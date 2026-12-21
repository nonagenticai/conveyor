#![forbid(unsafe_code)]
//! `ops.metrics` — concrete operations metrics derived from the tenant's own rows (T7, SPEC_V2
//! §9.2 and §10.4).
//!
//! §9.2 names `metrics` as a read-first diagnostic action. The read aggregates the tenant's
//! recorded incident records (the `incident` card type and its `meta` timestamps, the same
//! derivation `incidents.list` uses) and the `ops.*` approval rows. Every value is counted from a
//! store row; nothing is a placeholder or a defaulted zero the database cannot support.

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::incidents::INCIDENT_CARD_TYPE;

/// `ops.metrics` takes no input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpsMetricsIn {}

/// Count of incidents in one severity.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct SeverityCountOut {
    pub severity: String,
    pub count: i64,
}

/// Count of mitigations by the action they executed (`none` for a no-action mitigation).
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct MitigationCountOut {
    pub action: String,
    pub count: i64,
}

/// The incident counts, by the four states `incidents.list` derives.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct IncidentMetricsOut {
    pub total: i64,
    pub open: i64,
    pub triaged: i64,
    pub mitigated: i64,
    pub resolved: i64,
    pub with_runbook: i64,
    pub with_postmortem: i64,
    pub by_severity: Vec<SeverityCountOut>,
}

/// The `ops.*` approval rows in the tenant: the gates the operations family requested.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ApprovalMetricsOut {
    pub total: i64,
    pub pending: i64,
    pub approved: i64,
    pub rejected: i64,
}

/// `ops.metrics`'s output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct OpsMetricsOut {
    /// When the aggregation ran (RFC 3339).
    pub generated_at: String,
    /// The tenant's incidents, counted from the `incident` card rows.
    pub incidents: IncidentMetricsOut,
    /// The mitigations recorded on those incidents, by action.
    pub mitigations: Vec<MitigationCountOut>,
    /// The `ops.*` approval gates and their states.
    pub approvals: ApprovalMetricsOut,
}

#[derive(FromRow)]
struct IncidentTotalsRow {
    total: i64,
    open: i64,
    triaged: i64,
    mitigated: i64,
    resolved: i64,
    with_runbook: i64,
    with_postmortem: i64,
}

#[derive(FromRow)]
struct CountRow {
    label: String,
    count: i64,
}

#[derive(FromRow)]
struct ApprovalTotalsRow {
    total: i64,
    pending: i64,
    approved: i64,
    rejected: i64,
}

/// The operations metrics read: concrete counts from the tenant's incident and approval rows.
#[crate::action(
    name = "ops.metrics",
    version = 1,
    kind = "internal",
    scopes = ["ops:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant",
    agent_tier = "searchable"
)]
async fn ops_metrics(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: OpsMetricsIn,
) -> Result<HandlerOutput<OpsMetricsOut>, ActionError> {
    let totals: IncidentTotalsRow = sqlx::query_as(
        "SELECT count(*) AS total,
                count(*) FILTER (WHERE c.meta->>'triaged_at' IS NULL) AS open,
                count(*) FILTER (WHERE c.meta->>'triaged_at' IS NOT NULL
                                   AND c.meta->>'mitigated_at' IS NULL) AS triaged,
                count(*) FILTER (WHERE c.meta->>'mitigated_at' IS NOT NULL
                                   AND c.meta->>'resolved_at' IS NULL) AS mitigated,
                count(*) FILTER (WHERE c.meta->>'resolved_at' IS NOT NULL) AS resolved,
                count(*) FILTER (WHERE c.meta->>'runbook_procedure_id' IS NOT NULL) AS with_runbook,
                count(*) FILTER (WHERE c.meta->>'postmortem_asset_id' IS NOT NULL) AS with_postmortem
           FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND t.code = $2 AND c.archived_at IS NULL",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(INCIDENT_CARD_TYPE)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "ops.metrics: count the incident rows");
        ActionError::internal()
    })?;

    let severities: Vec<CountRow> = sqlx::query_as(
        "SELECT COALESCE(c.meta->>'severity', 'unknown') AS label, count(*) AS count
           FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND t.code = $2 AND c.archived_at IS NULL
          GROUP BY 1
          ORDER BY 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(INCIDENT_CARD_TYPE)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "ops.metrics: count the incidents by severity");
        ActionError::internal()
    })?;

    let mitigations: Vec<CountRow> = sqlx::query_as(
        "SELECT COALESCE(c.meta->'mitigation'->>'action', 'none') AS label, count(*) AS count
           FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND t.code = $2 AND c.archived_at IS NULL
            AND c.meta->'mitigation' IS NOT NULL
          GROUP BY 1
          ORDER BY 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(INCIDENT_CARD_TYPE)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "ops.metrics: count the mitigations by action");
        ActionError::internal()
    })?;

    let approvals: ApprovalTotalsRow = sqlx::query_as(
        "SELECT count(*) AS total,
                count(*) FILTER (WHERE status = 'pending') AS pending,
                count(*) FILTER (WHERE status = 'approved') AS approved,
                count(*) FILTER (WHERE status = 'rejected') AS rejected
           FROM approval
          WHERE tenant_id = $1 AND gate LIKE 'ops.%'",
    )
    .bind(ctx.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "ops.metrics: count the ops approval rows");
        ActionError::internal()
    })?;

    Ok(HandlerOutput::ok(OpsMetricsOut {
        generated_at: Utc::now().to_rfc3339(),
        incidents: IncidentMetricsOut {
            total: totals.total,
            open: totals.open,
            triaged: totals.triaged,
            mitigated: totals.mitigated,
            resolved: totals.resolved,
            with_runbook: totals.with_runbook,
            with_postmortem: totals.with_postmortem,
            by_severity: severities
                .into_iter()
                .map(|row| SeverityCountOut {
                    severity: row.label,
                    count: row.count,
                })
                .collect(),
        },
        mitigations: mitigations
            .into_iter()
            .map(|row| MitigationCountOut {
                action: row.label,
                count: row.count,
            })
            .collect(),
        approvals: ApprovalMetricsOut {
            total: approvals.total,
            pending: approvals.pending,
            approved: approvals.approved,
            rejected: approvals.rejected,
        },
    }))
}
