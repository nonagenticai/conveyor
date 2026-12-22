#![forbid(unsafe_code)]
//! Campaign-programme spend budgets, read-time usage roll-up and crossing approval links
//! (WP-CB; M5A.5, M3.3, D9).
//!
//! A budget is one USD ceiling per campaign (`campaign_budget`); at most one per tenant and
//! campaign. The spend it measures is **derived at read time** from the existing ledgers, never
//! copied into a second meter:
//!
//! * `inference_call` cost priced from `commercial_price`, exactly as the run budget and every
//!   report derive it (D52), for calls attributed to a run of the campaign;
//! * `tool_call.cost` for tools whose handler does **not** capture usage (a capturing handler's
//!   money is already the inference rows, so it is not counted twice), for the same runs;
//! * `usage_event` counts attributed to those runs (the `tool_call`, `turn` and `sales_paid_step`
//!   ledger units), informational only — the USD spend is never derived from a count;
//! * runs are attributed to a campaign through the campaign's project or lead card, or through
//!   a `gtm_run` row naming both the run and the campaign.
//!
//! A crossing opens an existing `approval` gate (`gate = 'campaign.budget'`, kind `budget`) and
//! records the append-only link in `campaign_budget_approval`. The approval row's status is the
//! one approval state: an approved link whose target matches the proposed ceiling raises the
//! effective ceiling at read time until it is applied once through `campaign.budget_set`. The
//! application is recorded on the approval row's `meta` (`campaign_budget_applied_at`), guarded
//! in the UPDATE itself so one approval cannot be applied twice, and the consumed link no longer
//! raises the effective ceiling (so a later lowering takes effect and cannot be undone by the
//! old approval). Nothing here decides an approval or writes an approved status — a person
//! decides through `approvals.decide`, and the store refuses the requester there.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

/// The approval gate name a campaign budget increase is opened under.
pub const BUDGET_APPROVAL_GATE: &str = "campaign.budget";
/// The approval kind stored on that gate row.
pub const BUDGET_APPROVAL_KIND: &str = "budget";

/// Failures that are more than a database error.
#[derive(Debug, thiserror::Error)]
pub enum CampaignBudgetStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such campaign budget in the caller's tenant.
    #[error("the campaign budget does not exist in this tenant")]
    NotFound,
    /// The budget moved since the caller read it; the compare-and-set version is stale.
    #[error(
        "the campaign budget is at version {current}, not the expected version {expected}; \
         re-read it and retry"
    )]
    VersionConflict {
        /// The version the caller read.
        expected: i64,
        /// The version the row is at now.
        current: i64,
    },
    /// The campaign already carries a budget in this tenant.
    #[error("the campaign already has a budget in this tenant")]
    Exists,
    /// The approval is not linked to this campaign budget.
    #[error("the approval is not linked to this campaign budget")]
    ApprovalUnlinked,
    /// The approval was opened for another gate than the budget increase gate.
    #[error("the approval was not opened for the campaign budget increase gate")]
    ApprovalWrongGate,
    /// The approval's target or linked ceiling does not match the requested ceiling.
    #[error("the approval does not authorise this campaign budget ceiling")]
    ApprovalWrongTarget,
    /// The linked approval exists but has not been approved.
    #[error("the linked campaign budget approval is not approved")]
    ApprovalNotApproved,
    /// The approval is already linked to a campaign budget crossing link.
    #[error("the approval is already linked to a campaign budget crossing")]
    ApprovalAlreadyLinked,
    /// The approved increase was already applied to the base ceiling once.
    #[error("the linked campaign budget approval has already been applied")]
    ApprovalAlreadyApplied,
}

fn constraint_is(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .is_some_and(|name| name == constraint)
}

/// The canonical approval target for one proposed campaign budget ceiling.
///
/// The target is computed server-side from the campaign id and the normalized ceiling, so the
/// approval a person signs and the budget update that names it agree by construction.
pub fn budget_approval_target(campaign_id: Uuid, ceiling_usd: Decimal) -> String {
    let normalized = ceiling_usd.round_dp(6).normalize();
    format!("campaign_budget/{campaign_id}/ceiling/{normalized}")
}

