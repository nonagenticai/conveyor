//! Liveness and readiness (CONTRACT §5).
//!
//! `/health` and `/health/live` answer without touching the database: a database outage
//! must not make the orchestrator restart a healthy process. `/health/ready` checks Postgres
//! through the runtime pool, the action-registry surface, and the worker's heartbeat (#2607):
//! a 200 reports the `database`, `action_registry` and `worker` components `ok`, while an
//! absent or stale heartbeat returns 503 naming the worker, so a fresh API with no live worker
//! is not reported ready for execution. The trade-off (documented in #2607) is that a worker
//! outage also turns API pods NotReady — the readiness signal is deliberate, not an outage of
//! the serving path.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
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

/// How long a spawned action-surface sweep may run before it is recorded as a failure.
///
/// The sweep runs off the request path, so a hung query would otherwise hold the refresh slot
/// for the life of the process; the timeout turns that into a visible `503` and lets the next
/// probe try again (#1971).
pub const SWEEP_TIMEOUT: Duration = Duration::from_secs(10);

/// How long a computed action-registry fingerprint answers before it is refreshed off-path.
///
/// The fingerprint is one scoped transaction per active tenant; on the compute node those reads
/// cross the site uplink, so six tenants cost ~26 round-trips and the probe blew its 1 s kubelet
/// deadline, the replica flapped NotReady and the Deployment sat `Available=False` (#2206). The
/// probe now answers from this slot and the fingerprint is recomputed off the request path. The
/// trade is **bounded staleness**: a registry change is seen within one TTL, not immediately.
/// That is safe because the sweep stays keyed by the fingerprint — the moment the fingerprint
/// moves, the next probe re-sweeps, so a surface that goes bad is still NotReady within one TTL.
pub const FINGERPRINT_TTL: Duration = READINESS_TTL;

/// The action-surface sweep's result, cached per process and keyed by the registry fingerprint.
///
/// A cache entry is the answer only while the approved action registry is unchanged: a row
/// approved, imported or retired moves the fingerprint and the probe re-sweeps, so a surface
/// that goes bad at runtime is still reported NotReady (#1465's contract).
///
/// The fingerprint itself is cached in a second slot with its own single-flight refresh (#2206):
/// the probe answers from the last value and recomputes off the request path, so the per-tenant
/// reads never sit inside the probe's budget.
#[derive(Debug, Default)]
pub struct ReadinessCache {
    inner: Mutex<Option<CachedSweep>>,
    refreshing: AtomicBool,
    fingerprint: Mutex<Option<CachedFingerprint>>,
    fingerprint_refreshing: AtomicBool,
}

#[derive(Clone, Debug)]
struct CachedSweep {
    fingerprint: String,
    at: Instant,
    result: Result<(), String>,
}

#[derive(Clone, Debug)]
struct CachedFingerprint {
    value: String,
    at: Instant,
}

impl ReadinessCache {
    /// A cache with no sweep yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a completed sweep for a registry fingerprint.
    pub fn store(&self, fingerprint: String, result: Result<(), String>) {
        self.store_at(fingerprint, Instant::now(), result);
    }

    /// Record a sweep at a chosen instant (the test seam for the TTL boundary).
    #[doc(hidden)]
    pub fn store_at(&self, fingerprint: String, at: Instant, result: Result<(), String>) {
        if let Ok(mut guard) = self.inner.lock() {
            *guard = Some(CachedSweep {
                fingerprint,
                at,
                result,
            });
        }
    }

    /// The cached result while the registry fingerprint matches and it is younger than the TTL.
    pub fn fresh(&self, fingerprint: &str) -> Option<Result<(), String>> {
        self.fresh_at(fingerprint, Instant::now(), READINESS_TTL)
    }

