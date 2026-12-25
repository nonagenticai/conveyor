#![forbid(unsafe_code)]
//! WP-CB — campaign-programme spend budget, read-time usage roll-up and crossing approval path
//! (M5A.5, M3.3, D9).
//!
//! Extends the `campaign.*` family:
//!
//! * `campaign.budget_set` sets one campaign's USD budget ceiling (and optional earlier approval
//!   threshold). Raising an existing ceiling requires a person-approved `approvals.*` gate for
//!   that exact target; no action approves itself or writes an approved gate row.
//! * `campaign.budget_get` and `campaign.budget_list` read the budget and its read-time state.
//! * `campaign.usage_get` returns the read-time usage roll-up derived from the existing
//!   `inference_call`, `tool_call` and `usage_event` ledgers; no metric is accepted from the
//!   caller.
//! * `campaign.budget_approval_request` opens the crossing approval through the existing
//!   `store::approval` gate row (`gate = 'campaign.budget'`, kind `budget`) and records the
//!   append-only crossing link. A person decides it with the existing `approvals.decide`; the
//!   store's separation of duties refuses the requester.
//!
//! The enforcement point is the existing run budget boundary (`enforce_run_budget` in invoke
//! and the broker's spend gate): a paid call tied to a campaign run with a budget is refused
//! before dispatch when the read-time roll-up has crossed the ceiling or approval threshold,
//! unless a person-approved increase raises the effective ceiling. A run with no campaign budget
//! keeps the existing behaviour unchanged.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{approval_error, invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::registry::registry;
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

/// The registered actions that write an `inference_call` ledger row.
fn captured_handlers() -> Vec<String> {
    registry()
        .iter()
        .filter(|spec| spec.captures_usage)
        .map(|spec| spec.name.to_string())
        .collect()
}

fn parse_usd(field: &str, raw: f64) -> Result<Decimal, ActionError> {
    if !raw.is_finite() {
        return Err(invalid(
            field,
            "invalid_value",
            "must be a finite USD amount",
        ));
    }
    let decimal = Decimal::try_from(raw)
        .map_err(|_| invalid(field, "invalid_value", "is not a decimal USD amount"))?;
    let rounded = decimal.round_dp(6);
    if rounded < Decimal::ZERO {
        return Err(invalid(field, "invalid_value", "must not be negative"));
    }
    Ok(rounded)
}

fn usd(value: Decimal) -> f64 {
    value.to_f64().unwrap_or_default()
}

fn budget_error(
    error: store::campaign_budget::CampaignBudgetStoreError,
    action: &str,
) -> ActionError {
    use store::campaign_budget::CampaignBudgetStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound => ActionError::resource_not_found("such campaign budget"),
        E::VersionConflict { expected, current } => ActionError::new(
            409,
            "campaign_budget_version_conflict",
            format!(
                "the campaign budget is at version {current}, not {expected}; re-read it and \
                 retry"
            ),
        ),
        E::Exists => ActionError::new(
            409,
            "campaign_budget_exists",
            "this campaign already has a budget in this tenant",
        ),
        E::ApprovalUnlinked => ActionError::new(
            403,
            "budget_approval_unlinked",
            "that approval is not a crossing approval linked to this campaign budget",
        ),
        E::ApprovalWrongGate => ActionError::new(
            403,
            "budget_approval_wrong_gate",
            "that approval was not opened for the campaign budget increase gate",
        ),
        E::ApprovalWrongTarget => ActionError::new(
            403,
            "budget_approval_wrong_target",
            "that approval does not authorise this exact campaign budget ceiling",
        ),
        E::ApprovalNotApproved => ActionError::new(
            403,
            "budget_approval_not_approved",
            "that campaign budget approval is not approved; only a person's approved gate \
             authorises a budget increase",
        ),
        E::ApprovalAlreadyLinked => ActionError::new(
            409,
            "budget_approval_already_linked",
            "that approval is already linked to a campaign budget crossing",
        ),
        E::ApprovalAlreadyApplied => ActionError::new(
            409,
            "budget_approval_already_applied",
            "that campaign budget approval has already been applied to the base ceiling; \
             raising the ceiling again requires a new approved approval",
        ),
    }
}

