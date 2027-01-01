//! The pre-spend token-budget gate.
//!
//! One HTTP call to billing's `POST /api/budget/reserve`, on the inference hot path, with a
//! sub-second budget and **no retries**. A transport or parsing problem fails open; a billing
//! **verdict** fails closed. `over_budget` and `tenant_archived` refuse, and so does
//! `no_active_budget`: SPEC_V2 §7.5 requires an undeclared budget to be a refusal, not an
//! unlimited allowance. A slow billing must degrade to "allowed" quickly rather than hold the
//! caller's request.
//!
//! A paid-only reserve is the exception: the caller must refuse it on anything but
//! [`GateReason::Ok`], so a billing outage never gives a paid call away.
//!
//! `INFERENCE_ROUTER_BUDGET_GATE_MODE` has three states — `off` makes no call at all, `shadow`
//! adjudicates and counts but never refuses, `enforce` (the default) refuses `over_budget` with
//! 429. The metric that matters counts **adjudications**, not refusals: an armed gate that is
//! never asked looks identical to one that works.
//!
//! The trait and the decision live here; the HTTP client is the ledger slice's.

use crate::provider::BoxFuture;

/// Why the gate answered as it did. The string forms are the reference's own reason codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateReason {
    Ok,
    OverBudget,
    TenantArchived,
    NoActiveBudget,
    RedisUnavailable,
    NoTenant,
    NoClient,
    Disabled,
    Timeout,
    Transport,
    BadStatus,
    BadBody,
    Unexpected,
    CircuitOpen,
}

impl GateReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::OverBudget => "over_budget",
            Self::TenantArchived => "tenant_archived",
            Self::NoActiveBudget => "no_active_budget",
            Self::RedisUnavailable => "redis_unavailable",
            Self::NoTenant => "no_tenant",
            Self::NoClient => "no_client",
            Self::Disabled => "disabled",
            Self::Timeout => "timeout",
            Self::Transport => "transport",
            Self::BadStatus => "bad_status",
            Self::BadBody => "bad_body",
            Self::Unexpected => "unexpected",
            Self::CircuitOpen => "circuit_open",
        }
    }

    /// The reasons that deny. Three are billing's **verdicts** — over the cap, the tenant is
    /// archived, or there is no active budget at all. The third is the §7.5 fix: an undeclared
    /// budget used to be indistinguishable from an unlimited one, so an unbudgeted run spent
    /// indefinitely. Transport, timeout, bad status and bad body still allow: a billing blip
    /// must not become an inference outage.
    pub fn deniable(self) -> bool {
        matches!(
            self,
            Self::OverBudget | Self::TenantArchived | Self::NoActiveBudget
        )
    }
}

/// What the gate decided, with the numbers the 429 body carries.
#[derive(Debug, Clone)]
pub struct GateDecision {
    pub reason: GateReason,
    /// Billing's handle for the reservation this request made. Carried into the cost event: a
    /// settlement that names no handle releases from an anonymous per-tenant pool and can drain
    /// other callers' live reservations.
    pub reservation_id: Option<String>,
    pub remaining_tokens: Option<i64>,
    pub cap_tokens: Option<i64>,
}

impl GateDecision {
    pub fn allow(reason: GateReason) -> Self {
        Self {
            reason,
            reservation_id: None,
            remaining_tokens: None,
            cap_tokens: None,
        }
    }
}

/// Billing's name for a licence's paid-only budget, on the reserve call and on the cost event.
/// Licence introspection calls the same add-on [`crate::auth::PAID_ADDON_SCOPE`].
pub const PAID_ONLY_SCOPE: &str = "paid_only";

/// The paid-only budget a paid-tier request reserves against: billing's scope name and the licence
/// that owns the budget. Billing alone knows what is left in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaidScope<'a> {
    pub scope: &'a str,
    pub license_id: &'a str,
}

/// The reserve call. Called at admission — before any provider is dialled, and before the canary
/// forward, because both spend money.
pub trait BudgetGate: Send + Sync {
    fn reserve<'a>(
        &'a self,
        tenant_id: &'a str,
        estimated_tokens: i64,
    ) -> BoxFuture<'a, GateDecision>;

    /// Reserve a paid-tier call from the licence's own paid-only budget. Only
    /// [`GateReason::Ok`] lets the call through.
    fn reserve_paid<'a>(
        &'a self,
        tenant_id: &'a str,
        estimated_tokens: i64,
        scope: PaidScope<'a>,
    ) -> BoxFuture<'a, GateDecision>;
}

/// Mode `off`, and the default in tests: no call, no latency, allow.
pub struct AllowAllGate;

impl BudgetGate for AllowAllGate {
    fn reserve<'a>(
        &'a self,
        _tenant_id: &'a str,
        _estimated_tokens: i64,
    ) -> BoxFuture<'a, GateDecision> {
        Box::pin(async { GateDecision::allow(GateReason::Disabled) })
    }

    fn reserve_paid<'a>(
        &'a self,
        _tenant_id: &'a str,
        _estimated_tokens: i64,
        _scope: PaidScope<'a>,
    ) -> BoxFuture<'a, GateDecision> {
        Box::pin(async { GateDecision::allow(GateReason::Disabled) })
    }
}

