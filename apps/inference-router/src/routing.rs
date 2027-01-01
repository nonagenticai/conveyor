//! Provider selection and the completion path.
//!
//! Two dispatch shapes, matching the live service:
//!
//! - **pinned** — an `X-Provider` header names the provider, or `request.model` is an alias exactly
//!   one enabled provider declares (auto-pin). Pinned dispatch has no failover: a provider failure
//!   is returned to the caller rather than answered by a different model;
//! - **chain** — every other request walks `default_chain` in order, skipping providers that are
//!   not configured, and fails with the last error when the chain is exhausted.
//!
//! A catalog alias that NO enabled provider declares is refused (503 `steering_alias_unavailable`)
//! instead of silently riding the chain: answering `tier-high` with local Gemma, HTTP 200, is the
//! failure this refusal exists to prevent.

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant, SystemTime};

use axum::http::StatusCode;
use futures_util::StreamExt;

use crate::catalog::Catalog;
use crate::contract::chunks::ChatCompletionChunk;
use crate::contract::schemas::{ChatCompletionRequest, ChatCompletionResponse};
use crate::platform_model::{self, PlatformModel};
use crate::policy::ResolvedHop;
use crate::provider::{self, AttemptOptions, Provider, UpstreamError};
use crate::scheduler::{Scheduler, SchedulerConfig};
use crate::tenant_provider::TenantProviderStore;
use crate::tiers::{MEDIUM_MODEL, PaidTier, SMALL_MODEL};
use uuid::Uuid;

/// The `X-IR-Error-Classification` header, exactly as the live service spells it.
pub const CLASSIFICATION_HEADER: &str = "X-IR-Error-Classification";

/// The refusal classification when the cumulative chain budget cannot fund another hop.
pub const CHAIN_DEADLINE_EXCEEDED: &str = "chain_deadline_exceeded";

/// The reference's default cumulative chain budget and minimum viable hop.
pub const DEFAULT_CHAIN_DEADLINE: Duration = Duration::from_secs(300);
pub const DEFAULT_CHAIN_MIN_HOP: Duration = Duration::from_secs(60);

/// The local default model and the provider that serves it.
pub const LOCAL_MODEL: &str = "local-llm";
pub const LOCAL_PROVIDER: &str = "pgx-local";
pub use crate::tiers::{EXTRA_LARGE_ENTITLEMENT, LARGE_ENTITLEMENT, LARGE_MODEL};
/// The paid provider whose dispatch requires a paid tier even when its catalog entry declares no
/// tier alias and no price.
pub const DEEPSEEK_PROVIDER: &str = "deepseek";
/// Refusal classification when `large` is requested without the verified entitlement.
pub const LARGE_REQUIRES_ENTITLEMENT: &str = "large_requires_entitlement";
/// Refusal classification when `deepseek` is targeted with any other model id.
pub const DEEPSEEK_REQUIRES_LARGE_MODEL: &str = "deepseek_requires_large_model";
/// Refusal classification when a provider reserved for a paid tier is targeted with another model.
pub const PROVIDER_RESERVED_FOR_TIER: &str = "provider_reserved_for_tier";
/// The refusal classification for a commercial provider without any paid entitlement.
pub const PROVIDER_REQUIRES_PAID_ENTITLEMENT: &str = "provider_requires_paid_entitlement";

/// The verified authority the router carries for one request. Default is unprivileged.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DispatchAccess {
    /// True only when the caller's verified licence plan carries [`LARGE_ENTITLEMENT`].
    pub large_entitled: bool,
    /// True only when that plan carries [`EXTRA_LARGE_ENTITLEMENT`].
    pub extra_large_entitled: bool,
}

impl DispatchAccess {
    pub fn from_identity(identity: &crate::auth::CallerIdentity) -> Self {
        Self {
            large_entitled: identity.has_entitlement(LARGE_ENTITLEMENT),
            extra_large_entitled: identity.has_entitlement(EXTRA_LARGE_ENTITLEMENT),
        }
    }

    fn allows(self, tier: PaidTier) -> bool {
        match tier {
            PaidTier::Large => self.large_entitled,
            PaidTier::ExtraLarge => self.extra_large_entitled,
        }
    }
}

fn is_deepseek_provider(provider: &str) -> bool {
    provider.trim().eq_ignore_ascii_case(DEEPSEEK_PROVIDER)
}

/// The refusal for a verified-but-unentitled (or unverified) request for a paid tier.
pub fn paid_tier_refusal(tier: PaidTier) -> Refusal {
    Refusal::detail(
        StatusCode::FORBIDDEN,
        format!(
            "Model '{}' requires a verified licence carrying the {} entitlement",
            tier.model(),
            tier.entitlement()
        ),
        tier.refusal(),
    )
}

/// The paid tiers a provider is reserved for; empty when any model may reach it.
///
/// Read from the catalog entry, not from the provider's name: an operator can point a paid tier
/// at another vendor, and the reservation has to follow the tier. The `deepseek` name stays
/// reserved on its own so that an entry written without aliases or prices is still closed.
fn reserved_tiers(catalog: &Catalog, provider: &str) -> Vec<PaidTier> {
    let mut tiers: Vec<PaidTier> = catalog
        .provider(provider.trim())
        .filter(|entry| entry.is_paid())
        .map(|entry| {
            PaidTier::ALL
                .into_iter()
                .filter(|tier| entry.model_aliases.contains_key(tier.model()))
                .collect()
        })
        .unwrap_or_default();
    if is_deepseek_provider(provider) && !tiers.contains(&PaidTier::Large) {
        tiers.push(PaidTier::Large);
    }
    tiers
}

/// A priced provider that no paid tier names. It has no tier of its own to gate it, so it takes a
/// paid entitlement and serves only a request that names it, never one that rides a chain.
fn is_commercial(catalog: &Catalog, provider: &str) -> bool {
    reserved_tiers(catalog, provider).is_empty()
        && catalog
            .provider(provider.trim())
            .is_some_and(crate::catalog::ProviderEntry::is_priced)
}

/// The provider a request without a policy names: its pin, else the one owner of its model name.
fn named_provider<'a>(
    catalog: &'a Catalog,
    request: &ChatCompletionRequest,
    x_provider: Option<&'a str>,
) -> Option<&'a str> {
    x_provider
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .or_else(|| catalog.alias_owner(&request.model))
        .or_else(|| catalog.model_id_owner(&request.model))
}

fn reserved_provider_refusal(provider: &str, tiers: &[PaidTier], model: &str) -> Refusal {
    let names: Vec<String> = tiers
        .iter()
        .map(|tier| format!("'{}'", tier.model()))
        .collect();
    Refusal::detail(
        StatusCode::FORBIDDEN,
        format!(
            "Provider '{provider}' is reachable only with model identifier {} (requested '{model}')",
            names.join(" or ")
        ),
        if is_deepseek_provider(provider) {
            DEEPSEEK_REQUIRES_LARGE_MODEL
        } else {
            PROVIDER_RESERVED_FOR_TIER
        },
    )
}

/// A paid tier is never served without its verified entitlement, whichever provider it names.
fn check_model_access(model: &str, access: DispatchAccess) -> Result<(), Refusal> {
    match PaidTier::from_model(model) {
        Some(tier) if !access.allows(tier) => Err(paid_tier_refusal(tier)),
        _ => Ok(()),
    }
}

/// The provider-level gate: a provider reserved for a paid tier requires that tier AND its
/// verified entitlement, and a commercial provider no tier names requires a paid entitlement. This
/// is checked on every route shape (pin, alias, model id, policy hop, chain selection), so a legacy
/// catalog alias can never reach a paid provider.
fn check_provider_access(
    catalog: &Catalog,
    provider: &str,
    request_model: &str,
    access: DispatchAccess,
) -> Result<(), Refusal> {
    check_tier_reservation(catalog, provider, request_model, access)?;
    let entitled = PaidTier::ALL.into_iter().any(|tier| access.allows(tier));
    if entitled || !is_commercial(catalog, provider) {
        return Ok(());
    }
    Err(Refusal::detail(
        StatusCode::FORBIDDEN,
        format!(
            "Provider '{provider}' is commercial: it requires a verified licence carrying a paid \
             entitlement"
        ),
        PROVIDER_REQUIRES_PAID_ENTITLEMENT,
    ))
}

fn check_tier_reservation(
    catalog: &Catalog,
    provider: &str,
    request_model: &str,
    access: DispatchAccess,
) -> Result<(), Refusal> {
    check_model_access(request_model, access)?;
    let tiers = reserved_tiers(catalog, provider);
    let named = PaidTier::from_model(request_model).is_some_and(|tier| tiers.contains(&tier));
    if tiers.is_empty() || named {
        return Ok(());
    }
    Err(reserved_provider_refusal(provider, &tiers, request_model))
}

/// Whether a provider may be a chain candidate for this request. A disallowed paid provider is
/// filtered out of default/routing chains rather than allowed to serve a later failover hop.
fn provider_dispatch_allowed(
    catalog: &Catalog,
    provider: &str,
    request_model: &str,
    access: DispatchAccess,
) -> bool {
    !is_commercial(catalog, provider)
        && check_provider_access(catalog, provider, request_model, access).is_ok()
}

fn check_policy_access(
    catalog: &Catalog,
    hops: &[ResolvedHop],
    request_model: &str,
    access: DispatchAccess,
) -> Result<(), Refusal> {
    check_model_access(request_model, access)?;
    for hop in hops {
        let target = &hop.hop.target;
        // The tenant's own credential pays for a BYO hop, whatever the vendor is called.
        if target.kind == "byo" {
            check_tier_reservation(catalog, &target.provider, request_model, access)?;
        } else {
            check_provider_access(catalog, &target.provider, request_model, access)?;
        }
    }
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error(transparent)]
    Provider(#[from] provider::BuildError),
}

/// A refusal the caller sees: either FastAPI's `{"detail": …}` or an OpenAI `{"error": …}`.
#[derive(Debug)]
pub struct Refusal {
    pub status: StatusCode,
    pub body: serde_json::Value,
    pub headers: Vec<(&'static str, String)>,
}

impl Refusal {
    pub fn detail(
        status: StatusCode,
        message: impl Into<String>,
        classification: &'static str,
    ) -> Self {
        Self {
            status,
            body: serde_json::json!({"detail": message.into()}),
            headers: vec![(CLASSIFICATION_HEADER, classification.to_owned())],
        }
    }

    pub fn openai(
        status: StatusCode,
        message: impl Into<String>,
        error_type: &'static str,
    ) -> Self {
        Self {
            status,
            body: serde_json::json!({"error": {"message": message.into(), "type": error_type}}),
            headers: Vec::new(),
        }
    }

    /// Tell the caller how long to wait before retrying (whole seconds).
    pub fn with_retry_after(mut self, seconds: u64) -> Self {
        self.headers.push(("Retry-After", seconds.to_string()));
        self
    }

    /// The reason the caller is given in the classification header.
    pub fn classification(&self) -> Option<&str> {
        self.headers
            .iter()
            .find(|(name, _)| *name == CLASSIFICATION_HEADER)
            .map(|(_, value)| value.as_str())
    }

    /// Log this refusal once, carrying what an operator needs and never the request body.
    ///
    /// `attempt` is the last failed provider attempt, when there was one: it names the provider
    /// and carries the upstream's own reason (the passed-through 400 included). A refusal taken
    /// before dispatch (policy, budget) has no attempt and logs the classification alone.
    pub fn log(&self, model: &str, tenant: Option<&str>, attempt: Option<&ProviderAttempt>) {
        let failure = attempt.and_then(|attempt| attempt.failure.as_ref());
        let classification = self
            .classification()
            .or_else(|| failure.map(|failure| failure.classification))
            .unwrap_or("unclassified");
        let tenant = tenant.unwrap_or("unattributed");
        match (attempt, failure) {
            (Some(attempt), Some(failure)) => tracing::warn!(
                status = self.status.as_u16(),
                classification,
                model,
                tenant,
                provider = %attempt.provider,
                upstream = %failure.describe,
                "completion request refused"
            ),
            _ => tracing::warn!(
                status = self.status.as_u16(),
                classification,
                model,
                tenant,
                "completion request refused"
            ),
        }
    }
}

/// The model spellings that mean "the router picks a provider": an omitted model arrives as the
/// schema default `gemma`, and the estate's older clients spell the same intent `default`.
pub(crate) fn router_picks(model: &str) -> bool {
    matches!(model.trim(), "" | "default" | "gemma")
}

/// The caller-facing model identifier recorded on usage rows and cost events.
///
/// The reserved router-pick spellings (an omitted model arrives as the schema default `gemma`,
/// and older clients spell the same intent `default` or empty) mean `local-llm`, the identifier
/// the owner names for the default local model. Every other spelling is preserved verbatim so
/// `local-llm`, `medium`, `small` and `large` remain distinct even when two of them resolve to
/// the same provider model.
pub fn requested_identifier(model: &str) -> String {
    if router_picks(model) {
        LOCAL_MODEL.to_owned()
    } else {
        model.trim().to_owned()
    }
}

/// The router's answer status for a provider failure: a shed slot and an upstream 429/503 are
/// "temporarily unavailable" (503, with pacing); every other upstream failure is a 502.
fn refusal_status(error: &UpstreamError) -> StatusCode {
    match error {
        UpstreamError::QueueRejected { .. } => StatusCode::SERVICE_UNAVAILABLE,
        UpstreamError::Status {
            status: 429 | 503, ..
        } => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::BAD_GATEWAY,
    }
}

/// Attach `Retry-After` to a 503 refusal, so the caller can pace its retry instead of guessing.
fn paced(refusal: Refusal, error: &UpstreamError) -> Refusal {
    if refusal.status != StatusCode::SERVICE_UNAVAILABLE {
        return refusal;
    }
    refusal.with_retry_after(
        error
            .retry_after()
            .unwrap_or(provider::SHED_RETRY_AFTER_SECS),
    )
}

/// The refusal the pinned path returns when the SAME provider answers blank twice.
///
/// The reference retries a blank pinned completion exactly once and then refuses; a ground-truth
/// provider is exempt and its blank answer is served. Byte-for-byte the reference's envelope.
pub fn empty_completion_refusal() -> Refusal {
    Refusal {
        status: StatusCode::BAD_GATEWAY,
        body: serde_json::json!({"error": {
            "message": "upstream returned an empty completion",
            "type": "upstream_empty_completion",
        }}),
        headers: vec![(CLASSIFICATION_HEADER, "upstream_empty_response".to_owned())],
    }
}

impl axum::response::IntoResponse for Refusal {
    fn into_response(self) -> axum::response::Response {
        let mut response = (self.status, axum::Json(self.body)).into_response();
        for (name, value) in self.headers {
            if let Ok(value) = axum::http::HeaderValue::from_str(&value) {
                response.headers_mut().insert(name, value);
            }
        }
        response
    }
}

/// The attempt produced the answer the caller received.
pub const OUTCOME_OK: &str = "ok";
/// The attempt answered, but with no bytes at all (`crate::empty::EmptyReason::Blank`).
pub const OUTCOME_EMPTY: &str = "empty";
/// The attempt answered with a vacuous payload and no result
/// (`crate::empty::EmptyReason::EmptyResult`).
pub const OUTCOME_EMPTY_RESULT: &str = "empty_result";
/// The attempt failed; `ProviderAttempt::failure` says how.
pub const OUTCOME_ERROR: &str = "error";
/// The call ended before the attempt did: nobody knows what it would have answered.
pub const OUTCOME_ABORTED: &str = "aborted";

/// The `path` label: how this attempt was reached. Fixed at dispatch and never derived from
/// traffic, so the four values partition every attempt exactly once — the reference's
/// `_PATH_ROUTED` / `_PATH_ROUTED_STREAM` / `_PATH_PINNED` / `_PATH_PINNED_STREAM`.
pub const PATH_ROUTED: &str = "routed";
pub const PATH_ROUTED_STREAM: &str = "routed_stream";
pub const PATH_PINNED: &str = "pinned";
pub const PATH_PINNED_STREAM: &str = "pinned_stream";

/// One dispatch attempt, in the order it happened. This is the unit the cost bus is billed on:
/// a request that fails over spends money on every attempt, not only on the one that served it.
#[derive(Debug, Clone)]
pub struct ProviderAttempt {
    pub provider: String,
    /// How the attempt was reached (policy/global chain vs the caller's `X-Provider` pin). Rides
    /// the attempt so the metric write path cannot disagree with how the request was dispatched.
    pub path: &'static str,
    /// The upstream model id this attempt was sent with (`None` = the provider's default).
    pub model_override: Option<String>,
    /// Measured around the provider call, so it includes the concurrency-slot wait — what the
    /// caller actually waited for.
    pub latency: Duration,
    /// How this attempt ended. Only `OUTCOME_OK` may be recorded as the row the caller was served:
    /// a blank upstream answer still returns 200, but it is not the served row.
    pub outcome: &'static str,
    /// The provider's usage for THIS attempt, when it reported one. Every attempt is billed with
    /// its own tokens — a failed attempt bills zero even when a later attempt served.
    pub usage: Option<crate::contract::schemas::Usage>,
    /// `None` when the attempt succeeded.
    pub failure: Option<AttemptFailure>,
    /// The exact bytes that went upstream and came back, when the attempt produced a response.
    /// The ledger hashes the request text even when capture is off, so the served attempt must
    /// carry it.
    pub bodies: Option<provider::UpstreamBodies>,
    /// The tenant credential used by a BYO attempt (`None` for platform/owner).
    pub credential_id: Option<Uuid>,
    /// The policy hop index this attempt belonged to (`None` outside a policy route).
    pub hop_index: Option<i16>,
    /// The policy hop reason for this attempt (`first` for hop 0, else `failover_error`).
    pub hop_reason: Option<&'static str>,
    /// The model the upstream reported serving THIS attempt, when it answered.
    pub served_model: Option<String>,
    /// The upstream provider's per-call request id for THIS attempt, when it answered.
    pub provider_request_id: Option<String>,
    /// The provider had this paid call and did not refuse it, so it may charge for it whether or
    /// not it reported usage. Always false for a call on the shared budget.
    pub chargeable: bool,
    /// The characters this attempt's answer generated. A stream counts its own.
    pub generated_chars: i64,
}

/// A failed attempt, reduced to what the ledger and the cost event may safely carry.
/// `UpstreamError` is not `Clone`, and the chain keeps the last one to build its refusal.
#[derive(Debug, Clone)]
pub struct AttemptFailure {
    pub classification: &'static str,
    pub describe: String,
    /// [`UpstreamError::overloaded`]: a paid call is not charged for this attempt.
    pub overloaded: bool,
}

/// The hop that served a policy-routed request, as the ledger records it.
#[derive(Debug, Clone)]
pub struct ServedHop {
    pub index: i16,
    /// `first` for the head of the chain, `failover_error` for anything reached after a failure.
    pub reason: &'static str,
    pub key_owner: &'static str,
    /// The tenant provider credential that served a BYO hop.
    pub credential_id: Option<Uuid>,
}

/// One completion call: the answer (or the refusal), plus every attempt it made on the way.
#[derive(Debug)]
pub struct CompletionOutcome {
    pub response: Result<ChatCompletionResponse, Refusal>,
    pub attempts: Vec<ProviderAttempt>,
    /// `Some` only when a tenant inference policy routed the request.
    pub served_hop: Option<ServedHop>,
}

/// The dispatch target the Laya gate selected for a `route_small` decision. Config-derived;
/// never built from request content.
#[derive(Debug, Clone)]
pub struct LayaSmallRoute {
    /// Provider name from the catalog.
    pub provider: String,
    /// Wall-clock budget for the small-tier attempt before it falls back.
    pub timeout: Duration,
}

/// The dispatch target the guarded deterministic-hint canary selected. Config-derived; never
/// built from request content.
#[derive(Debug, Clone)]
pub struct HintCanaryRoute {
    /// Provider name from the catalog (default `mini3-local`).
    pub provider: String,
    /// Wall-clock budget for the canary attempt before it falls back.
    pub timeout: Duration,
}

/// A stream that opened: the first chunk is already consumed, exactly as the reference reads
/// one chunk before it decides the attempt served (so a provider that accepts the connection
/// and then fails still fails over).
pub struct ServedStream {
    pub first: ChatCompletionChunk,
    pub rest: provider::ChunkStream,
    pub provider: String,
    pub model_override: Option<String>,
}

/// One streamed call: the opened stream (or the refusal), plus every attempt it made.
pub struct StreamOutcome {
    pub stream: Result<ServedStream, Refusal>,
    pub attempts: Vec<ProviderAttempt>,
    pub served_hop: Option<ServedHop>,
}

/// One immutable catalog generation: the catalog, the providers built for it, and its identity.
pub struct CatalogSnapshot {
    pub catalog: Arc<Catalog>,
    pub providers: BTreeMap<String, Arc<dyn Provider>>,
    pub generation: u64,
    pub source_sha256: String,
    pub loaded_at: SystemTime,
}

/// The last reload refusal, kept for the admin status route.
#[derive(Debug, Clone)]
pub struct ReloadRejection {
    pub sha256: String,
    pub reason: String,
    pub at: SystemTime,
}

/// What one reload attempt did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReloadOutcome {
    Unchanged {
        generation: u64,
    },
    Applied {
        generation: u64,
        changed_providers: Vec<String>,
    },
    Rejected {
        reason: String,
    },
}