/// One campaign-programme budget row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignBudgetRecord {
    /// Row id.
    pub id: Uuid,
    /// The campaign the budget belongs to.
    pub campaign_id: Uuid,
    /// The base ceiling in USD.
    pub ceiling_usd: Decimal,
    /// The optional earlier threshold at which an approval is required.
    pub approval_threshold_usd: Option<Decimal>,
    /// Row version.
    pub version: i64,
    /// Who set the budget.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Last write at.
    pub updated_at: DateTime<Utc>,
}

const BUDGET_COLUMNS: &str = "id, campaign_id, ceiling_usd, approval_threshold_usd, version, \
                              created_by, created_at, updated_at";

/// A budget to insert.
#[derive(Clone, Debug)]
pub struct NewCampaignBudget {
    /// The campaign the budget belongs to.
    pub campaign_id: Uuid,
    /// The base ceiling in USD.
    pub ceiling_usd: Decimal,
    /// The optional earlier approval threshold.
    pub approval_threshold_usd: Option<Decimal>,
    /// The actor who set it.
    pub created_by: Option<Uuid>,
}

/// One campaign's measured spend, derived at read time from the ledgers.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignUsage {
    /// Total priced spend in USD (`inference_cost_usd + tool_cost_usd`).
    pub spent_usd: Decimal,
    /// Priced inference spend in USD.
    pub inference_cost_usd: Decimal,
    /// Priced tool spend in USD (non-capturing handlers only).
    pub tool_cost_usd: Decimal,
    /// Inference ledger rows attributed to the campaign's runs.
    pub inference_calls: i64,
    /// Inference ledger rows that matched a price.
    pub priced_inference_calls: i64,
    /// Non-capturing tool ledger rows attributed to the campaign's runs.
    pub tool_calls: i64,
    /// Those tool rows that carried a cost.
    pub priced_tool_calls: i64,
    /// Metered `usage_event` rows attributed to the campaign.
    pub usage_events: i64,
    /// Runs attributed to the campaign.
    pub runs: i64,
}

/// Why the budget gate refuses a paid call before dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetBlock {
    /// The spent amount is at or above the effective ceiling.
    CeilingExceeded {
        /// Spent to date.
        spent_usd: Decimal,
        /// Effective ceiling (base ceiling or the highest approved increase).
        effective_ceiling_usd: Decimal,
    },
    /// The spent amount crossed the approval threshold with no approved increase.
    ApprovalRequired {
        /// Spent to date.
        spent_usd: Decimal,
        /// The configured approval threshold.
        threshold_usd: Decimal,
    },
}

/// One budget read together with its read-time usage and approval state.
#[derive(Clone, Debug)]
pub struct BudgetAssessment {
    /// The budget row.
    pub budget: CampaignBudgetRecord,
    /// The campaign's spend to date, derived from the ledgers.
    pub usage: CampaignUsage,
    /// The highest proposed ceiling of an approved linked approval, when one exists.
    pub approved_ceiling_usd: Option<Decimal>,
    /// The ceiling the gate actually enforces: base ceiling or the highest approved increase.
    pub effective_ceiling_usd: Decimal,
    /// A pending budget approval linked to this budget, when one exists.
    pub pending_approval_id: Option<Uuid>,
    /// The approved budget approval that produced `effective_ceiling_usd`, when one did.
    pub approved_approval_id: Option<Uuid>,
}

impl BudgetAssessment {
    /// Remaining headroom under the effective ceiling (never negative).
    pub fn remaining_usd(&self) -> Decimal {
        let remaining = self.effective_ceiling_usd - self.usage.spent_usd;
        if remaining < Decimal::ZERO {
            Decimal::ZERO
        } else {
            remaining
        }
    }

    /// Whether the approval threshold is crossed with no approved increase above the spend.
    fn threshold_approval_missing(&self) -> bool {
        self.budget.approval_threshold_usd.is_some_and(|threshold| {
            self.usage.spent_usd >= threshold
                && !self
                    .approved_ceiling_usd
                    .is_some_and(|approved| approved > self.usage.spent_usd)
        })
    }

