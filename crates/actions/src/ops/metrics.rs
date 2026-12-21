#![forbid(unsafe_code)]
//! `ops.metrics` — concrete operations metrics derived from the tenant's own rows (T7, SPEC_V2
//! §9.2 and §10.4).
//!
//! §9.2 names `metrics` as a read-first diagnostic action. The read aggregates the tenant's
//! recorded incident records (the `incident` card type and its `meta` timestamps, the same
//! derivation `incidents.list` uses) and the `ops.*` approval rows. Every value is counted from a
//! store row; nothing is a placeholder or a defaulted zero the database cannot support.

use std::collections::BTreeMap;

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use conveyor_store as store;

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

fn stamped(meta: &Value, key: &str) -> bool {
    meta.get(key).is_some_and(|value| !value.is_null())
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
    // A generous page: the metrics read counts every live incident of the tenant. The store's
    // list is the one incident derivation (the same CASE `incidents.list` uses).
    let incidents = store::card::list_cards_by_type_tx(
        &mut *tx,
        ctx.tenant,
        INCIDENT_CARD_TYPE,
        None,
        None,
        None,
        100_000,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "ops.metrics: read the incident rows");
        ActionError::internal()
    })?;

    let mut open = 0_i64;
    let mut triaged = 0_i64;
    let mut mitigated = 0_i64;
    let mut resolved = 0_i64;
    let mut with_runbook = 0_i64;
    let mut with_postmortem = 0_i64;
    let mut by_severity: BTreeMap<String, i64> = BTreeMap::new();
    let mut mitigations: BTreeMap<String, i64> = BTreeMap::new();
    for record in &incidents {
        let meta = &record.meta;
        if stamped(meta, "resolved_at") {
            resolved += 1;
        } else if stamped(meta, "mitigated_at") {
            mitigated += 1;
        } else if stamped(meta, "triaged_at") {
            triaged += 1;
        } else {
            open += 1;
        }
        if stamped(meta, "runbook_procedure_id") {
            with_runbook += 1;
        }
        if stamped(meta, "postmortem_asset_id") {
            with_postmortem += 1;
        }
        let severity = meta
            .get("severity")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_owned();
        *by_severity.entry(severity).or_insert(0) += 1;
        if let Some(mitigation) = meta.get("mitigation").filter(|value| !value.is_null()) {
            let action = mitigation
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or("none")
                .to_owned();
            *mitigations.entry(action).or_insert(0) += 1;
        }
    }

    let approvals = store::approval::list_approvals_tx(
        &mut *tx, ctx.tenant, None, None, None, None, None, None, 100_000,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "ops.metrics: read the approval rows");
        ActionError::internal()
    })?;
    let mut approval_total = 0_i64;
    let mut pending = 0_i64;
    let mut approved = 0_i64;
    let mut rejected = 0_i64;
    for record in &approvals {
        if !record.approval.gate.starts_with("ops.") {
            continue;
        }
        approval_total += 1;
        match record.approval.status.as_str() {
            "pending" => pending += 1,
            "approved" => approved += 1,
            "rejected" => rejected += 1,
            _ => {}
        }
    }

    Ok(HandlerOutput::ok(OpsMetricsOut {
        generated_at: Utc::now().to_rfc3339(),
        incidents: IncidentMetricsOut {
            total: incidents.len() as i64,
            open,
            triaged,
            mitigated,
            resolved,
            with_runbook,
            with_postmortem,
            by_severity: by_severity
                .into_iter()
                .map(|(severity, count)| SeverityCountOut { severity, count })
                .collect(),
        },
        mitigations: mitigations
            .into_iter()
            .map(|(action, count)| MitigationCountOut { action, count })
            .collect(),
        approvals: ApprovalMetricsOut {
            total: approval_total,
            pending,
            approved,
            rejected,
        },
    }))
}
