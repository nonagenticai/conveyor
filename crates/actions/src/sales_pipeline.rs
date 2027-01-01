#![forbid(unsafe_code)]
//! Wave E WP-E1 — M3 sales pipeline actions (local build-out).
//!
//! The sales pipeline rides the existing board/card spine (D5): a qualified `crm_lead` card from
//! an accepted marketing handover becomes a typed `opportunity` carrying its typed fields
//! (value, stage, source, next action, expected close), its owner and its linked company/contact
//! cards. That handover also gives a captured website prospect the typed `lead` row with an
//! accountable seat that `opportunity.create` requires (#4769). Companies and contacts are typed
//! `crm_company` / `crm_contact` cards plus their typed rows; their membership is the typed
//! card-to-card relation `contact.link_company` (gap G5).
//!
//! The M3 procedure set (`sales.m3`) is demo, pricing, proposal, contract and onboarding.
//! `opportunity.advance` walks the stages in order; `opportunity.step_document` produces the
//! proposal and contract as governed documents (stored and versioned in `document` /
//! `revision`) behind server-side `approvals.*` gates (`sales.proposal`, `sales.contract`), and
//! the advance past those stages refuses until the approval row is approved by a distinct
//! principal (the approval store refuses the requester and the bound job cannot request/finish
//! its own sale). `opportunity.paid_step` gates a paid stage on the tenant's licence row before
//! any write and records the unit in the tenant's `usage_event` ledger.
//!
//! Every write is transaction-scoped (`_tx`), every id is resolved in the caller's tenant before
//! a write, and a refusal leaves no row behind.

use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{approval_error, invalid, store_error};
use crate::documents::{DOCUMENT_CREATED, document_error, emit_document_event};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

use store::sales_pipeline::{
    M3_PROCEDURE, M3_PROCEDURE_KEY, M3_STAGES, SALES_PAID_STEP_USAGE_KIND,
};

// ── shared helpers ────────────────────────────────────────────────────────────────────────

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

/// Whether the caller must be refused as the job bound to the sales card.
///
/// The trusted identity is the server-side `HandlerCtx` principal (`actor_id` / `actor_kind`),
/// never the caller-supplied `job_binding_id`. A card with no bound job has nothing to refuse.
/// A human (`actor_kind == "user"`) is not the bound job and remains allowed. For a non-user
/// caller on a bound card:
///
/// * the caller is the bound job when the card's binding is the caller's active
///   `capability_agent` principal (the binding's direct executor agent or one of its process
///   step agents), or when the caller is the binding procedure's owner actor — the principal
///   `process.step` runs as — or when the caller declares the card's own binding;
/// * the caller is provably a different job when it resolves to at least one active
///   `capability_agent` principal and none of those agents is bound to the card's binding; and
/// * every other non-user caller (an unresolvable service actor, a human principal presented as
///   an agent, a nil actor) fails closed: we cannot prove it is a different job.
///
/// A caller-supplied binding that differs from the card's is never evidence of a different job;
/// it is recorded for attribution only.
pub(crate) async fn caller_is_bound_job(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    card_job_binding_id: Option<Uuid>,
    declared_job_binding_id: Option<Uuid>,
) -> Result<bool, ActionError> {
    let Some(bound) = card_job_binding_id else {
        return Ok(false);
    };
    if ctx.actor_kind == "user" {
        return Ok(false);
    }
    // A declared binding equal to the card's own binding is a refusal signal (one-way: a
    // different declaration proves nothing about the caller).
    if declared_job_binding_id == Some(bound) {
        return Ok(true);
    }
    let binding = match store::organisation::job_binding_get_tx(&mut *conn, ctx.tenant, bound).await
    {
        Ok(binding) => binding,
        Err(store::organisation::OrganisationStoreError::NotFound(_)) => {
            // The card names a binding that no longer resolves in this tenant; fail closed.
            return Ok(true);
        }
        Err(store::organisation::OrganisationStoreError::Database(error)) => {
            return Err(store_error(error, ctx.action));
        }
        Err(other) => {
            tracing::error!(%other, action = ctx.action, "sales bound-job binding read");
            return Err(ActionError::internal());
        }
    };
    let mut bound_agents: Vec<Uuid> = Vec::new();
    if let Some(agent_id) = binding.capability_agent_id {
        bound_agents.push(agent_id);
    }
    if let Some(process_id) = binding.process_id {
        let process_agents =
            store::process::process_agent_ids_tx(&mut *conn, ctx.tenant, process_id)
                .await
                .map_err(|error| store_error(error, ctx.action))?;
        bound_agents.extend(process_agents);
        let process = store::process::get_process_tx(&mut *conn, ctx.tenant, process_id)
            .await
            .map_err(|error| match error {
                store::process::ProcessStoreError::Database(error) => {
                    store_error(error, ctx.action)
                }
                other => {
                    tracing::error!(%other, action = ctx.action, "sales bound-job process read");
                    ActionError::internal()
                }
            })?;
        if !ctx.actor_id.is_nil()
            && process.and_then(|process| process.owner_user_id) == Some(ctx.actor_id)
        {
            // The procedure executor acts as the process owner with kind `service`; that
            // actor is the bound job itself and cannot approve or close its own card.
            return Ok(true);
        }
    }
    let caller_agents =
        store::identity::actor_capability_agents_tx(&mut *conn, ctx.tenant, ctx.actor_id)
            .await
            .map_err(|error| store_error(error, ctx.action))?;
    if caller_agents.is_empty() {
        // No trusted capability-agent principal: cannot prove the caller is a different job.
        return Ok(true);
    }
    Ok(caller_agents.iter().any(|id| bound_agents.contains(id)))
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn pipeline_error(
    error: store::sales_pipeline::SalesPipelineStoreError,
    action: &str,
) -> ActionError {
    use store::sales_pipeline::SalesPipelineStoreError as E;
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
                    tracing::error!(%other, action, "sales pipeline lane error");
                    ActionError::internal()
                }
            },
            other => {
                tracing::error!(%other, action, "sales pipeline board error");
                ActionError::internal()
            }
        },
        E::List(error) => match error {
            store::ListStoreError::Database(error) => store_error(error, action),
            store::ListStoreError::Parent(parent) => crate::control::parent_error(parent, action),
            other => {
                tracing::error!(%other, action, "sales pipeline lane error");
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
        E::ListNotFound => ActionError::resource_not_found("such list"),
        E::ListBoardMismatch => invalid(
            "list_id",
            "invalid_value",
            "the lane is not on the given board",
        ),
        E::MissingCardType => ActionError::internal(),
    }
}

fn require_non_blank(field: &str, raw: &str) -> Result<String, ActionError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(invalid(field, "required", "must not be empty"));
    }
    Ok(trimmed.to_owned())
}

fn normalize_currency(raw: &str) -> Result<String, ActionError> {
    let code = raw.trim().to_ascii_uppercase();
    if code.chars().count() != 3 || !code.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(invalid(
            "currency",
            "invalid_value",
            "currency must be a 3-letter ISO 4217 code",
        ));
    }
    Ok(code)
}

fn normalize_domain(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    (!trimmed.is_empty()).then_some(trimmed)
}