    /// The observable budget state: `within_budget`, `approval_threshold_reached` or
    /// `budget_exceeded`.
    pub fn state(&self) -> &'static str {
        if self.usage.spent_usd >= self.effective_ceiling_usd {
            "budget_exceeded"
        } else if self.threshold_approval_missing() {
            "approval_threshold_reached"
        } else {
            "within_budget"
        }
    }

    /// The refusal this budget imposes on a paid call, if any.
    pub fn block(&self) -> Option<BudgetBlock> {
        if self.usage.spent_usd >= self.effective_ceiling_usd {
            Some(BudgetBlock::CeilingExceeded {
                spent_usd: self.usage.spent_usd,
                effective_ceiling_usd: self.effective_ceiling_usd,
            })
        } else if self.threshold_approval_missing() {
            Some(BudgetBlock::ApprovalRequired {
                spent_usd: self.usage.spent_usd,
                threshold_usd: self.budget.approval_threshold_usd.unwrap_or(Decimal::ZERO),
            })
        } else {
            None
        }
    }
}

/// One crossing/approval link row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BudgetApprovalRecord {
    /// Row id.
    pub id: Uuid,
    /// The budget the link belongs to.
    pub budget_id: Uuid,
    /// The campaign the budget belongs to.
    pub campaign_id: Uuid,
    /// The existing `approval` gate row.
    pub approval_id: Uuid,
    /// `ceiling` or `threshold` — what triggered the request.
    pub trigger_kind: String,
    /// The ceiling the requester proposed.
    pub proposed_ceiling_usd: Decimal,
    /// The spend observed when the request was made.
    pub observed_spent_usd: Decimal,
    /// The exact approval target computed at request time.
    pub target: String,
    /// Who requested the increase.
    pub requested_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

const APPROVAL_COLUMNS: &str = "id, budget_id, campaign_id, approval_id, trigger_kind, \
                                proposed_ceiling_usd, observed_spent_usd, target, requested_by, \
                                created_at";

/// A crossing/approval link to insert.
#[derive(Clone, Debug)]
pub struct NewBudgetApproval<'a> {
    /// The budget the link belongs to.
    pub budget_id: Uuid,
    /// The campaign the budget belongs to.
    pub campaign_id: Uuid,
    /// The existing `approval` gate row.
    pub approval_id: Uuid,
    /// `ceiling` or `threshold`.
    pub trigger_kind: &'a str,
    /// The ceiling proposed.
    pub proposed_ceiling_usd: Decimal,
    /// The spend observed at request time.
    pub observed_spent_usd: Decimal,
    /// The exact target the approval names.
    pub target: &'a str,
    /// The requester.
    pub requested_by: Option<Uuid>,
}

/// Link a campaign to its budget row (`campaign.budget_id = budget_id`).
///
/// `campaign.budget_set` calls this after the budget row is created or updated so
/// `campaign.lifecycle_get` reports the budget the campaign is governed by; the tenant-composite
/// foreign key `campaign_budget_fk` (migration 0266) guarantees the row is the same tenant's.
pub async fn bind_campaign_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    budget_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE campaign
            SET budget_id = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(campaign_id)
    .bind(budget_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Read one campaign's budget row in the caller's tenant.
pub async fn get_campaign_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
) -> Result<Option<CampaignBudgetRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {BUDGET_COLUMNS} FROM campaign_budget
          WHERE tenant_id = $1 AND campaign_id = $2"
    );
    sqlx::query_as::<_, CampaignBudgetRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of the caller's campaign budgets, newest first.
