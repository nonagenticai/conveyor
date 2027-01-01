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
use conveyor_store::trace_link::NewTraceLink;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::governance::trace::trace_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// `campaign.create` — a reviewed brief and its accountable seat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignCreateIn {
    /// The campaign name.
    pub name: String,
    /// The reviewed campaign brief as a JSON object; `reviewed` must be `true`.
    pub brief: Value,
    /// The accountable marketing seat (`app_user.id`), an active member of the tenant.
    pub accountable_seat: Uuid,
    /// The tenant strategy set the campaign executes; it must be anchored to a programme or
    /// portfolio.
    pub strategy_set_id: Uuid,
    /// The published `course_of_action` model element the campaign realises; the `realises`
    /// trace link is written in the same transaction.
    pub course_of_action_element_id: Uuid,
    /// The programme the campaign rolls up to.
    pub programme_id: Uuid,
    /// The project the campaign delivers under.
    pub project_id: Uuid,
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

/// `campaign.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignGetIn {
    /// The campaign row id.
    pub campaign_id: Uuid,
}

/// `campaign.list` input: the shared pagination envelope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignListIn {
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `campaign.diagnose` input: one campaign and the real `analyse.*` invocation proving it.
///
/// The diagnostic has no caller-supplied metric or summary: every figure is measured at read
/// time from the tenant's lead/handover/usage rows, so no number can be invented by a caller.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignDiagnoseIn {
    /// The campaign measured.
    pub campaign_id: Uuid,
    /// The existing, successful `analyse.*` action invocation that produced the diagnostics.
    pub analyse_action_invocation_id: Uuid,
}

/// One campaign-scoped diagnostic measurement as `campaign.diagnose` and the read actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignDiagnosticOut {
    /// The diagnostic row id.
    pub id: String,
    /// The campaign measured.
    pub campaign_id: String,
    /// The `analyse.*` invocation that produced the diagnostic, when still present after retention.
    pub analyse_action_invocation_id: Option<String>,
    /// The diagnostics action name, copied from the invocation row.
    pub action: String,
    /// The invocation's canonical input hash, copied from the invocation row.
    pub input_hash: String,
    /// Always `ok`.
    pub outcome: String,
    /// Start of the measured window.
    pub period_start: DateTime<Utc>,
    /// End of the measured window.
    pub period_end: DateTime<Utc>,
    /// Campaign leads created inside the window (measured).
    pub leads_count: i64,
    /// Campaign leads inside the window that consented to contact (measured).
    pub consented_count: i64,
    /// Campaign leads whose latest qualification band is `qualified` (measured).
    pub qualified_count: i64,
    /// Handover records for campaign leads inside the window (measured).
    pub handovers_count: i64,
    /// Distinct campaign lead cards with a recorded sales transition inside the window
    /// (measured).
    pub conversions: i64,
    /// Inference calls attributed to the provenance invocation (measured).
    pub inference_calls: i64,
    /// Priced USD cost of those inference calls, derived at read time (measured).
    pub cost_usd: f64,
    /// The measured figures with their provenance copy.
    pub measures: Value,
    /// Deterministic summary derived from the measured figures.
    pub summary: String,
    /// The recording user, when known.
    pub created_by: Option<String>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// `campaign.diagnostics_get` input: one diagnostic of one campaign.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignDiagnosticsGetIn {
    /// The campaign the diagnostic belongs to.
    pub campaign_id: Uuid,
    /// The diagnostic row id.
    pub diagnostic_id: Uuid,
}

/// `campaign.diagnostics_list` input: one page of a campaign's diagnostics.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignDiagnosticsListIn {
    /// The campaign whose diagnostics are listed.
    pub campaign_id: Uuid,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// The strategy set joined to a campaign.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignStrategySetOut {
    /// The strategy set id.
    pub id: Uuid,
    /// The strategy set subject.
    pub subject: String,
    /// The strategy set title.
    pub title: String,
    /// The strategy set programme anchor, when set.
    pub programme_id: Option<Uuid>,
    /// The strategy set portfolio anchor, when set.
    pub portfolio_id: Option<Uuid>,
}

/// The programme joined to a campaign.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignProgrammeOut {
    /// The programme id.
    pub id: Uuid,
    /// The programme name.
    pub name: String,
}

/// The project joined to a campaign.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignProjectOut {
    /// The project id.
    pub id: Uuid,
    /// The project key.
    pub key: String,
    /// The project name.
    pub name: String,
}

/// The course-of-action element a campaign realises.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignCourseOfActionOut {
    /// The model element id.
    pub element_id: Uuid,
    /// The model that owns the element.
    pub model_id: Uuid,
    /// The element name.
    pub name: String,
    /// The element kind (`course_of_action`).
    pub kind: String,
}

/// Derived lead counts: computed by query, never stored columns.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignLeadCountsOut {
    /// Total leads of the campaign.
    pub captured: i64,
    /// Leads whose qualification marks `qualified: true`.
    pub qualified: i64,
    /// Leads with a `lead_handover` record.
    pub handed_over: i64,
}

