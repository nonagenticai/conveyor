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
    /// A new campaign lacks its programme or project, or a write removes one of them.
    #[error("a campaign needs a programme and a project")]
    Unanchored,
    /// The campaign's project has no open work package.
    #[error("the campaign's project has no open work package")]
    NoWorkPackage,
}

/// Type the refusal of the `campaign_anchor_guard` trigger (0345).
pub fn campaign_write_error(error: sqlx::Error) -> CampaignStoreError {
    let constraint = error
        .as_database_error()
        .and_then(|database| database.constraint());
    if constraint == Some("campaign_anchor_required") {
        CampaignStoreError::Unanchored
    } else {
        CampaignStoreError::Database(error)
    }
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

/// Whether the project has an open work package, which then stays open until the transaction ends.
///
/// `accepted` is finished work and `cancelled` is dropped work: neither is work a new campaign can
/// do. `FOR SHARE` waits for a concurrent cancel or delete and reads the row again after it, so
/// the last package cannot disappear between this check and the campaign insert.
async fn hold_open_work_package_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let held: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'work_package' AND status = 'open'
          LIMIT 1
            FOR SHARE",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(held.is_some())
}

/// Insert one campaign row, for a project that has an open work package (RQ-13, MSP-3).
///
/// `campaign.create` and `gtm.campaign_create` both write through here, so the rule holds for
/// both. It is about creation only: an existing campaign never needs a work package.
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
    if !hold_open_work_package_tx(&mut *conn, tenant, project_id).await? {
        return Err(CampaignStoreError::NoWorkPackage);
    }
    let sql = format!(
        "INSERT INTO campaign
             (tenant_id, name, brief, accountable_seat, programme_id, project_id,
              strategy_set_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {CAMPAIGN_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(name)
        .bind(brief)
        .bind(accountable_seat)
        .bind(programme_id)
        .bind(project_id)
        .bind(strategy_set_id)
        .fetch_one(&mut *conn)
        .await
        .map_err(campaign_write_error)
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
///
/// Takes the board lock first. A caller that created the fields and then waited for the board
/// could meet another that holds the board and waits for the fields' unique names.
pub async fn ensure_lead_fields_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    board_id: Uuid,
) -> Result<HashMap<String, Uuid>, CampaignStoreError> {
    position::lock_board_tx(&mut *conn, tenant, board_id).await?;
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

// ── WP-M5 (C2): campaign-scoped diagnostic measurements ──────────────────────────────────
//
// A diagnostic is an append-only measured record of one campaign, pinned to an existing
// `analyse.*` action invocation. Every figure is read-time over the tenant's existing
// lead/qualification/handover/sales_transition/inference_call rows inside the measured window;
// no metric is accepted from the caller and no figure is a stored column elsewhere.

/// Failures that are more than a database error for a diagnostic insert.
#[derive(Debug, thiserror::Error)]
pub enum DiagnosticStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// This action invocation already has a campaign diagnostic
    /// (`uq_campaign_diagnostic_invocation`).
    #[error("this action invocation already has a campaign diagnostic")]
    Exists,
}

fn constraint_is(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .is_some_and(|name| name == constraint)
}

/// The read-time measured figures of one campaign inside `[start, end)`.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignMeasures {
    /// Campaign leads created inside the window.
    pub leads_count: i64,
    /// Campaign leads inside the window that consented to contact.
    pub consented_count: i64,
    /// Campaign leads whose latest qualification band is `qualified`.
    pub qualified_count: i64,
    /// Handover records for campaign leads inside the window.
    pub handovers_count: i64,
    /// Distinct campaign lead cards with a recorded sales transition inside the window.
    pub conversions: i64,
    /// Inference calls attributed to the provenance invocation.
    pub inference_calls: i64,
    /// Priced USD cost of those inference calls, derived at read time from `commercial_price`.
    pub cost_usd: f64,
}

/// Compute the campaign's measured figures at read time from the tenant's recorded rows.
///
/// The window is `[period_start, period_end)`. Every subquery binds the tenant explicitly; an
/// absent source contributes a measured zero, never an invented number.
pub async fn measure_campaign_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    period_start: DateTime<Utc>,
    period_end: DateTime<Utc>,
    analyse_action_invocation_id: Uuid,
) -> Result<CampaignMeasures, sqlx::Error> {
    sqlx::query_as::<_, CampaignMeasures>(
        "WITH campaign_leads AS (
             SELECT l.id, l.card_id, l.consent_to_contact
               FROM lead l
              WHERE l.tenant_id = $1
                AND l.campaign_id = $2
                AND l.created_at >= $3
                AND l.created_at < $4
         )
         SELECT
             (SELECT count(*) FROM campaign_leads)::bigint AS leads_count,
             (SELECT count(*) FROM campaign_leads
               WHERE consent_to_contact)::bigint AS consented_count,
             (SELECT count(*)
                FROM campaign_leads cl
                JOIN LATERAL (
                    SELECT lq.band
                      FROM lead_qualification lq
                     WHERE lq.tenant_id = $1 AND lq.card_id = cl.card_id
                     ORDER BY lq.created_at DESC, lq.id DESC
                     LIMIT 1
                ) latest ON TRUE
               WHERE latest.band = 'qualified')::bigint AS qualified_count,
             (SELECT count(*)
                FROM campaign_leads cl
                JOIN lead_handover h
                  ON h.tenant_id = $1 AND h.card_id = cl.card_id
                 AND h.created_at >= $3 AND h.created_at < $4)::bigint AS handovers_count,
             (SELECT count(DISTINCT cl.card_id)
                FROM campaign_leads cl
                JOIN sales_transition st
                  ON st.tenant_id = $1 AND st.card_id = cl.card_id
                 AND st.created_at >= $3 AND st.created_at < $4)::bigint AS conversions,
             (SELECT count(*)
                FROM inference_call ic
               WHERE ic.tenant_id = $1
                 AND ic.action_invocation_id = $5)::bigint AS inference_calls,
             (SELECT coalesce(round(sum(priced.cost), 6), 0)::double precision
                FROM (
                    SELECT CASE
                               WHEN pr.model IS NULL THEN NULL
                               WHEN pr.unit = 'token' THEN
                                   (ic.prompt_tokens::numeric * pr.input_usd_per_1m
                                    + ic.completion_tokens::numeric * pr.output_usd_per_1m)
                                   / 1000000
                               WHEN ic.usage_units IS NOT NULL THEN
                                   ic.usage_units * pr.unit_usd
                               ELSE NULL
                           END AS cost
                      FROM inference_call ic
                      LEFT JOIN commercial_price pr
                             ON pr.model = coalesce(ic.served_model, ic.model)
                            AND ((pr.unit = 'token' AND ic.usage_unit IS NULL)
                                 OR pr.unit = ic.usage_unit)
                     WHERE ic.tenant_id = $1
                       AND ic.action_invocation_id = $5
                ) priced) AS cost_usd",
    )
    .bind(tenant.as_uuid())
    .bind(campaign_id)
    .bind(period_start)
    .bind(period_end)
    .bind(analyse_action_invocation_id)
    .fetch_one(&mut *conn)
    .await
}