/// The real gate: one `POST /api/budget/reserve` per request, with a hard total timeout and **no
/// retries** — this sits on the inference hot path, and a slow billing must degrade to "allowed"
/// quickly rather than hold the caller.
pub struct HttpBudgetGate {
    client: reqwest::Client,
    base: String,
    reserve_ttl_seconds: i64,
    mode: crate::config::GateMode,
    breaker: std::sync::Mutex<BudgetBreaker>,
    breaker_threshold: u32,
    breaker_cooldown: std::time::Duration,
}

#[derive(Debug, Default)]
struct BudgetBreaker {
    consecutive_failures: u32,
    open_until: Option<std::time::Instant>,
}

impl BudgetBreaker {
    /// `true` when a request may call billing (closed or the single half-open probe).
    fn admit(&mut self, threshold: u32) -> Result<(), GateReason> {
        if threshold == 0 {
            return Ok(());
        }
        let now = std::time::Instant::now();
        match self.open_until {
            Some(until) if now < until => Err(GateReason::CircuitOpen),
            Some(_) => {
                // Cooldown elapsed: half-open. Clearing the deadline lets the next failure
                // reopen immediately (consecutive count is still at threshold) and a success
                // reset the state.
                self.open_until = None;
                crate::metrics::record_budget_breaker("half_open");
                Ok(())
            }
            None => Ok(()),
        }
    }

    fn success(&mut self) {
        self.consecutive_failures = 0;
        self.open_until = None;
    }

    fn failure(&mut self, threshold: u32, cooldown: std::time::Duration) {
        if threshold == 0 {
            return;
        }
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        if self.consecutive_failures >= threshold {
            self.open_until = Some(std::time::Instant::now() + cooldown);
            crate::metrics::record_budget_breaker("open");
        }
    }
}

impl HttpBudgetGate {
    pub fn new(
        base: String,
        timeout: std::time::Duration,
        reserve_ttl_seconds: i64,
        mode: crate::config::GateMode,
    ) -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder().timeout(timeout).build()?;
        Ok(Self {
            client,
            base,
            reserve_ttl_seconds,
            mode,
            breaker: std::sync::Mutex::new(BudgetBreaker::default()),
            breaker_threshold: 5,
            breaker_cooldown: std::time::Duration::from_secs(30),
        })
    }

    /// Configure the infrastructure-failure circuit breaker (`threshold == 0` disables it).
    pub fn with_breaker(mut self, threshold: u32, cooldown: std::time::Duration) -> Self {
        self.breaker_threshold = threshold;
        self.breaker_cooldown = cooldown;
        self
    }

    fn record_infra_failure(&self) {
        self.breaker
            .lock()
            .expect("budget breaker lock")
            .failure(self.breaker_threshold, self.breaker_cooldown);
    }

    fn record_verdict(&self) {
        self.breaker.lock().expect("budget breaker lock").success();
    }

    /// The three shapes the reference accepts, in its order of preference: `data`,
    /// `error.details`, `detail`, then the top level.
    fn details(body: &serde_json::Value) -> &serde_json::Value {
        body.get("data")
            .or_else(|| body.pointer("/error/details"))
            .or_else(|| body.get("detail"))
            .unwrap_or(body)
    }
}

impl HttpBudgetGate {
    /// The reserve body: a shared call keeps its captured shape; a paid-tier call names the
    /// paid-only scope and the licence that owns it.
    fn reserve_body(
        estimated_tokens: i64,
        ttl_seconds: i64,
        scope: Option<PaidScope<'_>>,
    ) -> serde_json::Value {
        match scope {
            Some(scope) => serde_json::json!({
                "estimated_tokens": estimated_tokens,
                "ttl_seconds": ttl_seconds,
                "scope": scope.scope,
                "license_id": scope.license_id,
            }),
            None => serde_json::json!({
                "estimated_tokens": estimated_tokens,
                "ttl_seconds": ttl_seconds,
            }),
        }
    }

