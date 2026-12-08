//! Liveness and readiness (CONTRACT §5).
//!
//! `/health` and `/health/live` answer without touching the database: a database outage
//! must not make the orchestrator restart a healthy process. `/health/ready` is the one
//! probe that checks Postgres, through the runtime pool.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::State;
use serde::Serialize;
use utoipa::ToSchema;

use crate::error::ApiError;
use crate::state::AppState;

/// How long a completed action-surface sweep answers readiness before it is refreshed.
///
/// The sweep resolves every active tenant's imported surface; on 2026-12-08 it exceeded the
/// deployment's 1 s probe under the record's own load, the pods never became Ready, and every
/// public route answered 503. The probe now answers from this cache and the sweep refreshes
/// off the request path, so its cost can never pull the service from the load balancer.
pub const READINESS_TTL: Duration = Duration::from_secs(30);

/// The action-surface sweep's result, cached per process.
#[derive(Debug, Default)]
pub struct ReadinessCache {
    inner: Mutex<Option<(Instant, Result<(), String>)>>,
    refreshing: AtomicBool,
}

impl ReadinessCache {
    /// A cache with no sweep yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a completed sweep.
    pub fn store(&self, result: Result<(), String>) {
        self.store_at(Instant::now(), result);
    }

    /// Record a sweep at a chosen instant (the test seam for the TTL boundary).
    #[doc(hidden)]
    pub fn store_at(&self, at: Instant, result: Result<(), String>) {
        if let Ok(mut guard) = self.inner.lock() {
            *guard = Some((at, result));
        }
    }

    /// The cached result while it is younger than [`READINESS_TTL`].
    pub fn fresh(&self) -> Option<Result<(), String>> {
        self.fresh_at(Instant::now(), READINESS_TTL)
    }

    /// The cached result when younger than `ttl` at `now` (the test seam).
    #[doc(hidden)]
    pub fn fresh_at(&self, now: Instant, ttl: Duration) -> Option<Result<(), String>> {
        let guard = self.inner.lock().ok()?;
        match guard.as_ref() {
            Some((at, result)) if now.saturating_duration_since(*at) < ttl => Some(result.clone()),
            _ => None,
        }
    }

    /// The last result regardless of age — the answer while a refresh runs.
    pub fn last(&self) -> Option<Result<(), String>> {
        let guard = self.inner.lock().ok()?;
        guard.as_ref().map(|(_, result)| result.clone())
    }

    /// Claim the single refresh slot: true for exactly one caller per stale window.
    pub fn begin_refresh(&self) -> bool {
        !self.refreshing.swap(true, Ordering::SeqCst)
    }

    /// Release the refresh slot after the sweep (success or failure).
    pub fn end_refresh(&self) {
        self.refreshing.store(false, Ordering::SeqCst);
    }
}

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
    if let Some(result) = state.readiness.fresh() {
        return answer(result);
    }
    // A stale entry refreshes off the request path: the spawned sweep runs to completion even
    // when the probe's 1 s budget expires, and exactly one caller claims the refresh slot.
    if state.readiness.begin_refresh() {
        let pool = state.pool.clone();
        let readiness = std::sync::Arc::clone(&state.readiness);
        tokio::spawn(async move {
            let result = action_surface(&pool).await;
            readiness.store(result);
            readiness.end_refresh();
        });
    }
    match state.readiness.last() {
        Some(result) => answer(result),
        None => Err(ApiError::service_unavailable(
            "the action surface has not been verified yet",
        )),
    }
}

/// The probe's answer for a sweep result: 200 when the surface resolved, 503 with the detail.
fn answer(result: Result<(), String>) -> Result<Json<Health>, ApiError> {
    match result {
        Ok(()) => Ok(Json(Health::ok())),
        Err(detail) => {
            tracing::warn!(detail = %detail, "readiness: the action surface is not ready");
            Err(ApiError::service_unavailable(detail))
        }
    }
}

/// Every active tenant's approved imported rows resolve.
///
/// Discovery skips a malformed approved row and a direct call then fails as malformed; without
/// this probe that gap is visible only in a log line. One scoped read per active tenant — the
/// same enumeration the metrics sweep uses — and a tenant with no imported rows costs one empty
/// query. A compiled name is never a problem: it resolves compiled-first.
pub(crate) async fn action_surface(pool: &sqlx::PgPool) -> Result<(), String> {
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