/// One campaign with its joins and derived lead counts.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignOut {
    /// The campaign id.
    pub id: Uuid,
    /// The campaign name.
    pub name: String,
    /// The reviewed brief.
    pub brief: Value,
    /// The accountable marketing seat.
    pub accountable_seat: Uuid,
    /// The campaign status.
    pub status: String,
    /// The lead card created with the campaign, when one exists.
    pub lead_card_id: Option<Uuid>,
    /// The strategy set anchor.
    pub strategy_set_id: Option<Uuid>,
    /// The programme anchor.
    pub programme_id: Option<Uuid>,
    /// The project anchor.
    pub project_id: Option<Uuid>,
    /// The course-of-action element the campaign realises.
    pub course_of_action_element_id: Option<Uuid>,
    /// The joined strategy set.
    pub strategy_set: Option<CampaignStrategySetOut>,
    /// The joined programme.
    pub programme: Option<CampaignProgrammeOut>,
    /// The joined project.
    pub project: Option<CampaignProjectOut>,
    /// The joined course of action.
    pub course_of_action: Option<CampaignCourseOfActionOut>,
    /// Derived lead counts.
    pub lead_counts: CampaignLeadCountsOut,
    /// The campaign row version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last write instant.
    pub updated_at: DateTime<Utc>,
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

