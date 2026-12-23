#![forbid(unsafe_code)]
//! Wave E WP-E1 — the M3 sales pipeline store (local build-out).
//!
//! The typed sales records beside the existing board spine (D5): `sales_pipeline` (the board and
//! the M3 procedure stages), `company` and `contact` (typed `crm_company` / `crm_contact`
//! cards), `contact_company_link` (the typed card-to-card contact<->company relation, gap G5),
//! `opportunity` (the qualified `crm_lead` card plus its typed fields and links), `deal` (the
//! commercial record at the contract step) and `sales_step` (the M3 procedure step ledger: demo,
//! pricing, proposal, contract, onboarding).
//!
//! Every query takes the caller's tenant explicitly and binds `tenant_id`, on top of the
//! ENABLE + FORCE row-level security policy (`migrations/0247_sales_pipeline.sql`). This module
//! is transaction-only (`_tx`): the action layer opens the scoped transaction and the write and
//! its audit rows commit together.

use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::{Card, Code, TenantId};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::board::{self, BoardStoreError, NewCardType};
use crate::card::{self, CardStoreError, NewCard};
use crate::list::{self, ListStoreError};
use crate::position;

/// The card type code a sales company carries.
pub const COMPANY_CARD_TYPE_CODE: &str = "crm_company";
/// The card type code a sales contact carries.
pub const CONTACT_CARD_TYPE_CODE: &str = "crm_contact";
/// The M3 procedure key the pipeline row records.
pub const M3_PROCEDURE_KEY: &str = "sales.m3";
/// The `usage_event.kind` one gated, metered sales step writes.
pub const SALES_PAID_STEP_USAGE_KIND: &str = "sales_paid_step";
/// The five M3 procedure stages in order: demo, pricing, proposal, contract, onboarding.
pub const M3_STAGES: [&str; 5] = ["demo", "pricing", "proposal", "contract", "onboarding"];
/// The stages whose M3 step writes a governed document behind an approval gate.
pub const DOCUMENT_STAGES: [&str; 2] = ["proposal", "contract"];
/// The stages whose M3 step is a paid, licence-gated and metered generation step.
pub const PAID_STAGES: [&str; 1] = ["demo"];

/// One M3 procedure step descriptor.
#[derive(Clone, Copy, Debug)]
pub struct M3ProcedureStep {
    /// The stage name.
    pub stage: &'static str,
    /// The 1-based step position.
    pub position: i16,
    /// Whether the step writes a governed document.
    pub requires_document: bool,
    /// Whether the step parks on a server-side approval gate.
    pub requires_approval: bool,
    /// Whether the step is a paid generation step (licence-gated and metered).
    pub paid: bool,
    /// The bound default document-template key for a document-bearing step
    /// (`proposal.default` / `contract.default`, seeded by `seed/sales-templates.json`).
    pub template_key: Option<&'static str>,
    /// The bound default template version reference (`current`); `None` when no template is
    /// bound.
    pub template_version: Option<&'static str>,
}

/// The M3 procedure set: demo, pricing, proposal, contract, onboarding.
pub const M3_PROCEDURE: [M3ProcedureStep; 5] = [
    M3ProcedureStep {
        stage: "demo",
        position: 1,
        requires_document: false,
        requires_approval: false,
        paid: true,
        template_key: None,
        template_version: None,
    },
    M3ProcedureStep {
        stage: "pricing",
        position: 2,
        requires_document: false,
        requires_approval: false,
        paid: false,
        template_key: None,
        template_version: None,
    },
    M3ProcedureStep {
        stage: "proposal",
        position: 3,
        requires_document: true,
        requires_approval: true,
        paid: false,
        template_key: Some("proposal.default"),
        template_version: Some("current"),
    },
    M3ProcedureStep {
        stage: "contract",
        position: 4,
        requires_document: true,
        requires_approval: true,
        paid: false,
        template_key: Some("contract.default"),
        template_version: Some("current"),
    },
    M3ProcedureStep {
        stage: "onboarding",
        position: 5,
        requires_document: false,
        requires_approval: false,
        paid: false,
        template_key: None,
        template_version: None,
    },
];