// ── inputs and outputs ────────────────────────────────────────────────────────────────────

/// `campaign.budget_set` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignBudgetSetIn {
    /// The campaign whose budget is set.
    pub campaign_id: Uuid,
    /// The budget ceiling in USD.
    pub ceiling_usd: f64,
    /// An optional earlier USD threshold at which a paid call needs a person's approval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_threshold_usd: Option<f64>,
    /// The approved budget-increase approval that authorises raising an existing ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
}

/// `campaign.budget_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignBudgetGetIn {
    /// The campaign whose budget is read.
    pub campaign_id: Uuid,
}

/// `campaign.budget_list` input: the shared pagination envelope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignBudgetListIn {
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `campaign.usage_get` input: one campaign; no metric is accepted from the caller.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignUsageGetIn {
    /// The campaign whose read-time usage roll-up is read.
    pub campaign_id: Uuid,
}

/// `campaign.budget_approval_request` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignBudgetApprovalRequestIn {
    /// The campaign whose budget ceiling is to be raised.
    pub campaign_id: Uuid,
    /// The proposed new ceiling in USD; must exceed the current effective ceiling.
    pub proposed_ceiling_usd: f64,
    /// Why the increase is requested; stored on the approval gate row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// One campaign budget with its read-time usage and approval state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignBudgetOut {
    /// Budget row id.
    pub id: String,
    /// The campaign the budget belongs to.
    pub campaign_id: String,
    /// The campaign's programme anchor, when set.
    pub programme_id: Option<String>,
    /// The campaign's project anchor, when set.
    pub project_id: Option<String>,
    /// The base ceiling in USD.
    pub ceiling_usd: f64,
    /// The effective ceiling in USD (base ceiling or the highest approved increase).
    pub effective_ceiling_usd: f64,
    /// The earlier approval threshold, when set.
    pub approval_threshold_usd: Option<f64>,
    /// Read-time spend in USD from the existing ledgers.
    pub spent_usd: f64,
    /// Remaining headroom under the effective ceiling.
    pub remaining_usd: f64,
    /// `within_budget | approval_threshold_reached | budget_exceeded`.
    pub state: String,
    /// The pending crossing approval, when one exists.
    pub pending_approval_id: Option<String>,
    /// The approved crossing approval raising the effective ceiling, when one exists.
    pub approved_approval_id: Option<String>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// One budget row in `campaign.budget_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignBudgetSummaryOut {
    /// Budget row id.
    pub id: String,
    /// The campaign the budget belongs to.
    pub campaign_id: String,
    /// The base ceiling in USD.
    pub ceiling_usd: f64,
    /// The earlier approval threshold, when set.
    pub approval_threshold_usd: Option<f64>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// One campaign's read-time usage roll-up and budget state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignUsageOut {
    /// The campaign measured.
    pub campaign_id: String,
    /// The campaign's programme anchor, when set.
    pub programme_id: Option<String>,
    /// The campaign's project anchor, when set.
    pub project_id: Option<String>,
    /// Total priced spend in USD from the existing ledgers.
    pub spent_usd: f64,
    /// Priced inference spend in USD.
    pub inference_cost_usd: f64,
    /// Priced tool spend in USD (non-capturing handlers only).
    pub tool_cost_usd: f64,
    /// Inference ledger rows attributed to the campaign's runs.
    pub inference_calls: i64,
    /// Inference ledger rows that matched a price.
    pub priced_inference_calls: i64,
    /// Non-capturing tool ledger rows attributed to the campaign's runs.
    pub tool_calls: i64,
    /// Tool ledger rows that carried a cost.
    pub priced_tool_calls: i64,
    /// Metered `usage_event` rows attributed to the campaign.
    pub usage_events: i64,
    /// Runs attributed to the campaign.
    pub runs: i64,
    /// The budget id, when the campaign has a budget.
    pub budget_id: Option<String>,
    /// The base ceiling, when the campaign has a budget.
    pub ceiling_usd: Option<f64>,
    /// The effective ceiling, when the campaign has a budget.
    pub effective_ceiling_usd: Option<f64>,
    /// The earlier approval threshold, when set.
    pub approval_threshold_usd: Option<f64>,
    /// Remaining headroom under the effective ceiling, when the campaign has a budget.
    pub remaining_usd: Option<f64>,
    /// `no_budget | within_budget | approval_threshold_reached | budget_exceeded`.
    pub state: String,
    /// The pending crossing approval, when one exists.
    pub pending_approval_id: Option<String>,
    /// The approved crossing approval raising the effective ceiling, when one exists.
    pub approved_approval_id: Option<String>,
}

