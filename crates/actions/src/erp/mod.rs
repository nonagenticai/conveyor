#![forbid(unsafe_code)]
//! #3355 — the governance ERP register: parties, contracts, commitments, invoices, payments and
//! delivery acceptances (SPEC_V2 §8.3, §11.3, §11.4, §15.1 D45/D91).
//!
//! Every action is `kind = "internal"`, `tenancy = "tenant"` and lives over the six tables
//! `0243_erp_register.sql` creates through [`conveyor_store::erp`]. Reads (`*_list`, `*_get`)
//! declare `portfolio:read`; writes and transitions declare the new `erp:write` scope. Money-
//! moving actions (`erp.payment_create`, `erp.payment_capture`, `erp.payment_refund`) declare
//! `effect = "spend"` and, in the handler, require both an approved approval naming the action
//! and its target (`control::approvals::require_approval_tx`) and a declared spend budget on the
//! run named in `run_id` (D45).
//!
//! State guards live in the store: cancelled, paid/closed, void/paid and captured/failed/cancelled
//! rows are terminal (409 `invalid_state`), refunds are bounded by the captured payment
//! (422 `invalid_input`), and every update is version-guarded with `If-Match` / `_version`.
//!
//! Audit: every mutation writes one ERP `audit_event` row naming only the collection, the row
//! id and the action (`details = {"collection": "..."}`). No amount, party name or contact
//! detail is ever placed in `details`; the generic invocation audit row the engine writes beside
//! it carries only outcome/duration/spec hash.

use conveyor_store as store;
use conveyor_store::erp::ErpStoreError;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};

pub mod commitment;
pub mod contract;
pub mod delivery;
pub mod invoice;
pub mod party;
pub mod payment;

/// One ERP row addressed by id.
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ErpIdIn {
    /// The row id.
    pub id: Uuid,
}

/// Map an ERP store failure onto the typed action error:
/// * `not_found` (404) — absent in this tenant;
/// * `invalid_input` (422) — outside the resource vocabulary or range;
/// * `invalid_state` (409) — terminal or disallowed lifecycle state;
/// * `precondition-failed` (412) — the optimistic version guard lost a race.
pub fn store_error(error: ErpStoreError) -> ActionError {
    match error {
        ErpStoreError::Database(error) => crate::control::store_error(error, "erp"),
        ErpStoreError::NotFound => ActionError::resource_not_found("such ERP row"),
        ErpStoreError::InvalidInput(detail) => ActionError::new(422, "invalid_input", detail),
        ErpStoreError::InvalidState(detail) => ActionError::new(409, "invalid_state", detail),
        ErpStoreError::Stale(detail) => ActionError::precondition(detail),
    }
}

/// Resolve the caller's `If-Match` / `_version` precondition against the row's current version.
/// An absent precondition or a stale one is a `412` carrying the current representation.
pub fn expected_version(
    ctx: &HandlerCtx,
    id: Uuid,
    current_version: i64,
) -> Result<i64, ActionError> {
    let current = json!({ "id": id.to_string(), "version": current_version });
    let version = crate::control::require_precondition_with(ctx, ctx.action, current.clone())?;
    let expected = i64::try_from(version.get()).unwrap_or(i64::MAX);
    if expected != current_version {
        return Err(ActionError::precondition_with(
            current,
            format!(
                "{}: the row is at version {current_version}; re-read and retry",
                ctx.action
            ),
        ));
    }
    Ok(expected)
}

/// Write the id-free ERP audit row for a mutation: action, collection and row id only.
pub async fn audit_erp(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    collection: &'static str,
    id: Uuid,
) -> Result<(), ActionError> {
    let mut entry = store::audit::AuditEntry::service(ctx.action, "ok");
    entry.actor_id = Some(ctx.actor_id);
    entry.actor_kind = match ctx.actor_kind.as_str() {
        "agent" => "agent".to_owned(),
        "service" => "service".to_owned(),
        _ => "user".to_owned(),
    };
    entry.resource_type = Some(collection.to_owned());
    entry.resource_id = Some(id);
    entry.request_id = ctx.request_id.clone();
    entry.details = json!({ "collection": collection });
    store::audit::record(&mut *tx, ctx.tenant, &entry)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ctx.action, "record ERP audit_event");
            ActionError::internal()
        })?;
    Ok(())
}

/// D45: a spend action needs the run named in `run_id` to carry a declared spend budget that is
/// not yet exhausted. The resolution is the engine's own `store::inference::run_budget_tx`
/// (job release `anatomy.limits.cost_budget_usd`, binding `meta.limits`, or a lower
/// `run.inputs.limits`); an absent declaration is refused, never treated as unlimited.
pub async fn require_spend_budget(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    run_id: Option<Uuid>,
) -> Result<Uuid, ActionError> {
    let Some(run_id) = run_id else {
        return Err(ActionError::new(
            422,
            "budget_missing",
            format!(
                "{} is a spend action: name the run whose declared spend budget authorises it \
                 in `run_id`",
                ctx.action
            ),
        ));
    };
    let captured: Vec<String> = crate::registry::registry()
        .iter()
        .filter(|spec| spec.captures_usage)
        .map(|spec| spec.name.to_string())
        .collect();
    let budget = store::inference::run_budget_tx(&mut *tx, ctx.tenant, run_id, &captured)
        .await
        .map_err(|error| match error {
            store::inference::InferenceStoreError::Database(sqlx::Error::RowNotFound) => {
                ActionError::new(
                    422,
                    "budget_missing",
                    format!(
                        "run {run_id} has no declared spend budget (no such run in this tenant)"
                    ),
                )
            }
            other => {
                tracing::error!(%other, run = %run_id, "erp: read the run's spend budget");
                ActionError::internal()
            }
        })?;
    let Some(limit) = budget.limit_usd else {
        return Err(ActionError::new(
            422,
            "budget_missing",
            format!(
                "run {run_id} has no declared spend budget: declare `limits.cost_budget_usd` on \
                 the run's inputs, the job binding's meta or the job release before a spend \
                 action may run"
            ),
        ));
    };
    if budget.spent_usd >= limit {
        return Err(ActionError::new(
            429,
            "budget_exceeded",
            format!(
                "run {run_id} has spent {} of its {limit} USD spend budget; the spend action was \
                 refused before any row was written",
                budget.spent_usd
            ),
        ));
    }
    Ok(run_id)
}

/// Convert an optional `Value` into the extension document default `{}`.
pub fn extra_or_empty(extra: Option<Value>) -> Value {
    extra.unwrap_or_else(|| json!({}))
}

/// Convert an optional JSON array input into the default `[]`.
pub fn lines_or_empty(lines: Option<Value>) -> Value {
    lines.unwrap_or_else(|| json!([]))
}