/// Look up one M3 procedure step by stage name.
pub fn m3_step(stage: &str) -> Option<&'static M3ProcedureStep> {
    M3_PROCEDURE.iter().find(|step| step.stage == stage)
}

/// The next stage after `current` in the M3 sequence (`lead`/`qualified` -> `demo` -> ... ->
/// `won`); `None` for a terminal stage.
pub fn next_opportunity_stage(current: &str) -> Option<&'static str> {
    match current {
        "lead" | "qualified" => Some("demo"),
        "demo" => Some("pricing"),
        "pricing" => Some("proposal"),
        "proposal" => Some("contract"),
        "contract" => Some("onboarding"),
        "onboarding" => Some("won"),
        _ => None,
    }
}

/// Whether the stage name is one of the five M3 procedure stages.
pub fn is_m3_stage(stage: &str) -> bool {
    M3_STAGES.contains(&stage)
}

/// Failures that are more than a database error.
#[derive(Debug, thiserror::Error)]
pub enum SalesPipelineStoreError {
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
    /// The named lane is absent in the caller's tenant.
    #[error("the lane does not exist in this tenant")]
    ListNotFound,
    /// The lane belongs to another board.
    #[error("the lane is not on the given board")]
    ListBoardMismatch,
    /// The card type did not read back after ensure.
    #[error("the card type is missing after ensure")]
    MissingCardType,
}

/// One `sales_pipeline` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PipelineRecord {
    /// Row id.
    pub id: Uuid,
    /// Pipeline name.
    pub name: String,
    /// The board whose columns are the stages.
    pub board_id: Uuid,
    /// The owning project, when named.
    pub project_id: Option<Uuid>,
    /// The campaign programme the pipeline rolls up to, when named.
    pub campaign_id: Option<Uuid>,
    /// The procedure key (`sales.m3` by default).
    pub procedure_key: String,
    /// The stage names, as a JSON array of strings.
    pub stages: Value,
    /// `draft | active | archived`.
    pub status: String,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A pipeline to write.
#[derive(Clone, Debug)]
pub struct NewPipeline {
    /// Pipeline name.
    pub name: String,
    /// The board whose columns are the stages.
    pub board_id: Uuid,
    /// The owning project, when named.
    pub project_id: Option<Uuid>,
    /// The campaign, when named.
    pub campaign_id: Option<Uuid>,
    /// The procedure key.
    pub procedure_key: String,
    /// The stage names array.
    pub stages: Value,
}

/// One `company` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CompanyRecord {
    /// Row id.
    pub id: Uuid,
    /// The typed `crm_company` card.
    pub card_id: Uuid,
    /// Company name.
    pub name: String,
    /// Normalised domain, when recorded.
    pub domain: Option<String>,
    /// Website, when recorded.
    pub website: Option<String>,
    /// The accountable owner (`app_user.id`).
    pub owner_id: Uuid,
    /// Extra typed attributes.
    pub attributes: Value,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A company row to write (its card is created first).
#[derive(Clone, Debug)]
pub struct NewCompany {
    /// The typed `crm_company` card.
    pub card_id: Uuid,
    /// Company name.
    pub name: String,
    /// Normalised domain.
    pub domain: Option<String>,
    /// Website.
    pub website: Option<String>,
    /// The accountable owner.
    pub owner_id: Uuid,
    /// Extra typed attributes.
    pub attributes: Value,
}

/// One `contact` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ContactRecord {
    /// Row id.
    pub id: Uuid,
    /// The typed `crm_contact` card.
    pub card_id: Uuid,
    /// Contact name.
    pub name: String,
    /// Normalised email address, when recorded.
    pub email: Option<String>,
    /// Role/title, when recorded.
    pub title: Option<String>,
    /// The accountable owner (`app_user.id`).
    pub owner_id: Uuid,
    /// Extra typed attributes.
    pub attributes: Value,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A contact row to write (its card is created first).