/// The approval gate opened by `campaign.budget_approval_request`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignBudgetApprovalOut {
    /// The existing `approval` gate row id (decided with `approvals.decide`).
    pub approval_id: String,
    /// The campaign whose budget ceiling is to be raised.
    pub campaign_id: String,
    /// The budget row.
    pub budget_id: String,
    /// The approval status (`pending`).
    pub status: String,
    /// The crossing trigger (`ceiling` or `threshold`).
    pub trigger: String,
    /// The proposed ceiling in USD.
    pub proposed_ceiling_usd: f64,
    /// The spend observed at request time.
    pub observed_spent_usd: f64,
    /// The exact target the approval authorises.
    pub target: String,
    /// The requester, when recorded.
    pub requested_by: Option<String>,
    /// The required distinct decisions.
    pub required_decisions: u16,
    /// Approvals recorded so far.
    pub approvals: u16,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

fn budget_out(
    assessment: &store::campaign_budget::BudgetAssessment,
    campaign: &store::campaign::CampaignRecord,
) -> CampaignBudgetOut {
    CampaignBudgetOut {
        id: assessment.budget.id.to_string(),
        campaign_id: assessment.budget.campaign_id.to_string(),
        programme_id: campaign.programme_id.map(|id| id.to_string()),
        project_id: campaign.project_id.map(|id| id.to_string()),
        ceiling_usd: usd(assessment.budget.ceiling_usd),
        effective_ceiling_usd: usd(assessment.effective_ceiling_usd),
        approval_threshold_usd: assessment.budget.approval_threshold_usd.map(usd),
        spent_usd: usd(assessment.usage.spent_usd),
        remaining_usd: usd(assessment.remaining_usd()),
        state: assessment.state().to_owned(),
        pending_approval_id: assessment.pending_approval_id.map(|id| id.to_string()),
        approved_approval_id: assessment.approved_approval_id.map(|id| id.to_string()),
        version: assessment.budget.version,
        created_at: assessment.budget.created_at,
        updated_at: assessment.budget.updated_at,
    }
}