fn optional_trimmed(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn list_cursor(cursor: Option<&str>) -> Result<Option<(DateTime<Utc>, Uuid)>, ActionError> {
    match cursor {
        None => Ok(None),
        Some(raw) => store::actions::decode_time_cursor(raw)
            .map(Some)
            .ok_or_else(|| {
                invalid(
                    "cursor",
                    "invalid_cursor",
                    "not a cursor this service issued",
                )
            }),
    }
}

fn object_or_empty(field: &str, raw: Value) -> Result<Value, ActionError> {
    match raw {
        Value::Null => Ok(json!({})),
        value if value.is_object() => Ok(value),
        _ => Err(invalid(field, "invalid_value", "must be a JSON object")),
    }
}

async fn require_active_member(
    tx: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
    field: &str,
    action: &str,
) -> Result<(), ActionError> {
    if !store::campaign::is_tenant_member_tx(&mut *tx, tenant, user_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(invalid(
            field,
            "invalid_value",
            "must be an active member of this tenant",
        ));
    }
    Ok(())
}

async fn require_card_of_type(
    tx: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    expected: &str,
    field: &str,
    action: &str,
) -> Result<store::card::CardRecord, ActionError> {
    let record = store::card::get_card_record_tx(&mut *tx, tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    if record.card_type_code != expected {
        return Err(invalid(
            field,
            "card_type_mismatch",
            format!(
                "the card must be a {expected} card, got {}",
                record.card_type_code
            ),
        ));
    }
    Ok(record)
}

fn procedure_out() -> Vec<ProcedureStepOut> {
    M3_PROCEDURE
        .iter()
        .map(|step| ProcedureStepOut {
            stage: step.stage.to_owned(),
            position: step.position,
            requires_document: step.requires_document,
            requires_approval: step.requires_approval,
            paid: step.paid,
            template_key: step.template_key.map(str::to_owned),
            template_version: step.template_version.map(str::to_owned),
        })
        .collect()
}

fn pipeline_out(record: store::sales_pipeline::PipelineRecord) -> PipelineOut {
    PipelineOut {
        id: record.id,
        name: record.name,
        board_id: record.board_id,
        project_id: record.project_id,
        campaign_id: record.campaign_id,
        procedure_key: record.procedure_key,
        stages: record.stages,
        procedure: procedure_out(),
        status: record.status,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn company_out(record: store::sales_pipeline::CompanyRecord) -> CompanyOut {
    CompanyOut {
        id: record.id,
        card_id: record.card_id,
        name: record.name,
        domain: record.domain,
        website: record.website,
        owner_id: record.owner_id,
        attributes: record.attributes,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn contact_out(record: store::sales_pipeline::ContactRecord) -> ContactOut {
    ContactOut {
        id: record.id,
        card_id: record.card_id,
        name: record.name,
        email: record.email,
        title: record.title,
        owner_id: record.owner_id,
        attributes: record.attributes,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn link_out(record: store::sales_pipeline::ContactCompanyLinkRecord) -> LinkOut {
    LinkOut {
        id: record.id,
        contact_card_id: record.contact_card_id,
        company_card_id: record.company_card_id,
        relation: record.relation,
        role_title: record.role_title,
        is_primary: record.is_primary,
        created_by: record.created_by,
        created_at: record.created_at,
    }
}

fn lead_link_out(record: store::sales_pipeline::LeadLinkRecord) -> LeadLinkOut {
    LeadLinkOut {
        id: record.id,
        lead_card_id: record.lead_card_id,
        contact_id: record.contact_id,
        company_id: record.company_id,
        relation: record.relation,
        is_primary: record.is_primary,
        created_by: record.created_by,
        created_at: record.created_at,
    }
}

fn step_out(record: store::sales_pipeline::SalesStepRecord) -> SalesStepOut {
    SalesStepOut {
        id: record.id,
        opportunity_id: record.opportunity_id,
        card_id: record.card_id,
        stage: record.stage,
        position: record.position,
        status: record.status,
        document_id: record.document_id,
        approval_id: record.approval_id,
        paid: record.paid,
        usage_subject: record.usage_subject,
        evidence: record.evidence,
        actor_id: record.actor_id,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn opportunity_out(
    record: store::sales_pipeline::OpportunityRecord,
    steps: Vec<SalesStepOut>,
) -> OpportunityOut {
    OpportunityOut {
        id: record.id,
        card_id: record.card_id,
        lead_id: record.lead_id,
        pipeline_id: record.pipeline_id,
        company_id: record.company_id,
        contact_id: record.contact_id,
        stage: record.stage,
        amount_cents: record.amount_cents,
        currency: record.currency,
        probability: record.probability,
        owner_id: record.owner_id,
        source: record.source,
        next_action: record.next_action,
        expected_close_date: record.expected_close_date,
        attributes: record.attributes,
        stage_entered_at: record.stage_entered_at,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
        steps,
    }
}

fn deal_out(record: store::sales_pipeline::DealRecord) -> DealOut {
    DealOut {
        id: record.id,
        opportunity_id: record.opportunity_id,
        proposal_document_id: record.proposal_document_id,
        contract_document_id: record.contract_document_id,
        status: record.status,
        amount_cents: record.amount_cents,
        currency: record.currency,
        owner_id: record.owner_id,
        note: record.note,
        closed_at: record.closed_at,
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

// ── pipeline.* ────────────────────────────────────────────────────────────────────────────

/// `pipeline.create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PipelineCreateIn {
    /// The pipeline name.
    pub name: String,
    /// The existing board whose columns are the pipeline stages.
    pub board_id: Uuid,
    /// The owning project, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// The campaign programme the pipeline rolls up to, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<Uuid>,
    /// The procedure key; `sales.m3` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub procedure_key: Option<String>,
    /// The stage names; the M3 stages when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stages: Option<Vec<String>>,
}

/// One M3 procedure step descriptor as every procedure read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProcedureStepOut {
    /// The stage name (demo, pricing, proposal, contract, onboarding).
    pub stage: String,
    /// The 1-based position.
    pub position: i16,
    /// Whether the step writes a governed document.
    pub requires_document: bool,
    /// Whether the step parks on an approval gate.
    pub requires_approval: bool,
    /// Whether the step is a paid generation step.
    pub paid: bool,
    /// The bound default document-template key for a document-bearing step, when one is bound.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_key: Option<String>,
    /// The bound default template version reference (`current`), when a template is bound.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_version: Option<String>,
}

/// A sales pipeline.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PipelineOut {
    /// Row id.
    pub id: Uuid,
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
    /// The stage names.
    pub stages: Value,
    /// The M3 procedure set.
    pub procedure: Vec<ProcedureStepOut>,
    /// `draft | active | archived`.
    pub status: String,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// `pipeline.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PipelineGetIn {
    /// The pipeline id.
    pub pipeline_id: Uuid,
}

/// `pipeline.list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PipelineListIn {
    /// Only pipelines in this status (`draft | active | archived`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Only pipelines over this board.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board_id: Option<Uuid>,
    /// Only pipelines anchored to this campaign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<Uuid>,
    /// Opaque cursor from the previous page; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size, default 50, max 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// Create one sales pipeline over an existing board.
#[crate::action(
    name = "pipeline.create",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pipeline_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PipelineCreateIn,
) -> Result<HandlerOutput<PipelineOut>, ActionError> {
    let action = "pipeline.create";
    let name = require_non_blank("name", &input.name)?;
    if store::board::get_board_tx(&mut *tx, ctx.tenant, input.board_id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::resource_not_found("such board"));
    }
    if let Some(project_id) = input.project_id
        && !store::campaign::project_exists_tx(&mut *tx, ctx.tenant, project_id)
            .await
            .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::resource_not_found("such project"));
    }
    if let Some(campaign_id) = input.campaign_id
        && store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, campaign_id)
            .await
            .map_err(|error| store_error(error, action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such campaign"));
    }
    let procedure_key =
        optional_trimmed(input.procedure_key).unwrap_or_else(|| M3_PROCEDURE_KEY.to_owned());
    let stages = match input.stages {
        None => Value::Array(M3_STAGES.iter().map(|stage| json!(stage)).collect()),
        Some(stages) => {
            if stages.is_empty() {
                return Err(invalid(
                    "stages",
                    "required",
                    "at least one stage is required",
                ));
            }
            let mut names = Vec::with_capacity(stages.len());
            for stage in stages {
                let stage = stage.trim();
                if stage.is_empty() {
                    return Err(invalid(
                        "stages",
                        "invalid_value",
                        "every stage name must be non-blank",
                    ));
                }
                names.push(Value::String(stage.to_owned()));
            }
            Value::Array(names)
        }
    };
    let record = store::sales_pipeline::insert_pipeline_tx(
        &mut *tx,
        ctx.tenant,
        &store::sales_pipeline::NewPipeline {
            name,
            board_id: input.board_id,
            project_id: input.project_id,
            campaign_id: input.campaign_id,
            procedure_key,
            stages,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(pipeline_out(record)))
}

/// Read one sales pipeline with the M3 procedure set.
#[crate::action(
    name = "pipeline.get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pipeline_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PipelineGetIn,
) -> Result<HandlerOutput<PipelineOut>, ActionError> {
    let record = store::sales_pipeline::get_pipeline_tx(&mut *tx, ctx.tenant, input.pipeline_id)
        .await
        .map_err(|error| store_error(error, "pipeline.get"))?
        .ok_or_else(|| ActionError::resource_not_found("such pipeline"))?;
    Ok(HandlerOutput::ok(pipeline_out(record)))
}

/// One page of the tenant's sales pipelines, newest first.
#[crate::action(
    name = "pipeline.list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pipeline_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PipelineListIn,
) -> Result<Page<PipelineOut>, ActionError> {
    let action = "pipeline.list";
    let status = optional_trimmed(input.status);
    if let Some(status) = status.as_deref()
        && !matches!(status, "draft" | "active" | "archived")
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be draft, active or archived",
        ));
    }
    let limit = store::actions::clamp_limit(input.limit);
    let cursor = list_cursor(input.cursor.as_deref())?;
    let mut rows = store::sales_pipeline::list_pipelines_tx(
        &mut *tx,
        ctx.tenant,
        status.as_deref(),
        input.board_id,
        input.campaign_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(pipeline_out).collect(),
        next_cursor,
    })
}

// ── company.* ─────────────────────────────────────────────────────────────────────────────

/// `company.create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CompanyCreateIn {
    /// The company name.
    pub name: String,
    /// The accountable owner (`app_user.id`), an active member of the tenant.
    pub owner_id: Uuid,
    /// The CRM board that carries the typed `crm_company` card.
    pub board_id: Uuid,
    /// The lane the card is born in.
    pub list_id: Uuid,
    /// The company domain; normalised to lower case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// The company website.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// Extra typed attributes (a JSON object).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Value>,
}

/// A typed company record beside its `crm_company` card.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CompanyOut {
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
    /// The accountable owner.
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

/// `company.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CompanyGetIn {
    /// The company id.
    pub company_id: Uuid,
}

/// `company.list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompanyListIn {
    /// Only companies owned by this user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Uuid>,
    /// Opaque cursor from the previous page; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size, default 50, max 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// Create a typed company and its `crm_company` card.
#[crate::action(
    name = "company.create",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn company_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CompanyCreateIn,
) -> Result<HandlerOutput<CompanyOut>, ActionError> {
    let action = "company.create";
    let name = require_non_blank("name", &input.name)?;
    require_active_member(&mut *tx, ctx.tenant, input.owner_id, "owner_id", action).await?;
    let domain = input.domain.as_deref().and_then(normalize_domain);
    let website = optional_trimmed(input.website);
    let attributes = object_or_empty("attributes", input.attributes.unwrap_or(Value::Null))?;
    let meta = json!({
        "sales_company": true,
        "owner_id": input.owner_id.to_string(),
    });
    let card = store::sales_pipeline::insert_typed_card_tx(
        &mut *tx,
        ctx.tenant,
        input.board_id,
        input.list_id,
        store::sales_pipeline::COMPANY_CARD_TYPE_CODE,
        "CRM company",
        &name,
        recorded_actor(ctx.actor_id),
        &meta,
    )
    .await
    .map_err(|error| pipeline_error(error, action))?;
    let record = store::sales_pipeline::insert_company_tx(
        &mut *tx,
        ctx.tenant,
        &store::sales_pipeline::NewCompany {
            card_id: card.id,
            name,
            domain,
            website,
            owner_id: input.owner_id,
            attributes,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(company_out(record)))
}

/// Read one company record.
#[crate::action(
    name = "company.get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn company_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CompanyGetIn,
) -> Result<HandlerOutput<CompanyOut>, ActionError> {
    let record = store::sales_pipeline::get_company_tx(&mut *tx, ctx.tenant, input.company_id)
        .await
        .map_err(|error| store_error(error, "company.get"))?
        .ok_or_else(|| ActionError::resource_not_found("such company"))?;
    Ok(HandlerOutput::ok(company_out(record)))
}