pub async fn list_campaign_budgets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<CampaignBudgetRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {BUDGET_COLUMNS} FROM campaign_budget
          WHERE tenant_id = $1
            AND ($2::timestamptz IS NULL OR (created_at, id) < ($2::timestamptz, $3::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $4"
    );
    sqlx::query_as::<_, CampaignBudgetRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Insert one budget row. One budget per campaign per tenant.
pub async fn insert_campaign_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewCampaignBudget,
) -> Result<CampaignBudgetRecord, CampaignBudgetStoreError> {
    let sql = format!(
        "INSERT INTO campaign_budget
             (tenant_id, campaign_id, ceiling_usd, approval_threshold_usd, created_by)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING {BUDGET_COLUMNS}"
    );
    sqlx::query_as::<_, CampaignBudgetRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.campaign_id)
        .bind(new.ceiling_usd)
        .bind(new.approval_threshold_usd)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "campaign_budget_campaign_key") {
                CampaignBudgetStoreError::Exists
            } else {
                CampaignBudgetStoreError::Database(error)
            }
        })
}

/// Update one budget's ceiling and threshold, bumping its version under a compare-and-set guard.
///
/// The write matches only the row at `expected_version`; a concurrent writer that moved the row
/// first makes this return [`CampaignBudgetStoreError::VersionConflict`] without touching the
/// newer ceiling. The caller re-reads the row and retries. In `campaign.budget_set` the update
/// and the approval-consumption stamp share one transaction, so a conflict (or any other error)
/// rolls the stamp back and the approval stays available for the retry.
pub async fn update_campaign_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    ceiling_usd: Decimal,
    approval_threshold_usd: Option<Decimal>,
) -> Result<CampaignBudgetRecord, CampaignBudgetStoreError> {
    let sql = format!(
        "UPDATE campaign_budget
            SET ceiling_usd = $4, approval_threshold_usd = $5,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
         RETURNING {BUDGET_COLUMNS}"
    );
    let row = sqlx::query_as::<_, CampaignBudgetRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .bind(ceiling_usd)
        .bind(approval_threshold_usd)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => {
            // Zero matched rows means either the row is gone or its version moved. A read of the
            // current version tells them apart without writing anything.
            let current: Option<i64> = sqlx::query_scalar(
                "SELECT version FROM campaign_budget WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
            match current {
                Some(current) => Err(CampaignBudgetStoreError::VersionConflict {
                    expected: expected_version,
                    current,
                }),
                None => Err(CampaignBudgetStoreError::NotFound),
            }
        }
    }
}