/// One `campaign_diagnostic` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignDiagnosticRecord {
    /// Row id.
    pub id: Uuid,
    /// The campaign measured.
    pub campaign_id: Uuid,
    /// The `analyse.*` invocation that produced the diagnostic, when still present after retention.
    pub analyse_action_invocation_id: Option<Uuid>,
    /// The diagnostics action name.
    pub action: String,
    /// The invocation's canonical input hash.
    pub input_hash: String,
    /// Always `ok`.
    pub outcome: String,
    /// Start of the measured window.
    pub period_start: DateTime<Utc>,
    /// End of the measured window.
    pub period_end: DateTime<Utc>,
    /// Campaign leads created inside the window.
    pub leads_count: i64,
    /// Campaign leads inside the window that consented to contact.
    pub consented_count: i64,
    /// Campaign leads whose latest qualification band is `qualified`.
    pub qualified_count: i64,
    /// Handover records for campaign leads inside the window.
    pub handovers_count: i64,
    /// Distinct campaign lead cards with a recorded sales transition inside the window.
    pub conversions: i64,
    /// Inference calls attributed to the provenance invocation.
    pub inference_calls: i64,
    /// Priced USD cost of those inference calls.
    pub cost_usd: f64,
    /// The measured figures with their provenance copy.
    pub measures: Value,
    /// Deterministic summary derived from the measured figures.
    pub summary: String,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A diagnostic to insert.