/// One page of the tenant's companies, newest first.
#[crate::action(
    name = "company.list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn company_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CompanyListIn,
) -> Result<Page<CompanyOut>, ActionError> {
    let action = "company.list";
    let limit = store::actions::clamp_limit(input.limit);
    let cursor = list_cursor(input.cursor.as_deref())?;
    let mut rows = store::sales_pipeline::list_companies_tx(
        &mut *tx,
        ctx.tenant,
        input.owner_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(company_out).collect(),
        next_cursor,
    })
}

// ── contact.* ─────────────────────────────────────────────────────────────────────────────

/// `contact.create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContactCreateIn {
    /// The contact name.
    pub name: String,
    /// The accountable owner (`app_user.id`), an active member of the tenant.
    pub owner_id: Uuid,
    /// The CRM board that carries the typed `crm_contact` card.
    pub board_id: Uuid,
    /// The lane the card is born in.
    pub list_id: Uuid,
    /// The contact email; normalised to lower case and validated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The contact's role/title at the company.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Extra typed attributes (a JSON object).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Value>,
}

/// A typed contact record beside its `crm_contact` card.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContactOut {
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
    /// The accountable owner.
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

/// `contact.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContactGetIn {
    /// The contact id.
    pub contact_id: Uuid,
}

/// `contact.list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContactListIn {
    /// Only contacts owned by this user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Uuid>,
    /// Only contacts whose card is linked to this company through `contact_company_link`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_id: Option<Uuid>,
    /// Opaque cursor from the previous page; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size, default 50, max 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// Create a typed contact and its `crm_contact` card.
#[crate::action(
    name = "contact.create",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contact_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContactCreateIn,
) -> Result<HandlerOutput<ContactOut>, ActionError> {
    let action = "contact.create";
    let name = require_non_blank("name", &input.name)?;
    require_active_member(&mut *tx, ctx.tenant, input.owner_id, "owner_id", action).await?;
    let email = match input
        .email
        .as_deref()
        .map(str::trim)
        .filter(|raw| !raw.is_empty())
    {
        None => None,
        Some(raw) => Some(crate::lead::normalize_address(raw).map_err(|_| {
            invalid(
                "email",
                "invalid_address",
                "the contact email is not a valid email address",
            )
        })?),
    };
    let title = optional_trimmed(input.title);
    let attributes = object_or_empty("attributes", input.attributes.unwrap_or(Value::Null))?;
    let meta = json!({
        "sales_contact": true,
        "owner_id": input.owner_id.to_string(),
    });
    let card = store::sales_pipeline::insert_typed_card_tx(
        &mut *tx,
        ctx.tenant,
        input.board_id,
        input.list_id,
        store::sales_pipeline::CONTACT_CARD_TYPE_CODE,
        "CRM contact",
        &name,
        recorded_actor(ctx.actor_id),
        &meta,
    )
    .await
    .map_err(|error| pipeline_error(error, action))?;
    let record = store::sales_pipeline::insert_contact_tx(
        &mut *tx,
        ctx.tenant,
        &store::sales_pipeline::NewContact {
            card_id: card.id,
            name,
            email,
            title,
            owner_id: input.owner_id,
            attributes,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(contact_out(record)))
}

/// Read one contact record.
#[crate::action(
    name = "contact.get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contact_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContactGetIn,
) -> Result<HandlerOutput<ContactOut>, ActionError> {
    let record = store::sales_pipeline::get_contact_tx(&mut *tx, ctx.tenant, input.contact_id)
        .await
        .map_err(|error| store_error(error, "contact.get"))?
        .ok_or_else(|| ActionError::resource_not_found("such contact"))?;
    Ok(HandlerOutput::ok(contact_out(record)))
}

/// One page of the tenant's contacts, newest first.
#[crate::action(
    name = "contact.list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contact_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContactListIn,
) -> Result<Page<ContactOut>, ActionError> {
    let action = "contact.list";
    let limit = store::actions::clamp_limit(input.limit);
    let cursor = list_cursor(input.cursor.as_deref())?;
    let mut rows = store::sales_pipeline::list_contacts_tx(
        &mut *tx,
        ctx.tenant,
        input.owner_id,
        input.company_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(contact_out).collect(),
        next_cursor,
    })
}

/// `contact.link_company` input — the typed contact<->company card relation (gap G5).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContactLinkCompanyIn {
    /// The `crm_contact` card.
    pub contact_card_id: Uuid,
    /// The `crm_company` card.
    pub company_card_id: Uuid,
    /// The relation kind; `works_at` when absent (the only supported relation).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<String>,
    /// The role/title at the company.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_title: Option<String>,
    /// Whether this is the contact's primary company.
    #[serde(default)]
    pub is_primary: bool,
}

/// One typed contact<->company card link.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LinkOut {
    /// Row id.
    pub id: Uuid,
    /// The `crm_contact` card.
    pub contact_card_id: Uuid,
    /// The `crm_company` card.
    pub company_card_id: Uuid,
    /// The relation kind.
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

/// `contact.links` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContactLinksIn {
    /// Filter by the `crm_contact` card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_card_id: Option<Uuid>,
    /// Filter by the `crm_company` card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_card_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `contact.link_lead` input — the typed lead/card <-> contact/company relation (WP-M6).
///
/// Exactly one of `contact_id` and `company_id` names the target; the lead card is a
/// `crm_lead` card and the target record's card carries the matching `crm_contact` or
/// `crm_company` type, all resolved inside the caller's tenant.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContactLinkLeadIn {
    /// The `crm_lead` card.
    pub lead_card_id: Uuid,
    /// The linked `contact` row, when the target is a contact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    /// The linked `company` row, when the target is a company.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_id: Option<Uuid>,
    /// The relation kind; `associated` when absent (the only supported relation).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<String>,
    /// Whether this is the lead's primary slot for the target kind.
    #[serde(default)]
    pub is_primary: bool,
}

/// One typed lead/card <-> contact/company relation.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadLinkOut {
    /// Row id.
    pub id: Uuid,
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
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// `contact.lead_links` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContactLeadLinksIn {
    /// Filter by the `crm_lead` card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_card_id: Option<Uuid>,
    /// Filter by the `contact` row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    /// Filter by the `company` row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// Link a `crm_contact` card to a `crm_company` card through the typed relation table.
///
/// Both cards are resolved in the caller's tenant and their card types are verified; a wrong
/// type is a 422 `card_type_mismatch` and writes no row.
#[crate::action(
    name = "contact.link_company",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contact_link_company(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContactLinkCompanyIn,
) -> Result<HandlerOutput<LinkOut>, ActionError> {
    let action = "contact.link_company";
    if input.contact_card_id == input.company_card_id {
        return Err(invalid(
            "company_card_id",
            "invalid_value",
            "a contact card cannot be linked to itself",
        ));
    }
    let relation = optional_trimmed(input.relation).unwrap_or_else(|| "works_at".to_owned());
    if relation != "works_at" {
        return Err(invalid(
            "relation",
            "invalid_value",
            "only the works_at relation is supported",
        ));
    }
    require_card_of_type(
        &mut *tx,
        ctx.tenant,
        input.contact_card_id,
        store::sales_pipeline::CONTACT_CARD_TYPE_CODE,
        "contact_card_id",
        action,
    )
    .await?;
    require_card_of_type(
        &mut *tx,
        ctx.tenant,
        input.company_card_id,
        store::sales_pipeline::COMPANY_CARD_TYPE_CODE,
        "company_card_id",
        action,
    )
    .await?;
    let role_title = optional_trimmed(input.role_title);
    let record = store::sales_pipeline::insert_contact_company_link_tx(
        &mut *tx,
        ctx.tenant,
        &store::sales_pipeline::NewContactCompanyLink {
            contact_card_id: input.contact_card_id,
            company_card_id: input.company_card_id,
            relation,
            role_title,
            is_primary: input.is_primary,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(link_out(record)))
}

/// One page of typed contact<->company card links, newest first.
#[crate::action(
    name = "contact.links",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contact_links(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContactLinksIn,
) -> Result<Page<LinkOut>, ActionError> {
    let action = "contact.links";
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::sales_pipeline::list_contact_company_links_tx(
        &mut *tx,
        ctx.tenant,
        input.contact_card_id,
        input.company_card_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(link_out).collect(),
        next_cursor,
    })
}