#[derive(Clone, Debug)]
pub struct NewContact {
    /// The typed `crm_contact` card.
    pub card_id: Uuid,
    /// Contact name.
    pub name: String,
    /// Normalised email address.
    pub email: Option<String>,
    /// Role/title.
    pub title: Option<String>,
    /// The accountable owner.
    pub owner_id: Uuid,
    /// Extra typed attributes.
    pub attributes: Value,
}

/// One `contact_company_link` row (gap G5: the typed contact<->company card relation).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ContactCompanyLinkRecord {
    /// Row id.
    pub id: Uuid,
    /// The `crm_contact` card.
    pub contact_card_id: Uuid,
    /// The `crm_company` card.
    pub company_card_id: Uuid,
    /// The relation kind (`works_at`).
    pub relation: String,
    /// The role/title at the company, when recorded.
    pub role_title: Option<String>,
    /// Whether this is the contact's primary company.
    pub is_primary: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A typed contact<->company card link to write.
#[derive(Clone, Debug)]
pub struct NewContactCompanyLink {
    /// The `crm_contact` card.
    pub contact_card_id: Uuid,
    /// The `crm_company` card.
    pub company_card_id: Uuid,
    /// The relation kind.
    pub relation: String,
    /// The role/title at the company.
    pub role_title: Option<String>,
    /// Whether this is the contact's primary company.
    pub is_primary: bool,
    /// The recording user.
    pub created_by: Option<Uuid>,
}

/// One `lead_link` row (WP-M6: the typed lead/card <-> contact/company relation).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct LeadLinkRecord {
    /// Row id.
    pub id: Uuid,
    /// The `crm_lead` card.
    pub lead_card_id: Uuid,
    /// The linked `contact` row, when the target is a contact.
    pub contact_id: Option<Uuid>,
    /// The linked `company` row, when the target is a company.
    pub company_id: Option<Uuid>,
    /// The relation kind (`associated`).
    pub relation: String,
    /// Whether this is the lead's primary contact/company slot.
    pub is_primary: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A typed lead/card <-> contact/company link to write.
#[derive(Clone, Debug)]
pub struct NewLeadLink {
    /// The `crm_lead` card.
    pub lead_card_id: Uuid,
    /// The linked `contact` row, when the target is a contact.
    pub contact_id: Option<Uuid>,
    /// The linked `company` row, when the target is a company.
    pub company_id: Option<Uuid>,
    /// The relation kind.
    pub relation: String,
    /// Whether this is the lead's primary slot for the target kind.
    pub is_primary: bool,
    /// The recording user.
    pub created_by: Option<Uuid>,
}

/// One `opportunity` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct OpportunityRecord {
    /// Row id.
    pub id: Uuid,
    /// The typed `crm_lead` card.
    pub card_id: Uuid,
    /// The lead row, when the opportunity came from one.
    pub lead_id: Option<Uuid>,
    /// The pipeline, when bound.
    pub pipeline_id: Option<Uuid>,
    /// The linked company record, when linked.
    pub company_id: Option<Uuid>,
    /// The linked contact record, when linked.
    pub contact_id: Option<Uuid>,
    /// The pipeline stage.
    pub stage: String,
    /// The deal value in minor units (cents).
    pub amount_cents: i64,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// The win probability, 0-100.
    pub probability: i16,
    /// The accountable owner (`app_user.id`).
    pub owner_id: Uuid,
    /// The lead/opportunity source.
    pub source: String,
    /// The next action, when recorded.
    pub next_action: Option<String>,
    /// The expected close date, when recorded.
    pub expected_close_date: Option<NaiveDate>,
    /// Extra typed attributes.
    pub attributes: Value,
    /// When the current stage was entered.
    pub stage_entered_at: DateTime<Utc>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// An opportunity to write.