/// Read one campaign's spend at read time from the existing ledgers.
///
/// `captured_handlers` names the registered actions that write an `inference_call` row; their
/// tools' `tool_call.cost` is the same money and is not added a second time, exactly as
/// [`crate::inference::run_budget_tx`] does.
pub async fn usage_rollup_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    captured_handlers: &[String],
) -> Result<CampaignUsage, sqlx::Error> {
    sqlx::query_as::<_, CampaignUsage>(
        r#"
        WITH campaign_runs AS (
            SELECT DISTINCT r.id
              FROM run r
              JOIN campaign c ON c.tenant_id = r.tenant_id AND c.id = $2
             WHERE r.tenant_id = $1
               AND (
                   (c.project_id IS NOT NULL AND c.project_id = r.project_id)
                   OR (c.lead_card_id IS NOT NULL AND c.lead_card_id = r.card_id)
                   OR EXISTS (
                       SELECT 1
                         FROM gtm_run g
                        WHERE g.tenant_id = r.tenant_id
                          AND g.run_id = r.id
                          AND g.campaign_id = c.id
                   )
               )
        ),
        priced_inference AS (
            SELECT ic.id,
                   CASE
                       WHEN p.model IS NULL THEN NULL
                       WHEN p.unit = 'token' THEN
                           (ic.prompt_tokens::numeric * p.input_usd_per_1m
                            + ic.completion_tokens::numeric * p.output_usd_per_1m) / 1000000
                       WHEN ic.usage_units IS NOT NULL THEN ic.usage_units * p.unit_usd
                       ELSE NULL
                   END AS cost
              FROM inference_call ic
              JOIN campaign_runs cr ON cr.id = ic.run_id
              LEFT JOIN commercial_price p
                     ON p.model = coalesce(ic.served_model, ic.model)
                    AND ((p.unit = 'token' AND ic.usage_unit IS NULL)
                         OR p.unit = ic.usage_unit)
             WHERE ic.tenant_id = $1
        ),
        priced_tools AS (
            SELECT tc.id, tc.cost
              FROM tool_call tc
              JOIN campaign_runs cr ON cr.id = tc.run_id
              JOIN tool t ON t.id = tc.tool_id AND t.tenant_id = tc.tenant_id
             WHERE tc.tenant_id = $1
               AND NOT (t.handler_action = ANY($3::text[]))
        ),
        metered AS (
            SELECT ue.id
              FROM usage_event ue
             WHERE ue.tenant_id = $1
               AND (
                   (ue.kind = 'tool_call' AND EXISTS (
                       SELECT 1
                         FROM tool_call tc
                         JOIN campaign_runs cr ON cr.id = tc.run_id
                        WHERE tc.tenant_id = $1 AND tc.id::text = ue.subject
                   ))
                   OR (ue.kind = 'turn' AND EXISTS (
                       SELECT 1
                         FROM conversation_turn ct
                         JOIN conversation conv
                           ON conv.tenant_id = ct.tenant_id AND conv.id = ct.conversation_id
                         JOIN campaign c ON c.tenant_id = conv.tenant_id AND c.id = $2
                        WHERE ct.tenant_id = $1 AND ct.id::text = ue.subject
                          AND c.project_id IS NOT NULL AND c.project_id = conv.project_id
                   ))
                   OR (ue.kind = 'sales_paid_step' AND EXISTS (
                       SELECT 1
                         FROM sales_step ss
                         JOIN opportunity o
                           ON o.tenant_id = ss.tenant_id AND o.id = ss.opportunity_id
                         LEFT JOIN sales_pipeline sp
                           ON sp.tenant_id = o.tenant_id AND sp.id = o.pipeline_id
                         LEFT JOIN lead l
                           ON l.tenant_id = o.tenant_id AND l.card_id = o.card_id
                        WHERE ss.tenant_id = $1 AND ss.id::text = ue.subject
                          AND (l.campaign_id = $2 OR sp.campaign_id = $2)
                   ))
               )
        )
        SELECT
            (SELECT count(*)::bigint FROM campaign_runs) AS runs,
            (SELECT count(*)::bigint FROM priced_inference) AS inference_calls,
            (SELECT count(cost)::bigint FROM priced_inference) AS priced_inference_calls,
            (SELECT coalesce(round(sum(cost), 6), 0)::numeric(18,6)
               FROM priced_inference) AS inference_cost_usd,
            (SELECT count(*)::bigint FROM priced_tools) AS tool_calls,
            (SELECT count(cost)::bigint FROM priced_tools) AS priced_tool_calls,
            (SELECT coalesce(round(sum(cost), 6), 0)::numeric(18,6)
               FROM priced_tools) AS tool_cost_usd,
            (SELECT count(*)::bigint FROM metered) AS usage_events,
            (
                (SELECT coalesce(round(sum(cost), 6), 0) FROM priced_inference)
                + (SELECT coalesce(round(sum(cost), 6), 0) FROM priced_tools)
            )::numeric(18,6) AS spent_usd
        "#,
    )
    .bind(tenant.as_uuid())
    .bind(campaign_id)
    .bind(captured_handlers.to_vec())
    .fetch_one(&mut *conn)
    .await
}