/// Link a `crm_lead` card to a `contact` or `company` record through the typed relation table.
///
/// Exactly one of `contact_id` and `company_id` must be supplied. The lead card's `crm_lead`
/// type and the target record's `crm_contact` / `crm_company` card type are verified inside the
/// caller's tenant; a wrong type is a 422 `card_type_mismatch` and a self link is a 422
/// `invalid_value`, writing no row. A duplicate link is a 409 from the unique active slot.
#[crate::action(
    name = "contact.link_lead",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contact_link_lead(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContactLinkLeadIn,
) -> Result<HandlerOutput<LeadLinkOut>, ActionError> {
    let action = "contact.link_lead";
    match (input.contact_id, input.company_id) {
        (Some(_), Some(_)) => {
            return Err(invalid(
                "company_id",
                "invalid_value",
                "name exactly one of contact_id and company_id, not both",
            ));
        }
        (None, None) => {
            return Err(invalid(
                "contact_id",
                "required",
                "name either contact_id or company_id",
            ));
        }
        _ => {}
    }
    let relation = optional_trimmed(input.relation).unwrap_or_else(|| "associated".to_owned());
    if relation != "associated" {
        return Err(invalid(
            "relation",
            "invalid_value",
            "only the associated relation is supported",
        ));
    }
    require_card_of_type(
        &mut *tx,
        ctx.tenant,
        input.lead_card_id,
        store::campaign::LEAD_CARD_TYPE_CODE,
        "lead_card_id",
        action,
    )
    .await?;
    if let Some(contact_id) = input.contact_id {
        let contact = store::sales_pipeline::get_contact_tx(&mut *tx, ctx.tenant, contact_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such contact"))?;
        if contact.card_id == input.lead_card_id {
            return Err(invalid(
                "contact_id",
                "invalid_value",
                "a lead card cannot be linked to itself",
            ));
        }
        require_card_of_type(
            &mut *tx,
            ctx.tenant,
            contact.card_id,
            store::sales_pipeline::CONTACT_CARD_TYPE_CODE,
            "contact_id",
            action,
        )
        .await?;
    }
    if let Some(company_id) = input.company_id {
        let company = store::sales_pipeline::get_company_tx(&mut *tx, ctx.tenant, company_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such company"))?;
        if company.card_id == input.lead_card_id {
            return Err(invalid(
                "company_id",
                "invalid_value",
                "a lead card cannot be linked to itself",
            ));
        }
        require_card_of_type(
            &mut *tx,
            ctx.tenant,
            company.card_id,
            store::sales_pipeline::COMPANY_CARD_TYPE_CODE,
            "company_id",
            action,
        )
        .await?;
    }
    let record = store::sales_pipeline::insert_lead_link_tx(
        &mut *tx,
        ctx.tenant,
        &store::sales_pipeline::NewLeadLink {
            lead_card_id: input.lead_card_id,
            contact_id: input.contact_id,
            company_id: input.company_id,
            relation,
            is_primary: input.is_primary,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(lead_link_out(record)))
}

/// One page of typed lead/card <-> contact/company relations, newest first.
#[crate::action(
    name = "contact.lead_links",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn contact_lead_links(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContactLeadLinksIn,
) -> Result<Page<LeadLinkOut>, ActionError> {
    let action = "contact.lead_links";
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::sales_pipeline::list_lead_links_tx(
        &mut *tx,
        ctx.tenant,
        input.lead_card_id,
        input.contact_id,
        input.company_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(lead_link_out).collect(),
        next_cursor,
    })
}

// ── opportunity.* ─────────────────────────────────────────────────────────────────────────

/// `opportunity.create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpportunityCreateIn {
    /// The qualified `crm_lead` card from an accepted marketing handover.
    pub card_id: Uuid,
    /// The pipeline the opportunity belongs to, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipeline_id: Option<Uuid>,
    /// The linked company record, when one is linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_id: Option<Uuid>,
    /// The linked contact record, when one is linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    /// The accountable owner; the lead's accountable seat when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Uuid>,
    /// The value in minor units (cents); 0 when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_cents: Option<i64>,
    /// The 3-letter currency code; USD when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The win probability, 0-100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probability: Option<i16>,
    /// The source label; the lead's source when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The next action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_action: Option<String>,
    /// The expected close date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_close_date: Option<NaiveDate>,
    /// Extra typed attributes (a JSON object).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Value>,
}

/// One M3 procedure step row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SalesStepOut {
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

/// A typed opportunity with its card, links and procedure steps.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpportunityOut {
    /// Row id.
    pub id: Uuid,
    /// The typed `crm_lead` card.
    pub card_id: Uuid,
    /// The lead row, when the opportunity came from one.
    pub lead_id: Option<Uuid>,
    /// The pipeline, when bound.
    pub pipeline_id: Option<Uuid>,
    /// The linked company record.
    pub company_id: Option<Uuid>,
    /// The linked contact record.
    pub contact_id: Option<Uuid>,
    /// The pipeline stage.
    pub stage: String,
    /// The value in minor units (cents).
    pub amount_cents: i64,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// The win probability, 0-100.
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
    /// When the current stage was entered.
    pub stage_entered_at: DateTime<Utc>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
    /// The M3 procedure steps recorded for the opportunity.
    pub steps: Vec<SalesStepOut>,
}

/// `opportunity.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpportunityGetIn {
    /// The opportunity id.
    pub opportunity_id: Uuid,
}

/// `opportunity.list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpportunityListIn {
    /// Only opportunities in this pipeline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipeline_id: Option<Uuid>,
    /// Only opportunities in this stage (`lead | qualified | demo | pricing | proposal |
    /// contract | onboarding | won | lost`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    /// Only opportunities owned by this user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Uuid>,
    /// Opaque cursor from the previous page; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size, default 50, max 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// `opportunity.advance` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpportunityAdvanceIn {
    /// The opportunity id.
    pub opportunity_id: Uuid,
    /// The stage to move to; the next M3 stage when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    /// Evidence recorded with the transition.
    #[serde(default)]
    pub evidence: Value,
}

/// A recorded opportunity stage advance.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpportunityAdvanceOut {
    /// The opportunity id.
    pub opportunity_id: Uuid,
    /// The typed `crm_lead` card.
    pub card_id: Uuid,
    /// The stage the opportunity moved from.
    pub from_stage: String,
    /// The stage the opportunity moved to.
    pub stage: String,
    /// The opportunity version before the advance.
    pub from_version: i64,
    /// The opportunity version after the advance.
    pub version: i64,
    /// The new active procedure step, when the new stage is an M3 stage.
    pub step_id: Option<Uuid>,
    /// The new step's status.
    pub step_status: Option<String>,
    /// Evidence recorded with the advance.
    pub evidence: Value,
}

/// A template version reference accepted by `opportunity.step_document`: a positive integer or
/// the literal `"current"` (the highest version).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum TemplateVersionRef {
    /// An explicit positive version number.
    Number(i64),
    /// A numeric version string or `current`.
    Text(String),
}

/// `opportunity.step_document` input — generate a proposal or contract governed document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpportunityStepDocumentIn {
    /// The opportunity id.
    pub opportunity_id: Uuid,
    /// The document-bearing M3 stage (`proposal` or `contract`).
    pub stage: String,
    /// The document title.
    pub title: String,
    /// The Markdown body of the document. Required unless `template_key` is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// An optional versioned proposal/contract document template key (for example
    /// `proposal.default`). When supplied, the governed document body is composed from that
    /// template via the `pricing.template_get` store resolution instead of `body`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_key: Option<String>,
    /// The template version to pin (a positive integer or `"current"`); the current version
    /// when absent. Requires `template_key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_version: Option<TemplateVersionRef>,
    /// Evidence recorded with the step and carried on the approval gate.
    #[serde(default)]
    pub evidence: Value,
    /// Advisory attribution emitted by a caller that believes it is a bound job. It is never
    /// trusted to establish a different job: the self-approval guard derives identity from the
    /// authenticated principal and the card's bound binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<Uuid>,
}

/// A step document and the approval gate it parks on.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpportunityStepDocumentOut {
    /// The procedure step row.
    pub step_id: Uuid,
    /// The opportunity id.
    pub opportunity_id: Uuid,
    /// The typed `crm_lead` card.
    pub card_id: Uuid,
    /// The document-bearing stage.
    pub stage: String,
    /// The stored governed document id.
    pub document_id: Uuid,
    /// The stored document version.
    pub document_version: i64,
    /// The sha256 of the Markdown body.
    pub content_hash: String,
    /// The opened approval row.
    pub approval_id: Uuid,
    /// `pending` on a fresh gate.
    pub approval_status: String,
    /// The gate name (`sales.proposal` or `sales.contract`).
    pub gate: String,
    /// The approval target (`opportunity/<id>/<stage>`).
    pub target: String,
    /// Evidence recorded with the step.
    pub evidence: Value,
}

/// `opportunity.paid_step` input — a licence-gated, metered paid generation step.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpportunityPaidStepIn {
    /// The opportunity id.
    pub opportunity_id: Uuid,
    /// The paid M3 stage (`demo`); the opportunity's current stage when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    /// Evidence recorded with the paid step.
    #[serde(default)]
    pub evidence: Value,
}

/// The result of a gated, metered paid step.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpportunityPaidStepOut {
    /// The procedure step row.
    pub step_id: Uuid,
    /// The opportunity id.
    pub opportunity_id: Uuid,
    /// The typed `crm_lead` card.
    pub card_id: Uuid,
    /// The paid stage.
    pub stage: String,
    /// The app key the tenant's licence was checked for.
    pub app_key: String,
    /// The licence status that allowed the step (`active`).
    pub licence_status: String,
    /// Whether this call wrote the usage row (`false` on a replay).
    pub metered: bool,
    /// The `usage_event.kind` the unit was recorded under.
    pub usage_kind: String,
    /// The `usage_event.subject` (the step id).
    pub usage_subject: String,
    /// The metered quantity.
    pub quantity: i32,
    /// Evidence recorded with the paid step.
    pub evidence: Value,
}