#[derive(Clone, Debug)]
pub struct NewOpportunity {
    /// The typed `crm_lead` card.
    pub card_id: Uuid,
    /// The lead row.
    pub lead_id: Option<Uuid>,
    /// The pipeline.
    pub pipeline_id: Option<Uuid>,
    /// The linked company record.
    pub company_id: Option<Uuid>,
    /// The linked contact record.
    pub contact_id: Option<Uuid>,
    /// The starting stage.
    pub stage: String,
    /// The value in minor units.
    pub amount_cents: i64,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// The win probability.
    pub probability: i16,
    /// The accountable owner.
    pub owner_id: Uuid,
    /// The source.
    pub source: String,
    /// The next action.
    pub next_action: Option<String>,
    /// The expected close date.
    pub expected_close_date: Option<NaiveDate>,
    /// Extra typed attributes.
    pub attributes: Value,
}

/// One `deal` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct DealRecord {
    /// Row id.
    pub id: Uuid,
    /// The opportunity the deal is opened from.
    pub opportunity_id: Uuid,
    /// The proposal governed document, when recorded.
    pub proposal_document_id: Option<Uuid>,
    /// The contract governed document, when recorded.
    pub contract_document_id: Option<Uuid>,
    /// `open | won | lost`.
    pub status: String,
    /// The snapshot deal value in minor units.
    pub amount_cents: i64,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// The accountable owner.
    pub owner_id: Uuid,
    /// The closing note, when recorded.
    pub note: Option<String>,
    /// When the deal was closed; `None` while open.
    pub closed_at: Option<DateTime<Utc>>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A deal to write.
#[derive(Clone, Debug)]
pub struct NewDeal {
    /// The opportunity the deal is opened from.
    pub opportunity_id: Uuid,
    /// The proposal governed document.
    pub proposal_document_id: Option<Uuid>,
    /// The contract governed document.
    pub contract_document_id: Option<Uuid>,
    /// The snapshot deal value in minor units.
    pub amount_cents: i64,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// The accountable owner.
    pub owner_id: Uuid,
    /// The closing note.
    pub note: Option<String>,
}

/// One `sales_step` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SalesStepRecord {
    /// Row id.
    pub id: Uuid,
    /// The opportunity the step belongs to.
    pub opportunity_id: Uuid,
    /// The opportunity's typed card.
    pub card_id: Uuid,
    /// One of the five M3 stages.
    pub stage: String,
    /// The 1-based procedure position.
    pub position: i16,
    /// `active | pending_approval | approved | completed | refused`.
    pub status: String,
    /// The governed document of a document-bearing step.
    pub document_id: Option<Uuid>,
    /// The approval gate of a document-bearing step.
    pub approval_id: Option<Uuid>,
    /// Whether a paid step was metered.
    pub paid: bool,
    /// The usage-ledger subject of a paid step.
    pub usage_subject: Option<String>,
    /// The step evidence.
    pub evidence: Value,
    /// The recording actor, when known.
    pub actor_id: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A sales step to write.
#[derive(Clone, Debug)]
pub struct NewSalesStep {
    /// The opportunity the step belongs to.
    pub opportunity_id: Uuid,
    /// The opportunity's typed card.
    pub card_id: Uuid,
    /// The stage.
    pub stage: String,
    /// The 1-based position.
    pub position: i16,
    /// The starting status.
    pub status: String,
    /// The step evidence.
    pub evidence: Value,
    /// The recording actor.
    pub actor_id: Option<Uuid>,
}

const PIPELINE_COLUMNS: &str = "id, name, board_id, project_id, campaign_id, procedure_key, \
                                stages, status, version, created_at, updated_at";
const COMPANY_COLUMNS: &str = "id, card_id, name, domain, website, owner_id, attributes, \
                               version, created_at, updated_at";
const CONTACT_COLUMNS: &str = "id, card_id, name, email, title, owner_id, attributes, version, \
                               created_at, updated_at";
const LINK_COLUMNS: &str = "id, contact_card_id, company_card_id, relation, role_title, \
                            is_primary, created_by, created_at";
const LEAD_LINK_COLUMNS: &str = "id, lead_card_id, contact_id, company_id, relation, is_primary, \
                                 created_by, created_at";
const OPPORTUNITY_COLUMNS: &str = "id, card_id, lead_id, pipeline_id, company_id, contact_id, \
                                   stage, amount_cents, currency, probability, owner_id, source, \
                                   next_action, expected_close_date, attributes, stage_entered_at, \
                                   version, created_at, updated_at";
