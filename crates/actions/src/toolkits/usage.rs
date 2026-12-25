#![forbid(unsafe_code)]
//! `tools.usage` — the zero-use report (SPEC_V2 §11.9, §3 AP-09, §14 R13; T14, #83).
//!
//! One row per **published tool version** with its per-tool metrics over a bounded window, and
//! the zero-use subset named separately (SPEC_V2 §11.9: calls, success rate, p95 latency, error
//! classes and cost). The window is the caller's (`window_days`, default 30, clamped to a year)
//! rather than "since the beginning of time": a report with no window is a health claim about a
//! number nobody can reproduce, and the programme cycle is the caller's to choose.
//!
//! Every metric comes from `tool_call` — the ledger the broker writes after every call that
//! reached a resolved tool — never from a counter the dispatcher keeps. Only **in-window,
//! non-refused** calls contribute: a refused call never reached a destination, so it contributes
//! to no count, latency, error class or cost. A tool with no calls is therefore a fact about the
//! ledger, not about a process that may have restarted since, and a zero-use row carries empty
//! metrics.

use chrono::{Duration, Utc};
use conveyor_store as store;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;

/// The default window: one programme cycle is a month.
const DEFAULT_WINDOW_DAYS: i64 = 30;
/// The shortest window the report accepts.
const MIN_WINDOW_DAYS: i64 = 1;
/// The longest window the report accepts.
const MAX_WINDOW_DAYS: i64 = 365;

/// `tools.usage`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ToolsUsageIn {
    /// The window, in days (1..=365; default 30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_days: Option<i64>,
}

/// One published tool version and its use in the window.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct ToolUsage {
    /// The toolkit key.
    pub toolkit: String,
    /// The operation key.
    pub tool: String,
    /// The toolkit's owner — who is asked about a zero-use tool.
    pub owner: String,
    /// The pinned version.
    pub toolkit_version: i64,
    /// In-window non-refused calls.
    pub calls: i64,
    /// The newest call inside the window, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_call_at: Option<chrono::DateTime<Utc>>,
    /// True when the tool had no call in the window — the retirement flag.
    pub zero_use: bool,
    /// The share of in-window calls whose status is `ok` (0.0..=1.0); `null` for a zero-use tool.
    pub success_rate: Option<f64>,
    /// The 95th-percentile latency in milliseconds over the in-window calls (nearest-rank);
    /// `null` for a zero-use tool.
    pub p95_latency_ms: Option<f64>,
    /// Error classes with counts over the in-window calls; empty for a zero-use tool.
    pub error_classes: std::collections::BTreeMap<String, i64>,
    /// The total `tool_call.cost` over the in-window calls; 0.0 for a zero-use tool.
    pub total_cost: f64,
}

/// The report.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct ToolsUsageOut {
    /// The window the counts cover.
    pub window_days: i64,
    /// The window's lower bound.
    pub since: chrono::DateTime<Utc>,
    /// Every published tool version, in toolkit order.
    pub rows: Vec<ToolUsage>,
    /// The zero-use subset — the tools a retirement review starts from.
    pub zero_use: Vec<ToolUsage>,
}

#[crate::action(
    name = "tools.usage",
    version = 1,
    kind = "internal",
    scopes = ["tools:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tools_usage(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ToolsUsageIn,
) -> Result<ToolsUsageOut, ActionError> {
    let window_days = input.window_days.unwrap_or(DEFAULT_WINDOW_DAYS);
    if !(MIN_WINDOW_DAYS..=MAX_WINDOW_DAYS).contains(&window_days) {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "window_days".to_owned(),
            code: "range".to_owned(),
            detail: format!("{window_days} is outside {MIN_WINDOW_DAYS}..={MAX_WINDOW_DAYS}"),
        }]));
    }
    let since = Utc::now() - Duration::days(window_days);
    let rows = store::tool::usage_since(&mut *tx, ctx.tenant, since)
        .await
        .map_err(|error| {
            tracing::error!(%error, "usage: aggregate the tool ledger");
            ActionError::internal()
        })?;
    let rows: Vec<ToolUsage> = rows
        .into_iter()
        .map(|row| {
            let zero_use = row.calls == 0;
            ToolUsage {
                toolkit: row.toolkit_key,
                tool: row.tool_key,
                owner: row.owner,
                toolkit_version: row.toolkit_version,
                calls: row.calls,
                last_call_at: row.last_call_at,
                zero_use,
                success_rate: if zero_use {
                    None
                } else {
                    Some(row.ok_calls as f64 / row.calls as f64)
                },
                p95_latency_ms: if zero_use { None } else { row.p95_latency_ms },
                error_classes: if zero_use {
                    std::collections::BTreeMap::new()
                } else {
                    row.error_classes
                },
                total_cost: if zero_use { 0.0 } else { row.total_cost },
            }
        })
        .collect();
    let zero_use = rows.iter().filter(|row| row.zero_use).cloned().collect();
    Ok(ToolsUsageOut {
        window_days,
        since,
        rows,
        zero_use,
    })
}