/// Create a typed opportunity from an accepted, qualified lead handover.
///
/// The card must be a qualified `crm_lead` with an accepted `lead_handover` record and an active
/// accountable seat. When both a company and a contact are linked, the typed
/// `contact_company_link` between their cards must already exist (`contact.link_company`), and
/// every supplied `company_id` / `contact_id` must itself be linked to the lead card through
/// the typed `lead_link` relation (`contact.link_lead`). Both records are resolved inside the
/// caller's tenant; an unlinked or cross-tenant record is refused and writes no row.
#[crate::action(
    name = "opportunity.create",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn opportunity_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OpportunityCreateIn,
) -> Result<HandlerOutput<OpportunityOut>, ActionError> {
    let action = "opportunity.create";
    let record = store::card::get_card_record_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    if record.card_type_code != store::campaign::LEAD_CARD_TYPE_CODE {
        return Err(invalid(
            "card_id",
            "card_type_mismatch",
            "opportunity.create acts on a crm_lead card",
        ));
    }
    let qualified =
        store::campaign::card_field_value_tx(&mut *tx, ctx.tenant, input.card_id, "qualified")
            .await
            .map_err(|error| store_error(error, action))?
            == Some(Value::Bool(true));
    let lead = store::campaign::get_lead_by_card_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "sales_lead_unqualified",
                "the lead card has no typed lead row",
            )
        })?;
    let accountable =
        store::campaign::is_tenant_member_tx(&mut *tx, ctx.tenant, lead.accountable_seat)
            .await
            .map_err(|error| store_error(error, action))?;
    if !qualified || !accountable {
        return Err(ActionError::new(
            409,
            "sales_lead_unqualified",
            "the lead card fails its qualification fields (qualified=true and an accountable seat \
             are required)",
        ));
    }
    if store::lead_handover::get_handover_by_card_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::new(
            409,
            "sales_lead_not_handed_over",
            "the lead has no accepted marketing handover record; call lead.handover first",
        ));
    }
    if let Some(pipeline_id) = input.pipeline_id
        && store::sales_pipeline::get_pipeline_tx(&mut *tx, ctx.tenant, pipeline_id)
            .await
            .map_err(|error| store_error(error, action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such pipeline"));
    }
    let company = match input.company_id {
        None => None,
        Some(company_id) => Some(
            store::sales_pipeline::get_company_tx(&mut *tx, ctx.tenant, company_id)
                .await
                .map_err(|error| store_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such company"))?,
        ),
    };
    let contact = match input.contact_id {
        None => None,
        Some(contact_id) => Some(
            store::sales_pipeline::get_contact_tx(&mut *tx, ctx.tenant, contact_id)
                .await
                .map_err(|error| store_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such contact"))?,
        ),
    };
    if let (Some(company), Some(contact)) = (company.as_ref(), contact.as_ref())
        && store::sales_pipeline::get_contact_company_link_by_cards_tx(
            &mut *tx,
            ctx.tenant,
            contact.card_id,
            company.card_id,
        )
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::new(
            409,
            "contact_company_link_missing",
            format!(
                "contact {} is not linked to company {}; call contact.link_company first",
                contact.id, company.id
            ),
        ));
    }
    if let Some(company) = company.as_ref()
        && store::sales_pipeline::get_lead_link_by_lead_company_tx(
            &mut *tx,
            ctx.tenant,
            input.card_id,
            company.id,
        )
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::new(
            409,
            "lead_link_missing",
            format!(
                "company {} is not linked to lead card {}; call contact.link_lead first",
                company.id, input.card_id
            ),
        ));
    }
    if let Some(contact) = contact.as_ref()
        && store::sales_pipeline::get_lead_link_by_lead_contact_tx(
            &mut *tx,
            ctx.tenant,
            input.card_id,
            contact.id,
        )
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::new(
            409,
            "lead_link_missing",
            format!(
                "contact {} is not linked to lead card {}; call contact.link_lead first",
                contact.id, input.card_id
            ),
        ));
    }
    let owner_id = input.owner_id.unwrap_or(lead.accountable_seat);
    require_active_member(&mut *tx, ctx.tenant, owner_id, "owner_id", action).await?;
    let amount_cents = input.amount_cents.unwrap_or(0);
    if amount_cents < 0 {
        return Err(invalid(
            "amount_cents",
            "invalid_value",
            "amount_cents must be zero or greater",
        ));
    }
    let currency = match input.currency.as_deref() {
        Some(raw) => normalize_currency(raw)?,
        None => "USD".to_owned(),
    };
    let probability = input.probability.unwrap_or(0);
    if !(0..=100).contains(&probability) {
        return Err(invalid(
            "probability",
            "invalid_value",
            "probability must be between 0 and 100",
        ));
    }
    let source = optional_trimmed(input.source).unwrap_or_else(|| lead.source.clone());
    let next_action = optional_trimmed(input.next_action);
    let attributes = object_or_empty("attributes", input.attributes.unwrap_or(Value::Null))?;
    let opportunity = store::sales_pipeline::insert_opportunity_tx(
        &mut *tx,
        ctx.tenant,
        &store::sales_pipeline::NewOpportunity {
            card_id: input.card_id,
            lead_id: Some(lead.id),
            pipeline_id: input.pipeline_id,
            company_id: input.company_id,
            contact_id: input.contact_id,
            stage: "qualified".to_owned(),
            amount_cents,
            currency: currency.clone(),
            probability,
            owner_id,
            source: source.clone(),
            next_action: next_action.clone(),
            expected_close_date: input.expected_close_date,
            attributes,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let mut meta = record.meta.clone();
    if !meta.is_object() {
        meta = json!({});
    }
    if let Some(object) = meta.as_object_mut() {
        object.insert(
            "sales_opportunity_id".to_owned(),
            json!(opportunity.id.to_string()),
        );
        object.insert("sales_stage".to_owned(), json!(opportunity.stage));
        object.insert("sales_owner_id".to_owned(), json!(owner_id.to_string()));
        object.insert("sales_amount_cents".to_owned(), json!(amount_cents));
        object.insert("sales_currency".to_owned(), json!(currency));
        object.insert(
            "sales_pipeline_id".to_owned(),
            json!(input.pipeline_id.map(|id| id.to_string())),
        );
    }
    store::card::set_card_meta_tx(
        &mut *tx,
        ctx.tenant,
        input.card_id,
        &meta,
        record.card.version,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "stale", "the lead card moved; re-read it and retry"))?;
    Ok(HandlerOutput::created(opportunity_out(
        opportunity,
        Vec::new(),
    )))
}

/// Read one opportunity with its procedure steps.
#[crate::action(
    name = "opportunity.get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn opportunity_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OpportunityGetIn,
) -> Result<HandlerOutput<OpportunityOut>, ActionError> {
    let action = "opportunity.get";
    let record =
        store::sales_pipeline::get_opportunity_tx(&mut *tx, ctx.tenant, input.opportunity_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such opportunity"))?;
    let steps = store::sales_pipeline::list_sales_steps_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| store_error(error, action))?
        .into_iter()
        .map(step_out)
        .collect();
    Ok(HandlerOutput::ok(opportunity_out(record, steps)))
}

/// One page of the tenant's opportunities with their recorded procedure steps, newest first.
#[crate::action(
    name = "opportunity.list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn opportunity_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OpportunityListIn,
) -> Result<Page<OpportunityOut>, ActionError> {
    let action = "opportunity.list";
    let stage = optional_trimmed(input.stage);
    if let Some(stage) = stage.as_deref()
        && !matches!(
            stage,
            "lead"
                | "qualified"
                | "demo"
                | "pricing"
                | "proposal"
                | "contract"
                | "onboarding"
                | "won"
                | "lost"
        )
    {
        return Err(invalid(
            "stage",
            "invalid_value",
            "stage must be lead, qualified, demo, pricing, proposal, contract, onboarding, won or lost",
        ));
    }
    let limit = store::actions::clamp_limit(input.limit);
    let cursor = list_cursor(input.cursor.as_deref())?;
    let mut rows = store::sales_pipeline::list_opportunities_tx(
        &mut *tx,
        ctx.tenant,
        input.pipeline_id,
        stage.as_deref(),
        input.owner_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    let mut items = Vec::with_capacity(rows.len());
    for record in rows {
        let steps = store::sales_pipeline::list_sales_steps_tx(&mut *tx, ctx.tenant, record.id)
            .await
            .map_err(|error| store_error(error, action))?
            .into_iter()
            .map(step_out)
            .collect();
        items.push(opportunity_out(record, steps));
    }
    Ok(Page { items, next_cursor })
}

/// Advance an opportunity to the next M3 stage.
///
/// Leaving the `proposal` and `contract` stages refuses until the stage's governed document has
/// an **approved** approval gate (`approvals.decide`; the approver cannot be the requester).
/// When the approved stage is left, its step row is recorded `completed`; the other active
/// stages complete the same way when left.
#[crate::action(
    name = "opportunity.advance",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn opportunity_advance(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OpportunityAdvanceIn,
) -> Result<HandlerOutput<OpportunityAdvanceOut>, ActionError> {
    let action = "opportunity.advance";
    let evidence = object_or_empty("evidence", input.evidence)?;
    let opportunity =
        store::sales_pipeline::get_opportunity_tx(&mut *tx, ctx.tenant, input.opportunity_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such opportunity"))?;
    let current = opportunity.stage.clone();
    let next = store::sales_pipeline::next_opportunity_stage(&current).ok_or_else(|| {
        ActionError::new(
            409,
            "sales_opportunity_closed",
            format!("the opportunity is {current} and has no next stage"),
        )
    })?;
    if let Some(requested) = input.stage.as_deref().map(str::trim)
        && requested != next
    {
        return Err(invalid(
            "stage",
            "invalid_value",
            format!("the next stage from {current} is {next}, not {requested:?}"),
        ));
    }
    if store::sales_pipeline::m3_step(&current).is_some_and(|step| step.requires_approval) {
        let step = store::sales_pipeline::get_sales_step_tx(
            &mut *tx,
            ctx.tenant,
            opportunity.id,
            &current,
        )
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "sales_step_document_missing",
                format!(
                    "the {current} step has no document or approval gate; call \
                     opportunity.step_document first"
                ),
            )
        })?;
        let approval_id = step.approval_id.ok_or_else(|| {
            ActionError::new(
                409,
                "sales_step_document_missing",
                format!("the {current} step has no approval gate"),
            )
        })?;
        let approval = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval_id)
            .await
            .map_err(|error| approval_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such approval"))?;
        let status = approval.approval.status.as_str();
        if status != "approved" {
            return Err(ActionError::new(
                409,
                "sales_step_not_approved",
                format!(
                    "the {current} approval gate {approval_id} is {status}; the step cannot \
                     advance until a distinct approver approves it"
                ),
            ));
        }
        if step.status != "completed" {
            let _ = store::sales_pipeline::set_step_status_tx(
                &mut *tx,
                ctx.tenant,
                step.id,
                "completed",
            )
            .await
            .map_err(|error| store_error(error, action))?;
        }
    } else if store::sales_pipeline::is_m3_stage(&current)
        && let Some(step) =
            store::sales_pipeline::get_sales_step_tx(&mut *tx, ctx.tenant, opportunity.id, &current)
                .await
                .map_err(|error| store_error(error, action))?
        && step.status == "active"
    {
        let _ =
            store::sales_pipeline::set_step_status_tx(&mut *tx, ctx.tenant, step.id, "completed")
                .await
                .map_err(|error| store_error(error, action))?;
    }
    let updated = store::sales_pipeline::update_opportunity_stage_tx(
        &mut *tx,
        ctx.tenant,
        opportunity.id,
        opportunity.version,
        next,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "stale", "the opportunity moved; re-read it and retry"))?;
    let next_step = match store::sales_pipeline::m3_step(next) {
        None => None,
        Some(definition) => {
            let step = store::sales_pipeline::insert_sales_step_tx(
                &mut *tx,
                ctx.tenant,
                &store::sales_pipeline::NewSalesStep {
                    opportunity_id: opportunity.id,
                    card_id: opportunity.card_id,
                    stage: next.to_owned(),
                    position: definition.position,
                    status: "active".to_owned(),
                    evidence: evidence.clone(),
                    actor_id: recorded_actor(ctx.actor_id),
                },
            )
            .await
            .map_err(|error| store_error(error, action))?;
            Some(step)
        }
    };
    Ok(HandlerOutput::created(OpportunityAdvanceOut {
        opportunity_id: opportunity.id,
        card_id: opportunity.card_id,
        from_stage: current,
        stage: next.to_owned(),
        from_version: opportunity.version,
        version: updated.version,
        step_id: next_step.as_ref().map(|step| step.id),
        step_status: next_step.as_ref().map(|step| step.status.clone()),
        evidence,
    }))
}