const DEAL_COLUMNS: &str = "id, opportunity_id, proposal_document_id, contract_document_id, \
                            status, amount_cents, currency, owner_id, note, closed_at, version, \
                            created_at, updated_at";
const STEP_COLUMNS: &str = "id, opportunity_id, card_id, stage, position, status, document_id, \
                            approval_id, paid, usage_subject, evidence, actor_id, created_at, \
                            updated_at";

/// Insert one typed card (an existing `card_type` code is reused, a missing one is ensured) on
/// the named board lane. Mirrors `store::campaign::insert_lead_card_tx` for the contact and
/// company card types.
#[allow(clippy::too_many_arguments)]
pub async fn insert_typed_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    board_id: Uuid,
    list_id: Uuid,
    card_type_code: &str,
    card_type_label: &str,
    name: &str,
    created_by: Option<Uuid>,
    meta: &Value,
) -> Result<Card, SalesPipelineStoreError> {
    let lane = list::get_list_record_tx(&mut *conn, tenant, list_id)
        .await?
        .ok_or(SalesPipelineStoreError::ListNotFound)?;
    if lane.list.board_id != board_id {
        return Err(SalesPipelineStoreError::ListBoardMismatch);
    }
    let code = Code::parse(card_type_code)
        .map_err(|error| SalesPipelineStoreError::Board(error.into()))?;
    board::ensure_card_type_tx(&mut *conn, tenant, &NewCardType::new(code, card_type_label))
        .await?;
    let card_type = board::get_card_type_by_code_tx(&mut *conn, tenant, card_type_code)
        .await?
        .ok_or(SalesPipelineStoreError::MissingCardType)?;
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

/// Insert one sales pipeline row.
pub async fn insert_pipeline_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewPipeline,
) -> Result<PipelineRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO sales_pipeline
             (tenant_id, name, board_id, project_id, campaign_id, procedure_key, stages)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {PIPELINE_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&new.name)
        .bind(new.board_id)
        .bind(new.project_id)
        .bind(new.campaign_id)
        .bind(&new.procedure_key)
        .bind(&new.stages)
        .fetch_one(&mut *conn)
        .await
}