fn campaign_join_out(row: store::campaign::CampaignJoinRow) -> CampaignOut {
    let id = row.id;
    let strategy_set = match (
        row.strategy_set_id,
        row.strategy_set_subject,
        row.strategy_set_title,
    ) {
        (Some(id), Some(subject), Some(title)) => Some(CampaignStrategySetOut {
            id,
            subject,
            title,
            programme_id: row.strategy_set_programme_id,
            portfolio_id: row.strategy_set_portfolio_id,
        }),
        _ => None,
    };
    let programme = match (row.programme_id, row.programme_name) {
        (Some(id), Some(name)) => Some(CampaignProgrammeOut { id, name }),
        _ => None,
    };
    let project = match (row.project_id, row.project_key, row.project_name) {
        (Some(id), Some(key), Some(name)) => Some(CampaignProjectOut { id, key, name }),
        _ => None,
    };
    let course_of_action = match (
        row.course_of_action_element_id,
        row.course_of_action_model_id,
        row.course_of_action_name,
        row.course_of_action_kind,
    ) {
        (Some(element_id), Some(model_id), Some(name), Some(kind)) => {
            Some(CampaignCourseOfActionOut {
                element_id,
                model_id,
                name,
                kind,
            })
        }
        _ => None,
    };
    CampaignOut {
        id,
        name: row.name,
        brief: row.brief,
        accountable_seat: row.accountable_seat,
        status: row.status,
        lead_card_id: row.lead_card_id,
        strategy_set_id: row.strategy_set_id,
        programme_id: row.programme_id,
        project_id: row.project_id,
        course_of_action_element_id: row.course_of_action_element_id,
        strategy_set,
        programme,
        project,
        course_of_action,
        lead_counts: CampaignLeadCountsOut {
            captured: row.captured_leads,
            qualified: row.qualified_leads,
            handed_over: row.handed_over_leads,
        },
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

pub(crate) fn campaign_error(
    error: store::campaign::CampaignStoreError,
    action: &str,
) -> ActionError {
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
        E::NoWorkPackage => invalid(
            "project_id",
            "campaign_project_without_work_package",
            "a new campaign needs an open work package in its project; add one with wbs.create first",
        ),
        E::Unanchored => invalid(
            "project_id",
            "unanchored",
            "a campaign needs a programme and a project",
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
    let strategy_anchor =
        store::campaign::strategy_set_anchor_tx(&mut *tx, ctx.tenant, input.strategy_set_id)
            .await
            .map_err(|error| store_error(error, ctx.action))?
            .ok_or_else(|| ActionError::resource_not_found("such strategy set"))?;
    if strategy_anchor.programme_id.is_none() && strategy_anchor.portfolio_id.is_none() {
        return Err(invalid(
            "strategy_set_id",
            "unanchored",
            "the strategy set must be anchored to a programme or a portfolio",
        ));
    }
    let (element_kind, element_model_id) = store::campaign::model_element_kind_tx(
        &mut *tx,
        ctx.tenant,
        input.course_of_action_element_id,
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?
    .ok_or_else(|| ActionError::resource_not_found("such course-of-action element"))?;
    if element_kind != "course_of_action" {
        return Err(invalid(
            "course_of_action_element_id",
            "not_course_of_action",
            format!(
                "model element {} is kind {element_kind:?}, not course_of_action",
                input.course_of_action_element_id
            ),
        ));
    }
    if store::campaign::published_model_element_revision_tx(
        &mut *tx,
        ctx.tenant,
        element_model_id,
        input.course_of_action_element_id,
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?
    .is_none()
    {
        return Err(invalid(
            "course_of_action_element_id",
            "unpublished",
            format!(
                "model element {} is not in a published model revision",
                input.course_of_action_element_id
            ),
        ));
    }
    if !store::campaign::programme_exists_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
    {
        return Err(ActionError::resource_not_found("such programme"));
    }
    if !store::campaign::project_exists_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
    {
        return Err(ActionError::resource_not_found("such project"));
    }
    // CADR (#3340): the anchors must agree — the project belongs to the programme, the strategy
    // set's anchor matches the programme (or its portfolio) and the course-of-action model's
    // anchor matches the same programme/portfolio. Refusals happen before any insert.
    let programme_portfolio =
        store::campaign::programme_portfolio_tx(&mut *tx, ctx.tenant, input.programme_id)
            .await
            .map_err(|error| store_error(error, ctx.action))?
            .ok_or_else(|| ActionError::resource_not_found("such programme"))?;
    let project_anchor = store::campaign::project_anchor_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such project"))?;
    if project_anchor.programme_id != Some(input.programme_id) {
        return Err(invalid(
            "project_id",
            "anchor_mismatch",
            format!(
                "project {} is not in programme {}",
                input.project_id, input.programme_id
            ),
        ));
    }
    if let Some(set_programme) = strategy_anchor.programme_id
        && set_programme != input.programme_id
    {
        return Err(invalid(
            "strategy_set_id",
            "anchor_mismatch",
            format!(
                "strategy set {} is anchored to programme {set_programme}, not {}",
                input.strategy_set_id, input.programme_id
            ),
        ));
    }
    if let Some(set_portfolio) = strategy_anchor.portfolio_id
        && set_portfolio != programme_portfolio
    {
        return Err(invalid(
            "strategy_set_id",
            "anchor_mismatch",
            format!(
                "strategy set {} is anchored to portfolio {set_portfolio}, not the programme's portfolio {programme_portfolio}",
                input.strategy_set_id
            ),
        ));
    }
    if let Some(model_anchor) =
        store::campaign::model_anchors_tx(&mut *tx, ctx.tenant, element_model_id)
            .await
            .map_err(|error| store_error(error, ctx.action))?
    {
        if let Some(model_programme) = model_anchor.programme_id
            && model_programme != input.programme_id
        {
            return Err(invalid(
                "course_of_action_element_id",
                "anchor_mismatch",
                format!(
                    "the course-of-action model {element_model_id} is anchored to programme {model_programme}, not {}",
                    input.programme_id
                ),
            ));
        }
        if let Some(model_portfolio) = model_anchor.portfolio_id
            && model_portfolio != programme_portfolio
        {
            return Err(invalid(
                "course_of_action_element_id",
                "anchor_mismatch",
                format!(
                    "the course-of-action model {element_model_id} is anchored to portfolio {model_portfolio}, not the programme's portfolio {programme_portfolio}"
                ),
            ));
        }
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
        input.programme_id,
        input.project_id,
        input.strategy_set_id,
    )
    .await
    .map_err(|error| campaign_error(error, ctx.action))?;
    store::trace_link::insert_trace_link_tx(
        &mut *tx,
        ctx.tenant,
        &NewTraceLink {
            from_type: "campaign".to_owned(),
            from_id: campaign.id,
            to_type: "model_element".to_owned(),
            to_id: input.course_of_action_element_id,
            kind: "realises".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .map_err(|error| trace_error(error, ctx.action))?;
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

/// Read one campaign with its joins and derived lead counts.
#[crate::action(
    name = "campaign.get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignGetIn,
) -> Result<HandlerOutput<CampaignOut>, ActionError> {
    let action = ctx.action;
    let row = store::campaign::get_campaign_join_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    Ok(HandlerOutput::ok(campaign_join_out(row)))
}

/// One page of the caller's campaigns with joins and derived lead counts, newest first.
#[crate::action(
    name = "campaign.list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignListIn,
) -> Result<Page<CampaignOut>, ActionError> {
    let action = ctx.action;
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
    let mut rows = store::campaign::list_campaign_joins_tx(&mut *tx, ctx.tenant, cursor, limit + 1)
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
        items: rows.into_iter().map(campaign_join_out).collect(),
        next_cursor,
    })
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

// ── WP-M5 (C2): campaign-scoped diagnostics ──────────────────────────────────────────────

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

fn diagnostic_out(row: store::campaign::CampaignDiagnosticRecord) -> CampaignDiagnosticOut {
    CampaignDiagnosticOut {
        id: row.id.to_string(),
        campaign_id: row.campaign_id.to_string(),
        analyse_action_invocation_id: row.analyse_action_invocation_id.map(|id| id.to_string()),
        action: row.action,
        input_hash: row.input_hash,
        outcome: row.outcome,
        period_start: row.period_start,
        period_end: row.period_end,
        leads_count: row.leads_count,
        consented_count: row.consented_count,
        qualified_count: row.qualified_count,
        handovers_count: row.handovers_count,
        conversions: row.conversions,
        inference_calls: row.inference_calls,
        cost_usd: row.cost_usd,
        measures: row.measures,
        summary: row.summary,
        created_by: row.created_by.map(|id| id.to_string()),
        created_at: row.created_at,
    }
}

fn diagnostic_store_error(
    error: store::campaign::DiagnosticStoreError,
    action: &str,
) -> ActionError {
    use store::campaign::DiagnosticStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::Exists => ActionError::new(
            409,
            "campaign_diagnostic_exists",
            "this action invocation already has a campaign diagnostic",
        ),
    }
}

/// Measure one campaign at read time and record the append-only diagnostic row.
///
/// The provenance must be an existing, successful `analyse.*` action invocation in this tenant;
/// a missing, foreign, failed or non-`analyse.*` invocation is refused before any row is written.
/// The figures are computed by query from the tenant's recorded lead/qualification/handover/
/// sales/inference rows over `[campaign.created_at, invocation.created_at)` — the caller cannot
/// supply a metric or summary, so no number is invented.
#[crate::action(
    name = "campaign.diagnose",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_diagnose(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignDiagnoseIn,
) -> Result<HandlerOutput<CampaignDiagnosticOut>, ActionError> {
    let action = ctx.action;
    let campaign = store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    let invocation =
        store::gtm::get_invocation_tx(&mut *tx, ctx.tenant, input.analyse_action_invocation_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "action_invocation_missing",
                    format!(
                        "action_invocation {} does not exist in this tenant",
                        input.analyse_action_invocation_id
                    ),
                )
            })?;
    if invocation.outcome != "ok" {
        return Err(ActionError::new(
            409,
            "action_invocation_failed",
            format!(
                "action invocation {} ended {}; a campaign diagnostic needs a successful \
                 analyse.* invocation",
                invocation.id, invocation.outcome
            ),
        ));
    }
    if !invocation.action.starts_with("analyse.") {
        return Err(ActionError::new(
            422,
            "diagnostic_not_analyse",
            format!(
                "a campaign diagnostic must be an analyse.* action invocation, not {:?}",
                invocation.action
            ),
        ));
    }
    let period_start = campaign.created_at;
    let period_end = invocation.created_at;
    if period_end < period_start {
        return Err(ActionError::new(
            409,
            "diagnostic_invocation_predates_campaign",
            format!(
                "analyse invocation {} was recorded before campaign {} was created; there is no \
                 measured window",
                invocation.id, campaign.id
            ),
        ));
    }
    let measured = store::campaign::measure_campaign_tx(
        &mut *tx,
        ctx.tenant,
        campaign.id,
        period_start,
        period_end,
        invocation.id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let measures = json!({
        "campaign_id": campaign.id.to_string(),
        "period_start": period_start,
        "period_end": period_end,
        "leads_count": measured.leads_count,
        "consented_count": measured.consented_count,
        "qualified_count": measured.qualified_count,
        "handovers_count": measured.handovers_count,
        "conversions": measured.conversions,
        "inference_calls": measured.inference_calls,
        "cost_usd": measured.cost_usd,
        "provenance": {
            "action": invocation.action,
            "action_invocation_id": invocation.id.to_string(),
            "input_hash": invocation.input_hash,
        },
    });
    let summary = format!(
        "campaign {}: leads_count={} consented_count={} qualified_count={} \
         handovers_count={} conversions={} inference_calls={} cost_usd={:.6} period_start={} \
         period_end={} provenance={} invocation={} input_hash={}",
        campaign.id,
        measured.leads_count,
        measured.consented_count,
        measured.qualified_count,
        measured.handovers_count,
        measured.conversions,
        measured.inference_calls,
        measured.cost_usd,
        period_start.to_rfc3339(),
        period_end.to_rfc3339(),
        invocation.action,
        invocation.id,
        invocation.input_hash,
    );
    let record = store::campaign::insert_campaign_diagnostic_tx(
        &mut *tx,
        ctx.tenant,
        &store::campaign::NewCampaignDiagnostic {
            campaign_id: campaign.id,
            analyse_action_invocation_id: invocation.id,
            action: &invocation.action,
            input_hash: &invocation.input_hash,
            period_start,
            period_end,
            measures: &measured,
            measures_json: &measures,
            summary: &summary,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| diagnostic_store_error(error, action))?;
    Ok(HandlerOutput::created(diagnostic_out(record)))
}

/// Read one diagnostic of one campaign in the caller's tenant.
#[crate::action(
    name = "campaign.diagnostics_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_diagnostics_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignDiagnosticsGetIn,
) -> Result<HandlerOutput<CampaignDiagnosticOut>, ActionError> {
    let action = ctx.action;
    if store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::resource_not_found("such campaign"));
    }
    let row = store::campaign::get_campaign_diagnostic_tx(
        &mut *tx,
        ctx.tenant,
        input.campaign_id,
        input.diagnostic_id,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::resource_not_found("such campaign diagnostic"))?;
    Ok(HandlerOutput::ok(diagnostic_out(row)))
}

/// One page of a campaign's diagnostics in the caller's tenant, newest first.
#[crate::action(
    name = "campaign.diagnostics_list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_diagnostics_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignDiagnosticsListIn,
) -> Result<Page<CampaignDiagnosticOut>, ActionError> {
    let action = ctx.action;
    if store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::resource_not_found("such campaign"));
    }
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
    let mut rows = store::campaign::list_campaign_diagnostics_tx(
        &mut *tx,
        ctx.tenant,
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
        items: rows.into_iter().map(diagnostic_out).collect(),
        next_cursor,
    })
}