#[derive(Clone, Debug)]
pub struct NewCampaignDiagnostic<'a> {
    /// The campaign measured.
    pub campaign_id: Uuid,
    /// The `analyse.*` invocation.
    pub analyse_action_invocation_id: Uuid,
    /// The diagnostics action name.
    pub action: &'a str,
    /// The invocation's canonical input hash.
    pub input_hash: &'a str,
    /// Start of the measured window.
    pub period_start: DateTime<Utc>,
    /// End of the measured window.
    pub period_end: DateTime<Utc>,
    /// The measured figures.
    pub measures: &'a CampaignMeasures,
    /// The measured figures with their provenance copy.
    pub measures_json: &'a Value,
    /// Deterministic summary derived from the measured figures.
    pub summary: &'a str,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const DIAGNOSTIC_COLUMNS: &str = "id, campaign_id, analyse_action_invocation_id, action, \
                                  input_hash, outcome, period_start, period_end, leads_count, \
                                  consented_count, qualified_count, handovers_count, conversions, \
                                  inference_calls, cost_usd::double precision AS cost_usd, \
                                  measures, summary, created_by, created_at";

/// Insert one diagnostic; the unique index refuses a second diagnostic for the same
/// `action_invocation` in the tenant (one invocation is measured once).
pub async fn insert_campaign_diagnostic_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewCampaignDiagnostic<'_>,
) -> Result<CampaignDiagnosticRecord, DiagnosticStoreError> {
    let sql = format!(
        "INSERT INTO campaign_diagnostic
             (tenant_id, campaign_id, analyse_action_invocation_id, action, input_hash, outcome,
              period_start, period_end, leads_count, consented_count, qualified_count,
              handovers_count, conversions, inference_calls, cost_usd, measures, summary,
              created_by)
         VALUES ($1, $2, $3, $4, $5, 'ok', $6, $7, $8, $9, $10, $11, $12, $13,
                 $14::float8::numeric(18,6), $15, $16, $17)
         RETURNING {DIAGNOSTIC_COLUMNS}"
    );
    sqlx::query_as::<_, CampaignDiagnosticRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.campaign_id)
        .bind(new.analyse_action_invocation_id)
        .bind(new.action)
        .bind(new.input_hash)
        .bind(new.period_start)
        .bind(new.period_end)
        .bind(new.measures.leads_count)
        .bind(new.measures.consented_count)
        .bind(new.measures.qualified_count)
        .bind(new.measures.handovers_count)
        .bind(new.measures.conversions)
        .bind(new.measures.inference_calls)
        .bind(new.measures.cost_usd)
        .bind(new.measures_json)
        .bind(new.summary)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "uq_campaign_diagnostic_invocation") {
                DiagnosticStoreError::Exists
            } else {
                DiagnosticStoreError::Database(error)
            }
        })
}

/// Read one diagnostic of a campaign in the caller's tenant.
pub async fn get_campaign_diagnostic_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    diagnostic_id: Uuid,
) -> Result<Option<CampaignDiagnosticRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {DIAGNOSTIC_COLUMNS} FROM campaign_diagnostic
          WHERE tenant_id = $1 AND campaign_id = $2 AND id = $3"
    );
    sqlx::query_as::<_, CampaignDiagnosticRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(diagnostic_id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of a campaign's diagnostics in the caller's tenant, newest first.
pub async fn list_campaign_diagnostics_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<CampaignDiagnosticRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {DIAGNOSTIC_COLUMNS} FROM campaign_diagnostic
          WHERE tenant_id = $1
            AND campaign_id = $2
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    sqlx::query_as::<_, CampaignDiagnosticRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

// ── WP-IGC: campaign management lifecycle, targets, members and schedule (migration 0259) ─
//
// The management state lives beside the existing campaign row: `lifecycle_status` is the
// management lifecycle (`draft | active | paused | closed | archived`), separate from the
// legacy `status` column; the schedule window, the forward-compatible `budget_id` reference
// (no second budget table) and the optional `icp_profile_id` anchor are additive columns.
// Every lifecycle transition is appended to the append-only `campaign_transition` log.

/// Failures that are more than a database error for campaign management writes.
#[derive(Debug, thiserror::Error)]
pub enum CampaignManagementStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// The target is already assigned to the campaign (`campaign_target_id_key` /
    /// `campaign_target_ref_key`).
    #[error("this target is already assigned to the campaign")]
    TargetExists,
    /// The member is already assigned to the campaign with this role (`campaign_member_slot_key`).
    #[error("this member is already assigned to the campaign with this role")]
    MemberExists,
}