    /// The cached result when it matches `fingerprint` and is younger than `ttl` at `now`.
    #[doc(hidden)]
    pub fn fresh_at(
        &self,
        fingerprint: &str,
        now: Instant,
        ttl: Duration,
    ) -> Option<Result<(), String>> {
        let guard = self.inner.lock().ok()?;
        match guard.as_ref() {
            Some(cached)
                if cached.fingerprint == fingerprint
                    && now.saturating_duration_since(cached.at) < ttl =>
            {
                Some(cached.result.clone())
            }
            _ => None,
        }
    }

    /// Whether the cached sweep belongs to this registry fingerprint (fresh or not).
    pub fn matches(&self, fingerprint: &str) -> bool {
        self.inner
            .lock()
            .map(|guard| {
                guard
                    .as_ref()
                    .is_some_and(|cached| cached.fingerprint == fingerprint)
            })
            .unwrap_or(false)
    }

    /// The last result regardless of age — the answer while a refresh runs.
    pub fn last(&self) -> Option<Result<(), String>> {
        let guard = self.inner.lock().ok()?;
        guard.as_ref().map(|cached| cached.result.clone())
    }

    /// Claim the single refresh slot: true for exactly one caller per stale window.
    pub fn begin_refresh(&self) -> bool {
        !self.refreshing.swap(true, Ordering::SeqCst)
    }

    /// Release the refresh slot after the sweep (success or failure).
    pub fn end_refresh(&self) {
        self.refreshing.store(false, Ordering::SeqCst);
    }

    /// Record a freshly computed registry fingerprint.
    pub fn store_fingerprint(&self, value: String) {
        self.store_fingerprint_at(value, Instant::now());
    }

    /// Record a fingerprint at a chosen instant (the test seam for the TTL boundary).
    #[doc(hidden)]
    pub fn store_fingerprint_at(&self, value: String, at: Instant) {
        if let Ok(mut guard) = self.fingerprint.lock() {
            *guard = Some(CachedFingerprint { value, at });
        }
    }

    /// The cached fingerprint while it is younger than `ttl` at `now`.
    ///
    /// A stale entry returns `None`; the last value is still available through
    /// [`fingerprint_last`](Self::fingerprint_last) so the probe can answer it while a refresh
    /// runs off the request path.
    pub fn fingerprint_fresh(&self, now: Instant, ttl: Duration) -> Option<String> {
        let guard = self.fingerprint.lock().ok()?;
        match guard.as_ref() {
            Some(cached) if now.saturating_duration_since(cached.at) < ttl => {
                Some(cached.value.clone())
            }
            _ => None,
        }
    }

    /// The last fingerprint regardless of age — the answer while a refresh runs.
    pub fn fingerprint_last(&self) -> Option<String> {
        let guard = self.fingerprint.lock().ok()?;
        guard.as_ref().map(|cached| cached.value.clone())
    }

    /// Claim the single fingerprint-refresh slot: true for exactly one caller per stale window.
    pub fn begin_fingerprint_refresh(&self) -> bool {
        !self.fingerprint_refreshing.swap(true, Ordering::SeqCst)
    }

    /// Release the fingerprint-refresh slot after the recompute (success or failure).
    pub fn end_fingerprint_refresh(&self) {
        self.fingerprint_refreshing.store(false, Ordering::SeqCst);
    }
}

/// How many times the registry fingerprint has been recomputed in this process.
///
/// A test seam (#2206): a warm-cache probe must not move it, and a stale fingerprint must move
/// it from the off-path refresh rather than the request. It is a process-wide counter, honest
/// only because a test owns the process (`nextest` runs one test per process).
static FINGERPRINT_READS: AtomicUsize = AtomicUsize::new(0);

/// The number of registry-fingerprint recomputes so far (the #2206 test seam).
#[doc(hidden)]
pub fn fingerprint_reads() -> usize {
    FINGERPRINT_READS.load(Ordering::SeqCst)
}