/// Read one sales pipeline row in the caller's tenant.
pub async fn get_pipeline_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<PipelineRecord>, sqlx::Error> {
    let sql =
        format!("SELECT {PIPELINE_COLUMNS} FROM sales_pipeline WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of sales pipelines, optionally filtered, newest first.
pub async fn list_pipelines_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    board_id: Option<Uuid>,
    campaign_id: Option<Uuid>,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<PipelineRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {PIPELINE_COLUMNS} FROM sales_pipeline
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::uuid IS NULL OR board_id = $3)
            AND ($4::uuid IS NULL OR campaign_id = $4)
            AND ($5::timestamptz IS NULL
                 OR (created_at, id) < ($5::timestamptz, $6::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $7"
    );
    let (cursor_at, cursor_id) = match after {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(board_id)
        .bind(campaign_id)
        .bind(cursor_at)
        .bind(cursor_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Insert one company row.
pub async fn insert_company_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewCompany,
) -> Result<CompanyRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO company
             (tenant_id, card_id, name, domain, website, owner_id, attributes)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {COMPANY_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.card_id)
        .bind(&new.name)
        .bind(new.domain.as_deref())
        .bind(new.website.as_deref())
        .bind(new.owner_id)
        .bind(&new.attributes)
        .fetch_one(&mut *conn)
        .await
}

/// Read one company row in the caller's tenant.
pub async fn get_company_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<CompanyRecord>, sqlx::Error> {
    let sql = format!("SELECT {COMPANY_COLUMNS} FROM company WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of companies, optionally filtered, newest first.
pub async fn list_companies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    owner_id: Option<Uuid>,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<CompanyRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {COMPANY_COLUMNS} FROM company
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR owner_id = $2)
            AND ($3::timestamptz IS NULL
                 OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let (cursor_at, cursor_id) = match after {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(owner_id)
        .bind(cursor_at)
        .bind(cursor_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Insert one contact row.
pub async fn insert_contact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewContact,
) -> Result<ContactRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO contact
             (tenant_id, card_id, name, email, title, owner_id, attributes)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {CONTACT_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.card_id)
        .bind(&new.name)
        .bind(new.email.as_deref())
        .bind(new.title.as_deref())
        .bind(new.owner_id)
        .bind(&new.attributes)
        .fetch_one(&mut *conn)
        .await
}

/// Read one contact row in the caller's tenant.
pub async fn get_contact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ContactRecord>, sqlx::Error> {
    let sql = format!("SELECT {CONTACT_COLUMNS} FROM contact WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of contacts, optionally filtered by owner and by the company the contact's card is
/// linked to through `contact_company_link`, newest first.
pub async fn list_contacts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    owner_id: Option<Uuid>,
    company_id: Option<Uuid>,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ContactRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {CONTACT_COLUMNS} FROM contact
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR owner_id = $2)
            AND ($3::uuid IS NULL OR EXISTS (
                SELECT 1
                  FROM contact_company_link l
                  JOIN company co
                    ON co.tenant_id = l.tenant_id AND co.card_id = l.company_card_id
                 WHERE l.tenant_id = contact.tenant_id
                   AND l.contact_card_id = contact.card_id
                   AND co.id = $3
            ))
            AND ($4::timestamptz IS NULL
                 OR (created_at, id) < ($4::timestamptz, $5::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $6"
    );
    let (cursor_at, cursor_id) = match after {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(owner_id)
        .bind(company_id)
        .bind(cursor_at)
        .bind(cursor_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Insert one typed contact<->company card link (gap G5).
pub async fn insert_contact_company_link_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewContactCompanyLink,
) -> Result<ContactCompanyLinkRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO contact_company_link
             (tenant_id, contact_card_id, company_card_id, relation, role_title, is_primary,
              created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {LINK_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.contact_card_id)
        .bind(new.company_card_id)
        .bind(&new.relation)
        .bind(new.role_title.as_deref())
        .bind(new.is_primary)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read the typed contact<->company link between two cards, when it exists.
pub async fn get_contact_company_link_by_cards_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    contact_card_id: Uuid,
    company_card_id: Uuid,
) -> Result<Option<ContactCompanyLinkRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {LINK_COLUMNS}
           FROM contact_company_link
          WHERE tenant_id = $1 AND contact_card_id = $2 AND company_card_id = $3"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(contact_card_id)
        .bind(company_card_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Read one typed contact<->company link by id.
pub async fn get_contact_company_link_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ContactCompanyLinkRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {LINK_COLUMNS} FROM contact_company_link
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One keyset page of typed contact<->company links, newest first.
pub async fn list_contact_company_links_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    contact_card_id: Option<Uuid>,
    company_card_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ContactCompanyLinkRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {LINK_COLUMNS}
           FROM contact_company_link
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR contact_card_id = $2)
            AND ($3::uuid IS NULL OR company_card_id = $3)
            AND ($4::timestamptz IS NULL OR (created_at, id) < ($4, $5))
          ORDER BY created_at DESC, id DESC
          LIMIT $6"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(contact_card_id)
        .bind(company_card_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Insert one typed lead/card <-> contact/company link.
pub async fn insert_lead_link_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewLeadLink,
) -> Result<LeadLinkRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO lead_link
             (tenant_id, lead_card_id, contact_id, company_id, relation, is_primary, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {LEAD_LINK_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.lead_card_id)
        .bind(new.contact_id)
        .bind(new.company_id)
        .bind(&new.relation)
        .bind(new.is_primary)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one typed lead link by id in the caller's tenant.
pub async fn get_lead_link_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<LeadLinkRecord>, sqlx::Error> {
    let sql = format!("SELECT {LEAD_LINK_COLUMNS} FROM lead_link WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Read the typed lead <-> contact link for a lead card and contact row, when it exists.
pub async fn get_lead_link_by_lead_contact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    lead_card_id: Uuid,
    contact_id: Uuid,
) -> Result<Option<LeadLinkRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {LEAD_LINK_COLUMNS}
           FROM lead_link
          WHERE tenant_id = $1 AND lead_card_id = $2 AND contact_id = $3"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(lead_card_id)
        .bind(contact_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Read the typed lead <-> company link for a lead card and company row, when it exists.
pub async fn get_lead_link_by_lead_company_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    lead_card_id: Uuid,
    company_id: Uuid,
) -> Result<Option<LeadLinkRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {LEAD_LINK_COLUMNS}
           FROM lead_link
          WHERE tenant_id = $1 AND lead_card_id = $2 AND company_id = $3"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(lead_card_id)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
}

/// One keyset page of typed lead links, newest first.
pub async fn list_lead_links_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    lead_card_id: Option<Uuid>,
    contact_id: Option<Uuid>,
    company_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<LeadLinkRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {LEAD_LINK_COLUMNS}
           FROM lead_link
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR lead_card_id = $2)
            AND ($3::uuid IS NULL OR contact_id = $3)
            AND ($4::uuid IS NULL OR company_id = $4)
            AND ($5::timestamptz IS NULL OR (created_at, id) < ($5, $6))
          ORDER BY created_at DESC, id DESC
          LIMIT $7"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(lead_card_id)
        .bind(contact_id)
        .bind(company_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Insert one opportunity row.
pub async fn insert_opportunity_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewOpportunity,
) -> Result<OpportunityRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO opportunity
             (tenant_id, card_id, lead_id, pipeline_id, company_id, contact_id, stage,
              amount_cents, currency, probability, owner_id, source, next_action,
              expected_close_date, attributes)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
         RETURNING {OPPORTUNITY_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.card_id)
        .bind(new.lead_id)
        .bind(new.pipeline_id)
        .bind(new.company_id)
        .bind(new.contact_id)
        .bind(&new.stage)
        .bind(new.amount_cents)
        .bind(&new.currency)
        .bind(new.probability)
        .bind(new.owner_id)
        .bind(&new.source)
        .bind(new.next_action.as_deref())
        .bind(new.expected_close_date)
        .bind(&new.attributes)
        .fetch_one(&mut *conn)
        .await
}

/// Read one opportunity row in the caller's tenant.
pub async fn get_opportunity_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<OpportunityRecord>, sqlx::Error> {
    let sql =
        format!("SELECT {OPPORTUNITY_COLUMNS} FROM opportunity WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of opportunities, optionally filtered, newest first.
pub async fn list_opportunities_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    pipeline_id: Option<Uuid>,
    stage: Option<&str>,
    owner_id: Option<Uuid>,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<OpportunityRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {OPPORTUNITY_COLUMNS} FROM opportunity
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR pipeline_id = $2)
            AND ($3::text IS NULL OR stage = $3)
            AND ($4::uuid IS NULL OR owner_id = $4)
            AND ($5::timestamptz IS NULL
                 OR (created_at, id) < ($5::timestamptz, $6::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $7"
    );
    let (cursor_at, cursor_id) = match after {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(pipeline_id)
        .bind(stage)
        .bind(owner_id)
        .bind(cursor_at)
        .bind(cursor_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Read the opportunity of a card, when the card has one.
pub async fn get_opportunity_by_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<OpportunityRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {OPPORTUNITY_COLUMNS} FROM opportunity
          WHERE tenant_id = $1 AND card_id = $2"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Update one opportunity's stage at the caller's expected version.
pub async fn update_opportunity_stage_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    stage: &str,
) -> Result<Option<OpportunityRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE opportunity
            SET stage = $4, stage_entered_at = now(), version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {OPPORTUNITY_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .bind(stage)
        .fetch_optional(&mut *conn)
        .await
}

/// Insert one deal row.
pub async fn insert_deal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewDeal,
) -> Result<DealRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO deal
             (tenant_id, opportunity_id, proposal_document_id, contract_document_id,
              amount_cents, currency, owner_id, note)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {DEAL_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.opportunity_id)
        .bind(new.proposal_document_id)
        .bind(new.contract_document_id)
        .bind(new.amount_cents)
        .bind(&new.currency)
        .bind(new.owner_id)
        .bind(new.note.as_deref())
        .fetch_one(&mut *conn)
        .await
}

/// Read one deal row in the caller's tenant.
pub async fn get_deal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<DealRecord>, sqlx::Error> {
    let sql = format!("SELECT {DEAL_COLUMNS} FROM deal WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of deals, optionally filtered, newest first.
pub async fn list_deals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    opportunity_id: Option<Uuid>,
    owner_id: Option<Uuid>,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<DealRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {DEAL_COLUMNS} FROM deal
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::uuid IS NULL OR opportunity_id = $3)
            AND ($4::uuid IS NULL OR owner_id = $4)
            AND ($5::timestamptz IS NULL
                 OR (created_at, id) < ($5::timestamptz, $6::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $7"
    );
    let (cursor_at, cursor_id) = match after {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(opportunity_id)
        .bind(owner_id)
        .bind(cursor_at)
        .bind(cursor_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Read the deal opened from an opportunity, when one exists.
pub async fn get_deal_by_opportunity_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    opportunity_id: Uuid,
) -> Result<Option<DealRecord>, sqlx::Error> {
    let sql =
        format!("SELECT {DEAL_COLUMNS} FROM deal WHERE tenant_id = $1 AND opportunity_id = $2");
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(opportunity_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Close one open deal at the caller's expected version.
pub async fn update_deal_closed_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    status: &str,
    note: Option<&str>,
) -> Result<Option<DealRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE deal
            SET status = $4, note = COALESCE($5, note), closed_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status = 'open'
          RETURNING {DEAL_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .bind(status)
        .bind(note)
        .fetch_optional(&mut *conn)
        .await
}

/// Insert one M3 procedure step row.
pub async fn insert_sales_step_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewSalesStep,
) -> Result<SalesStepRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO sales_step
             (tenant_id, opportunity_id, card_id, stage, position, status, evidence, actor_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {STEP_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.opportunity_id)
        .bind(new.card_id)
        .bind(&new.stage)
        .bind(new.position)
        .bind(&new.status)
        .bind(&new.evidence)
        .bind(new.actor_id)
        .fetch_one(&mut *conn)
        .await
}

/// Read one opportunity's step row for a stage.
pub async fn get_sales_step_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    opportunity_id: Uuid,
    stage: &str,
) -> Result<Option<SalesStepRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {STEP_COLUMNS} FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = $3"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(opportunity_id)
        .bind(stage)
        .fetch_optional(&mut *conn)
        .await
}

/// Every step of one opportunity in procedure order.
pub async fn list_sales_steps_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    opportunity_id: Uuid,
) -> Result<Vec<SalesStepRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {STEP_COLUMNS} FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2
          ORDER BY position, id"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(opportunity_id)
        .fetch_all(&mut *conn)
        .await
}

/// Attach a governed document and its approval gate to an active step.
pub async fn attach_step_document_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    step_id: Uuid,
    document_id: Uuid,
    approval_id: Uuid,
    evidence: &Value,
) -> Result<Option<SalesStepRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE sales_step
            SET document_id = $3, approval_id = $4, status = 'pending_approval',
                evidence = $5, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'active'
          RETURNING {STEP_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(step_id)
        .bind(document_id)
        .bind(approval_id)
        .bind(evidence)
        .fetch_optional(&mut *conn)
        .await
}

/// Set one step's status.
pub async fn set_step_status_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    step_id: Uuid,
    status: &str,
) -> Result<Option<SalesStepRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE sales_step
            SET status = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {STEP_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(step_id)
        .bind(status)
        .fetch_optional(&mut *conn)
        .await
}

/// Record the licence-gated, metered usage subject on one sales step.
pub async fn mark_step_paid_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    step_id: Uuid,
    usage_subject: &str,
    evidence: &Value,
) -> Result<Option<SalesStepRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE sales_step
            SET paid = true, usage_subject = $3, evidence = $4, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {STEP_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(step_id)
        .bind(usage_subject)
        .bind(evidence)
        .fetch_optional(&mut *conn)
        .await
}