// ── WP-IGC: campaign management lifecycle, schedule, targets and members (migration 0259) ─
//
// These actions extend the campaign family without changing `campaign.create`, `campaign.get`,
// `campaign.list`, `lead.intake` or the diagnostics family. The management lifecycle
// (`draft | active | paused | closed | archived`) lives in `campaign.lifecycle_status` beside
// the legacy `status` column. `campaign.update`, `campaign.pause`, `campaign.resume`,
// `campaign.close`, `campaign.archive` and `campaign.schedule_set` append a `campaign_transition`
// row in the same transaction; `campaign.target_add/list` and `campaign.member_add/list` record
// typed target and member assignments; `campaign.lifecycle_get` and `campaign.transition_list`
// read the management state back. `budget_id` is a forward-compatible reference for the
// campaign budget work package and no second budget table is created here.

/// The closed vocabulary of campaign target kinds.
pub const CAMPAIGN_TARGET_KINDS: [&str; 8] = [
    "icp_profile",
    "persona",
    "segment",
    "company",
    "contact",
    "lead",
    "card",
    "custom",
];

/// The management state of one campaign as the management actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignManagementOut {
    /// The campaign id.
    pub id: Uuid,
    /// The campaign name.
    pub name: String,
    /// The reviewed brief.
    pub brief: Value,
    /// The accountable marketing seat.
    pub accountable_seat: Uuid,
    /// The legacy creation status (`draft | active | archived`).
    pub status: String,
    /// The management lifecycle (`draft | active | paused | closed | archived`).
    pub lifecycle_status: String,
    /// The schedule window start, when set.
    pub schedule_start_at: Option<DateTime<Utc>>,
    /// The schedule window end, when set.
    pub schedule_end_at: Option<DateTime<Utc>>,
    /// The forward-compatible budget reference, when set.
    pub budget_id: Option<Uuid>,
    /// The linked ICP profile, when set.
    pub icp_profile_id: Option<Uuid>,
    /// When the management lifecycle last moved.
    pub lifecycle_updated_at: Option<DateTime<Utc>>,
    /// The campaign row version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last write instant.
    pub updated_at: DateTime<Utc>,
}