/// A cheap change signal for the approved action registry.
///
/// The probe compares this with the cached sweep's fingerprint: an unchanged registry answers
/// from the cache; a changed one re-runs the sweep before answering, so a row that goes bad at
/// runtime is NotReady at the next probe. The query is an aggregate over a small table and
/// never reads a snapshot document.
pub(crate) async fn action_registry_fingerprint(pool: &sqlx::PgPool) -> Result<String, String> {
    FINGERPRINT_READS.fetch_add(1, Ordering::SeqCst);
    // The table is FORCE RLS: a pooled read without the tenant GUC sees no rows at all, so the
    // fingerprint is taken per active tenant in the same scoped transaction the sweep uses.
    let tenants = conveyor_store::tenants::active_ids(pool)
        .await
        .map_err(|error| error.to_string())?;
    // The tenants fan out. Serially this cost four round trips each on EVERY probe — the
    // database sits in another site than the pods, measured 2026-12-09 at 0.78 s per probe for
    // five tenants while the aggregate itself is 1.7 ms (#1971). The pool holds ten connections,
    // so five in flight cost one round-trip set instead of five in series.
    let mut set = tokio::task::JoinSet::new();
    for (index, tenant) in tenants.into_iter().enumerate() {
        let pool = pool.clone();
        set.spawn(async move { (index, tenant_fingerprint(&pool, tenant).await) });
    }
    let mut parts = Vec::with_capacity(set.len());
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(part) => parts.push(part),
            Err(error) => return Err(format!("the fingerprint task failed: {error}")),
        }
    }
    assemble_fingerprint(parts)
}

/// One tenant's part of the fingerprint: its approved-row count and newest approval.
async fn tenant_fingerprint(
    pool: &sqlx::PgPool,
    tenant: conveyor_store::TenantId,
) -> Result<String, String> {
    let mut tx = conveyor_store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| error.to_string())?;
    let row: Result<(String,), sqlx::Error> = sqlx::query_as(
        "SELECT count(*)::text || ':' || coalesce(max(approved_at)::text, '') \
           FROM action_registry WHERE approved_at IS NOT NULL",
    )
    .fetch_one(&mut *tx)
    .await;
    let _ = tx.rollback().await;
    let (fingerprint,) = row.map_err(|error| error.to_string())?;
    Ok(format!("{}={}", tenant.as_uuid(), fingerprint))
}

/// The fingerprint from per-tenant parts, in active-tenant order.
///
/// The fan-out completes out of order, so each part carries its index and the fingerprint is
/// reassembled in tenant order: the value must not depend on which task finished first, because
/// the cache compares it byte for byte. The first failure **in tenant order** is the one
/// reported, so an unhealthy tenant still names itself the way the serial loop did.
#[doc(hidden)]
pub fn assemble_fingerprint(parts: Vec<(usize, Result<String, String>)>) -> Result<String, String> {
    let mut ordered = parts;
    ordered.sort_by_key(|(index, _)| *index);
    Ok(ordered
        .into_iter()
        .map(|(_, part)| part)
        .collect::<Result<Vec<_>, _>>()?
        .join(";"))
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

/// The public `/health` document: liveness plus the deployment-injected serving digest (#2310 Design A); `digest` is omitted when unset.
#[derive(Debug, Serialize, ToSchema)]
pub struct ServingHealth {
    /// `ok` when the probe succeeded.
    pub status: String,
    /// The serving image digest the deployment injected (`CONVEYOR_DEPLOYED_DIGEST`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
}

impl ServingHealth {
    fn ok(digest: Option<&str>) -> Self {
        Self {
            status: "ok".to_owned(),
            digest: digest.map(str::to_owned),
        }
    }
}

/// One readiness component's state.
#[derive(Debug, Serialize, ToSchema)]
pub struct ComponentHealth {
    /// `ok`, `stale` or `absent`.
    pub status: String,
}

/// The `/health/ready` document: the dependency components and the worker.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReadyHealth {
    /// `ok` when every component answered.
    pub status: String,
    /// The database, action-registry and worker components.
    pub components: ReadyComponents,
}

/// The three components `/health/ready` checks.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReadyComponents {
    /// Postgres through the runtime pool.
    pub database: ComponentHealth,
    /// Every active tenant's approved action surface.
    pub action_registry: ComponentHealth,
    /// The worker heartbeat freshness.
    pub worker: ComponentHealth,
}