/// `tools.retire`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ToolsRetireIn {
    /// The toolkit's callable prefix.
    pub toolkit_key: String,
    /// The version to retire; absent = the latest version (draft or published).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolkit_version: Option<i64>,
    /// The window the zero-use claim covers (1..=365; default 30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_days: Option<i64>,
    /// The published owner decision that authorises the retirement.
    pub decision_ref: uuid::Uuid,
}

/// The retirement outcome.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct ToolsRetireOut {
    /// The toolkit key.
    pub toolkit: String,
    /// The retired version.
    pub toolkit_version: i64,
    /// The calls the window counted (must be zero).
    pub calls: i64,
    /// How many bindings the retirement disabled.
    pub bindings_disabled: u64,
}

#[crate::action(
    name = "tools.retire",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tools_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ToolsRetireIn,
) -> Result<ToolsRetireOut, ActionError> {
    let window_days = input.window_days.unwrap_or(DEFAULT_WINDOW_DAYS);
    if !(MIN_WINDOW_DAYS..=MAX_WINDOW_DAYS).contains(&window_days) {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "window_days".to_owned(),
            code: "range".to_owned(),
            detail: format!("{window_days} is outside {MIN_WINDOW_DAYS}..={MAX_WINDOW_DAYS}"),
        }]));
    }
    // The owner decision must be a published decision document in this tenant, exactly like an
    // approvals.decide delegation: a retirement is an owner act, never an anonymous write.
    let authorised: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM document
          WHERE tenant_id = $1 AND id = $2
            AND status = 'active' AND published_at IS NOT NULL AND category = 'decision'",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.decision_ref)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "retire: read the owner decision");
        ActionError::internal()
    })?;
    if authorised.is_none() {
        return Err(ActionError::new(
            422,
            "decision_ref_invalid",
            "decision_ref must name a published decision document in this tenant",
        ));
    }
    let toolkit = match input.toolkit_version {
        Some(version) => {
            store::tool::toolkit_by_key_version(&mut *tx, ctx.tenant, &input.toolkit_key, version)
                .await
        }
        None => store::tool::latest_toolkit(&mut *tx, ctx.tenant, &input.toolkit_key).await,
    }
    .map_err(|error| {
        tracing::error!(%error, "retire: read the toolkit");
        ActionError::internal()
    })?
    .ok_or_else(|| {
        ActionError::new(
            404,
            "toolkit_not_found",
            format!("no toolkit {:?} at that version", input.toolkit_key),
        )
    })?;
    if toolkit.status == "retired" {
        return Err(ActionError::new(
            409,
            "invalid_state",
            format!(
                "toolkit {:?} version {} is retired; retirement is terminal",
                toolkit.key, toolkit.toolkit_version
            ),
        ));
    }
    let since = Utc::now() - Duration::days(window_days);
    let rows = store::tool::usage_since(&mut *tx, ctx.tenant, since)
        .await
        .map_err(|error| {
            tracing::error!(%error, "retire: aggregate the tool ledger");
            ActionError::internal()
        })?;
    let calls: i64 = rows
        .iter()
        .filter(|row| {
            row.toolkit_key == toolkit.key && row.toolkit_version == toolkit.toolkit_version
        })
        .map(|row| row.calls)
        .sum();
    if calls > 0 {
        return Err(ActionError::new(
            409,
            "tool_in_use",
            format!(
                "toolkit {:?} version {} has {calls} call(s) in the {window_days}-day window; \
                 a zero-use retirement is refused",
                toolkit.key, toolkit.toolkit_version
            ),
        ));
    }
    // P2 (#3356): refusing a referenced toolkit BEFORE any write; the retire transaction then
    // tears down toolkit-scoped secrets and disables any remaining one-off run binding.
    let retired = store::authoring_retire::retire_toolkit_tx(
        &mut *tx,
        ctx.tenant,
        toolkit.id,
        ctx.actor_id,
        input.decision_ref,
    )
    .await
    .map_err(|error| match error {
        store::authoring_retire::AuthoringRetireError::NotFound(_) => ActionError::new(
            404,
            "toolkit_not_found",
            format!("no toolkit {:?} at that version", input.toolkit_key),
        ),
        store::authoring_retire::AuthoringRetireError::InUse { .. } => {
            ActionError::new(409, "in_use", error.to_string())
        }
        store::authoring_retire::AuthoringRetireError::Terminal { .. } => {
            ActionError::new(409, "invalid_state", error.to_string())
        }
        store::authoring_retire::AuthoringRetireError::Secret(error) => {
            tracing::error!(%error, "retire: toolkit secret teardown");
            ActionError::internal()
        }
        store::authoring_retire::AuthoringRetireError::Database(error) => {
            tracing::error!(%error, "retire: retire the toolkit");
            ActionError::internal()
        }
    })?;
    Ok(ToolsRetireOut {
        toolkit: retired.key,
        toolkit_version: retired.toolkit_version,
        calls,
        bindings_disabled: retired.bindings_disabled,
    })
}
