#![forbid(unsafe_code)]
//! RQ-10: the tenant's benchmark limits and climb defaults, read from the versioned
//! `tenant.settings` row inside the caller's transaction.
//!
//! The vocabulary, the defaults and the hard ceilings are [`conveyor_domain::tenant_limits`];
//! this module only reads the row and turns a refusal into an [`ActionError`]. A stored section
//! that cannot be read refuses `409 *_not_ready` instead of falling back to a default.

use conveyor_domain::TenantId;
use conveyor_domain::tenant_limits::{BenchmarkLimits, ClimbLimits, LimitError, setting_errors};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgConnection;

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
