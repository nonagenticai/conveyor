//! Whether one more model call can pass the run's spending limit.
//!
//! The invocation boundary refuses a call once the limit is spent, so the last call before that
//! may pass it. A loop that caps its answers can do better: it knows the most a call can cost and
//! stops before the limit can be passed.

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

/// Room for what the service and the model's chat template add around the request.
const PROMPT_MARGIN: usize = 4_096;

/// Refuse the call `input` when its highest possible cost does not fit in what is left.
///
/// A token is at least one byte, so the request's length bounds the prompt; `max_tokens`, which
/// the call carries, bounds the answer.
pub(super) async fn reserve(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    input: &Value,
    max_tokens: u32,
) -> Result<(), ActionError> {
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
    let mut tx = store::begin_scoped_read_only(pool, tenant)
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
    let _ = tx.rollback().await;
    // A run without a limit is refused where the call is made.
    let Some(limit) = budget.limit_usd else {
        return Ok(());
    };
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
    if budget.spent_usd + highest > limit {
        return Err(ActionError::new(
            429,
            BUDGET_REACHED,
            format!(
                "{} of {limit} USD is spent and the next model call may cost {highest}; the run \
                 stopped before the limit could be passed",
                budget.spent_usd
            ),
        ));
    }
    Ok(())
}

fn unreadable(error: impl std::fmt::Display) -> ActionError {
    tracing::error!(%error, "read the run's budget before a model call");
    ActionError::internal()
}
