//! Shared application state.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::http::HeaderMap;
use sqlx::PgPool;
use tokio::sync::Notify;

use crate::admin_auth::{AdminVerifier, production_source};
use crate::auth::{self, CallerIdentity, Introspector};
use crate::billing::{AllowAllGate, BudgetGate};
use crate::config::Config;
use crate::metering::{CostSink, NoopCostSink};
use crate::policy::PolicyStore;
use crate::routing::{Refusal, RouterService};
use crate::tiers::PaidTier;

/// The request-path collaborators that talk to other services.
///
/// One field, not four: `AppState` is cloned per request by axum, so the whole bundle sits behind
/// a single `Arc`. `ledger` is `None` only in unit and health tests — `serve` always supplies the
/// pool it already refuses to boot without.
pub struct AppDeps {
    pub ledger: Option<PgPool>,
    pub budget: Arc<dyn BudgetGate>,
    pub cost: Arc<dyn CostSink>,
    /// No pool is `None` only in unit and health tests, where no tenant can have a policy.
    pub policy: Arc<PolicyStore>,
    /// The Laya shadow classifier. `disabled()` (no token) in unit tests; `serve` builds it from
    /// the config. It is never awaited by a handler — see `laya::record_shadow`.
    pub laya: Arc<crate::laya::LayaClient>,
    /// The cached latest Laya policy per tenant and traffic class, refreshed by the policy updater
    /// and read synchronously by the request-path gate.
    pub laya_policy: Arc<crate::laya_policy::LayaPolicyCache>,
    /// The background non-streaming telemetry writer. `None` in unit and integration tests (which
    /// keep the original inline write path) and installed by `serve` with a bounded queue.
    pub writer: Option<Arc<crate::write_queue::TelemetryWriter>>,
}

impl Default for AppDeps {
    fn default() -> Self {
        Self {
            ledger: None,
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(NoopCostSink),
            policy: Arc::new(PolicyStore::new(None, std::time::Duration::from_secs(15))),
            laya: Arc::new(crate::laya::LayaClient::disabled()),
            laya_policy: Arc::new(crate::laya_policy::LayaPolicyCache::new()),
            writer: None,
        }
    }
}

/// Tracks background tasks spawned off a response body (stream finalisation, unopened-stream and
/// disconnect ledger writes) so graceful shutdown can wait for them before the runtime exits.
#[derive(Clone, Default)]
pub struct InflightTracker {
    inner: Arc<InflightTrackerInner>,
}

#[derive(Default)]
struct InflightTrackerInner {
    pending: AtomicUsize,
    idle: Notify,
}

impl InflightTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of tracked tasks that have not completed.
    pub fn pending(&self) -> usize {
        self.inner.pending.load(Ordering::SeqCst)
    }

    /// Spawn `future` on the current runtime and track it until completion. Returns `false` when
    /// there is no current Tokio runtime, in which case nothing was spawned.
    pub fn spawn<F>(&self, future: F) -> bool
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            return false;
        };
        self.inner.pending.fetch_add(1, Ordering::SeqCst);
        let guard = InflightGuard {
            inner: Arc::clone(&self.inner),
        };
        handle.spawn(async move {
            let _guard = guard;
            future.await;
        });
        true
    }

    /// Wait until no tracked task is pending, up to `timeout`. Returns `true` when idle.
    pub async fn wait_idle(&self, timeout: Duration) -> bool {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let notified = self.inner.idle.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.inner.pending.load(Ordering::SeqCst) == 0 {
                return true;
            }
            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                return self.inner.pending.load(Ordering::SeqCst) == 0;
            }
        }
    }
}

struct InflightGuard {
    inner: Arc<InflightTrackerInner>,
}