/// The management state of one campaign row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignManagementRecord {
    /// Row id.
    pub id: Uuid,
    /// Campaign name.
    pub name: String,
    /// The reviewed brief.
    pub brief: Value,
    /// The accountable marketing seat (`app_user.id`).
    pub accountable_seat: Uuid,
    /// The legacy creation status (`draft | active | archived`).
    pub status: String,
    /// The management lifecycle (`draft | active | paused | closed | archived`).
    pub lifecycle_status: String,
    /// Schedule window start, when set.
    pub schedule_start_at: Option<DateTime<Utc>>,
    /// Schedule window end, when set.
    pub schedule_end_at: Option<DateTime<Utc>>,
    /// Forward-compatible budget reference (the campaign budget work package owns the table).
    pub budget_id: Option<Uuid>,
    /// The ICP profile the campaign targets, when linked.
    pub icp_profile_id: Option<Uuid>,
    /// When the lifecycle last moved.
    pub lifecycle_updated_at: Option<DateTime<Utc>>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

const MANAGEMENT_COLUMNS: &str = "id, name, brief, accountable_seat, status, lifecycle_status, \
                                  schedule_start_at, schedule_end_at, budget_id, icp_profile_id, \
                                  lifecycle_updated_at, version, created_at, updated_at";

/// Read one campaign's management state in the caller's tenant.
pub async fn get_campaign_management_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<CampaignManagementRecord>, sqlx::Error> {
    let sql = format!("SELECT {MANAGEMENT_COLUMNS} FROM campaign WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as::<_, CampaignManagementRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// The nullable metadata fields `campaign.update` may change. A `None` field leaves the stored
/// value unchanged; `budget_id` and `icp_profile_id` are optional references.
#[derive(Clone, Debug, Default)]
pub struct CampaignManagementUpdate<'a> {
    /// New name, when supplied.
    pub name: Option<&'a str>,
    /// New reviewed brief, when supplied.
    pub brief: Option<&'a Value>,
    /// New accountable seat, when supplied.
    pub accountable_seat: Option<Uuid>,
    /// New forward-compatible budget reference, when supplied.
    pub budget_id: Option<Uuid>,
    /// New ICP profile link, when supplied.
    pub icp_profile_id: Option<Uuid>,
}

/// Update one campaign's metadata in the caller's tenant and bump its version.
pub async fn update_campaign_management_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    update: &CampaignManagementUpdate<'_>,
) -> Result<Option<CampaignManagementRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE campaign
            SET name = COALESCE($3, name),
                brief = COALESCE($4, brief),
                accountable_seat = COALESCE($5, accountable_seat),
                budget_id = COALESCE($6, budget_id),
                icp_profile_id = COALESCE($7, icp_profile_id),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {MANAGEMENT_COLUMNS}"
    );
    sqlx::query_as::<_, CampaignManagementRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(update.name)
        .bind(update.brief)
        .bind(update.accountable_seat)
        .bind(update.budget_id)
        .bind(update.icp_profile_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Move one campaign's lifecycle status from `from_status` to `to_status` (compare-and-set on
/// the current status) and bump its version. Returns `None` when the row is absent or its
/// lifecycle no longer equals `from_status`.
pub async fn set_campaign_lifecycle_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    from_status: &str,
    to_status: &str,
) -> Result<Option<CampaignManagementRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE campaign
            SET lifecycle_status = $4, lifecycle_updated_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND lifecycle_status = $3
          RETURNING {MANAGEMENT_COLUMNS}"
    );
    sqlx::query_as::<_, CampaignManagementRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(from_status)
        .bind(to_status)
        .fetch_optional(&mut *conn)
        .await
}