/// Parse a template version reference (`1`, `"1"` or `"current"`); `None` means the current
/// (highest) version.
fn parse_template_version_ref(reference: &TemplateVersionRef) -> Result<Option<i64>, ActionError> {
    let parsed = match reference {
        TemplateVersionRef::Number(version) => Some(*version),
        TemplateVersionRef::Text(raw) => {
            let text = raw.trim();
            if text.eq_ignore_ascii_case("current") {
                None
            } else {
                Some(text.parse::<i64>().map_err(|_| {
                    invalid(
                        "template_version",
                        "invalid_value",
                        "template_version must be a positive integer or \"current\"",
                    )
                })?)
            }
        }
    };
    if parsed.is_some_and(|version| version < 1) {
        return Err(invalid(
            "template_version",
            "invalid_value",
            "template_version must be a positive integer or \"current\"",
        ));
    }
    Ok(parsed)
}

fn template_kind_mismatch(expected: &str, found: &str, template_key: &str) -> ActionError {
    ActionError::new(
        409,
        "template_kind_mismatch",
        format!(
            "template {template_key} is a {found} template, not {expected}; the step cannot \
             compose a {expected} document from it"
        ),
    )
}

fn template_store_error(error: store::pricing::PricingStoreError, action: &str) -> ActionError {
    use store::pricing::PricingStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::AcceptanceAlreadyExists | E::SubjectVersionSuperseded | E::TemplateVersionConflict => {
            ActionError::internal()
        }
    }
}