fn summary_out(record: &store::campaign_budget::CampaignBudgetRecord) -> CampaignBudgetSummaryOut {
    CampaignBudgetSummaryOut {
        id: record.id.to_string(),
        campaign_id: record.campaign_id.to_string(),
        ceiling_usd: usd(record.ceiling_usd),
        approval_threshold_usd: record.approval_threshold_usd.map(usd),
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn usage_out(
    campaign: &store::campaign::CampaignRecord,
    usage: &store::campaign_budget::CampaignUsage,
    assessment: Option<&store::campaign_budget::BudgetAssessment>,
) -> CampaignUsageOut {
    CampaignUsageOut {
        campaign_id: campaign.id.to_string(),
        programme_id: campaign.programme_id.map(|id| id.to_string()),
        project_id: campaign.project_id.map(|id| id.to_string()),
        spent_usd: usd(usage.spent_usd),
        inference_cost_usd: usd(usage.inference_cost_usd),
        tool_cost_usd: usd(usage.tool_cost_usd),
        inference_calls: usage.inference_calls,
        priced_inference_calls: usage.priced_inference_calls,
        tool_calls: usage.tool_calls,
        priced_tool_calls: usage.priced_tool_calls,
        usage_events: usage.usage_events,
        runs: usage.runs,
        budget_id: assessment.map(|value| value.budget.id.to_string()),
        ceiling_usd: assessment.map(|value| usd(value.budget.ceiling_usd)),
        effective_ceiling_usd: assessment.map(|value| usd(value.effective_ceiling_usd)),
        approval_threshold_usd: assessment
            .and_then(|value| value.budget.approval_threshold_usd.map(usd)),
        remaining_usd: assessment.map(|value| usd(value.remaining_usd())),
        state: match assessment {
            Some(value) => value.state().to_owned(),
            None => "no_budget".to_owned(),
        },
        pending_approval_id: assessment
            .and_then(|value| value.pending_approval_id.map(|id| id.to_string())),
        approved_approval_id: assessment
            .and_then(|value| value.approved_approval_id.map(|id| id.to_string())),
    }
}

// ── actions ───────────────────────────────────────────────────────────────────────────────

/// Set one campaign's programme spend budget.
///
/// Creation is a direct write by the authorised tenant caller. Raising an existing ceiling
/// requires the `approval_id` of an approved `campaign.budget` gate for the exact proposed
/// ceiling — a person decided it through `approvals.decide`, never this action. Lowering the
/// ceiling (or changing the threshold) needs no approval.
#[crate::action(
    name = "campaign.budget_set",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_budget_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignBudgetSetIn,
) -> Result<HandlerOutput<CampaignBudgetOut>, ActionError> {
    let action = ctx.action;
    let campaign = store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    let ceiling = parse_usd("ceiling_usd", input.ceiling_usd)?;
    let threshold = input
        .approval_threshold_usd
        .map(|raw| parse_usd("approval_threshold_usd", raw))
        .transpose()?;
    let existing =
        store::campaign_budget::get_campaign_budget_tx(&mut *tx, ctx.tenant, campaign.id)
            .await
            .map_err(|error| store_error(error, action))?;
    let effective_threshold =
        threshold.or_else(|| existing.as_ref().and_then(|row| row.approval_threshold_usd));
    if let Some(threshold) = effective_threshold
        && threshold > ceiling
    {
        return Err(invalid(
            "approval_threshold_usd",
            "invalid_value",
            format!(
                "the approval threshold {threshold} USD may not exceed the budget ceiling \
                 {ceiling} USD"
            ),
        ));
    }
    let created = match existing {
        None => {
            store::campaign_budget::insert_campaign_budget_tx(
                &mut *tx,
                ctx.tenant,
                &store::campaign_budget::NewCampaignBudget {
                    campaign_id: campaign.id,
                    ceiling_usd: ceiling,
                    approval_threshold_usd: effective_threshold,
                    created_by: recorded_actor(ctx.actor_id),
                },
            )
            .await
            .map_err(|error| budget_error(error, action))?;
            true
        }
        Some(current) => {
            if ceiling > current.ceiling_usd {
                let approval_id = input.approval_id.ok_or_else(|| {
                    ActionError::new(
                        403,
                        "budget_approval_required",
                        format!(
                            "raising campaign {} budget from {} to {} USD requires a person's \
                             approved approval; open one with campaign.budget_approval_request \
                             and name it in approval_id",
                            campaign.id, current.ceiling_usd, ceiling
                        ),
                    )
                })?;
                let target = store::campaign_budget::budget_approval_target(campaign.id, ceiling);
                store::campaign_budget::validate_budget_increase_approval_tx(
                    &mut *tx,
                    ctx.tenant,
                    current.id,
                    campaign.id,
                    ceiling,
                    &target,
                    approval_id,
                )
                .await
                .map_err(|error| budget_error(error, action))?;
                // The approved increase is consumed exactly once; the application stamp on
                // the approval row's meta stops the link raising the effective ceiling after a
                // later lowering.
                store::campaign_budget::consume_budget_increase_approval_tx(
                    &mut *tx,
                    ctx.tenant,
                    approval_id,
                )
                .await
                .map_err(|error| budget_error(error, action))?;
            }
            store::campaign_budget::update_campaign_budget_tx(
                &mut *tx,
                ctx.tenant,
                current.id,
                current.version,
                ceiling,
                effective_threshold,
            )
            .await
            .map_err(|error| budget_error(error, action))?;
            false
        }
    };
    let budget = store::campaign_budget::get_campaign_budget_tx(&mut *tx, ctx.tenant, campaign.id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(ActionError::internal)?;
    store::campaign_budget::bind_campaign_budget_tx(&mut *tx, ctx.tenant, campaign.id, budget.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let captured = captured_handlers();
    let assessment =
        store::campaign_budget::assess_budget_tx(&mut *tx, ctx.tenant, campaign.id, &captured)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(ActionError::internal)?;
    let output = budget_out(&assessment, &campaign);
    if created {
        Ok(HandlerOutput::created(output))
    } else {
        Ok(HandlerOutput::ok(output))
    }
}

/// Read one campaign's budget with its read-time spend and state.
#[crate::action(
    name = "campaign.budget_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_budget_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignBudgetGetIn,
) -> Result<HandlerOutput<CampaignBudgetOut>, ActionError> {
    let action = ctx.action;
    let campaign = store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    let captured = captured_handlers();
    let assessment =
        store::campaign_budget::assess_budget_tx(&mut *tx, ctx.tenant, campaign.id, &captured)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such campaign budget"))?;
    Ok(HandlerOutput::ok(budget_out(&assessment, &campaign)))
}

/// One page of the caller's campaign budgets, newest first.
#[crate::action(
    name = "campaign.budget_list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_budget_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignBudgetListIn,
) -> Result<Page<CampaignBudgetSummaryOut>, ActionError> {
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
    let mut rows =
        store::campaign_budget::list_campaign_budgets_tx(&mut *tx, ctx.tenant, cursor, limit + 1)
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
        items: rows.iter().map(summary_out).collect(),
        next_cursor,
    })
}

