#![forbid(unsafe_code)]
//! `capability_agents.usage` — what each agent has run and what it has been granted (#1606 P8).
//!
//! The report exists because every number about the agent layer had to be hand-written SQL before
//! it: which agents have ever run, which are failing, which carry a tool grant, and which have a
//! principal. The counts come from the ledgers (`run`, `tool_binding`, `job_binding`,
//! `app_user`), never from a counter a process keeps, so a restarted dispatcher cannot change the
//! answer.
//!
//! The window is the caller's (`window_days`, default 30, at most a year), like `tools.usage`: a
//! report with no window is a health claim about a number nobody can reproduce.

use chrono::{Duration, Utc};
use conveyor_store as store;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::capability::invalid;
use crate::invoke::{ActionError, HandlerCtx};

/// The default window: one programme cycle is a month.
const DEFAULT_WINDOW_DAYS: i64 = 30;
/// The shortest window the report accepts.
const MIN_WINDOW_DAYS: i64 = 1;
/// The longest window the report accepts.
const MAX_WINDOW_DAYS: i64 = 365;

/// `capability_agents.usage`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct AgentUsageIn {
    /// The window, in days (1..=365; default 30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_days: Option<i64>,
}

/// One agent and its use in the window.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct AgentUsage {
    /// The agent row id.
    pub agent_id: uuid::Uuid,
    /// The agent's tenant-wide key.
    pub key: String,
    /// `draft | active | retired`.
    pub status: String,
    /// Runs that reached `succeeded` in the window.
    pub succeeded: i64,
    /// Runs that reached `failed` in the window.
    pub failed: i64,
    /// Runs that reached `cancelled` in the window.
    pub cancelled: i64,
    /// Runs still live in the window.
    pub running: i64,
    /// The newest run in the window, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_run_at: Option<chrono::DateTime<Utc>>,
    /// The newest run's status in the window, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_run_status: Option<String>,
    /// Enabled tool bindings naming this agent.
    pub bound_tools: i64,
    /// Job bindings naming this agent as their executor.
    pub bound_job_bindings: i64,
    /// The agent's `app_user` subject, when the principal exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_subject: Option<String>,
}

/// The report.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct AgentUsageOut {
    /// The window the run counts cover.
    pub window_days: i64,
    /// The window's lower bound.
    pub since: chrono::DateTime<Utc>,
    /// One row per agent, in key order; an agent with no runs is a row of zeros.
    pub rows: Vec<AgentUsage>,
}

#[crate::action(
    name = "capability_agents.usage",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capability_agents_usage(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AgentUsageIn,
) -> Result<AgentUsageOut, ActionError> {
    let window_days = input.window_days.unwrap_or(DEFAULT_WINDOW_DAYS);
    if !(MIN_WINDOW_DAYS..=MAX_WINDOW_DAYS).contains(&window_days) {
        return Err(invalid(
            "window_days",
            "range",
            format!("{window_days} is outside {MIN_WINDOW_DAYS}..={MAX_WINDOW_DAYS}"),
        ));
    }
    let since = Utc::now() - Duration::days(window_days);
    let rows = store::capability::agent_usage_since(&mut *tx, ctx.tenant, since)
        .await
        .map_err(|error| {
            tracing::error!(%error, "usage: aggregate the agent ledger");
            ActionError::internal()
        })?;
    let rows: Vec<AgentUsage> = rows
        .into_iter()
        .map(|row| AgentUsage {
            agent_id: row.agent_id,
            key: row.key,
            status: row.status,
            succeeded: row.succeeded,
            failed: row.failed,
            cancelled: row.cancelled,
            running: row.running,
            last_run_at: row.last_run_at,
            last_run_status: row.last_run_status,
            bound_tools: row.bound_tools,
            bound_job_bindings: row.bound_job_bindings,
            principal_subject: row.principal_subject,
        })
        .collect();
    Ok(AgentUsageOut {
        window_days,
        since,
        rows,
    })
}