/// `campaign.update` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignUpdateIn {
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The new campaign name.
    #[serde(default)]
    pub name: Option<String>,
    /// The new reviewed brief (a JSON object with `reviewed: true`).
    #[serde(default)]
    pub brief: Option<Value>,
    /// The new accountable seat: an active member of this tenant.
    #[serde(default)]
    pub accountable_seat: Option<Uuid>,
    /// The forward-compatible budget reference.
    #[serde(default)]
    pub budget_id: Option<Uuid>,
    /// The linked ICP profile of this tenant.
    #[serde(default)]
    pub icp_profile_id: Option<Uuid>,
}

/// `campaign.pause`, `campaign.resume`, `campaign.close` and `campaign.archive` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignLifecycleIn {
    /// The campaign id.
    pub campaign_id: Uuid,
    /// An optional reason recorded on the transition row.
    #[serde(default)]
    pub reason: Option<String>,
}

/// `campaign.schedule_set` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignScheduleSetIn {
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The schedule window start; absent clears the stored start.
    #[serde(default)]
    pub starts_at: Option<DateTime<Utc>>,
    /// The schedule window end; absent clears the stored end.
    #[serde(default)]
    pub ends_at: Option<DateTime<Utc>>,
}

/// `campaign.target_add` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignTargetAddIn {
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The closed target kind.
    pub target_kind: String,
    /// The typed target id: exactly one of `target_id` and `target_ref` is required.
    #[serde(default)]
    pub target_id: Option<Uuid>,
    /// The target reference: exactly one of `target_id` and `target_ref` is required.
    #[serde(default)]
    pub target_ref: Option<String>,
    /// An optional display label.
    #[serde(default)]
    pub label: Option<String>,
    /// The assignment provenance; `manual` when absent.
    #[serde(default)]
    pub source: Option<String>,
}

/// `campaign.target_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignTargetListIn {
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// One target assignment as the target actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignTargetOut {
    /// The assignment id.
    pub id: Uuid,
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The target kind.
    pub target_kind: String,
    /// The typed target id, when the target is a tenant row.
    pub target_id: Option<Uuid>,
    /// The target reference, when the target is a reference.
    pub target_ref: Option<String>,
    /// The display label.
    pub label: String,
    /// The assignment provenance.
    pub source: String,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `campaign.member_add` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignMemberAddIn {
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The member user id: an active member of this tenant.
    pub user_id: Uuid,
    /// The role on the campaign; `member` when absent.
    #[serde(default)]
    pub role: Option<String>,
}