/// Set (or clear) one campaign's schedule window and bump its version.
pub async fn set_campaign_schedule_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    schedule_start_at: Option<DateTime<Utc>>,
    schedule_end_at: Option<DateTime<Utc>>,
) -> Result<Option<CampaignManagementRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE campaign
            SET schedule_start_at = $3, schedule_end_at = $4,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {MANAGEMENT_COLUMNS}"
    );
    sqlx::query_as::<_, CampaignManagementRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(schedule_start_at)
        .bind(schedule_end_at)
        .fetch_optional(&mut *conn)
        .await
}

/// One `campaign_transition` row (append-only).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignTransitionRecord {
    /// Row id.
    pub id: Uuid,
    /// The campaign whose lifecycle moved.
    pub campaign_id: Uuid,
    /// The lifecycle status before the write.
    pub from_status: String,
    /// The lifecycle status after the write.
    pub to_status: String,
    /// `update | pause | resume | close | archive`.
    pub action: String,
    /// The recording actor, when known.
    pub actor_id: Option<Uuid>,
    /// The optional reason supplied by the caller.
    pub reason: Option<String>,
    /// Extra structured facts (e.g. the changed fields of an update).
    pub meta: Value,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A transition to append.
#[derive(Clone, Debug)]
pub struct NewCampaignTransition<'a> {
    /// The campaign.
    pub campaign_id: Uuid,
    /// The lifecycle status before the write.
    pub from_status: &'a str,
    /// The lifecycle status after the write.
    pub to_status: &'a str,
    /// `update | pause | resume | close | archive`.
    pub action: &'a str,
    /// The recording actor, when known.
    pub actor_id: Option<Uuid>,
    /// The optional reason.
    pub reason: Option<&'a str>,
    /// Extra structured facts.
    pub meta: &'a Value,
}

const TRANSITION_COLUMNS: &str =
    "id, campaign_id, from_status, to_status, action, actor_id, reason, meta, created_at";

/// Append one lifecycle transition row.
pub async fn insert_campaign_transition_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewCampaignTransition<'_>,
) -> Result<CampaignTransitionRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO campaign_transition
             (tenant_id, campaign_id, from_status, to_status, action, actor_id, reason, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {TRANSITION_COLUMNS}"
    );
    sqlx::query_as::<_, CampaignTransitionRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.campaign_id)
        .bind(new.from_status)
        .bind(new.to_status)
        .bind(new.action)
        .bind(new.actor_id)
        .bind(new.reason)
        .bind(new.meta)
        .fetch_one(&mut *conn)
        .await
}

/// One page of a campaign's transitions in the caller's tenant, newest first.
pub async fn list_campaign_transitions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<CampaignTransitionRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {TRANSITION_COLUMNS} FROM campaign_transition
          WHERE tenant_id = $1
            AND campaign_id = $2
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    sqlx::query_as::<_, CampaignTransitionRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// One `campaign_target` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignTargetRecord {
    /// Row id.
    pub id: Uuid,
    /// The campaign.
    pub campaign_id: Uuid,
    /// `icp_profile | persona | segment | company | contact | lead | card | custom`.
    pub target_kind: String,
    /// The typed target id, when the target is a tenant row.
    pub target_id: Option<Uuid>,
    /// The target reference, when the target is not a tenant row.
    pub target_ref: Option<String>,
    /// Optional display label.
    pub label: String,
    /// Provenance of the assignment (`manual`, `icp`, ...).
    pub source: String,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A target assignment to insert.
#[derive(Clone, Debug)]
pub struct NewCampaignTarget<'a> {
    /// The campaign.
    pub campaign_id: Uuid,
    /// The target kind.
    pub target_kind: &'a str,
    /// The typed target id.
    pub target_id: Option<Uuid>,
    /// The target reference.
    pub target_ref: Option<&'a str>,
    /// Display label.
    pub label: &'a str,
    /// Assignment provenance.
    pub source: &'a str,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const TARGET_COLUMNS: &str = "id, campaign_id, target_kind, target_id, target_ref, label, \
                              source, created_by, created_at";