/// The providers and the active immutable catalog snapshot.
#[derive(Clone)]
pub struct RouterService {
    snapshot: Arc<RwLock<Arc<CatalogSnapshot>>>,
    slot_wait: Duration,
    /// Cumulative wall-clock budget for a routed chain; `None` disables the deadline.
    chain_deadline: Option<Duration>,
    /// Minimum remaining chain budget worth dispatching another hop into.
    chain_min_hop: Duration,
    /// Ordering and passive breaker state, shared across catalog generations.
    scheduler: Arc<Scheduler>,
    last_rejection: Arc<std::sync::Mutex<Option<ReloadRejection>>>,
    /// Tenant BYO provider runtime store; `None` in tests that exercise only the boot catalog.
    tenant_providers: Option<Arc<TenantProviderStore>>,
    /// The two inputs of the active snapshot. One lock, so a file reload and an operator's
    /// selection cannot each install a snapshot built from the other's old value.
    sources: Arc<std::sync::Mutex<CatalogSources>>,
}

struct CatalogSources {
    /// The catalog as the YAML file declares it.
    base: Catalog,
    /// The operator's paid-model selections, laid over it.
    platform: Vec<PlatformModel>,
}

enum Route {
    Pinned {
        provider: String,
        model_override: Option<String>,
    },
    Chain(Vec<String>),
    Refused(Refusal),
}

/// One routed request's cumulative chain clock (reference `_chain_remaining` / `_hop_budget`).
struct ChainClock {
    start: Instant,
    deadline: Option<Instant>,
    budget: Option<Duration>,
    min_hop: Duration,
}

impl ChainClock {
    /// A clock over `budget`, or over what is left of the paid call when that is less.
    fn new(budget: Option<Duration>, min_hop: Duration) -> Self {
        let start = Instant::now();
        let budget = budget
            .into_iter()
            .chain(provider::progress::time_left())
            .min();
        Self {
            start,
            deadline: budget.map(|budget| start + budget),
            budget,
            min_hop,
        }
    }

    fn remaining(&self) -> Option<Duration> {
        self.deadline
            .map(|deadline| deadline.saturating_duration_since(Instant::now()))
    }

    /// Budget for this hop, reserving a viable hop for every later hop.
    fn hop_budget(&self, remaining: Duration, hops_after: usize) -> Duration {
        if hops_after == 0 {
            return remaining;
        }
        let reserved = self.min_hop.mul_f64(1.05 * hops_after as f64);
        let floor = self.min_hop.min(remaining);
        remaining.saturating_sub(reserved).max(floor)
    }

    fn exceeded(
        &self,
        remaining: Duration,
        attempted: &[String],
        skipped: &[String],
        last: Option<&UpstreamError>,
    ) -> Refusal {
        let elapsed = self.start.elapsed().as_secs_f64();
        let budget = self.budget.map_or(0.0, |budget| budget.as_secs_f64());
        let last_error = last
            .map(|error| format!("{}: {}", error.provider(), error.describe()))
            .unwrap_or_else(|| "none".to_owned());
        Refusal::detail(
            StatusCode::SERVICE_UNAVAILABLE,
            format!(
                "Chain deadline exceeded after {elapsed:.1}s (budget {budget:.0}s, {remaining:.1}s \
                 left, min viable hop {min_hop:.0}s). Tried {attempted}; skipped {skipped}. Last \
                 error: {last_error}",
                remaining = remaining.as_secs_f64(),
                min_hop = self.min_hop.as_secs_f64(),
                attempted = format_names(attempted),
                skipped = format_names(skipped),
            ),
            CHAIN_DEADLINE_EXCEEDED,
        )
    }
}

fn format_names(names: &[String]) -> String {
    if names.is_empty() {
        "none".to_owned()
    } else {
        format!("[{}]", names.join(", "))
    }
}

impl RouterService {
    /// The test/health constructor: default chain budget (300 s / 60 s min hop), matching the
    /// Python reference and the config defaults.
    pub fn new(catalog: Catalog, slot_wait: Duration) -> Result<Self, BuildError> {
        Self::with_chain_budget(
            catalog,
            slot_wait,
            Some(DEFAULT_CHAIN_DEADLINE),
            DEFAULT_CHAIN_MIN_HOP,
        )
    }

    /// Build the service from the process configuration, applying the chain-budget knobs.
    pub fn from_config(
        catalog: Catalog,
        config: &crate::config::Config,
    ) -> Result<Self, BuildError> {
        let slot_wait = Duration::from_secs_f64(config.provider_slot_wait_seconds);
        let chain_deadline = (config.chain_deadline_seconds > 0.0)
            .then(|| Duration::from_secs_f64(config.chain_deadline_seconds));
        let chain_min_hop = Duration::from_secs_f64(config.chain_min_hop_seconds);
        let scheduler_config = SchedulerConfig {
            failure_threshold: config.scheduler_breaker_threshold,
            cooldown: Duration::from_secs_f64(config.scheduler_breaker_cooldown_seconds),
        };
        Self::with_scheduler_config(
            catalog,
            slot_wait,
            chain_deadline,
            chain_min_hop,
            scheduler_config,
        )
    }

    /// Attach the tenant BYO provider store used by policy BYO hops.
    pub fn with_tenant_providers(mut self, store: Arc<TenantProviderStore>) -> Self {
        self.tenant_providers = Some(store);
        self
    }

    /// Build with explicit chain budget controls (used by the config path and integration
    /// tests).
    pub fn with_chain_budget(
        catalog: Catalog,
        slot_wait: Duration,
        chain_deadline: Option<Duration>,
        chain_min_hop: Duration,
    ) -> Result<Self, BuildError> {
        Self::with_scheduler_config(
            catalog,
            slot_wait,
            chain_deadline,
            chain_min_hop,
            SchedulerConfig::default(),
        )
    }

    /// Build with explicit chain budget and scheduler breaker controls.
    pub fn with_scheduler_config(
        catalog: Catalog,
        slot_wait: Duration,
        chain_deadline: Option<Duration>,
        chain_min_hop: Duration,
        scheduler_config: SchedulerConfig,
    ) -> Result<Self, BuildError> {
        let sources = CatalogSources {
            base: catalog.clone(),
            platform: Vec::new(),
        };
        let mut providers: BTreeMap<String, Arc<dyn Provider>> = BTreeMap::new();
        for entry in catalog.enabled() {
            providers.insert(
                entry.name.clone(),
                Arc::from(provider::build(entry, slot_wait)?),
            );
        }
        let snapshot = CatalogSnapshot {
            catalog: Arc::new(catalog),
            providers,
            generation: 0,
            source_sha256: String::new(),
            loaded_at: SystemTime::now(),
        };
        crate::metrics::set_catalog_generation(0);
        Ok(Self {
            snapshot: Arc::new(RwLock::new(Arc::new(snapshot))),
            slot_wait,
            chain_deadline,
            chain_min_hop,
            scheduler: Arc::new(Scheduler::new(scheduler_config)),
            last_rejection: Arc::new(std::sync::Mutex::new(None)),
            tenant_providers: None,
            sources: Arc::new(std::sync::Mutex::new(sources)),
        })
    }

    /// The active catalog generation, held for one request so catalog and providers agree.
    pub fn snapshot(&self) -> Arc<CatalogSnapshot> {
        self.snapshot.read().expect("catalog snapshot lock").clone()
    }

    pub fn catalog(&self) -> Arc<Catalog> {
        self.snapshot().catalog.clone()
    }

    pub fn scheduler(&self) -> &Scheduler {
        &self.scheduler
    }