/// Read one campaign's read-time usage roll-up from the existing ledgers.
#[crate::action(
    name = "campaign.usage_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_usage_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignUsageGetIn,
) -> Result<HandlerOutput<CampaignUsageOut>, ActionError> {
    let action = ctx.action;
    let campaign = store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    let captured = captured_handlers();
    let assessment =
        store::campaign_budget::assess_budget_tx(&mut *tx, ctx.tenant, campaign.id, &captured)
            .await
            .map_err(|error| store_error(error, action))?;
    let usage = match &assessment {
        Some(value) => value.usage.clone(),
        None => {
            store::campaign_budget::usage_rollup_tx(&mut *tx, ctx.tenant, campaign.id, &captured)
                .await
                .map_err(|error| store_error(error, action))?
        }
    };
    Ok(HandlerOutput::ok(usage_out(
        &campaign,
        &usage,
        assessment.as_ref(),
    )))
}

/// Open the existing approval gate for a campaign budget increase crossing.
///
/// The gate is a normal `approval` row with `gate = 'campaign.budget'` and kind `budget`; a
/// person decides it with `approvals.decide`. The requester is the authenticated principal,
/// never a body field, and the store refuses the requester from deciding their own gate.
#[crate::action(
    name = "campaign.budget_approval_request",
    version = 1,
    kind = "internal",
    scopes = ["cards:write", "approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_budget_approval_request(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignBudgetApprovalRequestIn,
) -> Result<HandlerOutput<CampaignBudgetApprovalOut>, ActionError> {
    let action = ctx.action;
    let campaign = store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    let budget = store::campaign_budget::get_campaign_budget_tx(&mut *tx, ctx.tenant, campaign.id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "campaign_budget_missing",
                format!(
                    "campaign {} has no budget; set one with campaign.budget_set before \
                         requesting an increase",
                    campaign.id
                ),
            )
        })?;
    let proposed = parse_usd("proposed_ceiling_usd", input.proposed_ceiling_usd)?;
    let captured = captured_handlers();
    let assessment =
        store::campaign_budget::assess_budget_tx(&mut *tx, ctx.tenant, campaign.id, &captured)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(ActionError::internal)?;
    if proposed <= assessment.effective_ceiling_usd {
        return Err(ActionError::new(
            422,
            "budget_increase_not_needed",
            format!(
                "the proposed ceiling {proposed} USD must exceed the current effective ceiling \
                 {} USD for campaign {}",
                assessment.effective_ceiling_usd, campaign.id
            ),
        ));
    }
    let trigger = match assessment.block() {
        Some(store::campaign_budget::BudgetBlock::ApprovalRequired { .. }) => "threshold",
        _ => "ceiling",
    };
    let target = store::campaign_budget::budget_approval_target(campaign.id, proposed);
    let floor = match store::approval_policy::get(
        &mut *tx,
        ctx.tenant,
        store::campaign_budget::BUDGET_APPROVAL_GATE,
    )
    .await
    {
        Ok(Some(policy)) => policy.required_decisions,
        Ok(None) => 1,
        Err(store::approval_policy::ApprovalPolicyStoreError::Database(error)) => {
            return Err(store_error(error, action));
        }
        Err(other) => {
            tracing::error!(%other, "campaign budget: read the approval policy");
            return Err(ActionError::internal());
        }
    };
    let reason = input
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            format!(
                "campaign {} budget: {} USD spent against the {} USD effective ceiling; raise to \
                 {} USD",
                campaign.id, assessment.usage.spent_usd, assessment.effective_ceiling_usd, proposed
            )
        });
    let meta = json!({
        "campaign_budget_id": budget.id.to_string(),
        "budget_id": budget.id.to_string(),
        "campaign_id": campaign.id.to_string(),
        "target": target.clone(),
        "proposed_ceiling_usd": proposed.normalize().to_string(),
        "observed_spent_usd": assessment.usage.spent_usd.normalize().to_string(),
        "trigger": trigger,
        "description": reason,
        "proposed_answer": format!("raise the campaign budget ceiling to {proposed} USD")
    });
    let new = store::approval::NewApproval {
        project_id: campaign.project_id,
        gate: store::campaign_budget::BUDGET_APPROVAL_GATE.to_owned(),
        kind: store::campaign_budget::BUDGET_APPROVAL_KIND.to_owned(),
        required_decisions: floor,
        requested_by: recorded_actor(ctx.actor_id),
        meta,
        ..store::approval::NewApproval::new(
            store::campaign_budget::BUDGET_APPROVAL_GATE,
            store::campaign_budget::BUDGET_APPROVAL_KIND,
        )
    };
    let approval = store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| match error {
            store::ApprovalStoreError::Conflict => ActionError::new(
                409,
                "campaign_budget_approval_pending",
                format!(
                    "campaign {} already has a pending budget approval; decide it before \
                     requesting another",
                    campaign.id
                ),
            ),
            other => approval_error(other, action),
        })?;
    let link = store::campaign_budget::insert_budget_approval_tx(
        &mut *tx,
        ctx.tenant,
        &store::campaign_budget::NewBudgetApproval {
            budget_id: budget.id,
            campaign_id: campaign.id,
            approval_id: approval.id,
            trigger_kind: trigger,
            proposed_ceiling_usd: proposed,
            observed_spent_usd: assessment.usage.spent_usd,
            target: &target,
            requested_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| budget_error(error, action))?;
    Ok(HandlerOutput::created(CampaignBudgetApprovalOut {
        approval_id: approval.id.to_string(),
        campaign_id: campaign.id.to_string(),
        budget_id: budget.id.to_string(),
        status: approval.status.as_str().to_owned(),
        trigger: trigger.to_owned(),
        proposed_ceiling_usd: usd(proposed),
        observed_spent_usd: usd(assessment.usage.spent_usd),
        target,
        requested_by: link.requested_by.map(|id| id.to_string()),
        required_decisions: approval.required_decisions,
        approvals: approval.approvals,
        created_at: link.created_at,
    }))
}
