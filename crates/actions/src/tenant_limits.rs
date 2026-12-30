#![forbid(unsafe_code)]
//! RQ-10: the tenant's benchmark limits and climb defaults, read from the versioned
//! `tenant.settings` row inside the caller's transaction.
//!
//! The vocabulary, the defaults and the hard ceilings are [`conveyor_domain::tenant_limits`];
//! this module only reads the row and turns a refusal into an [`ActionError`]. A stored section
//! that cannot be read refuses `409 *_not_ready` instead of falling back to a default.

use conveyor_domain::TenantId;
use conveyor_domain::tenant_limits::{
    BENCHMARK_SECTION, BenchmarkLimits, ClimbLimits, LimitError, setting_errors,
};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::benchmark::{benchmark_error, compare_two_tx};
use crate::invoke::ActionError;
use crate::spec::FieldError;

/// The tenant's benchmark limits and the settings version they were read at.
pub async fn benchmark_limits_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<(BenchmarkLimits, i64), ActionError> {
    let (settings, version) = settings_tx(conn, tenant).await?;
    let limits = BenchmarkLimits::from_settings(&settings)
        .map_err(|error| not_ready("benchmark_limits_not_ready", action, &error))?;
    Ok((limits, version))
}

/// The tenant's climb stopping defaults and the settings version they were read at.
pub async fn climb_limits_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<(ClimbLimits, i64), ActionError> {
    let (settings, version) = settings_tx(conn, tenant).await?;
    let limits = ClimbLimits::from_settings(&settings)
        .map_err(|error| not_ready("eval_climb_not_ready", action, &error))?;
    Ok((limits, version))
}

/// Refuse a settings document whose limit sections could not be used later.
pub(crate) fn validate_settings(settings: &Value) -> Result<(), ActionError> {
    let errors: Vec<FieldError> = setting_errors(settings).iter().map(field_error).collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(ActionError::invalid_input(errors))
    }
}

/// How many judged pairs are read when looking for a measured comparison.
const EVIDENCE_PAIRS: i64 = 20;

/// Refuse a looser significance limit without measured evidence.
///
/// The product's rule is `metrics.threshold_update`'s (AS-20 svc-20.2): a threshold is not
/// loosened on the caller's word, the evidence is computed from the ledger, and the refusal
/// happens before any write. Here the ledger is the tenant's own benchmark: at least one judged
/// comparison of two finished runs. Dropping a stricter setting is a loosening too, because the
/// limit in force rises; a stricter limit needs no evidence.
pub(crate) async fn require_alpha_evidence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    current: &Value,
    proposed: &Value,
    action: &str,
) -> Result<(), ActionError> {
    // A stored section that cannot be read is in force nowhere, so it is repaired against the
    // platform's default.
    let from = BenchmarkLimits::from_settings(current)
        .unwrap_or_default()
        .significance_alpha;
    let to = BenchmarkLimits::from_settings(proposed)
        .map_err(|error| ActionError::invalid_input(vec![field_error(&error)]))?
        .significance_alpha;
    if to <= from {
        return Ok(());
    }
    let pairs = store::benchmark::judged_pairs_tx(&mut *conn, tenant, EVIDENCE_PAIRS)
        .await
        .map_err(|error| benchmark_error(error, action))?;
    for (candidate, baseline) in pairs {
        let candidate = store::benchmark::get_run_tx(&mut *conn, tenant, candidate)
            .await
            .map_err(|error| benchmark_error(error, action))?;
        let baseline = store::benchmark::get_run_tx(&mut *conn, tenant, baseline)
            .await
            .map_err(|error| benchmark_error(error, action))?;
        if compare_two_tx(&mut *conn, tenant, &candidate, &baseline, action)
            .await?
            .comparable
        {
            return Ok(());
        }
    }
    Err(ActionError::new(
        409,
        "threshold_unmeasured",
        format!(
            "{action}: raising settings.{BENCHMARK_SECTION}.significance_alpha from {from} to {to} \
             is refused without a measured benchmark comparison (a judged candidate against a \
             comparable baseline); the stored setting is unchanged"
        ),
    ))
}

async fn settings_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<(Value, i64), ActionError> {
    let row = store::actions::tenant_get(&mut *conn, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read tenant settings for the tenant limits");
            ActionError::internal()
        })?;
    Ok(row.map_or_else(|| (json!({}), 0), |row| (row.settings, row.version)))
}

fn not_ready(code: &'static str, action: &str, error: &LimitError) -> ActionError {
    ActionError::new(
        409,
        code,
        format!("{action}: the tenant's settings cannot be used: {error}"),
    )
    .with_errors(vec![field_error(error)])
}

fn field_error(error: &LimitError) -> FieldError {
    FieldError {
        field: error.field.clone(),
        code: error.code.to_owned(),
        detail: error.detail.clone(),
    }
}

#[cfg(test)]
mod tests {
    use conveyor_domain::tenant_limits::TOOL_CALL_CEILING;

    /// The domain crate cannot see the workflow crate, so the shared bound is pinned here.
    #[test]
    fn the_tool_call_ceiling_is_the_workflow_wire_bound() {
        assert_eq!(TOOL_CALL_CEILING, conveyor_workflow::MAX_TOOL_CALLS);
    }
}