    async fn reserve_http(
        &self,
        tenant_id: &str,
        estimated_tokens: i64,
        scope: Option<PaidScope<'_>>,
    ) -> GateDecision {
        if self.mode == crate::config::GateMode::Off {
            return GateDecision::allow(GateReason::Disabled);
        }
        if tenant_id.trim().is_empty() {
            return GateDecision::allow(GateReason::NoTenant);
        }
        if let Err(reason) = self
            .breaker
            .lock()
            .expect("budget breaker lock")
            .admit(self.breaker_threshold)
        {
            crate::metrics::record_budget_breaker("short_circuit");
            return GateDecision::allow(reason);
        }
        let url = format!("{}/api/budget/reserve", self.base.trim_end_matches('/'));
        let ttl_seconds = match scope {
            Some(_) => crate::paid_calls::HOLD_SECONDS,
            None => self.reserve_ttl_seconds,
        };
        let sent = self
            .client
            .post(&url)
            .header("X-Tenant-Id", tenant_id)
            .json(&Self::reserve_body(estimated_tokens, ttl_seconds, scope))
            .send()
            .await;
        let response = match sent {
            Ok(response) => response,
            Err(error) => {
                let reason = if error.is_timeout() {
                    GateReason::Timeout
                } else {
                    GateReason::Transport
                };
                self.record_infra_failure();
                return GateDecision::allow(reason);
            }
        };
        let status = response.status();
        // A 4xx on a paid reserve is about that reserve, not about billing's health: counting it
        // would open the breaker and let shared calls skip their own reserve.
        let paid_rejection = scope.is_some() && status.is_client_error();
        let body: serde_json::Value = match response.json().await {
            Ok(body) => body,
            Err(_) => {
                if !paid_rejection {
                    self.record_infra_failure();
                }
                return GateDecision::allow(GateReason::BadBody);
            }
        };
        if status.is_success() {
            self.record_verdict();
            let details = Self::details(&body);
            // A billing without scopes ignores the field and holds the shared budget instead. Only
            // an answer that names the scope back proves the paid-only budget was used.
            if let Some(scope) = scope
                && details.get("scope").and_then(|value| value.as_str()) != Some(scope.scope)
            {
                tracing::warn!(
                    scope = scope.scope,
                    "billing did not confirm the budget scope; the paid call has no paid budget"
                );
                return GateDecision {
                    reason: GateReason::NoActiveBudget,
                    reservation_id: None,
                    remaining_tokens: Some(0),
                    cap_tokens: None,
                };
            }
            if scope.is_some() && details.get("allowed") != Some(&serde_json::Value::Bool(true)) {
                return GateDecision::allow(GateReason::Unexpected);
            }
            return GateDecision {
                reason: GateReason::Ok,
                reservation_id: details
                    .get("reservation_id")
                    .and_then(|value| value.as_str())
                    .map(str::to_owned),
                remaining_tokens: details.get("remaining_tokens").and_then(|v| v.as_i64()),
                cap_tokens: details.get("cap_tokens").and_then(|v| v.as_i64()),
            };
        }
        if status.as_u16() == 429 {
            let details = Self::details(&body);
            let reason = match details.get("reason").and_then(|value| value.as_str()) {
                Some("over_budget") => GateReason::OverBudget,
                Some("tenant_archived") => GateReason::TenantArchived,
                Some("no_active_budget") => GateReason::NoActiveBudget,
                Some("redis_unavailable") => GateReason::RedisUnavailable,
                _ => GateReason::Unexpected,
            };
            if reason == GateReason::RedisUnavailable {
                if !paid_rejection {
                    self.record_infra_failure();
                }
            } else {
                self.record_verdict();
            }
            return GateDecision {
                reason,
                reservation_id: None,
                remaining_tokens: details.get("remaining_tokens").and_then(|v| v.as_i64()),
                cap_tokens: details.get("cap_tokens").and_then(|v| v.as_i64()),
            };
        }
        if !paid_rejection {
            self.record_infra_failure();
        }
        GateDecision::allow(GateReason::BadStatus)
    }
}

impl BudgetGate for HttpBudgetGate {
    fn reserve<'a>(
        &'a self,
        tenant_id: &'a str,
        estimated_tokens: i64,
    ) -> BoxFuture<'a, GateDecision> {
        Box::pin(async move { self.reserve_http(tenant_id, estimated_tokens, None).await })
    }

    fn reserve_paid<'a>(
        &'a self,
        tenant_id: &'a str,
        estimated_tokens: i64,
        scope: PaidScope<'a>,
    ) -> BoxFuture<'a, GateDecision> {
        Box::pin(async move {
            self.reserve_http(tenant_id, estimated_tokens, Some(scope))
                .await
        })
    }
}

#[cfg(test)]
mod tests {
    use super::GateReason;

    /// SPEC_V2 §7.5: a billing verdict denies — including `no_active_budget`, because an
    /// undeclared budget is not an unlimited one. A transport or parse problem allows.
    #[test]
    fn a_billing_verdict_denies_and_an_unreachable_billing_allows() {
        for reason in [
            GateReason::OverBudget,
            GateReason::TenantArchived,
            GateReason::NoActiveBudget,
        ] {
            assert!(reason.deniable(), "{} must deny", reason.as_str());
        }
        for reason in [
            GateReason::Ok,
            GateReason::RedisUnavailable,
            GateReason::NoTenant,
            GateReason::NoClient,
            GateReason::Disabled,
            GateReason::Timeout,
            GateReason::Transport,
            GateReason::BadStatus,
            GateReason::BadBody,
            GateReason::Unexpected,
        ] {
            assert!(!reason.deniable(), "{} must allow", reason.as_str());
        }
    }
}