impl ReadyHealth {
    fn ok() -> Self {
        let ok = || ComponentHealth {
            status: "ok".to_owned(),
        };
        Self {
            status: "ok".to_owned(),
            components: ReadyComponents {
                database: ok(),
                action_registry: ok(),
                worker: ok(),
            },
        }
    }
}

/// Liveness: the process is serving HTTP. No database.
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses((status = 200, description = "The process is up", body = ServingHealth))
)]
pub async fn health(State(state): State<AppState>) -> Json<ServingHealth> {
    Json(ServingHealth::ok(state.config.deployed_digest.as_deref()))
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

/// Readiness: Postgres, the action surface and the worker heartbeat.
#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "health",
    responses(
        (status = 200, description = "The database and action surface answered and the worker is fresh", body = ReadyHealth),
        (status = 503, description = "A dependency or the worker is not ready", body = crate::error::ProblemDetail)
    )
)]
pub async fn ready(State(state): State<AppState>) -> Result<Json<ReadyHealth>, ApiError> {
    if let Err(error) = conveyor_store::ping(&state.pool).await {
        tracing::warn!(error = %error, "readiness probe failed");
        return Err(ApiError::service_unavailable("database is not ready"));
    }
    // The fingerprint is cached with its own TTL and refreshed off the request path (#2206): on a
    // warm cache the probe reads no registry at all; on a stale cache it answers the last value
    // and a single spawned refresh recomputes it. Only a boot with no value computes it inline.
    let fingerprint = match state
        .readiness
        .fingerprint_fresh(Instant::now(), FINGERPRINT_TTL)
    {
        Some(fingerprint) => fingerprint,
        None => match state.readiness.fingerprint_last() {
            Some(last) => {
                spawn_fingerprint_refresh(&state);
                last
            }
            None => match action_registry_fingerprint(&state.pool).await {
                Ok(fingerprint) => {
                    state.readiness.store_fingerprint(fingerprint.clone());
                    fingerprint
                }
                Err(error) => {
                    tracing::warn!(error = %error, "readiness: the action registry is not readable");
                    return Err(ApiError::service_unavailable(
                        "the action registry is not readable",
                    ));
                }
            },
        },
    };
    if let Some(result) = state.readiness.fresh(&fingerprint) {
        return answer(&state, result).await;
    }
    // The registry is unchanged and only the TTL lapsed: refresh off the request path and
    // answer with the last result, so the probe's budget never waits on the sweep. The
    // spawned sweep runs to completion even when the probe times out, and exactly one
    // caller claims the refresh slot.
    if state.readiness.matches(&fingerprint) {
        if state.readiness.begin_refresh() {
            let pool = state.pool.clone();
            let readiness = std::sync::Arc::clone(&state.readiness);
            tokio::spawn(async move {
                // The slot is released however the sweep ends — completion, panic,
                // cancellation or the timeout below (#1971).
                let _slot = RefreshSlot(std::sync::Arc::clone(&readiness));
                let sweep = tokio::time::timeout(SWEEP_TIMEOUT, action_surface(&pool)).await;
                let result = match sweep {
                    Ok(result) => result,
                    Err(_) => Err(format!(
                        "the action-surface sweep did not finish within {} s",
                        SWEEP_TIMEOUT.as_secs()
                    )),
                };
                readiness.store(fingerprint, result);
            });
        }
        return match state.readiness.last() {
            Some(result) => answer(&state, result).await,
            None => Err(ApiError::service_unavailable(
                "the action surface has not been verified yet",
            )),
        };
    }
    // No sweep yet, or the registry changed (a row approved, imported or retired): sweep now,
    // so the first probe after boot answers from a real sweep and a surface that can no longer
    // resolve is NotReady at this probe rather than one TTL later (#1465).
    //
    // The slot is claimed FIRST. An approval burst changes the fingerprint once and then hits the
    // probe with many concurrent requests, and every one of them used to run its own full sweep,
    // each holding a pooled connection for its duration (#2024). The probe that claims the slot
    // sweeps and answers from that sweep; the ones racing it answer the last result.
    if !state.readiness.begin_refresh() {
        return match state.readiness.last() {
            Some(result) => answer(&state, result).await,
            None => Err(ApiError::service_unavailable(
                "the action surface is being verified after a registry change",
            )),
        };
    }
    let _slot = RefreshSlot(std::sync::Arc::clone(&state.readiness));
    let result = match tokio::time::timeout(SWEEP_TIMEOUT, action_surface(&state.pool)).await {
        Ok(result) => result,
        Err(_) => Err(format!(
            "the action-surface sweep did not finish within {} s",
            SWEEP_TIMEOUT.as_secs()
        )),
    };
    state.readiness.store(fingerprint, result.clone());
    answer(&state, result).await
}

