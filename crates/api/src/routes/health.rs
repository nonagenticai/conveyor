//! Liveness and readiness (CONTRACT §5).
//!
//! `/health` and `/health/live` answer without touching the database: a database outage
//! must not make the orchestrator restart a healthy process. `/health/ready` is the one
//! probe that checks Postgres, through the runtime pool.

use axum::Json;
use axum::extract::State;
use serde::Serialize;
use utoipa::ToSchema;

use crate::error::ApiError;
use crate::state::AppState;

/// The health document.
#[derive(Debug, Serialize, ToSchema)]
pub struct Health {
    /// `ok` when the probe succeeded.
    pub status: String,
}

impl Health {
    fn ok() -> Self {
        Self {
            status: "ok".to_owned(),
        }
    }
}

/// Liveness: the process is serving HTTP. No database.
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses((status = 200, description = "The process is up", body = Health))
)]
pub async fn health() -> Json<Health> {
    Json(Health::ok())
}

/// Liveness, explicit name. No database.
#[utoipa::path(
    get,
    path = "/health/live",
    tag = "health",
    responses((status = 200, description = "The process is up", body = Health))
)]
pub async fn live() -> Json<Health> {
    Json(Health::ok())
}

/// Readiness: one `store::ping` through the runtime pool (so it also proves the pooler path).
#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "health",
    responses(
        (status = 200, description = "The database answered", body = Health),
        (status = 503, description = "The database did not answer", body = crate::error::ProblemDetail)
    )
)]
pub async fn ready(State(state): State<AppState>) -> Result<Json<Health>, ApiError> {
    if let Err(error) = conveyor_store::ping(&state.pool).await {
        tracing::warn!(error = %error, "readiness probe failed");
        return Err(ApiError::service_unavailable("database is not ready"));
    }
    if let Err(detail) = action_surface(&state.pool).await {
        tracing::warn!(detail = %detail, "readiness: the action surface is not ready");
        return Err(ApiError::service_unavailable(detail));
    }
    Ok(Json(Health::ok()))
}

/// Every active tenant's approved imported rows resolve.
///
/// Discovery skips a malformed approved row and a direct call then fails as malformed; without
/// this probe that gap is visible only in a log line. One scoped read per active tenant — the
/// same enumeration the metrics sweep uses — and a tenant with no imported rows costs one empty
/// query. A compiled name is never a problem: it resolves compiled-first.
async fn action_surface(pool: &sqlx::PgPool) -> Result<(), String> {
    let tenants = conveyor_store::tenants::active_ids(pool)
        .await
        .map_err(|error| format!("read the active tenants: {error}"))?;
    for tenant in tenants {
        let report = conveyor_actions::resolve::imported_report(pool, tenant)
            .await
            .map_err(|error| format!("resolve the action surface: {error}"))?;
        if let Some(problem) = report.problems.first() {
            let slug = conveyor_store::tenants::slug_by_id(pool, tenant.as_uuid())
                .await
                .ok()
                .flatten()
                .unwrap_or_else(|| tenant.to_string());
            return Err(format!(
                "the action surface is not ready: tenant {slug} action {:?}: {}",
                problem.name, problem.detail
            ));
        }
    }
    Ok(())
}