    /// Reload the catalog from `path`. An invalid candidate leaves the active snapshot untouched.
    pub fn reload_from_path(&self, path: &std::path::Path) -> ReloadOutcome {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) => {
                return self.reject_reload(
                    String::new(),
                    format!("cannot read {}: {error}", path.display()),
                );
            }
        };
        let sha = hex_digest(&bytes);
        let current = self.snapshot();
        if current.source_sha256 == sha {
            crate::metrics::record_catalog_reload("unchanged");
            return ReloadOutcome::Unchanged {
                generation: current.generation,
            };
        }
        let text = match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(error) => return self.reject_reload(sha, format!("not UTF-8: {error}")),
        };
        let catalog = match Catalog::from_yaml(&text) {
            Ok(catalog) => catalog,
            Err(error) => return self.reject_reload(sha, error.to_string()),
        };
        self.apply_catalog(catalog, sha)
    }

    /// Apply an already-parsed catalog as the next generation (test seam and reload body). The
    /// operator's paid-model selections are laid over it again.
    pub fn apply_catalog(&self, catalog: Catalog, source_sha256: String) -> ReloadOutcome {
        let mut sources = self.sources.lock().expect("catalog sources lock");
        let effective = platform_model::overlay(&catalog, &sources.platform);
        let outcome = self.install(effective, source_sha256);
        if matches!(outcome, ReloadOutcome::Applied { .. }) {
            sources.base = catalog;
        }
        outcome
    }

    /// Replace the operator's paid-model selections. A set that changes nothing keeps the active
    /// generation, so the poller can call this on every tick.
    pub fn apply_platform_models(&self, models: Vec<PlatformModel>) -> ReloadOutcome {
        let mut sources = self.sources.lock().expect("catalog sources lock");
        let current = self.snapshot();
        if sources.platform == models {
            return ReloadOutcome::Unchanged {
                generation: current.generation,
            };
        }
        let effective = platform_model::overlay(&sources.base, &models);
        let outcome = self.install(effective, current.source_sha256.clone());
        if matches!(outcome, ReloadOutcome::Applied { .. }) {
            sources.platform = models;
        }
        outcome
    }

    /// The operator's selections serving right now.
    pub fn platform_models(&self) -> Vec<PlatformModel> {
        self.sources
            .lock()
            .expect("catalog sources lock")
            .platform
            .clone()
    }

    /// The provider that serves `alias` right now, with the upstream model it is asked for.
    pub fn alias_provider(&self, alias: &str) -> Option<(Arc<dyn Provider>, String)> {
        let snap = self.snapshot();
        let entry = snap.catalog.provider(snap.catalog.alias_owner(alias)?)?;
        let provider = snap.providers.get(&entry.name)?;
        let model = entry.model_aliases.get(alias).unwrap_or(&entry.model);
        Some((Arc::clone(provider), model.clone()))
    }

    /// The catalog as the YAML file declares it, without the operator's selections.
    pub fn base_catalog(&self) -> Catalog {
        self.sources
            .lock()
            .expect("catalog sources lock")
            .base
            .clone()
    }

    /// Build and swap in the next snapshot. An invalid candidate leaves the active one untouched.
    fn install(&self, catalog: Catalog, source_sha256: String) -> ReloadOutcome {
        if let Err(error) = catalog.validate() {
            return self.reject_reload(source_sha256, error.to_string());
        }
        let current = self.snapshot();
        let mut providers: BTreeMap<String, Arc<dyn Provider>> = BTreeMap::new();
        let mut changed = Vec::new();
        for entry in catalog.enabled() {
            let unchanged = current
                .catalog
                .provider(&entry.name)
                .is_some_and(|old| old == entry);
            if unchanged && let Some(provider) = current.providers.get(&entry.name) {
                providers.insert(entry.name.clone(), Arc::clone(provider));
                continue;
            }
            match provider::build(entry, self.slot_wait) {
                Ok(provider) => {
                    providers.insert(entry.name.clone(), Arc::from(provider));
                    changed.push(entry.name.clone());
                }
                Err(error) => {
                    return self.reject_reload(source_sha256, error.to_string());
                }
            }
        }
        for name in current.providers.keys() {
            if !providers.contains_key(name) {
                changed.push(format!("-{name}"));
            }
        }
        let generation = current.generation + 1;
        let snapshot = Arc::new(CatalogSnapshot {
            catalog: Arc::new(catalog),
            providers,
            generation,
            source_sha256,
            loaded_at: SystemTime::now(),
        });
        *self.snapshot.write().expect("catalog snapshot lock") = snapshot;
        crate::metrics::record_catalog_reload("applied");
        crate::metrics::set_catalog_generation(generation);
        tracing::info!(
            generation,
            changed = %changed.join(","),
            "provider catalog reloaded"
        );
        ReloadOutcome::Applied {
            generation,
            changed_providers: changed,
        }
    }

    fn reject_reload(&self, sha256: String, reason: String) -> ReloadOutcome {
        crate::metrics::record_catalog_reload("rejected");
        let mut last = self.last_rejection.lock().expect("reload rejection lock");
        let same = last
            .as_ref()
            .is_some_and(|previous| previous.sha256 == sha256 && previous.reason == reason);
        if !same {
            tracing::warn!(%reason, "provider catalog reload rejected; keeping active snapshot");
        }
        *last = Some(ReloadRejection {
            sha256,
            reason: reason.clone(),
            at: SystemTime::now(),
        });
        ReloadOutcome::Rejected { reason }
    }

    /// Last reload refusal, if any.
    pub fn last_rejection(&self) -> Option<ReloadRejection> {
        self.last_rejection
            .lock()
            .expect("reload rejection lock")
            .clone()
    }

    /// Start the background catalog poller. The first tick fires immediately (a no-op when the
    /// file still hashes to the boot snapshot), then every `interval`.
    pub fn spawn_catalog_poller(
        &self,
        path: std::path::PathBuf,
        interval: Duration,
    ) -> tokio::task::JoinHandle<()> {
        let service = self.clone();
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(interval);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                ticker.tick().await;
                service.reload_from_path(&path);
            }
        })
    }

    /// Observation snapshot for the admin status route: generation, provider status and
    /// capabilities, scheduler breakers and the last reload refusal.
    pub fn status_json(&self) -> serde_json::Value {
        let snap = self.snapshot();
        let providers: Vec<serde_json::Value> = snap
            .providers
            .iter()
            .map(|(name, provider)| {
                let status = provider.status();
                let entry = snap.catalog.provider(name);
                serde_json::json!({
                    "name": name,
                    "capacity": status.capacity,
                    "available_slots": status.available_slots,
                    "waiters": status.waiters,
                    "success_total": status.success_total,
                    "error_total": status.error_total,
                    "capabilities": entry.and_then(|entry| entry.capabilities.as_ref()),
                })
            })
            .collect();
        let rejection = self.last_rejection().map(|rejection| {
            let seconds = rejection
                .at
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs());
            serde_json::json!({
                "sha256": rejection.sha256,
                "reason": rejection.reason,
                "at_unix": seconds,
            })
        });
        serde_json::json!({
            "generation": snap.generation,
            "source_sha256": snap.source_sha256,
            "providers": providers,
            "breakers": self.scheduler.status(),
            "last_rejection": rejection,
        })
    }

    pub fn slot_wait(&self) -> Duration {
        self.slot_wait
    }

    /// Serve one non-streaming completion, with every attempt it made.
    ///
    /// `policy` wins over the `X-Provider` pin and the alias auto-pin: a tenant with an active
    /// policy is routed by it, and the pin has already narrowed the hops during resolution.
    pub async fn complete(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
    ) -> CompletionOutcome {
        self.complete_with_access_for_tenant(
            request,
            x_provider,
            policy,
            DispatchAccess::default(),
            None,
        )
        .await
    }

    /// Serve one non-streaming completion carrying the caller's verified dispatch access.
    pub async fn complete_with_access(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        access: DispatchAccess,
    ) -> CompletionOutcome {
        self.complete_with_access_for_tenant(request, x_provider, policy, access, None)
            .await
    }

    /// `complete_with_access`, with the effective tenant so BYO policy hops can resolve their
    /// credential.
    pub async fn complete_with_access_for_tenant(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        access: DispatchAccess,
        tenant_id: Option<&str>,
    ) -> CompletionOutcome {
        let snap = self.snapshot();
        if let Some(hops) = policy {
            return self
                .complete_policy(&snap, hops, request, access, tenant_id)
                .await;
        }
        if let Err(refusal) = check_model_access(&request.model, access) {
            return CompletionOutcome {
                response: Err(refusal),
                attempts: Vec::new(),
                served_hop: None,
            };
        }
        match self.route(&snap, request, x_provider, access) {
            Route::Pinned {
                provider,
                model_override,
            } => {
                let small_model = model_override.as_deref();
                match self.small_overflow(&snap, request, x_provider, &provider) {
                    Some((medium, medium_model)) => {
                        let medium = (medium.as_str(), medium_model.as_deref());
                        self.complete_small(&snap, &provider, small_model, medium, request, access)
                            .await
                    }
                    None => {
                        self.complete_pinned(&snap, &provider, small_model, request, access)
                            .await
                    }
                }
            }
            Route::Chain(chain) => self.complete_chain(&snap, &chain, request, access).await,
            Route::Refused(refusal) => CompletionOutcome {
                response: Err(refusal),
                attempts: Vec::new(),
                served_hop: None,
            },
        }
    }

    /// Serve one non-streaming completion through the guarded deterministic-hint canary.
    ///
    /// Dispatches to `canary.provider` under `canary.timeout`; on a timeout, 5xx, connect /
    /// transport failure, slot-shed or blank answer it falls back to the normal dispatch (the
    /// default route: `local-llm` pins `pgx-local`). The failed canary attempt stays in
    /// `attempts` ahead of the fallback attempts, so the ledger row's `served_provider` and
    /// every cost event carry the provider that actually served (the write path marks every
    /// attempt after the first as `fallback_used`, so the served fallback cost event carries
    /// it too).
    pub async fn complete_with_hint_canary(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        access: DispatchAccess,
        tenant_id: Option<&str>,
        canary: &HintCanaryRoute,
    ) -> CompletionOutcome {
        if policy.is_some()
            || x_provider
                .map(str::trim)
                .is_some_and(|name| !name.is_empty())
        {
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        if let Err(refusal) = check_model_access(&request.model, access) {
            return CompletionOutcome {
                response: Err(refusal),
                attempts: Vec::new(),
                served_hop: None,
            };
        }
        let snap = self.snapshot();
        if snap.catalog.provider(&canary.provider).is_none()
            || !snap.providers.contains_key(&canary.provider)
        {
            crate::metrics::record_hint_canary_skipped("provider_unconfigured");
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        if !snap.providers.contains_key(LOCAL_PROVIDER) {
            crate::metrics::record_hint_canary_skipped("fallback_unconfigured");
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        if self.scheduler.is_open(&canary.provider) {
            crate::metrics::record_hint_canary_skipped("provider_unhealthy");
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        let Some(provider) = snap.providers.get(&canary.provider) else {
            crate::metrics::record_hint_canary_skipped("provider_unconfigured");
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        };
        let Some(catalog_entry) = snap.catalog.provider(&canary.provider) else {
            crate::metrics::record_hint_canary_skipped("provider_unconfigured");
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        };
        let ground_truth = catalog_entry.ground_truth;
        let model_override = routed_provider_model(catalog_entry, &request.model);
        crate::metrics::record_hint_canary_attempt(&canary.provider);
        let started = Instant::now();
        let result = dispatch_complete(
            &canary.provider,
            provider,
            request,
            model_override.as_deref(),
            AttemptOptions {
                budget: Some(canary.timeout),
                slot_wait: None,
            },
        )
        .await;
        let attempt = attempt_of(
            &canary.provider,
            PATH_PINNED,
            model_override.as_deref(),
            started,
            &result,
        );
        let failure_reason = match result {
            Ok(upstream) => {
                let mut response = upstream.response;
                let blank = !ground_truth
                    && matches!(
                        crate::empty::completion_reason(&response),
                        Some(crate::empty::EmptyReason::Blank)
                    )
                    && crate::empty::every_choice_blank(&response);
                if !blank {
                    self.scheduler.record_success(&canary.provider);
                    crate::metrics::record_hint_canary_served(&canary.provider, false);
                    record_hint_canary_latency(&attempt);
                    response.served_provider = Some(canary.provider.clone());
                    return CompletionOutcome {
                        response: Ok(response),
                        attempts: vec![attempt],
                        served_hop: None,
                    };
                }
                "upstream_empty_response"
            }
            Err(error) => {
                if !canary_should_fallback(&error) {
                    let refusal = if let UpstreamError::BadRequest { message, .. } = &error {
                        Refusal::openai(
                            StatusCode::BAD_REQUEST,
                            message.clone(),
                            "invalid_request_error",
                        )
                    } else {
                        let status = refusal_status(&error);
                        paced(
                            Refusal::detail(
                                status,
                                format!(
                                    "Canary provider '{}' failed: {}",
                                    canary.provider,
                                    error.describe()
                                ),
                                error.classification(),
                            ),
                            &error,
                        )
                    };
                    self.record_failure(&canary.provider);
                    record_hint_canary_latency(&attempt);
                    return CompletionOutcome {
                        response: Err(refusal),
                        attempts: vec![attempt],
                        served_hop: None,
                    };
                }
                error.classification()
            }
        };
        self.record_failure(&canary.provider);
        crate::metrics::record_hint_canary_error(&canary.provider, failure_reason);
        record_hint_canary_latency(&attempt);
        let mut fallback_outcome = self
            .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
            .await;
        let fallback_to = match &fallback_outcome.response {
            Ok(response) => response
                .served_provider
                .clone()
                .unwrap_or_else(|| LOCAL_PROVIDER.to_owned()),
            Err(_) => LOCAL_PROVIDER.to_owned(),
        };
        crate::metrics::record_hint_canary_fallback(&canary.provider, &fallback_to);
        for fallback_attempt in &fallback_outcome.attempts {
            crate::metrics::record_hint_canary_attempt(&fallback_attempt.provider);
            record_hint_canary_latency(fallback_attempt);
            canary_record_error(fallback_attempt);
        }
        if fallback_outcome.response.is_ok()
            && let Some(served) = fallback_outcome.attempts.last()
        {
            crate::metrics::record_hint_canary_served(&served.provider, true);
        }
        let mut attempts = Vec::with_capacity(fallback_outcome.attempts.len() + 1);
        attempts.push(attempt);
        attempts.extend(fallback_outcome.attempts);
        fallback_outcome.attempts = attempts;
        fallback_outcome
    }

    /// Serve one non-streaming completion through a Laya-selected small route.
    ///
    /// `route` is `None` unless the gate decided `route_small`; a missing route delegates to the
    /// normal dispatch unchanged. A policy route or the caller's `X-Provider` pin wins over the
    /// small route. Otherwise the request dispatches to `route.provider` under `route.timeout`;
    /// on a timeout, 5xx, connect/transport failure, slot shed or blank answer the failed attempt
    /// stays in `attempts` ahead of the normal-route attempts, exactly as the hint canary does.
    pub async fn complete_with_laya_route(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        access: DispatchAccess,
        tenant_id: Option<&str>,
        route: Option<&LayaSmallRoute>,
    ) -> CompletionOutcome {
        let Some(route) = route else {
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        };
        if policy.is_some()
            || x_provider
                .map(str::trim)
                .is_some_and(|name| !name.is_empty())
        {
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        if let Err(refusal) = check_model_access(&request.model, access) {
            return CompletionOutcome {
                response: Err(refusal),
                attempts: Vec::new(),
                served_hop: None,
            };
        }
        let snap = self.snapshot();
        let Some(catalog_entry) = snap.catalog.provider(&route.provider) else {
            tracing::debug!(
                provider = %route.provider,
                "laya small provider unconfigured; using normal route"
            );
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        };
        if !snap.providers.contains_key(&route.provider) {
            tracing::debug!(
                provider = %route.provider,
                "laya small provider unconfigured; using normal route"
            );
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        if self.scheduler.is_open(&route.provider) {
            tracing::debug!(
                provider = %route.provider,
                "laya small provider breaker open; using normal route"
            );
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        let Some(provider) = snap.providers.get(&route.provider) else {
            return self
                .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        };
        let ground_truth = catalog_entry.ground_truth;
        let model_override = routed_provider_model(catalog_entry, &request.model);
        let started = Instant::now();
        let result = dispatch_complete(
            &route.provider,
            provider,
            request,
            model_override.as_deref(),
            AttemptOptions {
                budget: Some(route.timeout),
                slot_wait: None,
            },
        )
        .await;
        let attempt = attempt_of(
            &route.provider,
            PATH_ROUTED,
            model_override.as_deref(),
            started,
            &result,
        );
        let failure_reason = match result {
            Ok(upstream) => {
                let mut response = upstream.response;
                let blank = !ground_truth
                    && matches!(
                        crate::empty::completion_reason(&response),
                        Some(crate::empty::EmptyReason::Blank)
                    )
                    && crate::empty::every_choice_blank(&response);
                if !blank {
                    self.scheduler.record_success(&route.provider);
                    response.served_provider = Some(route.provider.clone());
                    return CompletionOutcome {
                        response: Ok(response),
                        attempts: vec![attempt],
                        served_hop: None,
                    };
                }
                "upstream_empty_response"
            }
            Err(error) => {
                if !canary_should_fallback(&error) {
                    let refusal = if let UpstreamError::BadRequest { message, .. } = &error {
                        Refusal::openai(
                            StatusCode::BAD_REQUEST,
                            message.clone(),
                            "invalid_request_error",
                        )
                    } else {
                        let status = refusal_status(&error);
                        paced(
                            Refusal::detail(
                                status,
                                format!(
                                    "Laya small provider '{}' failed: {}",
                                    route.provider,
                                    error.describe()
                                ),
                                error.classification(),
                            ),
                            &error,
                        )
                    };
                    self.record_failure(&route.provider);
                    return CompletionOutcome {
                        response: Err(refusal),
                        attempts: vec![attempt],
                        served_hop: None,
                    };
                }
                error.classification()
            }
        };
        self.record_failure(&route.provider);
        tracing::debug!(
            provider = %route.provider,
            reason = failure_reason,
            "laya small route failed; using normal route"
        );
        let mut fallback_outcome = self
            .complete_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
            .await;
        let mut attempts = Vec::with_capacity(fallback_outcome.attempts.len() + 1);
        attempts.push(attempt);
        attempts.extend(fallback_outcome.attempts);
        fallback_outcome.attempts = attempts;
        fallback_outcome
    }

    /// Whether this request may be served by a commercial provider that no paid tier names, so its
    /// model name alone does not say it spends money.
    pub fn names_commercial_provider(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
    ) -> bool {
        let catalog = self.catalog();
        if let Some(hops) = policy {
            return hops.iter().any(|hop| {
                let target = &hop.hop.target;
                target.kind != "byo" && is_commercial(&catalog, &target.provider)
            });
        }
        named_provider(&catalog, request, x_provider)
            .is_some_and(|provider| is_commercial(&catalog, provider))
    }

    /// The attempt under way at `dialled` for policy hop `hop`, or before dispatch the one the
    /// request starts with, for a call that ends before dispatch reports one. `None` when no single
    /// provider is named.
    pub(crate) fn pending_attempt(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        dialled: Option<&str>,
        hop: Option<i16>,
        latency: Duration,
    ) -> Option<ProviderAttempt> {
        let identity = |hop: &ResolvedHop| {
            let target = &hop.hop.target;
            match byo_credential(hop) {
                Some(id) => format!("byo:{id}"),
                None => target.provider.clone(),
            }
        };
        let hop = policy.and_then(|hops| match hop {
            Some(index) => hops.iter().find(|hop| hop.index == index),
            None => hops.first(),
        });
        let provider = match (dialled, hop) {
            (Some(name), _) => name.to_owned(),
            (None, Some(hop)) => identity(hop),
            (None, None) => named_provider(&self.catalog(), request, x_provider)?.to_owned(),
        };
        Some(ProviderAttempt {
            provider,
            path: match (hop.is_some(), request.stream) {
                (true, false) => PATH_ROUTED,
                (true, true) => PATH_ROUTED_STREAM,
                (false, false) => PATH_PINNED,
                (false, true) => PATH_PINNED_STREAM,
            },
            model_override: None,
            latency,
            outcome: OUTCOME_ABORTED,
            usage: None,
            failure: None,
            bodies: None,
            credential_id: hop.and_then(byo_credential),
            hop_index: hop.map(|hop| hop.index),
            hop_reason: hop.map(hop_reason),
            served_model: None,
            provider_request_id: None,
            chargeable: false,
            generated_chars: 0,
        })
    }

    /// Check a non-streaming or streaming request against the large/deepseek gate WITHOUT
    /// dialling any provider. The handler runs this before budget/admission so a refused request
    /// leaves no provider attempt and no ledger row.
    pub fn preflight_access(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        access: DispatchAccess,
    ) -> Result<(), Refusal> {
        check_model_access(&request.model, access)?;
        if let Some(hops) = policy {
            return check_policy_access(&self.catalog(), hops, &request.model, access);
        }
        let snap = self.snapshot();
        if let Some(name) = x_provider.map(str::trim).filter(|name| !name.is_empty()) {
            if snap.catalog.provider(name).is_some() {
                check_provider_access(&snap.catalog, name, &request.model, access)?;
            }
            return Ok(());
        }
        if router_picks(&request.model) || request.model == LOCAL_MODEL {
            return Ok(());
        }
        if let Some(owner) = snap.catalog.alias_owner(&request.model) {
            check_provider_access(&snap.catalog, owner, &request.model, access)?;
        } else if let Some(owner) = snap.catalog.model_id_owner(&request.model) {
            check_provider_access(&snap.catalog, owner, &request.model, access)?;
        }
        Ok(())
    }

    /// Source-compatible wrapper: the route hint is record-only since #2842, so any supplied
    /// alias is deliberately ignored and selection is identical to [`Self::complete`].
    pub async fn complete_hinted(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        _hinted_alias: Option<&str>,
    ) -> CompletionOutcome {
        self.complete(request, x_provider, policy).await
    }

    /// Serve one streamed completion. Dispatch is `complete`'s; the one difference is that a
    /// provider counts as serving only after its first chunk arrives, which is also the
    /// failover boundary.
    pub async fn stream(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
    ) -> StreamOutcome {
        self.stream_with_access_for_tenant(
            request,
            x_provider,
            policy,
            DispatchAccess::default(),
            None,
        )
        .await
    }

    /// Serve one streamed completion carrying the caller's verified dispatch access.
    pub async fn stream_with_access(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        access: DispatchAccess,
    ) -> StreamOutcome {
        self.stream_with_access_for_tenant(request, x_provider, policy, access, None)
            .await
    }

    /// `stream_with_access`, with the effective tenant so BYO policy hops can resolve their
    /// credential.
    pub async fn stream_with_access_for_tenant(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        access: DispatchAccess,
        tenant_id: Option<&str>,
    ) -> StreamOutcome {
        let snap = self.snapshot();
        if let Some(hops) = policy {
            return self
                .stream_policy(&snap, hops, request, access, tenant_id)
                .await;
        }
        if let Err(refusal) = check_model_access(&request.model, access) {
            return StreamOutcome {
                stream: Err(refusal),
                attempts: Vec::new(),
                served_hop: None,
            };
        }
        match self.route(&snap, request, x_provider, access) {
            Route::Pinned {
                provider,
                model_override,
            } => {
                let small_model = model_override.as_deref();
                match self.small_overflow(&snap, request, x_provider, &provider) {
                    Some((medium, medium_model)) => {
                        let medium = (medium.as_str(), medium_model.as_deref());
                        self.stream_small(&snap, &provider, small_model, medium, request, access)
                            .await
                    }
                    None => {
                        self.stream_pinned(&snap, &provider, small_model, request, access)
                            .await
                    }
                }
            }
            Route::Chain(chain) => self.stream_chain(&snap, &chain, request, access).await,
            Route::Refused(refusal) => StreamOutcome {
                stream: Err(refusal),
                attempts: Vec::new(),
                served_hop: None,
            },
        }
    }

    /// The streaming twin of [`Self::complete_with_laya_route`]. A `None` route, a policy route,
    /// a caller pin, an unconfigured provider or an open breaker delegates unchanged; a failed
    /// small-route open keeps its failed attempt ahead of the normal-route attempts.
    pub async fn stream_with_laya_route(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        access: DispatchAccess,
        tenant_id: Option<&str>,
        route: Option<&LayaSmallRoute>,
    ) -> StreamOutcome {
        let Some(route) = route else {
            return self
                .stream_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        };
        if policy.is_some()
            || x_provider
                .map(str::trim)
                .is_some_and(|name| !name.is_empty())
        {
            return self
                .stream_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        if let Err(refusal) = check_model_access(&request.model, access) {
            return StreamOutcome {
                stream: Err(refusal),
                attempts: Vec::new(),
                served_hop: None,
            };
        }
        let snap = self.snapshot();
        let Some(catalog_entry) = snap.catalog.provider(&route.provider) else {
            tracing::debug!(
                provider = %route.provider,
                "laya small provider unconfigured; using normal route"
            );
            return self
                .stream_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        };
        if !snap.providers.contains_key(&route.provider) {
            tracing::debug!(
                provider = %route.provider,
                "laya small provider unconfigured; using normal route"
            );
            return self
                .stream_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        if self.scheduler.is_open(&route.provider) {
            tracing::debug!(
                provider = %route.provider,
                "laya small provider breaker open; using normal route"
            );
            return self
                .stream_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        }
        let Some(provider) = snap.providers.get(&route.provider) else {
            return self
                .stream_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                .await;
        };
        let model_override = routed_provider_model(catalog_entry, &request.model);
        let started = Instant::now();
        let result = open_stream(
            provider,
            &route.provider,
            model_override.as_deref(),
            request,
            AttemptOptions {
                budget: Some(route.timeout),
                slot_wait: None,
            },
        )
        .await;
        let attempt = attempt_of_stream(
            &route.provider,
            PATH_ROUTED_STREAM,
            model_override.as_deref(),
            started,
            result.as_ref().err(),
        );
        match result {
            Ok(served) => {
                self.scheduler.record_success(&route.provider);
                StreamOutcome {
                    stream: Ok(served),
                    attempts: vec![attempt],
                    served_hop: None,
                }
            }
            Err(error) => {
                self.record_failure(&route.provider);
                tracing::debug!(
                    provider = %route.provider,
                    reason = error.classification(),
                    "laya small stream failed; using normal route"
                );
                let mut fallback_outcome = self
                    .stream_with_access_for_tenant(request, x_provider, policy, access, tenant_id)
                    .await;
                let mut attempts = Vec::with_capacity(fallback_outcome.attempts.len() + 1);
                attempts.push(attempt);
                attempts.extend(fallback_outcome.attempts);
                fallback_outcome.attempts = attempts;
                fallback_outcome
            }
        }
    }

    /// Source-compatible wrapper: the route hint is record-only since #2842 (see
    /// [`Self::complete_hinted`]).
    pub async fn stream_hinted(
        &self,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        policy: Option<&[ResolvedHop]>,
        _hinted_alias: Option<&str>,
    ) -> StreamOutcome {
        self.stream(request, x_provider, policy).await
    }

    /// Where a `small` request goes when the small host cannot answer it: the free `medium`
    /// provider, as `(provider, upstream model)`.
    ///
    /// `None` keeps the ordinary pinned dispatch: a caller that pinned a provider asked for that
    /// provider, a catalog may forbid failover for the name, and a paid `medium` must never be
    /// spent on a request that asked for the free tier.
    fn small_overflow(
        &self,
        snap: &CatalogSnapshot,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        small: &str,
    ) -> Option<(String, Option<String>)> {
        let pinned = x_provider.is_some_and(|name| !name.trim().is_empty());
        let forbidden = snap
            .catalog
            .no_failover_aliases
            .iter()
            .any(|alias| alias == SMALL_MODEL);
        if pinned || forbidden || request.model != SMALL_MODEL {
            return None;
        }
        let owner = snap.catalog.alias_owner(MEDIUM_MODEL)?;
        let entry = snap.catalog.provider(owner)?;
        if owner == small || entry.is_paid() || !snap.providers.contains_key(owner) {
            return None;
        }
        Some((
            owner.to_owned(),
            entry.model_aliases.get(MEDIUM_MODEL).cloned(),
        ))
    }

    /// Why the small host should not be asked at all, or `None` when it should be tried.
    fn small_skip_reason(
        &self,
        snap: &CatalogSnapshot,
        request: &ChatCompletionRequest,
        small: &str,
    ) -> Option<&'static str> {
        if self.scheduler.is_open(small) {
            return Some("breaker_open");
        }
        snap.catalog
            .provider(small)
            .and_then(|entry| entry.capabilities.as_ref())
            .and_then(|capabilities| crate::scheduler::unfit_reason(capabilities, request))
    }

    /// Count a failed attempt at `name` towards its breaker, unless the time of its paid call ended
    /// it: that is the router's own limit and says nothing about the provider.
    fn record_failure(&self, name: &str) {
        if provider::progress::time_left() != Some(Duration::ZERO) {
            self.scheduler.record_failure(name);
        }
    }

    /// Book what a failed small attempt says about the host. A full slot is the normal state of a
    /// serial engine and a 400 is about the request, so neither opens the breaker.
    fn record_small_failure(&self, small: &str, error: &UpstreamError) {
        if !matches!(
            error,
            UpstreamError::QueueRejected { .. } | UpstreamError::BadRequest { .. }
        ) {
            self.record_failure(small);
        }
    }

    /// `small`, tried once on its own host without queueing, then answered by `medium`.
    async fn complete_small(
        &self,
        snap: &CatalogSnapshot,
        small: &str,
        small_model: Option<&str>,
        medium: (&str, Option<&str>),
        request: &ChatCompletionRequest,
        access: DispatchAccess,
    ) -> CompletionOutcome {
        let mut attempts = Vec::new();
        let reason = match (
            self.small_skip_reason(snap, request, small),
            snap.providers.get(small),
        ) {
            (Some(reason), _) => reason,
            (None, None) => "unconfigured",
            (None, Some(provider)) => {
                let started = Instant::now();
                let options = AttemptOptions {
                    budget: None,
                    slot_wait: Some(Duration::ZERO),
                };
                let result =
                    dispatch_complete(small, provider, request, small_model, options).await;
                attempts.push(attempt_of(
                    small,
                    PATH_ROUTED,
                    small_model,
                    started,
                    &result,
                ));
                match result {
                    Ok(upstream) => {
                        self.scheduler.record_success(small);
                        let mut response = upstream.response;
                        if !crate::empty::every_choice_blank(&response) {
                            response.served_provider = Some(small.to_owned());
                            return CompletionOutcome {
                                response: Ok(response),
                                attempts,
                                served_hop: None,
                            };
                        }
                        "upstream_empty_response"
                    }
                    Err(error) => {
                        self.record_small_failure(small, &error);
                        error.classification()
                    }
                }
            }
        };
        tracing::info!(provider = small, reason, "small request answered by medium");
        let mut outcome = self
            .complete_pinned(snap, medium.0, medium.1, request, access)
            .await;
        attempts.append(&mut outcome.attempts);
        outcome.attempts = attempts;
        outcome
    }

    /// The streaming twin of [`Self::complete_small`]; the first chunk is the failover boundary.
    async fn stream_small(
        &self,
        snap: &CatalogSnapshot,
        small: &str,
        small_model: Option<&str>,
        medium: (&str, Option<&str>),
        request: &ChatCompletionRequest,
        access: DispatchAccess,
    ) -> StreamOutcome {
        let mut attempts = Vec::new();
        let reason = match (
            self.small_skip_reason(snap, request, small),
            snap.providers.get(small),
        ) {
            (Some(reason), _) => reason,
            (None, None) => "unconfigured",
            (None, Some(provider)) => {
                let started = Instant::now();
                let options = AttemptOptions {
                    budget: None,
                    slot_wait: Some(Duration::ZERO),
                };
                let result = open_stream(provider, small, small_model, request, options).await;
                attempts.push(attempt_of_stream(
                    small,
                    PATH_ROUTED_STREAM,
                    small_model,
                    started,
                    result.as_ref().err(),
                ));
                match result {
                    Ok(served) => {
                        self.scheduler.record_success(small);
                        return StreamOutcome {
                            stream: Ok(served),
                            attempts,
                            served_hop: None,
                        };
                    }
                    Err(error) => {
                        self.record_small_failure(small, &error);
                        error.classification()
                    }
                }
            }
        };
        tracing::info!(provider = small, reason, "small stream answered by medium");
        let mut outcome = self
            .stream_pinned(snap, medium.0, medium.1, request, access)
            .await;
        attempts.append(&mut outcome.attempts);
        outcome.attempts = attempts;
        outcome
    }

    async fn stream_pinned(
        &self,
        snap: &CatalogSnapshot,
        name: &str,
        model_override: Option<&str>,
        request: &ChatCompletionRequest,
        access: DispatchAccess,
    ) -> StreamOutcome {
        let mut attempts = Vec::new();
        if let Err(refusal) = check_provider_access(&snap.catalog, name, &request.model, access) {
            return StreamOutcome {
                stream: Err(refusal),
                attempts,
                served_hop: None,
            };
        }
        let Some(provider) = snap.providers.get(name) else {
            return StreamOutcome {
                stream: Err(Refusal::detail(
                    StatusCode::BAD_REQUEST,
                    format!("Unknown provider: {name}"),
                    "unknown_provider",
                )),
                attempts,
                served_hop: None,
            };
        };
        let started = Instant::now();
        let result = open_stream(
            provider,
            name,
            model_override,
            request,
            AttemptOptions::default(),
        )
        .await;
        attempts.push(attempt_of_stream(
            name,
            PATH_PINNED_STREAM,
            model_override,
            started,
            result.as_ref().err(),
        ));
        let stream = match result {
            Ok(served) => Ok(served),
            Err(error) => {
                if let UpstreamError::BadRequest { message, .. } = &error {
                    return StreamOutcome {
                        stream: Err(Refusal::openai(
                            StatusCode::BAD_REQUEST,
                            message.clone(),
                            "invalid_request_error",
                        )),
                        attempts,
                        served_hop: None,
                    };
                }
                let status = refusal_status(&error);
                Err(paced(
                    Refusal::detail(
                        status,
                        format!("Pinned provider '{name}' failed: {}", error.describe()),
                        error.classification(),
                    ),
                    &error,
                ))
            }
        };
        StreamOutcome {
            stream,
            attempts,
            served_hop: None,
        }
    }

    async fn stream_chain(
        &self,
        snap: &CatalogSnapshot,
        chain: &[String],
        request: &ChatCompletionRequest,
        access: DispatchAccess,
    ) -> StreamOutcome {
        let mut attempts = Vec::new();
        let mut last: Option<UpstreamError> = None;
        let clock = ChainClock::new(self.chain_deadline, self.chain_min_hop);
        let mut attempted: Vec<String> = Vec::new();
        for (index, name) in chain.iter().enumerate() {
            if !provider_dispatch_allowed(&snap.catalog, name, &request.model, access) {
                continue;
            }
            let Some(provider) = snap.providers.get(name) else {
                continue;
            };
            let remaining = clock.remaining();
            if let Some(remaining) = remaining
                && remaining < clock.min_hop
            {
                let skipped: Vec<String> = chain[index..].to_vec();
                return StreamOutcome {
                    stream: Err(clock.exceeded(remaining, &attempted, &skipped, last.as_ref())),
                    attempts,
                    served_hop: None,
                };
            }
            let hops_after = chain[index + 1..]
                .iter()
                .filter(|later| snap.providers.contains_key(*later))
                .count();
            let budget = remaining.map(|remaining| clock.hop_budget(remaining, hops_after));
            let saturated = provider.available_slots() == Some(0);
            let fast_shed = saturated
                && chain
                    .iter()
                    .skip(index + 1)
                    .any(|later| provider_has_capacity(snap, later));
            let options = AttemptOptions {
                budget,
                slot_wait: fast_shed.then_some(Duration::ZERO),
            };
            let model_override = snap
                .catalog
                .provider(name)
                .and_then(|entry| entry.model_aliases.get(&request.model))
                .map(String::as_str);
            attempted.push(name.clone());
            let started = Instant::now();
            let result = open_stream(provider, name, model_override, request, options).await;
            attempts.push(attempt_of_stream(
                name,
                PATH_ROUTED_STREAM,
                model_override,
                started,
                result.as_ref().err(),
            ));
            match result {
                Ok(served) => {
                    self.scheduler.record_success(name);
                    return StreamOutcome {
                        stream: Ok(served),
                        attempts,
                        served_hop: None,
                    };
                }
                Err(error) => {
                    self.record_failure(name);
                    last = Some(error);
                }
            }
        }
        StreamOutcome {
            stream: Err(exhausted(last)),
            attempts,
            served_hop: None,
        }
    }

    async fn resolve_policy_hop(
        &self,
        snap: &CatalogSnapshot,
        hop: &ResolvedHop,
        tenant_id: Option<&str>,
    ) -> Result<Option<(Arc<dyn Provider>, String, Option<Uuid>)>, UpstreamError> {
        let target = &hop.hop.target;
        if target.kind == "byo" {
            let Some(credential_id) = target.credential_id else {
                return Err(UpstreamError::Transport {
                    provider: "byo".to_owned(),
                    message: "BYO hop is missing credential_id".to_owned(),
                });
            };
            let identity = format!("byo:{credential_id}");
            let Some(tenant) = tenant_id else {
                return Err(UpstreamError::Transport {
                    provider: identity,
                    message: "BYO hop requires a tenant context".to_owned(),
                });
            };
            let Some(store) = &self.tenant_providers else {
                return Err(UpstreamError::Transport {
                    provider: identity,
                    message: "tenant provider store is not configured".to_owned(),
                });
            };
            match store.resolve(tenant, credential_id).await {
                Ok(provider) => Ok(Some((provider, identity, Some(credential_id)))),
                Err(error) => Err(UpstreamError::Transport {
                    provider: identity,
                    message: error.to_string(),
                }),
            }
        } else {
            Ok(snap
                .providers
                .get(&target.provider)
                .cloned()
                .map(|provider| (provider, target.provider.clone(), None)))
        }
    }

    async fn stream_policy(
        &self,
        snap: &CatalogSnapshot,
        hops: &[ResolvedHop],
        request: &ChatCompletionRequest,
        access: DispatchAccess,
        tenant_id: Option<&str>,
    ) -> StreamOutcome {
        let mut attempts = Vec::new();
        if let Err(refusal) = check_policy_access(&snap.catalog, hops, &request.model, access) {
            return StreamOutcome {
                stream: Err(refusal),
                attempts,
                served_hop: None,
            };
        }
        let mut last: Option<UpstreamError> = None;
        let clock = ChainClock::new(self.chain_deadline, self.chain_min_hop);
        let mut attempted: Vec<String> = Vec::new();
        let later_reachable = |later: &ResolvedHop| {
            later.hop.target.kind == "byo"
                || snap.providers.contains_key(&later.hop.target.provider)
        };
        for (index, hop) in hops.iter().enumerate() {
            let resolved = match self.resolve_policy_hop(snap, hop, tenant_id).await {
                Ok(value) => value,
                Err(error) => {
                    last = Some(error);
                    if !hop.hop.failover_on_error {
                        break;
                    }
                    continue;
                }
            };
            let Some((provider, attempt_name, credential_id)) = resolved else {
                continue;
            };
            let remaining = clock.remaining();
            if let Some(remaining) = remaining
                && remaining < clock.min_hop
            {
                let skipped: Vec<String> = hops[index..]
                    .iter()
                    .map(|hop| hop.hop.target.provider.clone())
                    .collect();
                return StreamOutcome {
                    stream: Err(clock.exceeded(remaining, &attempted, &skipped, last.as_ref())),
                    attempts,
                    served_hop: None,
                };
            }
            let hops_after = hops[index + 1..]
                .iter()
                .filter(|later| later_reachable(later))
                .count();
            let budget = remaining.map(|remaining| clock.hop_budget(remaining, hops_after));
            let saturated = credential_id.is_none() && provider.available_slots() == Some(0);
            let fast_shed = saturated
                && hop.hop.failover_on_error
                && hops.iter().skip(index + 1).any(|later| {
                    later.hop.target.kind == "byo"
                        || provider_has_capacity(snap, &later.hop.target.provider)
                });
            let options = AttemptOptions {
                budget,
                slot_wait: fast_shed.then_some(Duration::ZERO),
            };
            let model_override = Some(hop.hop.model.as_str());
            attempted.push(attempt_name.clone());
            let started = Instant::now();
            provider::progress::at_hop(hop.index);
            let result =
                open_stream(&provider, &attempt_name, model_override, request, options).await;
            attempts.push(attempt_of_stream(
                &attempt_name,
                PATH_ROUTED_STREAM,
                model_override,
                started,
                result.as_ref().err(),
            ));
            if let Some(attempt) = attempts.last_mut() {
                attempt.credential_id = credential_id;
                attempt.hop_index = Some(hop.index);
                attempt.hop_reason = Some(hop_reason(hop));
                provider::progress::attribute(attempt);
            }
            match result {
                Ok(served) => {
                    return StreamOutcome {
                        stream: Ok(served),
                        attempts,
                        served_hop: Some(ServedHop {
                            index: hop.index,
                            reason: hop_reason(hop),
                            key_owner: key_owner(&hop.hop.target.kind),
                            credential_id,
                        }),
                    };
                }
                Err(error) => {
                    let failover = hop.hop.failover_on_error;
                    last = Some(error);
                    if !failover {
                        break;
                    }
                }
            }
        }
        StreamOutcome {
            stream: Err(exhausted(last)),
            attempts,
            served_hop: None,
        }
    }

    /// Whether a provider is BUILT and has a free execution slot right now.
    ///
    /// An unknown name answers `false`, not `true`: selection reads this before preferring a
    /// hinted hop, and a hop naming a provider this process never built (a disabled catalog
    /// entry, a stale policy) must leave the route exactly as it is today — dispatch skips an
    /// unknown hop, so "true" would turn a valid request into an empty chain.
    pub fn provider_has_capacity(&self, name: &str) -> bool {
        let snap = self.snapshot();
        provider_has_capacity(&snap, name)
    }

    /// The declared context window (tokens) of a provider in the active catalog, when its
    /// catalog entry states one. A provider absent from the catalog or without a declared
    /// window answers `None`: the Laya gate then makes no context-fit ruling for it.
    pub fn provider_context_window(&self, name: &str) -> Option<u32> {
        let snap = self.snapshot();
        snap.catalog
            .provider(name)?
            .capabilities
            .as_ref()?
            .context_window
    }

    /// The dispatch decision: explicit `X-Provider` pin, alias auto-pin, model-id auto-pin, or
    /// the default chain. The route hint is record-only since #2842 and never influences this.
    fn route(
        &self,
        snap: &CatalogSnapshot,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
        access: DispatchAccess,
    ) -> Route {
        if let Err(refusal) = check_model_access(&request.model, access) {
            return Route::Refused(refusal);
        }
        if let Some(name) = x_provider.map(str::trim).filter(|name| !name.is_empty()) {
            let Some(entry) = snap.catalog.provider(name) else {
                return Route::Refused(Refusal::detail(
                    StatusCode::BAD_REQUEST,
                    format!("Unknown provider: {name}"),
                    "unknown_provider",
                ));
            };
            if let Err(refusal) = check_provider_access(&snap.catalog, name, &request.model, access)
            {
                return Route::Refused(refusal);
            }
            // A pinned dispatch forwards the caller's model verbatim unless it is one of this
            // provider's registered aliases. A router-pick sentinel is the local-llm default.
            let model_override = if router_picks(&request.model) {
                Some(LOCAL_MODEL.to_owned())
            } else {
                entry
                    .model_aliases
                    .get(&request.model)
                    .cloned()
                    .or_else(|| Some(request.model.clone()).filter(|model| !model.is_empty()))
            };
            return Route::Pinned {
                provider: name.to_owned(),
                model_override,
            };
        }

        // The router-pick sentinels and `local-llm` pin pgx-local whenever that provider is
        // configured, independent of the catalog aliases and of `default_chain`, so local traffic
        // can never be answered or failed over to deepseek. Without a pgx-local (synthetic test
        // catalogs) the normal alias/model-id path below still cannot reach deepseek: the
        // provider gate rejects deepseek for any model other than `large`.
        if (router_picks(&request.model) || request.model == LOCAL_MODEL)
            && snap.catalog.provider(LOCAL_PROVIDER).is_some()
            && snap.providers.contains_key(LOCAL_PROVIDER)
        {
            return Route::Pinned {
                provider: LOCAL_PROVIDER.to_owned(),
                model_override: Some(LOCAL_MODEL.to_owned()),
            };
        }

        if let Some(owner) = snap.catalog.alias_owner(&request.model) {
            if let Err(refusal) =
                check_provider_access(&snap.catalog, owner, &request.model, access)
            {
                return Route::Refused(refusal);
            }
            let entry = snap
                .catalog
                .provider(owner)
                .expect("an alias owner is an enabled provider");
            return Route::Pinned {
                provider: owner.to_owned(),
                model_override: entry.model_aliases.get(&request.model).cloned(),
            };
        }

        // A model id exactly one enabled provider serves is that provider's answer: pin it, so a
        // request for one model can never be answered by another provider's model.
        if let Some(owner) = snap.catalog.model_id_owner(&request.model) {
            if let Err(refusal) =
                check_provider_access(&snap.catalog, owner, &request.model, access)
            {
                return Route::Refused(refusal);
            }
            return Route::Pinned {
                provider: owner.to_owned(),
                model_override: Some(request.model.clone()),
            };
        }

        // A logical routing alias is resolved by the capability scheduler over every enabled
        // provider; it is never auto-pinned to one owner.
        if let Some(alias) = snap.catalog.routing_aliases.get(&request.model) {
            let pool: Vec<String> = snap
                .catalog
                .enabled()
                .map(|entry| entry.name.clone())
                .filter(|name| {
                    provider_dispatch_allowed(&snap.catalog, name, &request.model, access)
                })
                .collect();
            if pool.is_empty() {
                return Route::Refused(Refusal::detail(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "No providers available for this request",
                    "chain_empty",
                ));
            }
            let selection =
                self.scheduler
                    .select(&snap.catalog, &snap.providers, request, &pool, Some(alias));
            return self.scheduled_route(selection, false);
        }

        // A catalog alias nothing enabled can serve must not fall through to a different model.
        // A shared alias is the documented exception: two or more enabled providers declare it,
        // so it has no single owner and rides `default_chain` (catalog.rs § shared_aliases).
        if snap.catalog.any_provider_declares(&request.model)
            && !snap.catalog.is_shared_alias(&request.model)
        {
            return Route::Refused(Refusal::detail(
                StatusCode::SERVICE_UNAVAILABLE,
                format!(
                    "Model '{}' is a catalog alias no enabled provider can serve",
                    request.model
                ),
                "steering_alias_unavailable",
            ));
        }

        // A name nothing in the catalog declares is not a request for "whichever provider is
        // first": answering a name the catalog does not declare with the local model is the silent
        // substitution this refusal exists to prevent (measured 2026-11-19: 81 such calls, HTTP 200). The
        // router-pick sentinels are the documented "you choose" spellings, and a shared alias
        // rides the chain by design.
        if !router_picks(&request.model)
            && !snap.catalog.is_shared_alias(&request.model)
            && !snap.catalog.any_provider_serves_model(&request.model)
        {
            return Route::Refused(Refusal::detail(
                StatusCode::NOT_FOUND,
                format!(
                    "Unknown model: '{}'. No provider declares that alias; send a declared alias, \
                     an X-Provider header, or omit the model for the default chain.",
                    request.model
                ),
                "unknown_model",
            ));
        }

        let pool: Vec<String> = snap
            .catalog
            .default_chain
            .iter()
            .filter(|name| snap.providers.contains_key(*name))
            .filter(|name| provider_dispatch_allowed(&snap.catalog, name, &request.model, access))
            .cloned()
            .collect();
        if pool.is_empty() {
            return Route::Refused(Refusal::detail(
                StatusCode::SERVICE_UNAVAILABLE,
                "No providers available for this request",
                "chain_empty",
            ));
        }
        let selection = self
            .scheduler
            .select(&snap.catalog, &snap.providers, request, &pool, None);
        self.scheduled_route(selection, false)
    }

    /// Turn a scheduler selection into a chain route or a capability refusal, and count it.
    fn scheduled_route(&self, selection: crate::scheduler::Selection, pool_empty: bool) -> Route {
        for (_, reason) in &selection.excluded {
            crate::metrics::record_scheduler_excluded(reason);
        }
        if selection.chain.is_empty() {
            crate::metrics::record_scheduler_selection("no_capable_provider");
            return Route::Refused(Refusal::detail(
                StatusCode::SERVICE_UNAVAILABLE,
                if pool_empty {
                    "No providers available for this request"
                } else {
                    "No configured provider declares the capabilities this request requires"
                },
                if pool_empty {
                    "chain_empty"
                } else {
                    "no_capable_provider"
                },
            ));
        }
        crate::metrics::record_scheduler_selection("selected");
        Route::Chain(selection.chain)
    }

    async fn complete_pinned(
        &self,
        snap: &CatalogSnapshot,
        name: &str,
        model_override: Option<&str>,
        request: &ChatCompletionRequest,
        access: DispatchAccess,
    ) -> CompletionOutcome {
        let mut attempts = Vec::new();
        if let Err(refusal) = check_provider_access(&snap.catalog, name, &request.model, access) {
            return CompletionOutcome {
                response: Err(refusal),
                attempts,
                served_hop: None,
            };
        }
        let Some(provider) = snap.providers.get(name) else {
            // `route` only pins an enabled provider; this is unreachable, but the refusal is the
            // same one the caller would have received for an unknown name.
            return CompletionOutcome {
                response: Err(Refusal::detail(
                    StatusCode::BAD_REQUEST,
                    format!("Unknown provider: {name}"),
                    "unknown_provider",
                )),
                attempts,
                served_hop: None,
            };
        };
        let ground_truth = snap
            .catalog
            .provider(name)
            .is_some_and(|entry| entry.ground_truth);
        let mut blank_retried = false;
        loop {
            let started = Instant::now();
            let result = dispatch_complete(
                name,
                provider,
                request,
                model_override,
                AttemptOptions::default(),
            )
            .await;
            attempts.push(attempt_of(
                name,
                PATH_PINNED,
                model_override,
                started,
                &result,
            ));
            match result {
                Ok(upstream) => {
                    let mut response = upstream.response;
                    // The reference retries a blank pinned completion once against the SAME
                    // provider, refuses a second blank, and never retries ground truth.
                    let blank = !ground_truth
                        && matches!(
                            crate::empty::completion_reason(&response),
                            Some(crate::empty::EmptyReason::Blank)
                        )
                        && crate::empty::every_choice_blank(&response);
                    if blank {
                        if blank_retried {
                            return CompletionOutcome {
                                response: Err(empty_completion_refusal()),
                                attempts,
                                served_hop: None,
                            };
                        }
                        blank_retried = true;
                        continue;
                    }
                    response.served_provider = Some(name.to_owned());
                    return CompletionOutcome {
                        response: Ok(response),
                        attempts,
                        served_hop: None,
                    };
                }
                Err(error) => {
                    if let UpstreamError::BadRequest { message, .. } = &error {
                        // A 400 is the REQUEST's fault: pass the upstream's own reason through.
                        return CompletionOutcome {
                            response: Err(Refusal::openai(
                                StatusCode::BAD_REQUEST,
                                message.clone(),
                                "invalid_request_error",
                            )),
                            attempts,
                            served_hop: None,
                        };
                    }
                    let status = refusal_status(&error);
                    return CompletionOutcome {
                        response: Err(paced(
                            Refusal::detail(
                                status,
                                format!("Pinned provider '{name}' failed: {}", error.describe()),
                                error.classification(),
                            ),
                            &error,
                        )),
                        attempts,
                        served_hop: None,
                    };
                }
            }
        }
    }

    async fn complete_chain(
        &self,
        snap: &CatalogSnapshot,
        chain: &[String],
        request: &ChatCompletionRequest,
        access: DispatchAccess,
    ) -> CompletionOutcome {
        let mut attempts = Vec::new();
        let mut last: Option<UpstreamError> = None;
        // A blank completion is retried once at the REQUEST level: the retry is the next hop when
        // the chain has one, else the same provider again. A second blank is refused.
        let mut blank_retried = false;
        let clock = ChainClock::new(self.chain_deadline, self.chain_min_hop);
        let mut attempted: Vec<String> = Vec::new();
        let mut index = 0;
        while index < chain.len() {
            let name = &chain[index];
            if !provider_dispatch_allowed(&snap.catalog, name, &request.model, access) {
                index += 1;
                continue;
            }
            let Some(provider) = snap.providers.get(name) else {
                index += 1;
                continue;
            };
            let remaining = clock.remaining();
            if let Some(remaining) = remaining
                && remaining < clock.min_hop
            {
                let skipped: Vec<String> = chain[index..].to_vec();
                return CompletionOutcome {
                    response: Err(clock.exceeded(remaining, &attempted, &skipped, last.as_ref())),
                    attempts,
                    served_hop: None,
                };
            }
            let hops_after = chain[index + 1..]
                .iter()
                .filter(|later| snap.providers.contains_key(*later))
                .count();
            let budget = remaining.map(|remaining| clock.hop_budget(remaining, hops_after));
            let saturated = provider.available_slots() == Some(0);
            let fast_shed = saturated
                && chain
                    .iter()
                    .skip(index + 1)
                    .any(|later| provider_has_capacity(snap, later));
            let options = AttemptOptions {
                budget,
                slot_wait: fast_shed.then_some(Duration::ZERO),
            };
            let entry = snap.catalog.provider(name);
            let ground_truth = entry.is_some_and(|entry| entry.ground_truth);
            let model_override = entry
                .and_then(|entry| entry.model_aliases.get(&request.model))
                .map(String::as_str);
            attempted.push(name.clone());
            let started = Instant::now();
            let result = dispatch_complete(name, provider, request, model_override, options).await;
            attempts.push(attempt_of(
                name,
                PATH_ROUTED,
                model_override,
                started,
                &result,
            ));
            match result {
                Ok(upstream) => {
                    self.scheduler.record_success(name);
                    let mut response = upstream.response;
                    let blank = !ground_truth
                        && matches!(
                            crate::empty::completion_reason(&response),
                            Some(crate::empty::EmptyReason::Blank)
                        )
                        && crate::empty::every_choice_blank(&response);
                    if blank {
                        if blank_retried {
                            return CompletionOutcome {
                                response: Err(empty_completion_refusal()),
                                attempts,
                                served_hop: None,
                            };
                        }
                        blank_retried = true;
                        // Advance only when a next hop is reachable; otherwise retry this one.
                        if index + 1 < chain.len() {
                            index += 1;
                        }
                        continue;
                    }
                    response.served_provider = Some(name.clone());
                    return CompletionOutcome {
                        response: Ok(response),
                        attempts,
                        served_hop: None,
                    };
                }
                Err(error) => {
                    self.record_failure(name);
                    last = Some(error);
                    index += 1;
                }
            }
        }
        let response = match last {
            Some(error) => {
                let refusal = Refusal::detail(
                    StatusCode::SERVICE_UNAVAILABLE,
                    format!(
                        "All providers failed. Last error: {}: {}",
                        error.provider(),
                        error.describe()
                    ),
                    error.classification(),
                );
                // Pace the caller only when the failure itself names a wait: an auth or schema
                // failure will not be cured by retrying in five seconds.
                Err(match error.retry_after() {
                    Some(seconds) => refusal.with_retry_after(seconds),
                    None => refusal,
                })
            }
            None => Err(Refusal::detail(
                StatusCode::SERVICE_UNAVAILABLE,
                "No providers available for this request",
                "chain_empty",
            )),
        };
        CompletionOutcome {
            response,
            attempts,
            served_hop: None,
        }
    }
    /// Dispatch a policy-routed request through the resolved hops, in order.
    ///
    /// A hop that fails is followed only when the policy says `failover_on_error`; otherwise the
    /// chain stops there and the caller sees the 503. A blank completion is retried once — on the
    /// next hop when it fails over and one exists, else on the same hop — and a second blank is
    /// the reference 502. Every attempt is recorded either way.
    async fn complete_policy(
        &self,
        snap: &CatalogSnapshot,
        hops: &[ResolvedHop],
        request: &ChatCompletionRequest,
        access: DispatchAccess,
        tenant_id: Option<&str>,
    ) -> CompletionOutcome {
        let mut attempts = Vec::new();
        if let Err(refusal) = check_policy_access(&snap.catalog, hops, &request.model, access) {
            return CompletionOutcome {
                response: Err(refusal),
                attempts,
                served_hop: None,
            };
        }
        let mut last: Option<UpstreamError> = None;
        // A blank completion is retried once at the REQUEST level: the next hop when the policy
        // fails over and another hop exists, else the SAME hop again. A second blank is refused.
        let mut blank_retried = false;
        let clock = ChainClock::new(self.chain_deadline, self.chain_min_hop);
        let mut attempted: Vec<String> = Vec::new();
        let later_reachable = |later: &ResolvedHop| {
            later.hop.target.kind == "byo"
                || snap.providers.contains_key(&later.hop.target.provider)
        };
        let mut index = 0;
        while index < hops.len() {
            let hop = &hops[index];
            let resolved = match self.resolve_policy_hop(snap, hop, tenant_id).await {
                Ok(value) => value,
                Err(error) => {
                    last = Some(error);
                    if !hop.hop.failover_on_error {
                        break;
                    }
                    index += 1;
                    continue;
                }
            };
            let Some((provider, attempt_name, credential_id)) = resolved else {
                index += 1;
                continue;
            };
            let remaining = clock.remaining();
            if let Some(remaining) = remaining
                && remaining < clock.min_hop
            {
                let skipped: Vec<String> = hops[index..]
                    .iter()
                    .map(|hop| hop.hop.target.provider.clone())
                    .collect();
                return CompletionOutcome {
                    response: Err(clock.exceeded(remaining, &attempted, &skipped, last.as_ref())),
                    attempts,
                    served_hop: None,
                };
            }
            let hops_after = hops[index + 1..]
                .iter()
                .filter(|later| later_reachable(later))
                .count();
            let budget = remaining.map(|remaining| clock.hop_budget(remaining, hops_after));
            let saturated = credential_id.is_none() && provider.available_slots() == Some(0);
            let fast_shed = saturated
                && hop.hop.failover_on_error
                && hops.iter().skip(index + 1).any(|later| {
                    later.hop.target.kind == "byo"
                        || provider_has_capacity(snap, &later.hop.target.provider)
                });
            let options = AttemptOptions {
                budget,
                slot_wait: fast_shed.then_some(Duration::ZERO),
            };
            let ground_truth = credential_id.is_none()
                && snap
                    .catalog
                    .provider(&attempt_name)
                    .is_some_and(|entry| entry.ground_truth);
            let model_override = Some(hop.hop.model.as_str());
            attempted.push(attempt_name.clone());
            let started = Instant::now();
            provider::progress::at_hop(hop.index);
            let result =
                dispatch_complete(&attempt_name, &provider, request, model_override, options).await;
            attempts.push(attempt_of(
                &attempt_name,
                PATH_ROUTED,
                model_override,
                started,
                &result,
            ));
            if let Some(attempt) = attempts.last_mut() {
                attempt.credential_id = credential_id;
                attempt.hop_index = Some(hop.index);
                attempt.hop_reason = Some(hop_reason(hop));
                provider::progress::attribute(attempt);
            }
            match result {
                Ok(upstream) => {
                    let mut response = upstream.response;
                    let blank = !ground_truth
                        && matches!(
                            crate::empty::completion_reason(&response),
                            Some(crate::empty::EmptyReason::Blank)
                        )
                        && crate::empty::every_choice_blank(&response);
                    if blank {
                        if blank_retried {
                            return CompletionOutcome {
                                response: Err(empty_completion_refusal()),
                                attempts,
                                served_hop: None,
                            };
                        }
                        blank_retried = true;
                        if hop.hop.failover_on_error && index + 1 < hops.len() {
                            index += 1;
                        }
                        continue;
                    }
                    response.served_provider = Some(attempt_name.clone());
                    return CompletionOutcome {
                        response: Ok(response),
                        attempts,
                        served_hop: Some(ServedHop {
                            index: hop.index,
                            reason: hop_reason(hop),
                            key_owner: key_owner(&hop.hop.target.kind),
                            credential_id,
                        }),
                    };
                }
                Err(error) => {
                    let failover = hop.hop.failover_on_error;
                    last = Some(error);
                    if !failover {
                        break;
                    }
                    index += 1;
                }
            }
        }
        let response = match last {
            Some(error) => {
                let refusal = Refusal::detail(
                    StatusCode::SERVICE_UNAVAILABLE,
                    format!(
                        "All providers failed. Last error: {}: {}",
                        error.provider(),
                        error.describe()
                    ),
                    error.classification(),
                );
                // Pace the caller only when the failure itself names a wait: an auth or schema
                // failure will not be cured by retrying in five seconds.
                Err(match error.retry_after() {
                    Some(seconds) => refusal.with_retry_after(seconds),
                    None => refusal,
                })
            }
            None => Err(Refusal::detail(
                StatusCode::SERVICE_UNAVAILABLE,
                "No providers available for this request",
                "chain_empty",
            )),
        };
        CompletionOutcome {
            response,
            attempts,
            served_hop: None,
        }
    }
}

/// Whether a provider is BUILT in this snapshot and has a free execution slot right now.
fn provider_has_capacity(snap: &CatalogSnapshot, name: &str) -> bool {
    match snap.providers.get(name) {
        Some(provider) => provider.available_slots().is_none_or(|slots| slots > 0),
        None => false,
    }
}

/// The policy hop reason: the first hop is `first`, every later hop follows a failure.
fn byo_credential(hop: &ResolvedHop) -> Option<Uuid> {
    let target = &hop.hop.target;
    target.credential_id.filter(|_| target.kind == "byo")
}

fn hop_reason(hop: &ResolvedHop) -> &'static str {
    if hop.index == 0 {
        "first"
    } else {
        "failover_error"
    }
}

/// `inference_call.key_owner`: which party's credential a hop would spend.
fn key_owner(kind: &str) -> &'static str {
    match kind {
        "owner" => "owner",
        "byo" => "tenant",
        _ => "platform",
    }
}

/// Snapshot one attempt before its result is consumed: the chain keeps the last error.
fn attempt_of(
    provider: &str,
    path: &'static str,
    model_override: Option<&str>,
    started: Instant,
    result: &Result<provider::UpstreamResponse, UpstreamError>,
) -> ProviderAttempt {
    let usage = result
        .as_ref()
        .ok()
        .map(|upstream| upstream.response.usage.clone());
    // A provider that answers 200 with no usable content did not serve this request; the reason
    // rides on the attempt so the write path can refuse to record it as the served row.
    let outcome = match result {
        Ok(upstream) => match crate::empty::completion_reason(&upstream.response) {
            Some(crate::empty::EmptyReason::EmptyResult) => OUTCOME_EMPTY_RESULT,
            Some(crate::empty::EmptyReason::Blank) => OUTCOME_EMPTY,
            None => OUTCOME_OK,
        },
        Err(_) => OUTCOME_ERROR,
    };
    let attempt = ProviderAttempt {
        provider: provider.to_owned(),
        path,
        model_override: model_override.map(str::to_owned),
        latency: started.elapsed(),
        outcome,
        usage,
        failure: result.as_ref().err().map(|error| AttemptFailure {
            classification: error.classification(),
            describe: error.describe(),
            overloaded: error.overloaded(),
        }),
        bodies: result.as_ref().ok().map(|upstream| upstream.bodies.clone()),
        credential_id: None,
        hop_index: None,
        hop_reason: None,
        served_model: result
            .as_ref()
            .ok()
            .and_then(|upstream| upstream.response.served_model.clone()),
        provider_request_id: result
            .as_ref()
            .ok()
            .and_then(|upstream| upstream.response.provider_request_id.clone()),
        chargeable: chargeable(result.as_ref().err()),
        generated_chars: result
            .as_ref()
            .map_or(0, |upstream| generated_chars(&upstream.response)),
    };
    provider::progress::finish(&attempt);
    attempt
}

/// Whether the provider may charge for the paid attempt that just ended. It had the request, and it
/// is not certain that nothing ran. Certain is a 4xx, where the provider turned the request itself
/// down, and a provider that says it is overloaded. A 408 is not one of those, and any other 5xx
/// can come from a gateway after the model worked.
fn chargeable(failure: Option<&UpstreamError>) -> bool {
    let refused = match failure {
        Some(error) if error.overloaded() => true,
        Some(UpstreamError::Status { status, .. }) => (400..500).contains(status) && *status != 408,
        Some(
            UpstreamError::BadRequest { .. }
            | UpstreamError::QueueRejected { .. }
            | UpstreamError::Unsupported { .. },
        ) => true,
        _ => false,
    };
    provider::progress::contacted() && !refused
}

/// The characters a provider generated, counted as [`crate::stream::StreamCapture`] counts a
/// stream's.
fn generated_chars(response: &ChatCompletionResponse) -> i64 {
    let count = |text: &str| text.chars().count() as i64;
    let mut chars = 0;
    for choice in &response.choices {
        let message = &choice.message;
        chars += message.content.as_str().map_or(0, count);
        chars += message.reasoning_content.as_deref().map_or(0, count);
        for call in message.tool_calls.iter().flatten() {
            chars += count(&call.function.name) + count(&call.function.arguments);
        }
    }
    chars
}

/// The upstream model id for an explicit provider route (Laya small route or hint canary):
/// the provider's alias for the requested model when declared, else its `small` alias, else the
/// catalog provider's own model. This prevents sending a caller's unrelated model id (for
/// example `local-llm`) to a provider that only serves its configured small model.
fn routed_provider_model(
    entry: &crate::catalog::ProviderEntry,
    request_model: &str,
) -> Option<String> {
    entry
        .model_aliases
        .get(request_model)
        .cloned()
        .or_else(|| entry.model_aliases.get("small").cloned())
        .or_else(|| (!entry.model.is_empty()).then(|| entry.model.clone()))
}

/// The options of an attempt at `name`, held to what is left of the paid call. With nothing left
/// the attempt is not made.
fn within_call(name: &str, options: AttemptOptions) -> Result<AttemptOptions, UpstreamError> {
    let Some(left) = provider::progress::time_left() else {
        return Ok(options);
    };
    if left.is_zero() {
        return Err(UpstreamError::Timeout {
            provider: name.to_owned(),
        });
    }
    Ok(AttemptOptions {
        budget: Some(options.budget.map_or(left, |budget| budget.min(left))),
        ..options
    })
}

/// Run one non-streaming provider attempt under its attempt budget with an absolute timer.
///
/// The timer is independent of the provider implementation, so deadline enforcement holds for
/// test fakes that ignore [`AttemptOptions::budget`].
async fn dispatch_complete(
    name: &str,
    provider: &Arc<dyn Provider>,
    request: &ChatCompletionRequest,
    model_override: Option<&str>,
    options: AttemptOptions,
) -> Result<provider::UpstreamResponse, UpstreamError> {
    provider::progress::begin(name).await;
    let options = within_call(name, options)?;
    let future = provider.complete_attempt(request, model_override, options);
    match options.budget {
        Some(budget) => {
            let deadline = tokio::time::Instant::now() + budget;
            match tokio::time::timeout_at(deadline, future).await {
                Ok(result) => result,
                Err(_) => Err(UpstreamError::Timeout {
                    provider: name.to_owned(),
                }),
            }
        }
        None => future.await,
    }
}

/// Whether a failed canary attempt falls back to the default route.
///
/// A timeout, an upstream 5xx, a connect/transport failure and a saturated-slot shed say nothing
/// about the request, so the default provider can answer it. A 400 (or any other 4xx), an auth,
/// schema, malformed-JSON or empty-stream failure is returned to the caller rather than sent to
/// a second provider.
fn canary_should_fallback(error: &UpstreamError) -> bool {
    match error {
        UpstreamError::Timeout { .. }
        | UpstreamError::Transport { .. }
        | UpstreamError::QueueRejected { .. } => true,
        UpstreamError::Status { status, .. } => (500..=599).contains(status),
        _ => false,
    }
}

/// The bounded `outcome` label for the canary latency histogram.
fn canary_outcome_label(outcome: &str) -> &'static str {
    match outcome {
        OUTCOME_OK => "ok",
        OUTCOME_EMPTY => "empty",
        OUTCOME_EMPTY_RESULT => "empty_result",
        _ => "error",
    }
}

/// Observe one canary-path attempt on the canary latency histogram.
fn record_hint_canary_latency(attempt: &ProviderAttempt) {
    crate::metrics::record_hint_canary_latency(
        &attempt.provider,
        canary_outcome_label(attempt.outcome),
        attempt.latency,
    );
}

/// Count a canary-path attempt that ended in an error or a blank answer, under its bounded
/// classification.
fn canary_record_error(attempt: &ProviderAttempt) {
    if attempt.outcome == OUTCOME_ERROR
        && let Some(failure) = attempt.failure.as_ref()
    {
        crate::metrics::record_hint_canary_error(&attempt.provider, failure.classification);
    } else if attempt.outcome == OUTCOME_EMPTY {
        crate::metrics::record_hint_canary_error(&attempt.provider, "upstream_empty_response");
    }
}

/// Open a provider stream and consume its first chunk. The chunk is returned to the caller, not
/// dropped: the client must receive it, and the relay's capture must see it.
///
/// The chain deadline's streaming scope is deliberately the open + first chunk (the reference's
/// rule): once the caller is receiving an incremental stream it is no longer waiting in silence.
/// The remaining chunks are relayed without a deadline, preserving RelayStream finalization.
async fn open_stream(
    provider: &Arc<dyn Provider>,
    name: &str,
    model_override: Option<&str>,
    request: &ChatCompletionRequest,
    options: AttemptOptions,
) -> Result<ServedStream, UpstreamError> {
    provider::progress::begin(name).await;
    let options = within_call(name, options)?;
    let future = async move {
        let mut chunks = provider
            .stream_attempt(request, model_override, options)
            .await?;
        match chunks.next().await {
            Some(Ok(first)) => Ok(ServedStream {
                first,
                rest: chunks,
                provider: name.to_owned(),
                model_override: model_override.map(str::to_owned),
            }),
            Some(Err(error)) => Err(error),
            // The reference's `anext` raises StopAsyncIteration here and the attempt fails over.
            None => Err(UpstreamError::Empty {
                provider: name.to_owned(),
                body: "stream ended before the first chunk".to_owned(),
            }),
        }
    };
    match options.budget {
        Some(budget) => {
            let deadline = tokio::time::Instant::now() + budget;
            match tokio::time::timeout_at(deadline, future).await {
                Ok(result) => result,
                Err(_) => Err(UpstreamError::Timeout {
                    provider: name.to_owned(),
                }),
            }
        }
        None => future.await,
    }
}

/// Snapshot a streamed attempt. A stream is never captured, so `bodies` stays `None`; the ledger
/// hashes the request fingerprint instead of upstream text.
fn attempt_of_stream(
    provider: &str,
    path: &'static str,
    model_override: Option<&str>,
    started: Instant,
    failure: Option<&UpstreamError>,
) -> ProviderAttempt {
    let attempt = ProviderAttempt {
        provider: provider.to_owned(),
        path,
        model_override: model_override.map(str::to_owned),
        latency: started.elapsed(),
        outcome: if failure.is_some() {
            OUTCOME_ERROR
        } else {
            OUTCOME_OK
        },
        // The stream cost path is unchanged: it meters from the usage chunk, not the attempt.
        usage: None,
        failure: failure.map(|error| AttemptFailure {
            classification: error.classification(),
            describe: error.describe(),
            overloaded: error.overloaded(),
        }),
        bodies: None,
        credential_id: None,
        hop_index: None,
        hop_reason: None,
        served_model: None,
        provider_request_id: None,
        chargeable: chargeable(failure),
        generated_chars: 0,
    };
    provider::progress::finish(&attempt);
    attempt
}

/// The refusal a chain or policy returns when every attempt failed.
fn exhausted(last: Option<UpstreamError>) -> Refusal {
    match last {
        Some(error) => Refusal::detail(
            StatusCode::SERVICE_UNAVAILABLE,
            format!(
                "All providers failed. Last error: {}: {}",
                error.provider(),
                error.describe()
            ),
            error.classification(),
        ),
        None => Refusal::detail(
            StatusCode::SERVICE_UNAVAILABLE,
            "No providers available for this request",
            "chain_empty",
        ),
    }
}

/// Lower-case hex SHA-256 of `bytes`.
pub fn hex_digest(bytes: &[u8]) -> String {
    use sha2::Digest;
    let digest = sha2::Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::catalog::Catalog;
    use crate::contract::schemas::{ChatCompletionResponse, ChatMessage, Choice, Role, Usage};

    /// A provider that answers with a fixed response or a fixed error.
    struct Fake {
        name: String,
        answer: Result<(), (&'static str, &'static str)>,
    }

    impl Provider for Fake {
        fn name(&self) -> &str {
            &self.name
        }

        fn complete<'a>(
            &'a self,
            _request: &'a ChatCompletionRequest,
            _model_override: Option<&'a str>,
        ) -> provider::BoxFuture<'a, Result<provider::UpstreamResponse, UpstreamError>> {
            Box::pin(async move {
                match &self.answer {
                    Ok(()) => Ok(usable_response("the answer")),
                    Err((kind, message)) => match *kind {
                        "status" => Err(UpstreamError::Status {
                            provider: self.name.clone(),
                            status: 500,
                            body: (*message).to_owned(),
                            retry_after: None,
                        }),
                        "rate_limited" => Err(UpstreamError::Status {
                            provider: self.name.clone(),
                            status: 429,
                            body: (*message).to_owned(),
                            retry_after: Some(30),
                        }),
                        "unavailable" => Err(UpstreamError::Status {
                            provider: self.name.clone(),
                            status: 503,
                            body: (*message).to_owned(),
                            retry_after: None,
                        }),
                        "bad_request" => Err(UpstreamError::BadRequest {
                            provider: self.name.clone(),
                            message: (*message).to_owned(),
                        }),
                        "queue" => Err(UpstreamError::QueueRejected {
                            provider: self.name.clone(),
                        }),
                        "hangs" => std::future::pending().await,
                        _ => Err(UpstreamError::Empty {
                            provider: self.name.clone(),
                            body: (*message).to_owned(),
                        }),
                    },
                }
            })
        }

        fn stream<'a>(
            &'a self,
            _request: &'a ChatCompletionRequest,
            _model_override: Option<&'a str>,
        ) -> provider::BoxFuture<'a, Result<provider::ChunkStream, UpstreamError>> {
            Box::pin(async move {
                Err(UpstreamError::Unsupported {
                    provider: self.name.clone(),
                })
            })
        }
    }

    /// A 200 with one usable choice whose content is `content`.
    fn usable_response(content: &str) -> provider::UpstreamResponse {
        provider::UpstreamResponse {
            response: ChatCompletionResponse {
                choices: vec![Choice {
                    finish_reason: "stop".to_owned(),
                    index: 0,
                    message: ChatMessage {
                        content: serde_json::json!(content),
                        reasoning_content: None,
                        role: Role::Assistant,
                        tool_call_id: None,
                        tool_calls: None,
                    },
                }],
                created: 0,
                id: "id".to_owned(),
                model: "m".to_owned(),
                object: "chat.completion".to_owned(),
                provider_request_id: None,
                served_model: Some("m".to_owned()),
                served_model_root: None,
                served_provider: None,
                usage: Usage::default(),
            },
            bodies: provider::UpstreamBodies {
                request_text: String::new(),
                response_text: String::new(),
            },
        }
    }

    fn catalog() -> Catalog {
        Catalog::from_yaml(
            r#"
providers:
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:1/v1
    model: local-llm
    model_aliases:
      local-llm: local-llm
      tier-high: local-llm
  - name: deepseek
    enabled: false
    protocol: openai
    endpoint: https://api.example.com/v1
    model: deepseek-v4-flash
    api_key_env: DEEPSEEK_KEY
    model_aliases:
      local-llm: deepseek-v4-flash
default_chain: [pgx-local, deepseek]
"#,
        )
        .expect("catalog")
    }

    fn service_from_parts(
        catalog: Catalog,
        providers: BTreeMap<String, Arc<dyn Provider>>,
    ) -> RouterService {
        let sources = CatalogSources {
            base: catalog.clone(),
            platform: Vec::new(),
        };
        let snapshot = CatalogSnapshot {
            catalog: Arc::new(catalog),
            providers,
            generation: 0,
            source_sha256: String::new(),
            loaded_at: SystemTime::now(),
        };
        RouterService {
            snapshot: Arc::new(RwLock::new(Arc::new(snapshot))),
            slot_wait: Duration::from_secs(1),
            chain_deadline: Some(Duration::from_secs(300)),
            chain_min_hop: Duration::from_secs(60),
            scheduler: Arc::new(Scheduler::new(SchedulerConfig::default())),
            last_rejection: Arc::new(std::sync::Mutex::new(None)),
            tenant_providers: None,
            sources: Arc::new(std::sync::Mutex::new(sources)),
        }
    }

    fn route_of(
        service: &RouterService,
        request: &ChatCompletionRequest,
        x_provider: Option<&str>,
    ) -> Route {
        service.route(
            &service.snapshot(),
            request,
            x_provider,
            DispatchAccess::default(),
        )
    }

    fn service(answer: Result<(), (&'static str, &'static str)>) -> RouterService {
        service_with(catalog(), answer)
    }

    fn service_with(
        catalog: Catalog,
        answer: Result<(), (&'static str, &'static str)>,
    ) -> RouterService {
        let mut providers: BTreeMap<String, Arc<dyn Provider>> = BTreeMap::new();
        providers.insert(
            "pgx-local".to_owned(),
            Arc::new(Fake {
                name: "pgx-local".to_owned(),
                answer,
            }),
        );
        service_from_parts(catalog, providers)
    }

    /// An attempt that the limit of its paid call ends says nothing about the provider. One that
    /// the chain's deadline ends still counts.
    #[tokio::test]
    async fn the_limit_of_a_paid_call_does_not_open_the_breaker() {
        const LIMIT: Duration = Duration::from_millis(30);
        let chain = ["pgx-local".to_owned()];
        for (of_the_call, opens) in [(true, false), (false, true)] {
            let mut service = service(Err(("hangs", "")));
            service.chain_deadline = (!of_the_call).then_some(LIMIT);
            service.chain_min_hop = Duration::ZERO;
            for _ in 0..SchedulerConfig::default().failure_threshold {
                let mut progress = provider::progress::Progress::default();
                progress.attempts_end = of_the_call.then(|| tokio::time::Instant::now() + LIMIT);
                let snap = service.snapshot();
                let request = request("local-llm");
                let dispatch =
                    service.complete_chain(&snap, &chain, &request, DispatchAccess::default());
                let dispatch =
                    provider::progress::record(tokio::sync::watch::Sender::new(progress), dispatch);
                let outcome = tokio::time::timeout(Duration::from_secs(5), dispatch)
                    .await
                    .expect("ends at its limit");
                assert!(outcome.response.is_err());
                assert_eq!(outcome.attempts.len(), 1);
            }
            assert_eq!(
                service.scheduler.is_open("pgx-local"),
                opens,
                "limit of the call: {of_the_call}"
            );
        }
    }

    fn header<'a>(refusal: &'a Refusal, name: &str) -> Option<&'a str> {
        refusal
            .headers
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }

    fn request(model: &str) -> ChatCompletionRequest {
        ChatCompletionRequest {
            enable_reasoning: false,
            frequency_penalty: None,
            presence_penalty: None,
            stop: None,
            parallel_tool_calls: None,
            chat_template_kwargs: None,
            top_p: None,
            max_tokens: None,
            messages: vec![ChatMessage {
                content: serde_json::json!("hi"),
                reasoning_content: None,
                role: Role::User,
                tool_call_id: None,
                tool_calls: None,
            }],
            model: model.to_owned(),
            repetition_penalty: None,
            response_format: None,
            seed: None,
            stream: false,
            temperature: 0.1,
            tool_choice: serde_json::Value::Null,
            tools: None,
            reasoning_effort: None,
        }
    }

    #[tokio::test]
    async fn an_alias_auto_pins_to_its_owner() {
        let response = service(Ok(()))
            .complete(&request("tier-high"), None, None)
            .await
            .response
            .expect("completion");
        assert_eq!(response.served_provider.as_deref(), Some("pgx-local"));
    }

    #[tokio::test]
    async fn an_x_provider_pin_is_honoured_and_a_failure_is_not_failed_over() {
        let service = service(Err(("status", "boom")));
        let error = service
            .complete(&request("local-llm"), Some("pgx-local"), None)
            .await
            .response
            .expect_err("pinned failure");
        assert_eq!(error.status, StatusCode::BAD_GATEWAY);
        assert!(
            error.body["detail"]
                .as_str()
                .expect("detail")
                .contains("Pinned provider 'pgx-local' failed")
        );

        // Even with a chain that would retry, the call was pinned.
        let request = request("tier-high");
        let error = service
            .complete(&request, Some("pgx-local"), None)
            .await
            .response
            .expect_err("pinned");
        assert_eq!(error.status, StatusCode::BAD_GATEWAY);
    }

    #[tokio::test]
    async fn an_unknown_pin_is_a_400() {
        let error = service(Ok(()))
            .complete(&request("m"), Some("ghost"), None)
            .await
            .response
            .expect_err("unknown");
        assert_eq!(error.status, StatusCode::BAD_REQUEST);
        assert_eq!(error.body["detail"], "Unknown provider: ghost");
    }

    #[tokio::test]
    async fn an_unavailable_steering_alias_is_refused_not_silently_answered() {
        // `deepseek-v4-flash` is declared only by the disabled deepseek.
        let yaml = r#"
providers:
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:1/v1
    model: local-llm
  - name: deepseek
    enabled: false
    protocol: openai
    endpoint: https://api.example.com/v1
    model: deepseek-v4-flash
    model_aliases:
      deepseek-v4-flash: deepseek-v4-flash
default_chain: [pgx-local]
"#;
        let catalog = Catalog::from_yaml(yaml).expect("catalog");
        let mut providers: BTreeMap<String, Arc<dyn Provider>> = BTreeMap::new();
        providers.insert(
            "pgx-local".to_owned(),
            Arc::new(Fake {
                name: "pgx-local".to_owned(),
                answer: Ok(()),
            }),
        );
        let service = service_from_parts(catalog, providers);
        let error = service
            .complete(&request("deepseek-v4-flash"), None, None)
            .await
            .response
            .expect_err("nothing can serve it");
        assert_eq!(error.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(error.headers[0].0, CLASSIFICATION_HEADER);
        assert_eq!(error.headers[0].1, "steering_alias_unavailable");
    }

    #[tokio::test]
    async fn a_router_pick_sentinel_pins_pgx_local_and_a_failure_is_a_503() {
        let service = service(Err(("unavailable", "down")));
        let error = service
            .complete(&request("default"), None, None)
            .await
            .response
            .expect_err("pinned");
        assert_eq!(error.status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(
            error.body["detail"]
                .as_str()
                .expect("detail")
                .starts_with("Pinned provider 'pgx-local' failed:")
        );
        assert_eq!(error.headers[0].1, "upstream_5xx");
    }

    #[tokio::test]
    async fn an_undeclared_model_is_refused_instead_of_being_substituted() {
        // Measured live 2026-11-19: 81 calls naming an undeclared alias were answered by the local model,
        // HTTP 200. The refusal is the fix; no upstream is called at all.
        let service = service(Ok(()));
        let error = service
            .complete(&request("undeclared-model"), None, None)
            .await
            .response
            .expect_err("404");
        assert_eq!(error.status, StatusCode::NOT_FOUND);
        assert_eq!(error.headers[0].1, "unknown_model");
    }

    fn commercial_catalog() -> Catalog {
        Catalog::from_yaml(
            r#"
providers:
  - name: pgx-local
    enabled: true
    protocol: openai
    endpoint: http://127.0.0.1:1/v1
    model: local-llm
  - name: keyed-local
    enabled: true
    protocol: openai
    endpoint: http://127.0.0.1:1/v1
    model: keyed-model
    api_key_env: KEYED_LOCAL_KEY
  - name: vendor-solo
    enabled: true
    protocol: openai
    endpoint: http://127.0.0.1:1/v1
    model: solo-model
    cost_output_per_1m: 15.0
default_chain: [pgx-local, vendor-solo]
"#,
        )
        .expect("catalog")
    }

    fn hops(kind: &str, provider: &str) -> Vec<ResolvedHop> {
        vec![ResolvedHop {
            index: 0,
            hop: serde_json::from_value(serde_json::json!({
                "target": {"kind": kind, "provider": provider},
                "model": "solo-model"
            }))
            .expect("hop"),
        }]
    }

    #[test]
    fn a_key_without_a_price_does_not_make_a_provider_commercial() {
        let catalog = commercial_catalog();
        let nobody = DispatchAccess::default();
        for provider in ["pgx-local", "keyed-local"] {
            assert!(!is_commercial(&catalog, provider), "{provider}");
            assert!(check_provider_access(&catalog, provider, "medium", nobody).is_ok());
        }
        assert!(is_commercial(&catalog, "vendor-solo"));
    }

    #[test]
    fn a_policy_hop_to_a_commercial_provider_needs_a_paid_entitlement_unless_the_tenant_pays() {
        let catalog = commercial_catalog();
        let nobody = DispatchAccess::default();
        let entitled = DispatchAccess {
            large_entitled: true,
            ..DispatchAccess::default()
        };
        let platform = hops("platform", "vendor-solo");
        let byo = hops("byo", "vendor-solo");
        let refusal = check_policy_access(&catalog, &platform, "medium", nobody)
            .expect_err("no paid entitlement");
        assert_eq!(refusal.status, StatusCode::FORBIDDEN);
        assert!(check_policy_access(&catalog, &platform, "medium", entitled).is_ok());
        assert!(check_policy_access(&catalog, &byo, "medium", nobody).is_ok());

        let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
        let medium = request("medium");
        assert!(router.names_commercial_provider(&medium, None, Some(&platform)));
        assert!(!router.names_commercial_provider(&medium, None, Some(&byo)));
    }

    #[test]
    fn a_pending_attempt_names_the_hop_that_was_dialled() {
        let router = RouterService::new(commercial_catalog(), Duration::from_secs(1));
        let router = router.expect("router");
        let credential = Uuid::from_u128(7);
        let mut policy = hops("platform", "vendor-solo");
        policy.extend(hops("byo", "acme"));
        policy[1].index = 1;
        policy[1].hop.target.credential_id = Some(credential);
        let solo = request("solo-model");
        let pending = |policy: Option<&[ResolvedHop]>, dialled: Option<&str>, hop| {
            router
                .pending_attempt(&solo, None, policy, dialled, hop, Duration::ZERO)
                .expect("a provider is named")
        };

        let first = pending(Some(&policy), None, None);
        assert_eq!(first.provider, "vendor-solo");
        assert_eq!(
            (first.hop_index, first.hop_reason),
            (Some(0), Some("first"))
        );
        assert_eq!(first.credential_id, None);

        let byo = format!("byo:{credential}");
        let second = pending(Some(&policy), Some(&byo), Some(1));
        assert_eq!(second.provider, byo);
        assert_eq!(
            (second.hop_index, second.hop_reason),
            (Some(1), Some("failover_error"))
        );
        assert_eq!(second.credential_id, Some(credential));

        assert_eq!(pending(None, None, None).provider, "vendor-solo");
        assert_eq!(pending(None, Some("pgx-local"), None).provider, "pgx-local");
    }

    #[tokio::test]
    async fn a_shared_alias_rides_the_chain() {
        // Catalog validation lets an alias two enabled providers declare ride the chain; the
        // any_provider_declares refusal must not turn that into a 503.
        let catalog = Catalog::from_yaml(
            r#"
providers:
  - name: pgx-local
    enabled: true
    protocol: openai
    endpoint: http://127.0.0.1:1/v1
    model: local-llm
    model_aliases:
      tier-shared: local-llm
  - name: deepseek
    enabled: true
    protocol: openai
    endpoint: https://api.example.com/v1
    model: deepseek-v4-flash
    api_key_env: DEEPSEEK_KEY
    model_aliases:
      tier-shared: deepseek-v4-flash
shared_aliases: [tier-shared]
default_chain: [pgx-local, deepseek]
"#,
        )
        .expect("catalog");
        // Only pgx-local is registered, so the chain filters to it and answers.
        let outcome = service_with(catalog, Ok(()))
            .complete(&request("tier-shared"), None, None)
            .await;
        assert!(
            outcome.response.is_ok(),
            "a shared alias must ride the chain"
        );
    }

    #[tokio::test]
    async fn a_shed_503_carries_retry_after() {
        let service = service(Err(("queue", "shed")));
        let error = service
            .complete(&request("default"), None, None)
            .await
            .response
            .expect_err("shed");
        assert_eq!(error.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(header(&error, "Retry-After"), Some("5"));
    }

    #[tokio::test]
    async fn an_upstream_429_is_a_503_with_its_own_retry_after() {
        let service = service(Err(("rate_limited", "slow down")));
        let error = service
            .complete(&request("default"), None, None)
            .await
            .response
            .expect_err("rate limited");
        assert_eq!(error.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(header(&error, "Retry-After"), Some("30"));
        assert_eq!(error.headers[0].1, "rate_limited");
    }

    #[tokio::test]
    async fn a_pinned_upstream_503_is_paced_even_without_a_hint() {
        let service = service(Err(("unavailable", "down")));
        let error = service
            .complete(&request("local-llm"), Some("pgx-local"), None)
            .await
            .response
            .expect_err("503");
        assert_eq!(error.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(header(&error, "Retry-After"), Some("5"));
    }

    #[tokio::test]
    async fn a_bad_request_is_passed_through_as_a_400_envelope() {
        let service = service(Err(("bad_request", "prompt too long")));
        let error = service
            .complete(&request("local-llm"), Some("pgx-local"), None)
            .await
            .response
            .expect_err("400");
        assert_eq!(error.status, StatusCode::BAD_REQUEST);
        assert_eq!(error.body["error"]["message"], "prompt too long");
        assert_eq!(error.body["error"]["type"], "invalid_request_error");
    }

    #[tokio::test]
    async fn every_attempt_is_recorded_even_when_the_request_fails() {
        // A failed request still made an attempt that the cost bus must bill.
        let outcome = service(Err(("status", "boom")))
            .complete(&request("local-llm"), Some("pgx-local"), None)
            .await;
        assert!(outcome.response.is_err());
        assert_eq!(outcome.attempts.len(), 1);
        assert_eq!(outcome.attempts[0].provider, "pgx-local");
        let failure = outcome.attempts[0]
            .failure
            .as_ref()
            .expect("a failed attempt");
        assert_eq!(failure.classification, "upstream_5xx");

        // A served request records the attempt with no failure.
        let outcome = service(Ok(()))
            .complete(&request("tier-high"), None, None)
            .await;
        assert!(outcome.response.is_ok());
        assert_eq!(outcome.attempts.len(), 1);
        assert!(outcome.attempts[0].failure.is_none());
        assert_eq!(outcome.attempts[0].provider, "pgx-local");
    }

    /// One scripted upstream answer, in the order the harness consumes it.
    enum Reply {
        /// A 200 with whitespace-only content: `EmptyReason::Blank`.
        Blank,
        /// A 200 with a real answer.
        Usable,
        /// A 200 whose content is `{}`: `EmptyReason::EmptyResult`, not a blank.
        Vacuous,
    }

    /// A provider that answers from a script, so a retry sees a different answer than attempt one.
    struct Scripted {
        name: String,
        replies: std::sync::Mutex<std::collections::VecDeque<Reply>>,
    }

    impl Provider for Scripted {
        fn name(&self) -> &str {
            &self.name
        }

        fn complete<'a>(
            &'a self,
            _request: &'a ChatCompletionRequest,
            _model_override: Option<&'a str>,
        ) -> provider::BoxFuture<'a, Result<provider::UpstreamResponse, UpstreamError>> {
            Box::pin(async move {
                let reply = self
                    .replies
                    .lock()
                    .expect("replies")
                    .pop_front()
                    .expect("the script ran out of replies");
                Ok(match reply {
                    Reply::Blank => usable_response("   "),
                    Reply::Usable => usable_response("the answer"),
                    Reply::Vacuous => usable_response("{}"),
                })
            })
        }

        fn stream<'a>(
            &'a self,
            _request: &'a ChatCompletionRequest,
            _model_override: Option<&'a str>,
        ) -> provider::BoxFuture<'a, Result<provider::ChunkStream, UpstreamError>> {
            Box::pin(async move {
                Err(UpstreamError::Unsupported {
                    provider: self.name.clone(),
                })
            })
        }
    }

    fn scripted_service(replies: Vec<Reply>, ground_truth: bool) -> RouterService {
        let yaml = format!(
            r#"
providers:
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:1/v1
    model: local-llm
    is_ground_truth: {ground_truth}
default_chain: [pgx-local]
"#
        );
        let catalog = Catalog::from_yaml(&yaml).expect("catalog");
        let mut providers: BTreeMap<String, Arc<dyn Provider>> = BTreeMap::new();
        providers.insert(
            "pgx-local".to_owned(),
            Arc::new(Scripted {
                name: "pgx-local".to_owned(),
                replies: std::sync::Mutex::new(std::collections::VecDeque::from(replies)),
            }),
        );
        service_from_parts(catalog, providers)
    }

    #[tokio::test]
    async fn a_blank_pinned_completion_is_retried_once_and_the_retry_serves() {
        let outcome = scripted_service(vec![Reply::Blank, Reply::Usable], false)
            .complete(&request("local-llm"), Some("pgx-local"), None)
            .await;
        let response = outcome.response.expect("the retry served");
        assert_eq!(response.served_provider.as_deref(), Some("pgx-local"));
        assert_eq!(outcome.attempts.len(), 2);
    }

    #[tokio::test]
    async fn a_second_blank_pinned_completion_is_the_reference_502() {
        let outcome = scripted_service(vec![Reply::Blank, Reply::Blank], false)
            .complete(&request("local-llm"), Some("pgx-local"), None)
            .await;
        assert_eq!(outcome.attempts.len(), 2, "exactly one retry");
        let error = outcome.response.expect_err("a second blank is refused");
        assert_eq!(error.status, StatusCode::BAD_GATEWAY);
        assert_eq!(
            error.body,
            serde_json::json!({"error": {
                "message": "upstream returned an empty completion",
                "type": "upstream_empty_completion",
            }})
        );
        assert_eq!(error.headers.len(), 1);
        assert_eq!(error.headers[0].0, CLASSIFICATION_HEADER);
        assert_eq!(error.headers[0].1, "upstream_empty_response");
    }

    #[tokio::test]
    async fn an_empty_result_is_not_retried() {
        // The queue's `Usable` reply is never reached: a vacuous `{}` is a 200 answer, not a blank.
        let outcome = scripted_service(vec![Reply::Vacuous, Reply::Usable], false)
            .complete(&request("local-llm"), Some("pgx-local"), None)
            .await;
        assert!(outcome.response.is_ok());
        assert_eq!(outcome.attempts.len(), 1);
        assert_eq!(outcome.attempts[0].outcome, OUTCOME_EMPTY_RESULT);
    }

    #[tokio::test]
    async fn a_ground_truth_blank_is_served_not_retried() {
        let outcome = scripted_service(vec![Reply::Blank, Reply::Usable], true)
            .complete(&request("local-llm"), Some("pgx-local"), None)
            .await;
        let response = outcome
            .response
            .expect("a ground-truth blank is the answer");
        assert_eq!(response.served_provider.as_deref(), Some("pgx-local"));
        assert_eq!(outcome.attempts.len(), 1, "the flag suppresses the retry");
    }

    /// A service whose default chain is `providers` in order, each answering from its own script.
    /// `ground_truth` names the one provider flagged ground truth, if any.
    fn scripted_chain_service(
        providers: Vec<(&str, Vec<Reply>)>,
        ground_truth: Option<&str>,
    ) -> RouterService {
        let entries: String = providers
            .iter()
            .map(|(name, _)| {
                let flag = if ground_truth == Some(*name) {
                    "    is_ground_truth: true\n"
                } else {
                    ""
                };
                format!(
                    "  - name: {name}\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://127.0.0.1:1/v1\n    model: {name}-model\n{flag}"
                )
            })
            .collect();
        let chain = providers
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(", ");
        let catalog =
            Catalog::from_yaml(&format!("providers:\n{entries}default_chain: [{chain}]\n"))
                .expect("catalog");
        let mut map: BTreeMap<String, Arc<dyn Provider>> = BTreeMap::new();
        for (name, replies) in providers {
            map.insert(
                name.to_owned(),
                Arc::new(Scripted {
                    name: name.to_owned(),
                    replies: std::sync::Mutex::new(std::collections::VecDeque::from(replies)),
                }),
            );
        }
        service_from_parts(catalog, map)
    }

    fn resolved_hop(
        index: i16,
        provider: &str,
        failover_on_error: bool,
    ) -> crate::policy::ResolvedHop {
        crate::policy::ResolvedHop {
            index,
            hop: crate::policy::Hop {
                target: crate::policy::Target {
                    kind: "platform".to_owned(),
                    provider: provider.to_owned(),
                    credential_id: None,
                },
                model: "local-llm".to_owned(),
                failover_on_error,
                failover_on_validation: false,
            },
        }
    }

    #[tokio::test]
    async fn a_blank_chain_completion_is_retried_once_on_the_next_hop() {
        let outcome = scripted_chain_service(
            vec![("alpha", vec![Reply::Blank]), ("beta", vec![Reply::Usable])],
            None,
        )
        .complete(&request("default"), None, None)
        .await;
        let response = outcome.response.expect("the next hop served");
        assert_eq!(response.served_provider.as_deref(), Some("beta"));
        assert_eq!(outcome.attempts.len(), 2);
    }

    #[tokio::test]
    async fn a_second_blank_chain_completion_is_the_reference_502() {
        // One provider: the retry lands on the same provider, and a second blank ends it.
        let outcome =
            scripted_chain_service(vec![("alpha", vec![Reply::Blank, Reply::Blank])], None)
                .complete(&request("default"), None, None)
                .await;
        assert_eq!(outcome.attempts.len(), 2, "exactly one retry");
        let error = outcome.response.expect_err("a second blank is refused");
        assert_eq!(error.status, StatusCode::BAD_GATEWAY);
        assert_eq!(
            error.body,
            serde_json::json!({"error": {
                "message": "upstream returned an empty completion",
                "type": "upstream_empty_completion",
            }})
        );
        assert_eq!(error.headers[0].1, "upstream_empty_response");
    }

    #[tokio::test]
    async fn the_blank_retry_is_request_level_across_chain_hops() {
        // alpha blanks and beta blanks: blank_retried is request-level, so gamma is never reached.
        let outcome = scripted_chain_service(
            vec![
                ("alpha", vec![Reply::Blank]),
                ("beta", vec![Reply::Blank]),
                ("gamma", vec![Reply::Usable]),
            ],
            None,
        )
        .complete(&request("default"), None, None)
        .await;
        assert_eq!(outcome.attempts.len(), 2);
        let error = outcome.response.expect_err("the second blank is refused");
        assert_eq!(error.status, StatusCode::BAD_GATEWAY);
    }

    #[tokio::test]
    async fn a_ground_truth_chain_blank_is_served_not_retried() {
        let outcome = scripted_chain_service(
            vec![("alpha", vec![Reply::Blank]), ("beta", vec![Reply::Usable])],
            Some("alpha"),
        )
        .complete(&request("default"), None, None)
        .await;
        let response = outcome
            .response
            .expect("a ground-truth blank is the answer");
        assert_eq!(response.served_provider.as_deref(), Some("alpha"));
        assert_eq!(outcome.attempts.len(), 1, "the flag suppresses the retry");
    }

    #[tokio::test]
    async fn a_blank_policy_hop_fails_over_to_the_next_hop() {
        let service = scripted_chain_service(
            vec![("alpha", vec![Reply::Blank]), ("beta", vec![Reply::Usable])],
            None,
        );
        let hops = vec![
            resolved_hop(0, "alpha", true),
            resolved_hop(1, "beta", true),
        ];
        let snap = service.snapshot();
        let outcome = service
            .complete_policy(
                &snap,
                &hops,
                &request("default"),
                DispatchAccess::default(),
                None,
            )
            .await;
        let response = outcome.response.expect("the next hop served");
        assert_eq!(response.served_provider.as_deref(), Some("beta"));
        assert_eq!(outcome.attempts.len(), 2);
        let served = outcome.served_hop.expect("a served hop");
        assert_eq!(served.index, 1);
        assert_eq!(served.reason, "failover_error");
    }

    #[tokio::test]
    async fn a_blank_policy_hop_without_failover_is_retried_itself() {
        let service =
            scripted_chain_service(vec![("alpha", vec![Reply::Blank, Reply::Usable])], None);
        let hops = vec![resolved_hop(0, "alpha", false)];
        let snap = service.snapshot();
        let outcome = service
            .complete_policy(
                &snap,
                &hops,
                &request("default"),
                DispatchAccess::default(),
                None,
            )
            .await;
        let response = outcome.response.expect("the retry served");
        assert_eq!(response.served_provider.as_deref(), Some("alpha"));
        assert_eq!(outcome.attempts.len(), 2);
        let served = outcome.served_hop.expect("a served hop");
        assert_eq!(served.index, 0);
        assert_eq!(served.reason, "first");

        // A second blank on that retry is the reference 502, not a third attempt.
        let service =
            scripted_chain_service(vec![("alpha", vec![Reply::Blank, Reply::Blank])], None);
        let hops = vec![resolved_hop(0, "alpha", false)];
        let snap = service.snapshot();
        let outcome = service
            .complete_policy(
                &snap,
                &hops,
                &request("default"),
                DispatchAccess::default(),
                None,
            )
            .await;
        assert_eq!(outcome.attempts.len(), 2);
        let error = outcome.response.expect_err("a second blank is refused");
        assert_eq!(error.status, StatusCode::BAD_GATEWAY);
    }

    // ── the route hint's enforced chain ─────────────────────────────────────────────────────

    fn hint_catalog() -> Catalog {
        Catalog::from_yaml(
            r#"
providers:
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:1/v1
    model: local-llm
    model_aliases:
      local-llm: local-llm
  - name: mini3-low
    enabled: true
    customer_eligible: false
    protocol: openai
    endpoint: http://127.0.0.1:1/v1
    model: tiny
    model_aliases:
      tier-low: tiny
default_chain: [pgx-local]
no_failover_aliases:
  - tier-low
"#,
        )
        .expect("catalog")
    }

    /// A provider whose free-slot count the test decides.
    struct SlotFake {
        name: String,
        free: usize,
    }

    impl Provider for SlotFake {
        fn name(&self) -> &str {
            &self.name
        }

        fn complete<'a>(
            &'a self,
            _request: &'a ChatCompletionRequest,
            _model_override: Option<&'a str>,
        ) -> provider::BoxFuture<'a, Result<provider::UpstreamResponse, UpstreamError>> {
            Box::pin(async move {
                Err(UpstreamError::Transport {
                    provider: self.name.clone(),
                    message: "route-only test provider".to_owned(),
                })
            })
        }

        fn stream<'a>(
            &'a self,
            _request: &'a ChatCompletionRequest,
            _model_override: Option<&'a str>,
        ) -> provider::BoxFuture<'a, Result<provider::ChunkStream, UpstreamError>> {
            Box::pin(async move {
                Err(UpstreamError::Transport {
                    provider: self.name.clone(),
                    message: "route-only test provider".to_owned(),
                })
            })
        }

        fn available_slots(&self) -> Option<usize> {
            Some(self.free)
        }
    }

    fn hint_service(mini3_free: usize) -> RouterService {
        let mut providers: BTreeMap<String, Arc<dyn Provider>> = BTreeMap::new();
        providers.insert(
            "pgx-local".to_owned(),
            Arc::new(Fake {
                name: "pgx-local".to_owned(),
                answer: Ok(()),
            }),
        );
        providers.insert(
            "mini3-low".to_owned(),
            Arc::new(SlotFake {
                name: "mini3-low".to_owned(),
                free: mini3_free,
            }),
        );
        service_from_parts(hint_catalog(), providers)
    }

    fn pinned_of(route: Route) -> (String, Option<String>) {
        match route {
            Route::Pinned {
                provider,
                model_override,
            } => (provider, model_override),
            _ => panic!("expected a pinned route"),
        }
    }

    #[test]
    fn a_router_pick_pins_pgx_local_and_never_starts_with_the_small_tier() {
        let service = hint_service(1);
        for model in ["gemma", "", "default"] {
            assert_eq!(
                pinned_of(route_of(&service, &request(model), None)),
                ("pgx-local".to_owned(), Some("local-llm".to_owned())),
                "model {model:?} must default to local-llm on pgx-local, not tier-low"
            );
        }
        // A saturated small provider changes nothing: it was never eligible for router picks.
        let saturated = hint_service(0);
        assert_eq!(
            pinned_of(route_of(&saturated, &request("gemma"), None)),
            ("pgx-local".to_owned(), Some("local-llm".to_owned()))
        );
    }

    #[test]
    fn pins_and_explicit_models_keep_precedence() {
        let service = hint_service(1);
        match route_of(&service, &request("gemma"), Some("pgx-local")) {
            Route::Pinned { provider, .. } => assert_eq!(provider, "pgx-local"),
            _ => panic!("an X-Provider pin must stay pinned"),
        }
        match route_of(&service, &request("local-llm"), None) {
            Route::Pinned { provider, .. } => assert_eq!(provider, "pgx-local"),
            _ => panic!("an aliased model must stay pinned to its owner"),
        }
        match route_of(&service, &request("tiny"), None) {
            Route::Pinned { provider, .. } => assert_eq!(provider, "mini3-low"),
            _ => panic!("a provider-served model id must stay pinned"),
        }
        match route_of(&service, &request("undeclared-model"), None) {
            Route::Refused(_) => {}
            _ => panic!("an unknown model must stay refused"),
        }
    }

    #[test]
    fn capacity_is_false_for_a_provider_this_process_never_built() {
        let service = hint_service(1);
        assert!(!service.provider_has_capacity("disabled-low"));
        assert!(!service.provider_has_capacity("pgx-local-something"));
        assert!(service.provider_has_capacity("pgx-local"));
        assert!(service.provider_has_capacity("mini3-low"));
    }
}