/// Assess one campaign budget: its read-time spend, approved ceiling and refusal state.
///
/// Returns `None` when the campaign has no budget row in this tenant.
pub async fn assess_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    captured_handlers: &[String],
) -> Result<Option<BudgetAssessment>, sqlx::Error> {
    let Some(budget) = get_campaign_budget_tx(&mut *conn, tenant, campaign_id).await? else {
        return Ok(None);
    };
    let usage = usage_rollup_tx(&mut *conn, tenant, campaign_id, captured_handlers).await?;
    #[derive(sqlx::FromRow)]
    struct LinkRow {
        approval_id: Uuid,
        status: String,
        proposed_ceiling_usd: Decimal,
        target_matches: bool,
        applied: bool,
    }
    let links: Vec<LinkRow> = sqlx::query_as(
        "SELECT ca.approval_id, a.status, ca.proposed_ceiling_usd,
                (a.meta->>'target' = ca.target) AS target_matches,
                (a.meta ? 'campaign_budget_applied_at') AS applied
           FROM campaign_budget_approval ca
           JOIN approval a ON a.tenant_id = ca.tenant_id AND a.id = ca.approval_id
          WHERE ca.tenant_id = $1 AND ca.budget_id = $2
          ORDER BY ca.created_at DESC, ca.id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(budget.id)
    .fetch_all(&mut *conn)
    .await?;
    let mut approved_ceiling_usd: Option<Decimal> = None;
    let mut approved_approval_id: Option<Uuid> = None;
    let mut pending_approval_id: Option<Uuid> = None;
    for link in links {
        if link.status == "pending" && pending_approval_id.is_none() {
            pending_approval_id = Some(link.approval_id);
        }
        if link.status == "approved"
            && !link.applied
            && link.target_matches
            && approved_ceiling_usd.is_none_or(|current| link.proposed_ceiling_usd > current)
        {
            approved_ceiling_usd = Some(link.proposed_ceiling_usd);
            approved_approval_id = Some(link.approval_id);
        }
    }
    let effective_ceiling_usd = match approved_ceiling_usd {
        Some(approved) if approved > budget.ceiling_usd => approved,
        _ => budget.ceiling_usd,
    };
    Ok(Some(BudgetAssessment {
        budget,
        usage,
        approved_ceiling_usd,
        effective_ceiling_usd,
        pending_approval_id,
        approved_approval_id,
    }))
}

/// Every campaign budget that applies to a run, assessed read-time.
///
/// A run belongs to a campaign through the campaign's project (`run.project_id`), the campaign's
/// lead card (`run.card_id`) or a `gtm_run` row naming both. A run that matches no campaign
/// budget yields an empty list — the existing run-budget behaviour is unchanged.
pub async fn run_campaign_budgets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    captured_handlers: &[String],
) -> Result<Vec<BudgetAssessment>, sqlx::Error> {
    let campaign_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT b.campaign_id
           FROM run r
           JOIN campaign c ON c.tenant_id = r.tenant_id
           JOIN campaign_budget b ON b.tenant_id = c.tenant_id AND b.campaign_id = c.id
          WHERE r.tenant_id = $1 AND r.id = $2
            AND (
                (c.project_id IS NOT NULL AND c.project_id = r.project_id)
                OR (c.lead_card_id IS NOT NULL AND c.lead_card_id = r.card_id)
                OR EXISTS (
                    SELECT 1
                      FROM gtm_run g
                     WHERE g.tenant_id = r.tenant_id
                       AND g.run_id = r.id
                       AND g.campaign_id = c.id
                )
            )
          ORDER BY b.campaign_id",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut assessments = Vec::with_capacity(campaign_ids.len());
    for campaign_id in campaign_ids {
        if let Some(assessment) =
            assess_budget_tx(&mut *conn, tenant, campaign_id, captured_handlers).await?
        {
            assessments.push(assessment);
        }
    }
    Ok(assessments)
}

/// Insert one append-only crossing link to an approval gate row.
pub async fn insert_budget_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewBudgetApproval<'_>,
) -> Result<BudgetApprovalRecord, CampaignBudgetStoreError> {
    let sql = format!(
        "INSERT INTO campaign_budget_approval
             (tenant_id, budget_id, campaign_id, approval_id, trigger_kind,
              proposed_ceiling_usd, observed_spent_usd, target, requested_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING {APPROVAL_COLUMNS}"
    );
    sqlx::query_as::<_, BudgetApprovalRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.budget_id)
        .bind(new.campaign_id)
        .bind(new.approval_id)
        .bind(new.trigger_kind)
        .bind(new.proposed_ceiling_usd)
        .bind(new.observed_spent_usd)
        .bind(new.target)
        .bind(new.requested_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "campaign_budget_approval_approval_key") {
                CampaignBudgetStoreError::ApprovalAlreadyLinked
            } else {
                CampaignBudgetStoreError::Database(error)
            }
        })
}