/// Releases the cache's refresh slot however the spawned sweep ends.
///
/// A guard, not a call at the end of the task: a panic, a cancellation or the sweep's timeout
/// must all leave the slot claimable, or the probe answers a stale result for the life of the
/// process.
#[doc(hidden)]
pub struct RefreshSlot(pub std::sync::Arc<ReadinessCache>);

impl Drop for RefreshSlot {
    fn drop(&mut self) {
        self.0.end_refresh();
    }
}

/// Start one off-path registry-fingerprint recompute, if none is already running.
///
/// Single-flight: a burst of stale probes spawns exactly one recompute, and the guard releases
/// the slot however the task ends — success, failure, panic, cancellation or the timeout.
fn spawn_fingerprint_refresh(state: &AppState) {
    if !state.readiness.begin_fingerprint_refresh() {
        return;
    }
    let pool = state.pool.clone();
    let readiness = std::sync::Arc::clone(&state.readiness);
    tokio::spawn(async move {
        let _slot = FingerprintRefreshSlot(std::sync::Arc::clone(&readiness));
        match tokio::time::timeout(SWEEP_TIMEOUT, action_registry_fingerprint(&pool)).await {
            Ok(Ok(fingerprint)) => readiness.store_fingerprint(fingerprint),
            Ok(Err(error)) => {
                tracing::warn!(error = %error, "readiness: the fingerprint refresh failed")
            }
            Err(_) => tracing::warn!(
                "readiness: the fingerprint refresh did not finish within {} s",
                SWEEP_TIMEOUT.as_secs()
            ),
        }
    });
}

/// Releases the fingerprint-refresh slot however the spawned recompute ends.
#[doc(hidden)]
pub struct FingerprintRefreshSlot(pub std::sync::Arc<ReadinessCache>);

impl Drop for FingerprintRefreshSlot {
    fn drop(&mut self) {
        self.0.end_fingerprint_refresh();
    }
}

/// The probe's answer for a sweep result: 503 on a failed surface, then the worker liveness
/// check (#2607): 200 with all components ok when a fresh heartbeat exists, 503 naming the worker
/// when the heartbeat is absent or stale.
async fn answer(
    state: &AppState,
    result: Result<(), String>,
) -> Result<Json<ReadyHealth>, ApiError> {
    if let Err(detail) = result {
        tracing::warn!(detail = %detail, "readiness: the action surface is not ready");
        return Err(ApiError::service_unavailable(detail));
    }
    let heartbeat = match conveyor_store::worker_heartbeat::read(&state.pool).await {
        Ok(heartbeat) => heartbeat,
        Err(error) => {
            tracing::warn!(error = %error, "readiness: the worker heartbeat is unreadable");
            return Err(ApiError::service_unavailable(
                "the worker is not ready: heartbeat could not be read",
            ));
        }
    };
    match heartbeat.state {
        conveyor_store::worker_heartbeat::HeartbeatState::Ok => Ok(Json(ReadyHealth::ok())),
        conveyor_store::worker_heartbeat::HeartbeatState::Stale => {
            let age = heartbeat.age_secs.unwrap_or_default();
            let detail = format!(
                "the worker is not ready: heartbeat is stale (last seen {age}s ago, \
                 freshness window {}s)",
                conveyor_store::worker_heartbeat::FRESHNESS.as_secs()
            );
            tracing::warn!(detail = %detail, "readiness: the worker is stale");
            Err(ApiError::service_unavailable(detail))
        }
        conveyor_store::worker_heartbeat::HeartbeatState::Absent => {
            let detail =
                "the worker is not ready: heartbeat is absent (no worker has reported)".to_owned();
            tracing::warn!(detail = %detail, "readiness: the worker is absent");
            Err(ApiError::service_unavailable(detail))
        }
    }
}