impl Drop for InflightGuard {
    fn drop(&mut self) {
        if self.inner.pending.fetch_sub(1, Ordering::SeqCst) == 1 {
            self.inner.idle.notify_waiters();
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    config: Arc<Config>,
    router: Arc<RouterService>,
    introspector: Arc<Introspector>,
    deps: Arc<AppDeps>,
    admin: Arc<AdminVerifier>,
    stream_tasks: InflightTracker,
    paid_calls: crate::paid_calls::PaidCalls,
}

impl AppState {
    /// Test and health-test defaults: no pool, allow-all budget, no-op cost sink.
    pub fn new(config: Config, router: RouterService) -> Self {
        Self::with_deps(config, router, AppDeps::default())
    }

    /// The real constructor: every collaborator supplied by the caller.
    ///
    /// The admin verifier is built from the same config; tests that need a fixed key set use
    /// [`AppState::with_admin`] instead of mutating process-global environment.
    pub fn with_deps(config: Config, router: RouterService, deps: AppDeps) -> Self {
        let admin = Arc::new(AdminVerifier::from_config(&config, production_source()));
        Self::assemble(config, router, deps, admin)
    }

    /// A constructor with an injected admin verifier (integration tests).
    pub fn with_admin(
        config: Config,
        router: RouterService,
        deps: AppDeps,
        admin: Arc<AdminVerifier>,
    ) -> Self {
        Self::assemble(config, router, deps, admin)
    }

    fn assemble(
        config: Config,
        router: RouterService,
        deps: AppDeps,
        admin: Arc<AdminVerifier>,
    ) -> Self {
        let introspector = Introspector::new(
            config.introspect_url.clone(),
            Duration::from_secs_f64(config.introspect_timeout_seconds),
        );
        Self {
            config: Arc::new(config),
            router: Arc::new(router),
            introspector: Arc::new(introspector),
            deps: Arc::new(deps),
            admin,
            stream_tasks: InflightTracker::new(),
            paid_calls: crate::paid_calls::PaidCalls::default(),
        }
    }

    /// The completions gate: verify the caller against the licence server.
    pub async fn authorize(&self, headers: &HeaderMap) -> Result<CallerIdentity, Refusal> {
        auth::authorize(
            self.config.introspect_mode,
            &self.introspector,
            self.config.introspect_fail_open,
            headers,
        )
        .await
    }

    /// The caller AND the tenant the request is FOR. Every token-spending and tenant-scoped
    /// route resolves both here, so completions and the listings can never disagree.
    pub async fn caller(
        &self,
        headers: &HeaderMap,
    ) -> Result<(CallerIdentity, auth::EffectiveTenant), Refusal> {
        let identity = self.authorize(headers).await?;
        Ok((identity.clone(), self.effective(headers, &identity)))
    }

    /// The already-resolved caller, proven for the model it asked for. When the request names a
    /// paid tier, the caller is forced through the verified introspection gate regardless of the
    /// global introspect mode or `fail_open`, and must carry that tier's plan entitlement. The
    /// verified identity replaces the asserted one, so the effective tenant is recomputed from it.
    pub async fn prove_for_model(
        &self,
        headers: &HeaderMap,
        caller: (CallerIdentity, auth::EffectiveTenant),
        model: &str,
    ) -> Result<(CallerIdentity, auth::EffectiveTenant), Refusal> {
        match PaidTier::from_model(model) {
            Some(tier) if !caller.0.has_entitlement(tier.entitlement()) => {
                let identity = auth::authorize_tier(&self.introspector, headers, tier).await?;
                Ok((identity.clone(), self.effective(headers, &identity)))
            }
            _ => Ok(caller),
        }
    }

    fn effective(&self, headers: &HeaderMap, identity: &CallerIdentity) -> auth::EffectiveTenant {
        auth::effective_tenant(
            headers
                .get("x-effective-tenant-id")
                .and_then(|value| value.to_str().ok()),
            identity.subject_id.as_deref(),
            identity.tenant_id.as_deref(),
            &self.config.auth_delegating_subjects,
        )
    }

    /// `/api/whoami` asks the licence server directly: fresh, uncached, and without the app
    /// check (it REPORTS the app, and lets the caller judge it).
    pub fn introspector(&self) -> &Introspector {
        &self.introspector
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn router(&self) -> &RouterService {
        &self.router
    }

    /// An owned handle for work that outlives the request frame: the streaming body keeps the
    /// open future alive after the response head has been sent.
    pub fn router_shared(&self) -> Arc<RouterService> {
        Arc::clone(&self.router)
    }

    pub fn deps(&self) -> &AppDeps {
        &self.deps
    }

    /// The tracker for background stream-finalisation tasks, cloned by the spawner and awaited by
    /// graceful shutdown.
    pub fn stream_tasks(&self) -> InflightTracker {
        self.stream_tasks.clone()
    }

    /// The same state with other bounds on paid calls.
    pub fn with_paid_calls(mut self, paid_calls: crate::paid_calls::PaidCalls) -> Self {
        self.paid_calls = paid_calls;
        self
    }

    /// The bounds on paid calls that outlive their caller or the router.
    pub fn paid_calls(&self) -> &crate::paid_calls::PaidCalls {
        &self.paid_calls
    }

    /// The `/api/admin/*` verifier. Every admin handler calls it before doing anything else.
    pub fn admin(&self) -> &AdminVerifier {
        &self.admin
    }
}
