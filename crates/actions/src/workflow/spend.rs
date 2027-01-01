//! Whether one more model call can pass the run's spending limit.
//!
//! The invocation boundary refuses a call once the limit is spent, so the last call before that
//! may pass it. A loop that caps its answers can do better: it knows the most a call can cost and
//! stops before the limit can be passed. Such a loop also has a limit on its calls and its time,
//! for a model that costs little or nothing.
//!
//! What a call cost is known when its answer arrives. Until then, and for good when it never does,
//! the call counts at the most it can have cost.

use chrono::Utc;
use conveyor_domain::TenantId;
use conveyor_store as store;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{ActionError, usage_capturing_actions};
use crate::registry::registry;
use crate::service_endpoint::{registry as endpoints, service};

/// The next call could pass the run's limit.
pub(crate) const BUDGET_REACHED: &str = "delivery_budget_reached";
/// What the next call costs is not known.
pub(crate) const MODEL_UNPRICED: &str = "delivery_model_unpriced";

/// The run made as many model calls as one run may.
pub(crate) const CALL_LIMIT: &str = "delivery_call_limit";
/// The run worked as long as one run may.
pub(crate) const TIME_LIMIT: &str = "delivery_time_limit";

/// The most model calls one run may make, and the longest it may work, over all its dispatches.
/// The time it waits for a person's decision does not count.
const MAX_RUN_CALLS: i64 = 120;
const MAX_RUN_SECS: i64 = 4 * 60 * 60;

/// The failures with a server status that say the model did not work: the service asked to wait, or
/// nothing was sent.
const NOT_BILLED: [&str; 4] = [
    "action-upstream-throttled",
    "action-circuit-open",
    "action-service-unconfigured",
    "unconfigured",
];

/// Room for what the service and the model's chat template add around the request.
const PROMPT_MARGIN: usize = 4_096;

/// A model call that counts at its highest cost until [`settle`] says what became of it.
pub(super) struct OpenCall {
    step_id: Uuid,
    call: Uuid,
}

/// Refuse the call `input` when its highest possible cost does not fit in what is left, and note
/// that cost under the step `step_id` before the call is sent.
///
/// A token is at least one byte, so the request's length bounds the prompt; `max_tokens`, which
/// the call carries, bounds the answer.
pub(super) async fn reserve(
    pool: &PgPool,
    tenant: TenantId,
    (run_id, step_id): (Uuid, Uuid),
    input: &Value,
    max_tokens: u32,
) -> Result<Option<OpenCall>, ActionError> {
    within(pool, tenant, run_id, MAX_RUN_CALLS - 1).await?;
    // The gateway asks the model registered for the service, when there is one.
    let endpoint = endpoints::load_for_tenant(pool, tenant, service::INFERENCE)
        .await
        .map_err(unreadable)?;
    let registered = endpoint.and_then(|endpoint| endpoint.model);
    let model = registered
        .as_deref()
        .or_else(|| input.get("model").and_then(Value::as_str))
        .unwrap_or_default();
    let prompt = i64::try_from(input.to_string().len() + PROMPT_MARGIN).unwrap_or(i64::MAX);
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(unreadable)?;
    let budget = store::inference::run_budget_tx(
        &mut tx,
        tenant,
        run_id,
        &usage_capturing_actions(registry()),
    )
    .await
    .map_err(unreadable)?;
    let ceilings = store::inference::call_ceilings_tx(
        &mut tx,
        tenant,
        run_id,
        model,
        prompt,
        i64::from(max_tokens),
    )
    .await
    .map_err(unreadable)?;
    // A run without a limit is refused where the call is made.
    let Some(limit) = budget.limit_usd else {
        return Ok(None);
    };
    let open = store::delivery_rework::open_cost_tx(&mut tx, tenant, run_id)
        .await
        .map_err(unreadable)?;
    let mut highest = Decimal::ZERO;
    for ceiling in ceilings {
        let Some(usd) = ceiling.usd else {
            return Err(ActionError::new(
                409,
                MODEL_UNPRICED,
                format!(
                    "the model {:?} has no price, so the run's limit of {limit} USD cannot be kept",
                    ceiling.model
                ),
            ));
        };
        highest = highest.max(usd);
    }
    if budget.spent_usd + open + highest > limit {
        return Err(ActionError::new(
            429,
            BUDGET_REACHED,
            format!(
                "{} of {limit} USD is spent, calls whose cost is not known may have cost {open} \
                 and the next model call may cost {highest}; the run stopped before the limit \
                 could be passed",
                budget.spent_usd
            ),
        ));
    }
    let call = Uuid::now_v7();
    store::delivery_rework::open_call_tx(&mut tx, tenant, step_id, call, highest)
        .await
        .map_err(unreadable)?;
    tx.commit().await.map_err(unreadable)?;
    Ok(Some(OpenCall { step_id, call }))
}

/// Stop counting `open` at its highest cost, when `answer` tells what it cost.
///
/// An answer that reports its tokens is in the ledger at its real cost. A call that was refused, or
/// never sent, cost nothing. Everything else may have been billed and keeps counting.
pub(super) async fn settle(
    pool: &PgPool,
    tenant: TenantId,
    open: &OpenCall,
    answer: Result<&Value, &ActionError>,
) -> Result<(), ActionError> {
    let known = match answer {
        Ok(body) => {
            let usage = body.get("output").unwrap_or(body).get("usage");
            ["prompt_tokens", "completion_tokens"].iter().any(|key| {
                usage
                    .and_then(|usage| usage.get(key))
                    .and_then(Value::as_i64)
                    .is_some_and(|tokens| tokens > 0)
            })
        }
        Err(error) => error.status < 500 || NOT_BILLED.contains(&error.code),
    };
    if !known {
        return Ok(());
    }
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(unreadable)?;
    store::delivery_rework::settle_call_tx(&mut tx, tenant, open.step_id, open.call)
        .await
        .map_err(unreadable)?;
    tx.commit().await.map_err(unreadable)
}

/// Refuse a run that has worked longer than one run may.
pub(crate) async fn within_time(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<(), ActionError> {
    within(pool, tenant, run_id, i64::MAX).await
}

/// Refuse a run that made more than `calls` model calls or worked too long. Both come from the
/// run's own rows, so a restart does not start them again.
async fn within(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    calls: i64,
) -> Result<(), ActionError> {
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(unreadable)?;
    let used = store::delivery_rework::run_use_tx(&mut tx, tenant, run_id, Utc::now())
        .await
        .map_err(unreadable)?;
    let _ = tx.rollback().await;
    let Some(used) = used else {
        return Ok(());
    };
    if used.model_calls > calls {
        return Err(ActionError::new(
            429,
            CALL_LIMIT,
            format!(
                "the run made {} model calls; one run may make {MAX_RUN_CALLS}",
                used.model_calls
            ),
        ));
    }
    if used.worked_secs > MAX_RUN_SECS {
        return Err(ActionError::new(
            429,
            TIME_LIMIT,
            format!(
                "the run has worked for {} minutes; one run may work for {}",
                used.worked_secs / 60,
                MAX_RUN_SECS / 60
            ),
        ));
    }
    Ok(())
}

fn unreadable(error: impl std::fmt::Display) -> ActionError {
    tracing::error!(%error, "read the run's budget before a model call");
    ActionError::internal()
}