/// Maximum number of tenant checks in flight at once in one action-surface sweep (#4504).
///
/// The runtime pool holds ten connections; a bounded fan-out lets the sweep scale with one
/// round-trip set instead of one per tenant without starving the pool under a burst.
const SWEEP_FANOUT: usize = 8;

/// Every active tenant's approved imported rows resolve.
///
/// Discovery skips a malformed approved row and a direct call then fails as malformed; without
/// this probe that gap is visible only in a log line. One scoped read per active tenant — the
/// same enumeration the metrics sweep uses — and a tenant with no imported rows costs one empty
/// query. A compiled name is never a problem: it resolves compiled-first.
///
/// The tenants are checked concurrently with a bounded fan-out (#4504). The sweep used to walk
/// them serially; under the 2026-12-29 load a handful of slow tenant reads exceeded the 10 s
/// `SWEEP_TIMEOUT` and flapped the pods NotReady. The caller's one `SWEEP_TIMEOUT` deadline
/// still bounds the whole sweep, and the first failure in active-tenant order is reported — the
/// same refusal the serial loop named — so a genuinely failing tenant still fails readiness.
pub(crate) async fn action_surface(pool: &sqlx::PgPool) -> Result<(), String> {
    action_surface_with_delay(pool, Duration::ZERO).await
}

/// [`action_surface`] with a per-tenant latency injected before each tenant check.
///
/// A test seam (#4504): the concurrency test proves the tenant checks overlap without mocking
/// the database. Production always passes [`Duration::ZERO`].
#[doc(hidden)]
pub async fn action_surface_with_delay(pool: &sqlx::PgPool, delay: Duration) -> Result<(), String> {
    let tenants = conveyor_store::tenants::active_ids(pool)
        .await
        .map_err(|error| format!("read the active tenants: {error}"))?;
    if tenants.is_empty() {
        return Ok(());
    }
    let mut set = tokio::task::JoinSet::new();
    let mut next = 0usize;
    let mut results: Vec<(usize, Result<(), String>)> = Vec::with_capacity(tenants.len());
    while next < tenants.len() && set.len() < SWEEP_FANOUT {
        let index = next;
        next += 1;
        set.spawn(sweep_one_tenant(pool.clone(), tenants[index], index, delay));
    }
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(result) => results.push(result),
            Err(error) => {
                return Err(format!("the action-surface sweep task failed: {error}"));
            }
        }
        if next < tenants.len() {
            let index = next;
            next += 1;
            set.spawn(sweep_one_tenant(pool.clone(), tenants[index], index, delay));
        }
    }
    results.sort_by_key(|(index, _)| *index);
    for (_, result) in results {
        result?;
    }
    Ok(())
}

/// One tenant's slot in the concurrent sweep, carrying its active-tenant index so the first
/// failure can be reported in tenant order.
async fn sweep_one_tenant(
    pool: sqlx::PgPool,
    tenant: conveyor_store::TenantId,
    index: usize,
    delay: Duration,
) -> (usize, Result<(), String>) {
    if !delay.is_zero() {
        tokio::time::sleep(delay).await;
    }
    (index, tenant_action_surface(&pool, tenant).await)
}

/// One active tenant's action surface: its approved imported rows resolve and carry no problem.
async fn tenant_action_surface(
    pool: &sqlx::PgPool,
    tenant: conveyor_store::TenantId,
) -> Result<(), String> {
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
    Ok(())
}