/// `campaign.member_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignMemberListIn {
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// One member assignment as the member actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignMemberOut {
    /// The assignment id.
    pub id: Uuid,
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The member user id.
    pub user_id: Uuid,
    /// The role on the campaign.
    pub role: String,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `campaign.transition_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignTransitionListIn {
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// One lifecycle transition as `campaign.transition_list` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignTransitionOut {
    /// The transition row id.
    pub id: Uuid,
    /// The campaign id.
    pub campaign_id: Uuid,
    /// The lifecycle status before the write.
    pub from_status: String,
    /// The lifecycle status after the write.
    pub to_status: String,
    /// The transition action (`update | pause | resume | close | archive`).
    pub action: String,
    /// The recording actor, when known.
    pub actor_id: Option<Uuid>,
    /// The optional reason.
    pub reason: Option<String>,
    /// Extra structured facts.
    pub meta: Value,
    /// When the transition was appended.
    pub created_at: DateTime<Utc>,
}

fn campaign_management_error(
    error: store::campaign::CampaignManagementStoreError,
    action: &str,
) -> ActionError {
    use store::campaign::CampaignManagementStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::TargetExists => ActionError::new(
            409,
            "campaign_target_exists",
            "this target is already assigned to the campaign",
        ),
        E::MemberExists => ActionError::new(
            409,
            "campaign_member_exists",
            "this member is already assigned to the campaign with this role",
        ),
    }
}

fn management_out(row: store::campaign::CampaignManagementRecord) -> CampaignManagementOut {
    CampaignManagementOut {
        id: row.id,
        name: row.name,
        brief: row.brief,
        accountable_seat: row.accountable_seat,
        status: row.status,
        lifecycle_status: row.lifecycle_status,
        schedule_start_at: row.schedule_start_at,
        schedule_end_at: row.schedule_end_at,
        budget_id: row.budget_id,
        icp_profile_id: row.icp_profile_id,
        lifecycle_updated_at: row.lifecycle_updated_at,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn target_out(row: store::campaign::CampaignTargetRecord) -> CampaignTargetOut {
    CampaignTargetOut {
        id: row.id,
        campaign_id: row.campaign_id,
        target_kind: row.target_kind,
        target_id: row.target_id,
        target_ref: row.target_ref,
        label: row.label,
        source: row.source,
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn member_out(row: store::campaign::CampaignMemberRecord) -> CampaignMemberOut {
    CampaignMemberOut {
        id: row.id,
        campaign_id: row.campaign_id,
        user_id: row.user_id,
        role: row.role,
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn transition_out(row: store::campaign::CampaignTransitionRecord) -> CampaignTransitionOut {
    CampaignTransitionOut {
        id: row.id,
        campaign_id: row.campaign_id,
        from_status: row.from_status,
        to_status: row.to_status,
        action: row.action,
        actor_id: row.actor_id,
        reason: row.reason,
        meta: row.meta,
        created_at: row.created_at,
    }
}

fn management_trimmed(raw: Option<String>) -> Option<String> {
    raw.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

async fn load_campaign_management_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    campaign_id: Uuid,
) -> Result<store::campaign::CampaignManagementRecord, ActionError> {
    store::campaign::get_campaign_management_tx(&mut *conn, ctx.tenant, campaign_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))
}

fn ensure_campaign_editable(
    row: &store::campaign::CampaignManagementRecord,
) -> Result<(), ActionError> {
    if row.lifecycle_status == "archived" {
        return Err(ActionError::new(
            409,
            "campaign_archived",
            format!("campaign {} is archived; this change is refused", row.id),
        ));
    }
    if row.lifecycle_status == "closed" {
        return Err(ActionError::new(
            409,
            "campaign_closed",
            format!("campaign {} is closed; this change is refused", row.id),
        ));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn append_campaign_transition_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    campaign_id: Uuid,
    from_status: &str,
    to_status: &str,
    action_kind: &str,
    reason: Option<&str>,
    meta: &Value,
) -> Result<Uuid, ActionError> {
    let row = store::campaign::insert_campaign_transition_tx(
        &mut *conn,
        ctx.tenant,
        &store::campaign::NewCampaignTransition {
            campaign_id,
            from_status,
            to_status,
            action: action_kind,
            actor_id: recorded_actor(ctx.actor_id),
            reason,
            meta,
        },
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    Ok(row.id)
}

/// Update the editable metadata of one campaign and record the transition.
#[crate::action(
    name = "campaign.update",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignUpdateIn,
) -> Result<HandlerOutput<CampaignManagementOut>, ActionError> {
    let action = ctx.action;
    let current = load_campaign_management_tx(&mut *tx, &ctx, input.campaign_id).await?;
    ensure_campaign_editable(&current)?;
    if input.name.is_none()
        && input.brief.is_none()
        && input.accountable_seat.is_none()
        && input.budget_id.is_none()
        && input.icp_profile_id.is_none()
    {
        return Err(invalid(
            "update",
            "no_change",
            "at least one of name, brief, accountable_seat, budget_id or icp_profile_id is required",
        ));
    }
    let mut changed: Vec<&str> = Vec::new();
    let name = match input.name {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(invalid("name", "required", "must not be empty"));
            }
            changed.push("name");
            Some(trimmed.to_owned())
        }
        None => None,
    };
    if let Some(brief) = input.brief.as_ref() {
        if !brief.is_object() || brief.get("reviewed").and_then(Value::as_bool) != Some(true) {
            return Err(invalid(
                "brief",
                "not_reviewed",
                "a campaign brief must be a JSON object with `reviewed: true`",
            ));
        }
        changed.push("brief");
    }
    if let Some(accountable_seat) = input.accountable_seat {
        if !store::campaign::is_tenant_member_tx(&mut *tx, ctx.tenant, accountable_seat)
            .await
            .map_err(|error| store_error(error, action))?
        {
            return Err(invalid(
                "accountable_seat",
                "invalid_value",
                "the accountable seat must be an active member of this tenant",
            ));
        }
        changed.push("accountable_seat");
    }
    if let Some(budget_id) = input.budget_id {
        if budget_id.is_nil() {
            return Err(invalid(
                "budget_id",
                "invalid_value",
                "the budget reference must not be the nil uuid",
            ));
        }
        // The referenced budget must belong to the same campaign and tenant (migration 0266
        // adds the tenant-composite foreign key; this validates before the write for a named 422).
        let budget_campaign = sqlx::query_scalar::<_, Uuid>(
            "SELECT campaign_id FROM campaign_budget WHERE tenant_id = $1 AND id = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(budget_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        match budget_campaign {
            None => {
                return Err(invalid(
                    "budget_id",
                    "budget_missing",
                    "the budget reference must be an existing campaign budget of this tenant",
                ));
            }
            Some(owner) if owner != current.id => {
                return Err(invalid(
                    "budget_id",
                    "budget_mismatch",
                    "the budget reference belongs to a different campaign",
                ));
            }
            Some(_) => {}
        }
        changed.push("budget_id");
    }
    if let Some(icp_profile_id) = input.icp_profile_id {
        if store::icp::get_profile_tx(&mut *tx, ctx.tenant, icp_profile_id)
            .await
            .map_err(|error| store_error(error, action))?
            .is_none()
        {
            return Err(ActionError::resource_not_found("such ICP profile"));
        }
        changed.push("icp_profile_id");
    }
    let update = store::campaign::CampaignManagementUpdate {
        name: name.as_deref(),
        brief: input.brief.as_ref(),
        accountable_seat: input.accountable_seat,
        budget_id: input.budget_id,
        icp_profile_id: input.icp_profile_id,
    };
    let updated =
        store::campaign::update_campaign_management_tx(&mut *tx, ctx.tenant, current.id, &update)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    let from_status = current.lifecycle_status.as_str();
    let to_status = updated.lifecycle_status.as_str();
    append_campaign_transition_tx(
        &mut *tx,
        &ctx,
        updated.id,
        from_status,
        to_status,
        "update",
        None,
        &json!({"changed": changed}),
    )
    .await?;
    Ok(HandlerOutput::ok(management_out(updated)))
}

/// `campaign.pause` — move an active campaign to `paused`.
#[crate::action(
    name = "campaign.pause",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_pause(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignLifecycleIn,
) -> Result<HandlerOutput<CampaignManagementOut>, ActionError> {
    campaign_lifecycle_transition(&mut *tx, ctx, input, "pause").await
}

/// `campaign.resume` — move a paused campaign back to `active`.
#[crate::action(
    name = "campaign.resume",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_resume(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignLifecycleIn,
) -> Result<HandlerOutput<CampaignManagementOut>, ActionError> {
    campaign_lifecycle_transition(&mut *tx, ctx, input, "resume").await
}

/// `campaign.close` — move an active or paused campaign to `closed`.
#[crate::action(
    name = "campaign.close",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignLifecycleIn,
) -> Result<HandlerOutput<CampaignManagementOut>, ActionError> {
    campaign_lifecycle_transition(&mut *tx, ctx, input, "close").await
}

/// `campaign.archive` — move any non-archived campaign to `archived` (terminal).
#[crate::action(
    name = "campaign.archive",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_archive(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignLifecycleIn,
) -> Result<HandlerOutput<CampaignManagementOut>, ActionError> {
    campaign_lifecycle_transition(&mut *tx, ctx, input, "archive").await
}

async fn campaign_lifecycle_transition(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignLifecycleIn,
    action_kind: &str,
) -> Result<HandlerOutput<CampaignManagementOut>, ActionError> {
    let action = ctx.action;
    let current = load_campaign_management_tx(&mut *tx, &ctx, input.campaign_id).await?;
    let from = current.lifecycle_status.as_str();
    if from == "archived" {
        return Err(ActionError::new(
            409,
            "campaign_archived",
            format!(
                "campaign {} is archived; no lifecycle transition is allowed",
                current.id
            ),
        ));
    }
    let to = match (action_kind, from) {
        ("pause", "active") => "paused",
        ("resume", "paused") => "active",
        ("close", "active" | "paused") => "closed",
        ("archive", _) => "archived",
        _ => {
            return Err(ActionError::new(
                409,
                "campaign_status_transition_refused",
                format!(
                    "campaign {} is {from}; {action_kind} is not an allowed transition",
                    current.id
                ),
            ));
        }
    };
    let reason = management_trimmed(input.reason);
    let updated =
        store::campaign::set_campaign_lifecycle_tx(&mut *tx, ctx.tenant, current.id, from, to)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "campaign_status_transition_refused",
                    "the campaign lifecycle changed concurrently; re-read and retry",
                )
            })?;
    append_campaign_transition_tx(
        &mut *tx,
        &ctx,
        updated.id,
        from,
        to,
        action_kind,
        reason.as_deref(),
        &json!({}),
    )
    .await?;
    Ok(HandlerOutput::ok(management_out(updated)))
}

/// `campaign.schedule_set` — set or clear the campaign's schedule window.
#[crate::action(
    name = "campaign.schedule_set",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_schedule_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignScheduleSetIn,
) -> Result<HandlerOutput<CampaignManagementOut>, ActionError> {
    let action = ctx.action;
    let current = load_campaign_management_tx(&mut *tx, &ctx, input.campaign_id).await?;
    ensure_campaign_editable(&current)?;
    if let (Some(starts_at), Some(ends_at)) = (input.starts_at, input.ends_at)
        && ends_at < starts_at
    {
        return Err(invalid(
            "ends_at",
            "invalid_value",
            "ends_at must not precede starts_at",
        ));
    }
    let updated = store::campaign::set_campaign_schedule_tx(
        &mut *tx,
        ctx.tenant,
        current.id,
        input.starts_at,
        input.ends_at,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    let from_status = current.lifecycle_status.as_str();
    let to_status = updated.lifecycle_status.as_str();
    append_campaign_transition_tx(
        &mut *tx,
        &ctx,
        updated.id,
        from_status,
        to_status,
        "update",
        Some("schedule"),
        &json!({
            "schedule_start_at": input.starts_at,
            "schedule_end_at": input.ends_at,
        }),
    )
    .await?;
    Ok(HandlerOutput::ok(management_out(updated)))
}

/// `campaign.lifecycle_get` — read one campaign's management state.
#[crate::action(
    name = "campaign.lifecycle_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_lifecycle_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignGetIn,
) -> Result<HandlerOutput<CampaignManagementOut>, ActionError> {
    let current = load_campaign_management_tx(&mut *tx, &ctx, input.campaign_id).await?;
    Ok(HandlerOutput::ok(management_out(current)))
}

/// `campaign.target_add` — assign one typed or referenced target to a campaign.
#[crate::action(
    name = "campaign.target_add",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_target_add(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignTargetAddIn,
) -> Result<HandlerOutput<CampaignTargetOut>, ActionError> {
    let action = ctx.action;
    let kind = input.target_kind.trim().to_owned();
    if !CAMPAIGN_TARGET_KINDS.contains(&kind.as_str()) {
        return Err(invalid(
            "target_kind",
            "invalid_value",
            format!(
                "target_kind must be one of: {}",
                CAMPAIGN_TARGET_KINDS.join(", ")
            ),
        ));
    }
    let current = load_campaign_management_tx(&mut *tx, &ctx, input.campaign_id).await?;
    ensure_campaign_editable(&current)?;
    let target_ref = management_trimmed(input.target_ref);
    let (target_id, target_ref) = match (input.target_id, target_ref) {
        (Some(_), Some(_)) | (None, None) => {
            return Err(invalid(
                "target_id",
                "invalid_value",
                "exactly one of target_id and target_ref is required",
            ));
        }
        (Some(target_id), None) => {
            if kind == "custom" {
                return Err(invalid(
                    "target_id",
                    "invalid_value",
                    "a custom target needs target_ref, not target_id",
                ));
            }
            if !store::campaign::campaign_target_exists_tx(&mut *tx, ctx.tenant, &kind, target_id)
                .await
                .map_err(|error| store_error(error, action))?
            {
                return Err(invalid(
                    "target_id",
                    "target_missing",
                    format!("{kind} {target_id} does not exist in this tenant"),
                ));
            }
            (Some(target_id), None)
        }
        (None, Some(target_ref)) => (None, Some(target_ref)),
    };
    let label = input
        .label
        .map(|value| value.trim().to_owned())
        .unwrap_or_default();
    let source = management_trimmed(input.source).unwrap_or_else(|| "manual".to_owned());
    let row = store::campaign::insert_campaign_target_tx(
        &mut *tx,
        ctx.tenant,
        &store::campaign::NewCampaignTarget {
            campaign_id: current.id,
            target_kind: kind.as_str(),
            target_id,
            target_ref: target_ref.as_deref(),
            label: label.as_str(),
            source: source.as_str(),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| campaign_management_error(error, action))?;
    Ok(HandlerOutput::created(target_out(row)))
}

/// `campaign.target_list` — one page of a campaign's target assignments, newest first.
#[crate::action(
    name = "campaign.target_list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_target_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignTargetListIn,
) -> Result<Page<CampaignTargetOut>, ActionError> {
    let action = ctx.action;
    let _campaign = load_campaign_management_tx(&mut *tx, &ctx, input.campaign_id).await?;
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
    let mut rows = store::campaign::list_campaign_targets_tx(
        &mut *tx,
        ctx.tenant,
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
        items: rows.into_iter().map(target_out).collect(),
        next_cursor,
    })
}

/// `campaign.member_add` — assign one active tenant member to a campaign with a role.
#[crate::action(
    name = "campaign.member_add",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_member_add(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignMemberAddIn,
) -> Result<HandlerOutput<CampaignMemberOut>, ActionError> {
    let action = ctx.action;
    let current = load_campaign_management_tx(&mut *tx, &ctx, input.campaign_id).await?;
    ensure_campaign_editable(&current)?;
    if !store::campaign::is_tenant_member_tx(&mut *tx, ctx.tenant, input.user_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(invalid(
            "user_id",
            "invalid_value",
            "the member must be an active member of this tenant",
        ));
    }
    let role = management_trimmed(input.role).unwrap_or_else(|| "member".to_owned());
    let row = store::campaign::insert_campaign_member_tx(
        &mut *tx,
        ctx.tenant,
        &store::campaign::NewCampaignMember {
            campaign_id: current.id,
            user_id: input.user_id,
            role: role.as_str(),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| campaign_management_error(error, action))?;
    Ok(HandlerOutput::created(member_out(row)))
}

/// `campaign.member_list` — one page of a campaign's member assignments, newest first.
#[crate::action(
    name = "campaign.member_list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_member_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignMemberListIn,
) -> Result<Page<CampaignMemberOut>, ActionError> {
    let action = ctx.action;
    let _campaign = load_campaign_management_tx(&mut *tx, &ctx, input.campaign_id).await?;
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
    let mut rows = store::campaign::list_campaign_members_tx(
        &mut *tx,
        ctx.tenant,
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
        items: rows.into_iter().map(member_out).collect(),
        next_cursor,
    })
}

/// `campaign.transition_list` — one page of a campaign's lifecycle transitions, newest first.
#[crate::action(
    name = "campaign.transition_list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_transition_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignTransitionListIn,
) -> Result<Page<CampaignTransitionOut>, ActionError> {
    let action = ctx.action;
    let _campaign = load_campaign_management_tx(&mut *tx, &ctx, input.campaign_id).await?;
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
    let mut rows = store::campaign::list_campaign_transitions_tx(
        &mut *tx,
        ctx.tenant,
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
        items: rows.into_iter().map(transition_out).collect(),
        next_cursor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_campaign_is_a_422_and_not_a_database_error() {
        use store::campaign::CampaignStoreError as E;
        for (error, code) in [
            (E::Unanchored, "unanchored"),
            (E::NoWorkPackage, "campaign_project_without_work_package"),
        ] {
            let refusal = campaign_error(error, "campaign.create");
            assert_eq!(refusal.status, 422, "{refusal:?}");
            assert_eq!(refusal.errors[0].field, "project_id", "{refusal:?}");
            assert_eq!(refusal.errors[0].code, code, "{refusal:?}");
        }
    }
}