/// Insert one campaign target; a duplicate target slot refuses.
pub async fn insert_campaign_target_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewCampaignTarget<'_>,
) -> Result<CampaignTargetRecord, CampaignManagementStoreError> {
    let sql = format!(
        "INSERT INTO campaign_target
             (tenant_id, campaign_id, target_kind, target_id, target_ref, label, source,
              created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {TARGET_COLUMNS}"
    );
    sqlx::query_as::<_, CampaignTargetRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.campaign_id)
        .bind(new.target_kind)
        .bind(new.target_id)
        .bind(new.target_ref)
        .bind(new.label)
        .bind(new.source)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "campaign_target_id_key")
                || constraint_is(&error, "campaign_target_ref_key")
            {
                CampaignManagementStoreError::TargetExists
            } else {
                CampaignManagementStoreError::Database(error)
            }
        })
}

/// One page of a campaign's targets in the caller's tenant, newest first.
pub async fn list_campaign_targets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<CampaignTargetRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {TARGET_COLUMNS} FROM campaign_target
          WHERE tenant_id = $1
            AND campaign_id = $2
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    sqlx::query_as::<_, CampaignTargetRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// One `campaign_member` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignMemberRecord {
    /// Row id.
    pub id: Uuid,
    /// The campaign.
    pub campaign_id: Uuid,
    /// The assigned tenant member.
    pub user_id: Uuid,
    /// The role on the campaign.
    pub role: String,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A member assignment to insert.
#[derive(Clone, Debug)]
pub struct NewCampaignMember<'a> {
    /// The campaign.
    pub campaign_id: Uuid,
    /// The assigned tenant member.
    pub user_id: Uuid,
    /// The role on the campaign.
    pub role: &'a str,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const MEMBER_COLUMNS: &str = "id, campaign_id, user_id, role, created_by, created_at";

/// Insert one campaign member; a duplicate (campaign, user, role) refuses.
pub async fn insert_campaign_member_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewCampaignMember<'_>,
) -> Result<CampaignMemberRecord, CampaignManagementStoreError> {
    let sql = format!(
        "INSERT INTO campaign_member
             (tenant_id, campaign_id, user_id, role, created_by)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING {MEMBER_COLUMNS}"
    );
    sqlx::query_as::<_, CampaignMemberRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.campaign_id)
        .bind(new.user_id)
        .bind(new.role)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "campaign_member_slot_key") {
                CampaignManagementStoreError::MemberExists
            } else {
                CampaignManagementStoreError::Database(error)
            }
        })
}

/// One page of a campaign's members in the caller's tenant, newest first.
pub async fn list_campaign_members_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<CampaignMemberRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {MEMBER_COLUMNS} FROM campaign_member
          WHERE tenant_id = $1
            AND campaign_id = $2
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    sqlx::query_as::<_, CampaignMemberRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Whether a typed target id exists in the caller's tenant for `target_kind`.
///
/// Unknown kinds return `false`; the action layer validates the closed kind vocabulary before
/// calling this. A `custom` target is a reference, not a row, and is handled there.
pub async fn campaign_target_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    target_kind: &str,
    target_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let sql = match target_kind {
        "icp_profile" => {
            "SELECT EXISTS (SELECT 1 FROM icp_profile WHERE tenant_id = $1 AND id = $2)"
        }
        "persona" => "SELECT EXISTS (SELECT 1 FROM icp_persona WHERE tenant_id = $1 AND id = $2)",
        "segment" => "SELECT EXISTS (SELECT 1 FROM icp_segment WHERE tenant_id = $1 AND id = $2)",
        "company" => "SELECT EXISTS (SELECT 1 FROM company WHERE tenant_id = $1 AND id = $2)",
        "contact" => "SELECT EXISTS (SELECT 1 FROM contact WHERE tenant_id = $1 AND id = $2)",
        "lead" => "SELECT EXISTS (SELECT 1 FROM lead WHERE tenant_id = $1 AND id = $2)",
        "card" => "SELECT EXISTS (SELECT 1 FROM card WHERE tenant_id = $1 AND id = $2)",
        _ => return Ok(false),
    };
    sqlx::query_scalar(AssertSqlSafe(sql.to_owned()))
        .bind(tenant.as_uuid())
        .bind(target_id)
        .fetch_one(&mut *conn)
        .await
}