fn compose_sales_template(
    raw: &str,
    stage: &str,
    opportunity: &store::sales_pipeline::OpportunityRecord,
    card: &store::card::CardRecord,
) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(start) = rest.find("{{") {
        let Some(close) = rest[start + 2..].find("}}") else {
            out.push_str(rest);
            return out;
        };
        let end = start + 2 + close + 2;
        out.push_str(&rest[..start]);
        let token = &rest[start + 2..end - 2];
        let value = match token {
            "opportunity.name" | "card.name" => Some(card.name.clone()),
            "card.id" => Some(card.card.id.to_string()),
            "opportunity.id" => Some(opportunity.id.to_string()),
            "opportunity.stage" => Some(opportunity.stage.clone()),
            "opportunity.currency" => Some(opportunity.currency.clone()),
            "opportunity.source" => Some(opportunity.source.clone()),
            "opportunity.next_action" => Some(opportunity.next_action.clone().unwrap_or_default()),
            "opportunity.amount_cents" => Some(opportunity.amount_cents.to_string()),
            "opportunity.probability" => Some(opportunity.probability.to_string()),
            "stage" => Some(stage.to_owned()),
            _ => None,
        };
        match value {
            Some(value) => out.push_str(&value),
            None => out.push_str(&rest[start..end]),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Resolve a versioned proposal/contract document template through the same store lookup
/// `pricing.template_get` uses and compose its body with the opportunity/card facts.
#[allow(clippy::too_many_arguments)]
async fn resolve_step_template_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    stage: &str,
    template_key: &str,
    version: Option<i64>,
    opportunity: &store::sales_pipeline::OpportunityRecord,
    card: &store::card::CardRecord,
    action: &str,
) -> Result<(String, Value), ActionError> {
    let record =
        store::pricing::get_template_version_tx(&mut *conn, tenant, stage, template_key, version)
            .await
            .map_err(|error| template_store_error(error, action))?;
    let record = match record {
        Some(record) => record,
        None => {
            let other_kind = if stage == "proposal" {
                "contract"
            } else {
                "proposal"
            };
            let exact_other = store::pricing::get_template_version_tx(
                &mut *conn,
                tenant,
                other_kind,
                template_key,
                version,
            )
            .await
            .map_err(|error| template_store_error(error, action))?;
            if exact_other.is_some() {
                return Err(template_kind_mismatch(stage, other_kind, template_key));
            }
            let any_stage = store::pricing::get_template_version_tx(
                &mut *conn,
                tenant,
                stage,
                template_key,
                None,
            )
            .await
            .map_err(|error| template_store_error(error, action))?;
            if any_stage.is_some() {
                let detail = match version {
                    Some(version) => {
                        format!("template {stage}/{template_key} has no version {version}")
                    }
                    None => format!("template {stage}/{template_key} has no current version"),
                };
                return Err(ActionError::new(409, "template_version_not_found", detail));
            }
            let any_other = store::pricing::get_template_version_tx(
                &mut *conn,
                tenant,
                other_kind,
                template_key,
                None,
            )
            .await
            .map_err(|error| template_store_error(error, action))?;
            if any_other.is_some() {
                return Err(template_kind_mismatch(stage, other_kind, template_key));
            }
            return Err(ActionError::new(
                409,
                "template_not_found",
                format!(
                    "no {stage} document template {template_key} exists in this tenant; set \
                     one with pricing.template_set"
                ),
            ));
        }
    };
    if record.template_kind != stage {
        return Err(template_kind_mismatch(
            stage,
            &record.template_kind,
            template_key,
        ));
    }
    let raw = match (&record.body_template, record.document_id) {
        (Some(body), _) => body.clone(),
        (None, Some(document_id)) => {
            let pinned = record.document_version.ok_or_else(|| {
                ActionError::new(
                    409,
                    "template_version_not_found",
                    format!("template {stage}/{template_key} does not pin a document version"),
                )
            })?;
            let document = store::document::get_document_tx(&mut *conn, tenant, document_id)
                .await
                .map_err(|error| document_error(error, action))?
                .ok_or_else(|| {
                    ActionError::new(
                        409,
                        "template_document_missing",
                        format!(
                            "template {stage}/{template_key} names governed document \
                             {document_id}, which does not exist in this tenant"
                        ),
                    )
                })?;
            if document.status != "active" {
                return Err(ActionError::new(
                    409,
                    "template_document_unapproved",
                    format!(
                        "template document {document_id} is {}, not active; the template \
                         cannot be composed",
                        document.status
                    ),
                ));
            }
            let current = i64::try_from(document.version.get()).unwrap_or(i64::MAX);
            if current != pinned {
                return Err(ActionError::new(
                    409,
                    "template_document_version_mismatch",
                    format!(
                        "template document {document_id} is at version {current}, not the \
                         pinned version {pinned}"
                    ),
                ));
            }
            document
                .body
                .filter(|body| !body.trim().is_empty())
                .ok_or_else(|| {
                    ActionError::new(
                        409,
                        "template_document_empty",
                        format!("template document {document_id} carries no body to compose from"),
                    )
                })?
        }
        (None, None) => {
            return Err(ActionError::new(
                409,
                "template_empty",
                format!(
                    "template {stage}/{template_key} carries neither an inline body template \
                     nor a governed document"
                ),
            ));
        }
    };
    let body = compose_sales_template(&raw, stage, opportunity, card);
    if body.trim().is_empty() {
        return Err(ActionError::new(
            409,
            "template_empty",
            format!("template {stage}/{template_key} composed to an empty body"),
        ));
    }
    if body.len() > crate::documents::MAX_OUTPUT_BYTES {
        return Err(ActionError::new(
            413,
            "payload_too_large",
            format!(
                "the composed {stage} body is {} bytes; the cap is {}",
                body.len(),
                crate::documents::MAX_OUTPUT_BYTES
            ),
        ));
    }
    let meta = json!({
        "template_id": record.id,
        "template_key": record.template_key,
        "template_kind": record.template_kind,
        "template_version": record.version,
        "template_content_hash": record.content_hash,
    });
    Ok((body, meta))
}

/// Generate the proposal or contract governed document for the opportunity's current stage and
/// park the step on a server-side approval gate.
///
/// The document is stored and versioned through the existing document store (`document` +
/// `revision`); the approval gate is the only transition past the step. When `template_key` is
/// supplied, the body is resolved through `pricing.template_get`'s store lookup
/// (`get_template_version_tx`) and composed from the versioned template; otherwise the supplied
/// `body` is used unchanged. The bound job carrying
/// the card cannot open its own gate (`409 sales_self_approval`) — the guard resolves the
/// caller's identity from the authenticated principal and the card's bound binding, failing
/// closed for a non-user caller that cannot be proven to be a different job — and the approval
/// store refuses the requester as approver.
#[crate::action(
    name = "opportunity.step_document",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn opportunity_step_document(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OpportunityStepDocumentIn,
) -> Result<HandlerOutput<OpportunityStepDocumentOut>, ActionError> {
    let action = "opportunity.step_document";
    let stage = input.stage.trim();
    let Some(definition) = store::sales_pipeline::m3_step(stage) else {
        return Err(invalid(
            "stage",
            "invalid_value",
            "stage must be a document-bearing M3 stage: proposal or contract",
        ));
    };
    if !definition.requires_document {
        return Err(invalid(
            "stage",
            "invalid_value",
            "stage must be a document-bearing M3 stage: proposal or contract",
        ));
    }
    if stage != "proposal" && stage != "contract" {
        return Err(invalid(
            "stage",
            "invalid_value",
            "stage must be a document-bearing M3 stage: proposal or contract",
        ));
    }
    let opportunity =
        store::sales_pipeline::get_opportunity_tx(&mut *tx, ctx.tenant, input.opportunity_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such opportunity"))?;
    if opportunity.stage != stage {
        return Err(ActionError::new(
            409,
            "sales_stage_mismatch",
            format!(
                "the opportunity is at {}, not {stage}; advance it to {stage} first",
                opportunity.stage
            ),
        ));
    }
    let card = store::card::get_card_record_tx(&mut *tx, ctx.tenant, opportunity.card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    if caller_is_bound_job(&mut *tx, &ctx, card.job_binding_id, input.job_binding_id).await? {
        return Err(ActionError::new(
            409,
            "sales_self_approval",
            "the job bound to the sales card cannot request its own proposal/contract gate; \
             no document or approval row is written",
        ));
    }
    let step =
        match store::sales_pipeline::get_sales_step_tx(&mut *tx, ctx.tenant, opportunity.id, stage)
            .await
            .map_err(|error| store_error(error, action))?
        {
            Some(step) => {
                if step.status != "active"
                    || step.document_id.is_some()
                    || step.approval_id.is_some()
                {
                    return Err(ActionError::new(
                        409,
                        "sales_step_exists",
                        format!(
                            "the {stage} step already carries a document or a gate (status {})",
                            step.status
                        ),
                    ));
                }
                step
            }
            None => store::sales_pipeline::insert_sales_step_tx(
                &mut *tx,
                ctx.tenant,
                &store::sales_pipeline::NewSalesStep {
                    opportunity_id: opportunity.id,
                    card_id: opportunity.card_id,
                    stage: stage.to_owned(),
                    position: definition.position,
                    status: "active".to_owned(),
                    evidence: json!({}),
                    actor_id: recorded_actor(ctx.actor_id),
                },
            )
            .await
            .map_err(|error| store_error(error, action))?,
        };
    let title = require_non_blank("title", &input.title)?;
    let template_key = match input.template_key.as_deref() {
        Some(raw) => Some(crate::pricing::normalize_template_key(raw)?),
        None => None,
    };
    if template_key.is_none() && input.template_version.is_some() {
        return Err(invalid(
            "template_key",
            "required",
            "template_version requires template_key",
        ));
    }
    let (body, template_meta) = match template_key {
        Some(template_key) => {
            if input
                .body
                .as_deref()
                .is_some_and(|raw| !raw.trim().is_empty())
            {
                return Err(invalid(
                    "body",
                    "invalid_value",
                    "provide either body or template_key, not both",
                ));
            }
            let template_version = match input.template_version.as_ref() {
                Some(reference) => parse_template_version_ref(reference)?,
                None => None,
            };
            let (body, meta) = resolve_step_template_tx(
                &mut *tx,
                ctx.tenant,
                stage,
                &template_key,
                template_version,
                &opportunity,
                &card,
                action,
            )
            .await?;
            (body, Some(meta))
        }
        None => {
            let body = input.body.unwrap_or_default();
            if body.trim().is_empty() {
                return Err(invalid("body", "required", "must not be empty"));
            }
            if body.len() > crate::documents::MAX_OUTPUT_BYTES {
                return Err(ActionError::new(
                    413,
                    "payload_too_large",
                    format!(
                        "the {stage} body is {} bytes; the cap is {}",
                        body.len(),
                        crate::documents::MAX_OUTPUT_BYTES
                    ),
                ));
            }
            (body, None)
        }
    };
    let board = store::board::get_board_tx(&mut *tx, ctx.tenant, card.card.board_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;
    let evidence = object_or_empty("evidence", input.evidence)?;
    let content_hash = sha256_hex(&body);
    let document_id = Uuid::now_v7();
    let mut meta = json!({
        "content_type": "text/markdown",
        "size_bytes": body.len() as i64,
        "sha256": content_hash.clone(),
        "kind": format!("sales_{stage}"),
        "opportunity_id": opportunity.id,
        "stage": stage,
        "card_id": opportunity.card_id,
    });
    if let Some(template_meta) = template_meta {
        meta["template"] = template_meta;
    }
    let document = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: Some(board.project_id),
            card_id: Some(opportunity.card_id),
            parent_document_id: None,
            kind: "document".to_owned(),
            title,
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(content_hash.clone()),
            body: Some(body),
            external_ref: None,
            meta,
            publishable: false,
            category: None,
            unit: None,
            created_by: recorded_actor(ctx.actor_id),
            updated_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| document_error(error, action))?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &document,
        "created",
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| document_error(error, action))?;
    emit_document_event(
        &mut *tx,
        &ctx,
        DOCUMENT_CREATED,
        document_id,
        json!({"id": document_id, "version": document.version.get(), "text": true}),
    )
    .await?;
    let gate = format!("sales.{stage}");
    let target = format!("opportunity/{}/{}", opportunity.id, stage);
    let approval = store::approval::insert_approval_tx(
        &mut *tx,
        ctx.tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: Some(opportunity.card_id),
            project_id: Some(board.project_id),
            eval_id: None,
            gate: gate.clone(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: recorded_actor(ctx.actor_id),
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({
                "target": target,
                "description": format!(
                    "Approve the sales {stage} document for opportunity {}",
                    opportunity.id
                ),
                "evidence": evidence.clone(),
                "document_id": document_id,
                "opportunity_id": opportunity.id,
                "stage": stage,
                "job_binding_id": input.job_binding_id.map(|id| id.to_string()),
            }),
        },
    )
    .await
    .map_err(|error| approval_error(error, action))?;
    let attached = store::sales_pipeline::attach_step_document_tx(
        &mut *tx,
        ctx.tenant,
        step.id,
        document_id,
        approval.id,
        &evidence,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| {
        ActionError::new(
            409,
            "sales_step_exists",
            "the step is no longer active; another caller attached a document",
        )
    })?;
    Ok(HandlerOutput::created(OpportunityStepDocumentOut {
        step_id: attached.id,
        opportunity_id: opportunity.id,
        card_id: opportunity.card_id,
        stage: stage.to_owned(),
        document_id,
        document_version: i64::try_from(document.version.get()).unwrap_or(i64::MAX),
        content_hash,
        approval_id: approval.id,
        approval_status: approval.status.as_str().to_owned(),
        gate,
        target,
        evidence,
    }))
}

/// Run a licence-gated, metered paid generation step.
///
/// The tenant's licence row is checked **before** any write: an absent, inactive or expired
/// licence is a `403 sales_licence_refused` with no step write and no usage row. When allowed,
/// the unit is recorded in the tenant's `usage_event` ledger (`kind = sales_paid_step`, subject
/// the step id) inside the same transaction; the existing unit key makes a replay a no-op.
#[crate::action(
    name = "opportunity.paid_step",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn opportunity_paid_step(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OpportunityPaidStepIn,
) -> Result<HandlerOutput<OpportunityPaidStepOut>, ActionError> {
    let action = "opportunity.paid_step";
    let opportunity =
        store::sales_pipeline::get_opportunity_tx(&mut *tx, ctx.tenant, input.opportunity_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such opportunity"))?;
    let stage = optional_trimmed(input.stage).unwrap_or_else(|| opportunity.stage.clone());
    let Some(definition) = store::sales_pipeline::m3_step(&stage) else {
        return Err(invalid(
            "stage",
            "invalid_value",
            format!("{stage:?} is not an M3 procedure stage"),
        ));
    };
    if !definition.paid {
        return Err(invalid(
            "stage",
            "not_paid",
            format!("the {stage} stage is not a paid generation step"),
        ));
    }
    if opportunity.stage != stage {
        return Err(ActionError::new(
            409,
            "sales_stage_mismatch",
            format!(
                "the opportunity is at {}, not {stage}; advance it to {stage} first",
                opportunity.stage
            ),
        ));
    }
    // The licence gate runs BEFORE any step or usage write: a refusal leaves zero rows.
    let licence = store::actions::licence_get(&mut *tx, &ctx.app_key)
        .await
        .map_err(|error| store_error(error, action))?;
    let allowed = licence.as_ref().is_some_and(|row| {
        row.status == "active" && row.expires_at.is_none_or(|at| at > Utc::now())
    });
    if !allowed {
        let state = licence
            .as_ref()
            .map(|row| row.status.as_str())
            .unwrap_or("absent");
        return Err(ActionError::new(
            403,
            "sales_licence_refused",
            format!(
                "the tenant licence for app {:?} is {state}; the paid step is refused before any \
                 spend or usage row",
                ctx.app_key
            ),
        ));
    }
    let evidence = object_or_empty("evidence", input.evidence)?;
    let step = match store::sales_pipeline::get_sales_step_tx(
        &mut *tx,
        ctx.tenant,
        opportunity.id,
        &stage,
    )
    .await
    .map_err(|error| store_error(error, action))?
    {
        Some(step) => {
            if step.status == "completed" || step.status == "refused" {
                return Err(ActionError::new(
                    409,
                    "sales_step_closed",
                    format!("the {stage} step is {}", step.status),
                ));
            }
            step
        }
        None => store::sales_pipeline::insert_sales_step_tx(
            &mut *tx,
            ctx.tenant,
            &store::sales_pipeline::NewSalesStep {
                opportunity_id: opportunity.id,
                card_id: opportunity.card_id,
                stage: stage.clone(),
                position: definition.position,
                status: "active".to_owned(),
                evidence: json!({}),
                actor_id: recorded_actor(ctx.actor_id),
            },
        )
        .await
        .map_err(|error| store_error(error, action))?,
    };
    let usage_subject = step.id.to_string();
    let metered = store::usage::record_usage_tx(
        &mut *tx,
        ctx.tenant,
        SALES_PAID_STEP_USAGE_KIND,
        &usage_subject,
        1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    store::sales_pipeline::mark_step_paid_tx(
        &mut *tx,
        ctx.tenant,
        step.id,
        &usage_subject,
        &evidence,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(ActionError::internal)?;
    Ok(HandlerOutput::created(OpportunityPaidStepOut {
        step_id: step.id,
        opportunity_id: opportunity.id,
        card_id: opportunity.card_id,
        stage,
        app_key: ctx.app_key.clone(),
        licence_status: licence
            .as_ref()
            .map(|row| row.status.clone())
            .unwrap_or_else(|| "active".to_owned()),
        metered,
        usage_kind: SALES_PAID_STEP_USAGE_KIND.to_owned(),
        usage_subject,
        quantity: 1,
        evidence,
    }))
}

// ── deal.* ────────────────────────────────────────────────────────────────────────────────

/// `deal.open` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DealOpenIn {
    /// The opportunity the deal is opened from.
    pub opportunity_id: Uuid,
    /// The proposal governed document; the proposal step's document when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_document_id: Option<Uuid>,
    /// The contract governed document; the contract step's document when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_document_id: Option<Uuid>,
    /// The value in minor units; the opportunity's value when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_cents: Option<i64>,
    /// The 3-letter currency code; the opportunity's currency when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The accountable owner; the opportunity's owner when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Uuid>,
    /// A note recorded on the deal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// `deal.close` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DealCloseIn {
    /// The deal id.
    pub deal_id: Uuid,
    /// `won` or `lost`.
    pub outcome: String,
    /// A closing note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Advisory attribution emitted by a caller that believes it is a bound job. It is never
    /// trusted to establish a different job: the self-approval guard derives identity from the
    /// authenticated principal and the card's bound binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<Uuid>,
}

/// `deal.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DealGetIn {
    /// The deal id.
    pub deal_id: Uuid,
}

/// `deal.list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DealListIn {
    /// Only deals in this status (`open | won | lost`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Only the deal opened from this opportunity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opportunity_id: Option<Uuid>,
    /// Only deals owned by this user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Uuid>,
    /// Opaque cursor from the previous page; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size, default 50, max 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// A commercial deal opened from an opportunity.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DealOut {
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
    /// The snapshot value in minor units.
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

fn deal_stage_ready(stage: &str) -> bool {
    matches!(stage, "contract")
}

/// Open the commercial deal from an opportunity that has reached the contract step.
///
/// The opportunity must be at the `contract` stage (not earlier, not `onboarding`, `won` or
/// `lost`) and the contract step must already carry its governed document and approval gate
/// (`opportunity.step_document`); the open deal snapshots the contract document and the value.
#[crate::action(
    name = "deal.open",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn deal_open(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DealOpenIn,
) -> Result<HandlerOutput<DealOut>, ActionError> {
    let action = "deal.open";
    let opportunity =
        store::sales_pipeline::get_opportunity_tx(&mut *tx, ctx.tenant, input.opportunity_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such opportunity"))?;
    if !deal_stage_ready(&opportunity.stage) {
        return Err(ActionError::new(
            409,
            "sales_deal_not_ready",
            format!(
                "the opportunity is at {}; a deal opens at the contract step with its document \
                 and approval gate",
                opportunity.stage
            ),
        ));
    }
    if store::sales_pipeline::get_deal_by_opportunity_tx(&mut *tx, ctx.tenant, opportunity.id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_some()
    {
        return Err(ActionError::new(
            409,
            "sales_deal_exists",
            "the opportunity already has a deal",
        ));
    }
    let contract_step =
        store::sales_pipeline::get_sales_step_tx(&mut *tx, ctx.tenant, opportunity.id, "contract")
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "sales_step_document_missing",
                    "the contract step has no document or approval gate; call \
                     opportunity.step_document first",
                )
            })?;
    if contract_step.document_id.is_none() || contract_step.approval_id.is_none() {
        return Err(ActionError::new(
            409,
            "sales_step_document_missing",
            "the contract step has no document or approval gate; call \
             opportunity.step_document first",
        ));
    }
    let owner_id = input.owner_id.unwrap_or(opportunity.owner_id);
    require_active_member(&mut *tx, ctx.tenant, owner_id, "owner_id", action).await?;
    let amount_cents = input.amount_cents.unwrap_or(opportunity.amount_cents);
    if amount_cents < 0 {
        return Err(invalid(
            "amount_cents",
            "invalid_value",
            "amount_cents must be zero or greater",
        ));
    }
    let currency = match input.currency.as_deref() {
        Some(raw) => normalize_currency(raw)?,
        None => opportunity.currency.clone(),
    };
    let proposal_document_id = match input.proposal_document_id {
        Some(id) => Some(id),
        None => store::sales_pipeline::get_sales_step_tx(
            &mut *tx,
            ctx.tenant,
            opportunity.id,
            "proposal",
        )
        .await
        .map_err(|error| store_error(error, action))?
        .and_then(|step| step.document_id),
    };
    let contract_document_id = match input.contract_document_id {
        Some(id) => Some(id),
        None => contract_step.document_id,
    };
    for document_id in [proposal_document_id, contract_document_id]
        .into_iter()
        .flatten()
    {
        if store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
            .await
            .map_err(|error| document_error(error, action))?
            .is_none()
        {
            return Err(ActionError::resource_not_found("such document"));
        }
    }
    let record = store::sales_pipeline::insert_deal_tx(
        &mut *tx,
        ctx.tenant,
        &store::sales_pipeline::NewDeal {
            opportunity_id: opportunity.id,
            proposal_document_id,
            contract_document_id,
            amount_cents,
            currency,
            owner_id,
            note: optional_trimmed(input.note),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(deal_out(record)))
}

/// Close an open deal as won or lost.
///
/// A `won` close requires the opportunity's contract step whose approval gate is **approved**
/// and records that step `completed`; the bound job carrying the card cannot close its own deal
/// (`409 sales_self_approval`) — the guard resolves the caller's identity from the authenticated
/// principal and the card's bound binding, failing closed for a non-user caller that cannot be
/// proven to be a different job.
#[crate::action(
    name = "deal.close",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn deal_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DealCloseIn,
) -> Result<HandlerOutput<DealOut>, ActionError> {
    let action = "deal.close";
    let outcome = input.outcome.trim().to_ascii_lowercase();
    if outcome != "won" && outcome != "lost" {
        return Err(invalid(
            "outcome",
            "invalid_value",
            "outcome must be won or lost",
        ));
    }
    let deal = store::sales_pipeline::get_deal_tx(&mut *tx, ctx.tenant, input.deal_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such deal"))?;
    if deal.status != "open" {
        return Err(ActionError::new(
            409,
            "sales_deal_closed",
            format!("the deal is already {}", deal.status),
        ));
    }
    let opportunity =
        store::sales_pipeline::get_opportunity_tx(&mut *tx, ctx.tenant, deal.opportunity_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such opportunity"))?;
    if outcome == "won" {
        let card = store::card::get_card_record_tx(&mut *tx, ctx.tenant, opportunity.card_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("card"))?;
        if caller_is_bound_job(&mut *tx, &ctx, card.job_binding_id, input.job_binding_id).await? {
            return Err(ActionError::new(
                409,
                "sales_self_approval",
                "the job bound to the sales card cannot close its own sale; no deal or \
                 opportunity row is changed",
            ));
        }
        let step = store::sales_pipeline::get_sales_step_tx(
            &mut *tx,
            ctx.tenant,
            opportunity.id,
            "contract",
        )
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "sales_step_document_missing",
                "the contract step has no document or approval gate",
            )
        })?;
        let approval_id = step.approval_id.ok_or_else(|| {
            ActionError::new(
                409,
                "sales_step_document_missing",
                "the contract step has no approval gate",
            )
        })?;
        let approval = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval_id)
            .await
            .map_err(|error| approval_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such approval"))?;
        let status = approval.approval.status.as_str();
        if status != "approved" {
            return Err(ActionError::new(
                409,
                "sales_step_not_approved",
                format!(
                    "the contract approval gate {approval_id} is {status}; the deal cannot be \
                     won until a distinct approver approves it"
                ),
            ));
        }
        if step.status != "completed" {
            let _ = store::sales_pipeline::set_step_status_tx(
                &mut *tx,
                ctx.tenant,
                step.id,
                "completed",
            )
            .await
            .map_err(|error| store_error(error, action))?;
        }
    }
    let updated = store::sales_pipeline::update_deal_closed_tx(
        &mut *tx,
        ctx.tenant,
        deal.id,
        deal.version,
        &outcome,
        optional_trimmed(input.note).as_deref(),
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "stale", "the deal moved; re-read it and retry"))?;
    store::sales_pipeline::update_opportunity_stage_tx(
        &mut *tx,
        ctx.tenant,
        opportunity.id,
        opportunity.version,
        &outcome,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "stale", "the opportunity moved; re-read it and retry"))?;
    Ok(HandlerOutput::ok(deal_out(updated)))
}

/// Read one deal.
#[crate::action(
    name = "deal.get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn deal_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DealGetIn,
) -> Result<HandlerOutput<DealOut>, ActionError> {
    let record = store::sales_pipeline::get_deal_tx(&mut *tx, ctx.tenant, input.deal_id)
        .await
        .map_err(|error| store_error(error, "deal.get"))?
        .ok_or_else(|| ActionError::resource_not_found("such deal"))?;
    Ok(HandlerOutput::ok(deal_out(record)))
}

/// One page of the tenant's deals, newest first.
#[crate::action(
    name = "deal.list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn deal_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DealListIn,
) -> Result<Page<DealOut>, ActionError> {
    let action = "deal.list";
    let status = optional_trimmed(input.status);
    if let Some(status) = status.as_deref()
        && !matches!(status, "open" | "won" | "lost")
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be open, won or lost",
        ));
    }
    let limit = store::actions::clamp_limit(input.limit);
    let cursor = list_cursor(input.cursor.as_deref())?;
    let mut rows = store::sales_pipeline::list_deals_tx(
        &mut *tx,
        ctx.tenant,
        status.as_deref(),
        input.opportunity_id,
        input.owner_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(deal_out).collect(),
        next_cursor,
    })
}