/// Read the crossing link for one approval row, if it is a campaign budget approval.
pub async fn get_budget_approval_by_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<BudgetApprovalRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {APPROVAL_COLUMNS} FROM campaign_budget_approval
          WHERE tenant_id = $1 AND approval_id = $2"
    );
    sqlx::query_as::<_, BudgetApprovalRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await
}

/// List the crossing links of one budget, newest first.
pub async fn list_budget_approvals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    budget_id: Uuid,
) -> Result<Vec<BudgetApprovalRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {APPROVAL_COLUMNS} FROM campaign_budget_approval
          WHERE tenant_id = $1 AND budget_id = $2
          ORDER BY created_at DESC, id DESC"
    );
    sqlx::query_as::<_, BudgetApprovalRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(budget_id)
        .fetch_all(&mut *conn)
        .await
}

/// Validate that one approval authorises raising `budget_id` to `ceiling_usd`.
///
/// The link must exist for this budget and campaign, the link's proposed ceiling and computed
/// target must match the requested ceiling, and the approval row must be approved under gate
/// `campaign.budget` for the exact same target. A pending, rejected or foreign-gate approval
/// authorises nothing.
pub async fn validate_budget_increase_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    budget_id: Uuid,
    campaign_id: Uuid,
    ceiling_usd: Decimal,
    expected_target: &str,
    approval_id: Uuid,
) -> Result<(), CampaignBudgetStoreError> {
    let Some(link) = get_budget_approval_by_approval_tx(&mut *conn, tenant, approval_id).await?
    else {
        return Err(CampaignBudgetStoreError::ApprovalUnlinked);
    };
    if link.budget_id != budget_id || link.campaign_id != campaign_id {
        return Err(CampaignBudgetStoreError::ApprovalUnlinked);
    }
    if link.target != expected_target || link.proposed_ceiling_usd != ceiling_usd {
        return Err(CampaignBudgetStoreError::ApprovalWrongTarget);
    }
    #[derive(sqlx::FromRow)]
    struct Row {
        status: String,
        gate: String,
        target: Option<String>,
        applied: bool,
    }
    let row: Option<Row> = sqlx::query_as(
        "SELECT status, gate, meta->>'target' AS target,
                (meta ? 'campaign_budget_applied_at') AS applied
           FROM approval
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Err(CampaignBudgetStoreError::ApprovalUnlinked);
    };
    if row.gate != BUDGET_APPROVAL_GATE {
        return Err(CampaignBudgetStoreError::ApprovalWrongGate);
    }
    if row.target.as_deref() != Some(expected_target) {
        return Err(CampaignBudgetStoreError::ApprovalWrongTarget);
    }
    if row.status != "approved" {
        return Err(CampaignBudgetStoreError::ApprovalNotApproved);
    }
    if row.applied {
        return Err(CampaignBudgetStoreError::ApprovalAlreadyApplied);
    }
    Ok(())
}

/// Mark one approved campaign budget increase as applied exactly once.
///
/// The application stamp lives on the existing approval row's `meta`
/// (`campaign_budget_applied_at`), so no second table or column duplicates approval state. The
/// UPDATE is status- and flag-guarded: a concurrent second application affects zero rows and
/// is refused as already applied. The approval row's `version` advances with the stamp.
pub async fn consume_budget_increase_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<(), CampaignBudgetStoreError> {
    let result = sqlx::query(
        "UPDATE approval
            SET meta = meta || jsonb_build_object('campaign_budget_applied_at', now()),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'approved'
            AND NOT (meta ? 'campaign_budget_applied_at')",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .execute(&mut *conn)
    .await?;
    if result.rows_affected() == 0 {
        return Err(CampaignBudgetStoreError::ApprovalAlreadyApplied);
    }
    Ok(())
}
