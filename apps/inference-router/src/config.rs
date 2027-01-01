//! Configuration from the environment.
//!
//! The names are the live service's (`INFERENCE_ROUTER_*`), deliberately: the deployment reuses
//! the existing ConfigMap mount and Secret, so the cutover is a deployment, not a config rewrite.
//! `from_lookup` exists so the parser is testable without mutating process-global environment
//! variables (tests run in parallel in one process).

use std::net::{Ipv4Addr, SocketAddr};

use crate::auth::Mode;
use std::path::PathBuf;

/// The port the live service binds when `BIND_ADDR` is absent.
pub const DEFAULT_PORT: u16 = 8150;

/// The live deployment's provider catalog mount (`settings.py:532`).
pub const DEFAULT_PROVIDERS_CONFIG: &str = "/config/providers.yaml";

/// Everything the process reads before it serves a request.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The listener address (`BIND_ADDR`, else `0.0.0.0:$INFERENCE_ROUTER_PORT`).
    pub bind: SocketAddr,
    /// `INFERENCE_ROUTER_METRICS_PORT` — the dedicated Prometheus scrape port. Absent or `0`
    /// disables the listener; the API port never serves `/metrics`.
    pub metrics_port: u16,
    /// The service's own database. Required to serve; `--print-openapi` never reads it.
    pub database_url: Option<String>,
    /// The provider catalog YAML (the live ConfigMap's mount path by default).
    pub providers_config_path: PathBuf,
    /// `INFERENCE_ROUTER_CATALOG_RELOAD_SECONDS` — how often the providers file is polled for
    /// changes; `0` disables hot reload (boot-time catalog only). Default 10 s.
    pub catalog_reload_seconds: f64,
    /// `INFERENCE_ROUTER_ENVIRONMENT` — `development` also enables the docs routes.
    pub environment: String,
    /// `ENABLE_DOCS=true` (the live deployment sets it) or `environment == development`.
    pub docs_enabled: bool,
    /// How long a request waits for a per-provider concurrency slot before it is shed as
    /// `queue_rejected` (`PROVIDER_SLOT_WAIT_TIMEOUT`, default 30 s).
    pub provider_slot_wait_seconds: f64,
    /// `INFERENCE_ROUTER_CHAIN_DEADLINE_SECONDS` — cumulative wall-clock budget (seconds) for an
    /// entire routed failover chain. `<= 0` disables the deadline; the default is 300 s (the
    /// Python reference's default; the live deployment sets 1200 s). Pinned dispatch is exempt.
    pub chain_deadline_seconds: f64,
    /// `INFERENCE_ROUTER_CHAIN_MIN_HOP_SECONDS` — minimum remaining chain budget (seconds)
    /// required to dispatch another hop, and the per-hop reservation unit; default 60 s, must be
    /// positive finite.
    pub chain_min_hop_seconds: f64,
    /// `INFERENCE_ROUTER_SCHEDULER_BREAKER_THRESHOLD` — consecutive failed attempts before the
    /// scheduler skips a provider while another eligible provider exists (`0` disables).
    pub scheduler_breaker_threshold: u32,
    /// `INFERENCE_ROUTER_SCHEDULER_BREAKER_COOLDOWN_SECONDS` — cooldown before a half-open probe.
    pub scheduler_breaker_cooldown_seconds: f64,
    /// How long the streaming handler waits for the upstream stream to open before it flushes
    /// the SSE response head and starts keepalives (`INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS`,
    /// default 35 000, or the provider slot wait when that is larger). `0` disables the early
    /// flush and restores the baseline behaviour; a non-zero value must at least cover the
    /// provider slot wait, otherwise a slow shed would surface as a mid-stream error instead of
    /// its HTTP status.
    pub stream_headers_grace_ms: u64,
    /// The keepalive-comment cadence while a stream waits for its upstream
    /// (`INFERENCE_ROUTER_STREAM_KEEPALIVE_MS`, default 10 000). Must stay below every caller's
    /// stream-idle budget.
    pub stream_keepalive_ms: u64,
    /// `INFERENCE_ROUTER_INTROSPECT_MODE` (`off` | `observe` | `enforce`); when unset, `enforce`
    /// iff `INFERENCE_ROUTER_REQUIRE_CALLER_LICENSE` is true, else `off`.
    pub introspect_mode: Mode,
    /// `INFERENCE_ROUTER_LICENSE_INTROSPECT_URL` — the licences `/license/introspect` endpoint.
    pub introspect_url: String,
    /// `INFERENCE_ROUTER_LICENSE_INTROSPECT_TIMEOUT` (seconds, default 2).
    pub introspect_timeout_seconds: f64,
    /// `INFERENCE_ROUTER_LICENSE_INTROSPECT_FAIL_OPEN` (default true): an outage is not a verdict.
    pub introspect_fail_open: bool,
    /// `SERVICE_ACTOR_ID` — this service's own Keycloak subject, stamped as the cost event's
    /// `actor_id` when the caller sent no `X-Actor-Id`. Same name and meaning as every other
    /// emitter in the estate (billing's attribution rule triages it with `printenv` in the pod).
    /// Absent is legal: the actor stays empty, exactly as it did before the port.
    pub service_actor_id: Option<String>,
    /// `INFERENCE_ROUTER_METERING_REDIS_URL` — the cost bus. Absent means metering is off, and the
    /// boot log says so; it is never a silent no-op.
    pub metering_redis_url: Option<String>,
    /// `INFERENCE_ROUTER_METERING_COSTS_ENABLED` (the reference defaults to true).
    pub metering_costs_enabled: bool,
    /// `INFERENCE_ROUTER_METERING_COSTS_STREAM` (the reference default; the live deployment sets
    /// `billing:costs`).
    pub metering_costs_stream: String,
    /// `INFERENCE_ROUTER_BUDGET_GATE_MODE` — `off` makes no call at all; **absent means
    /// `enforce`**, so an unbudgeted deploy is refused rather than silently allowed (§7.5).
    pub budget_gate_mode: GateMode,
    /// `INFERENCE_ROUTER_BUDGET_GATE_BILLING_BASE_URL` — billing's `/api/budget/reserve` origin.
    pub budget_gate_billing_base_url: String,
    /// `INFERENCE_ROUTER_BUDGET_GATE_TIMEOUT_SECONDS` — the WHOLE reserve call, no retries.
    pub budget_gate_timeout_seconds: f64,
    /// `INFERENCE_ROUTER_BUDGET_GATE_RESERVE_TTL_SECONDS` — billing accepts 5..=600.
    pub budget_gate_reserve_ttl_seconds: i64,
    /// `INFERENCE_ROUTER_BUDGET_GATE_BREAKER_THRESHOLD` — consecutive billing infrastructure
    /// failures before the budget gate stops calling billing; `0` disables the breaker.
    pub budget_gate_breaker_threshold: u32,
    /// `INFERENCE_ROUTER_BUDGET_GATE_BREAKER_COOLDOWN_SECONDS` — how long an open breaker skips
    /// the reserve before one half-open probe is allowed.
    pub budget_gate_breaker_cooldown_seconds: f64,
    /// `INFERENCE_ROUTER_PAID_ADDON_REQUIRED` (default false) — when `true`, a paid tier needs the
    /// licence's active paid-only add-on and an allowed reservation from it, in every gate mode.
    /// Otherwise a paid call spends the shared budget. It grants nothing: the tier's plan
    /// entitlement is required either way.
    pub paid_addon_required: bool,
    /// `INFERENCE_ROUTER_PAID_SHUTDOWN_DRAIN_SECONDS` — how long open paid calls may go on after
    /// the stop signal before they are ended and booked; above 0 and at most 840, the default. The
    /// deployment's termination grace period must be longer.
    pub paid_shutdown_drain: std::time::Duration,
    /// `INFERENCE_ROUTER_POLICY_MODE` — `store` runs the store and admin API but routes globally.
    pub policy_mode: PolicyMode,
    /// `INFERENCE_ROUTER_POLICY_CACHE_TTL_SECONDS` — bounds staleness with the epoch poll.
    pub policy_cache_ttl_seconds: f64,
    /// `INFERENCE_ROUTER_POLICY_EPOCH_POLL_SECONDS` — no LISTEN/NOTIFY: pgbouncer pools.
    pub policy_epoch_poll_seconds: f64,
    /// `INFERENCE_ROUTER_ROUTE_HINT` — `off` (default), `shadow` or `enforce`. The hint is
    /// computed and recorded on every call; `shadow` stays record-only, while `enforce` enables
    /// the guarded deterministic-hint canary (default sample 0, so off until configured).
    pub route_hint_mode: RouteHintMode,
    /// `INFERENCE_ROUTER_ROUTE_HINT_SMALL_MAX_TOKENS` — the estimated prompt size at or below
    /// which a tool-free request is hinted `tier-small`.
    pub route_hint_small_max_tokens: u32,
    /// `INFERENCE_ROUTER_ROUTE_HINT_SMALL_ALIAS` — the catalog alias whose owner the hinted
    /// small tier prefers (default `tier-low`, the low tier the catalog already declares).
    pub route_hint_small_alias: String,
    /// `INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT` — deterministic 0..=100 sample percentage of
    /// guard-eligible requests routed to the canary provider in `enforce` mode. Default 0 (off).
    pub route_hint_canary_percent: u8,
    /// `INFERENCE_ROUTER_ROUTE_HINT_CANARY_TENANT` — the single effective tenant identifier the
    /// canary may route (default `svc-strata-rag`). Any other tenant is refused by the guard.
    pub route_hint_canary_tenant: String,
    /// `INFERENCE_ROUTER_ROUTE_HINT_CANARY_PROVIDER` — provider the canary dispatches to
    /// (default `mini3-local`). Must be configured in the catalog for the canary to engage.
    pub route_hint_canary_provider: String,
    /// `INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_PROMPT_TOKENS` — prompt token estimate ceiling for
    /// a canary-eligible request (default 32768).
    pub route_hint_canary_max_prompt_tokens: i64,
    /// `INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_TOKENS` — request `max_tokens` ceiling for a
    /// canary-eligible request (default 2048); an absent `max_tokens` is not eligible.
    pub route_hint_canary_max_tokens: u32,
    /// `INFERENCE_ROUTER_ROUTE_HINT_CANARY_TIMEOUT_MS` — wall-clock budget for one canary attempt
    /// before falling back to the default route (default 30000).
    pub route_hint_canary_timeout_ms: u64,
    /// `INFERENCE_ROUTER_LAYA_MODE` — `off` (default), `shadow` or `enforce`. `shadow` classifies a
    /// sampled request with Laya in a DETACHED task and records the answer on
    /// `inference_laya_shadow`; nothing in routing reads it. `enforce` enables the synchronous
    /// policy gate, while policies in `shadow`/`off` still leave routing unchanged.
    pub laya_mode: LayaMode,
    /// `INFERENCE_ROUTER_LAYA_URL` — the Jev API base behind the licence-gated gateway. No pod
    /// can dial the pgx bridge directly; the gateway route is the sanctioned path.
    pub laya_url: String,
    /// `INFERENCE_ROUTER_LAYA_MODEL` — the Jev model name.
    pub laya_model: String,
    /// `INFERENCE_ROUTER_LAYA_TIMEOUT_MS` — the whole classify call, per attempt (default
    /// 5000 ms).
    pub laya_timeout_ms: u64,
    /// `INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS` — wall-clock budget for the Laya-routed
    /// small-tier dispatch before falling back to the normal route, for both buffered and
    /// streaming completions (default 15000 ms; must be positive). Kept separate from the
    /// synchronous Laya classification timeout above.
    pub laya_small_timeout_ms: u64,
    /// `INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT` — 0..=100, bucketed deterministically off the
    /// request fingerprint so a request always makes the same decision.
    pub laya_sample_percent: u8,
    /// `INFERENCE_ROUTER_LAYA_MAX_CONCURRENCY` — in-flight classify calls per pod.
    pub laya_max_concurrency: usize,
    /// `INFERENCE_ROUTER_LAYA_MAX_STATE_CHARS` — the classifier state character budget (default
    /// 6144, inside the checkpoint's 8192-position window); the state builder keeps the smaller
    /// of this, the 6144-character state ceiling and `max_state_tokens` × 4.
    pub laya_max_state_chars: usize,
    /// `INFERENCE_ROUTER_LAYA_MAX_STATE_TOKENS` — the Laya context budget (default 1536, the
    /// token quarter of the raised 6144-character state); the state builder keeps the smaller
    /// of this × 4 characters and `max_state_chars` and records truncation.
    pub laya_max_state_tokens: usize,
    /// `INFERENCE_ROUTER_LAYA_HOLDOUT_PERCENT` — deterministic control arm share for quality
    /// sampling (0..=100, default 2).
    pub laya_holdout_percent: f64,
    /// `INFERENCE_ROUTER_LAYA_BREAKER_FAILURES` — consecutive failures before the breaker opens.
    pub laya_breaker_failures: u32,
    /// `INFERENCE_ROUTER_LAYA_BREAKER_COOLDOWN_MS` — open-breaker cooldown before one probe.
    pub laya_breaker_cooldown_ms: u64,
    /// `INFERENCE_ROUTER_LAYA_RETENTION_DAYS` — shadow/quality retention window.
    pub laya_retention_days: u32,
    /// `INFERENCE_ROUTER_LAYA_MIN_TOP_PROBABILITY` — shadow abstain threshold on the top class
    /// probability (`0` records the argmax as before).
    pub laya_min_top_probability: f64,
    /// `INFERENCE_ROUTER_LAYA_MIN_MARGIN` — shadow abstain threshold on top-minus-second
    /// probability (`0` records the argmax as before).
    pub laya_min_margin: f64,
    /// `INFERENCE_ROUTER_LAYA_LICENCE_TOKEN` — the app-`laya` licence token. Absent is legal:
    /// the shadow is skipped (`no_token`), never a boot failure.
    pub laya_licence_token: Option<LicenceToken>,
    /// `INFERENCE_ROUTER_EXTRA_CA_CERT` — path to a PEM CA certificate added to the Laya HTTP
    /// client's default roots (unset/empty keeps the default public roots only).
    pub laya_extra_ca_cert: Option<String>,
    /// `INFERENCE_ROUTER_LAYA_SMALL_PROVIDER` — catalog provider for Laya-routed small requests.
    pub laya_small_provider: String,
    /// `INFERENCE_ROUTER_LAYA_QUALITY_SAMPLE_PERCENT` — deterministic quality-sample bucket share
    /// (0..=100, default 100).
    pub laya_quality_sample_percent: u8,
    /// `INFERENCE_ROUTER_LAYA_JUDGE_URL` — pgx vLLM OpenAI-compatible base URL for the judge.
    pub laya_judge_url: String,
    /// `INFERENCE_ROUTER_LAYA_JUDGE_MODEL` — model alias the judge requests.
    pub laya_judge_model: String,
    /// `INFERENCE_ROUTER_LAYA_JUDGE_TIMEOUT_MS` — whole judge call timeout.
    pub laya_judge_timeout_ms: u64,
    /// `INFERENCE_ROUTER_LAYA_JUDGE_MAX_CONCURRENCY` — in-flight judge calls per pod.
    pub laya_judge_max_concurrency: usize,
    /// `INFERENCE_ROUTER_LAYA_JUDGE_INTERVAL_SECONDS` — judge worker tick interval.
    pub laya_judge_interval_seconds: f64,
    /// `INFERENCE_ROUTER_LAYA_JUDGE_BATCH_SIZE` — max pending samples per judge tick.
    pub laya_judge_batch_size: i64,
    /// `INFERENCE_ROUTER_LAYA_UPDATER_INTERVAL_SECONDS` — policy updater tick interval.
    pub laya_updater_interval_seconds: f64,
    /// `INFERENCE_ROUTER_LAYA_RETENTION_INTERVAL_SECONDS` — retention worker tick interval.
    pub laya_retention_interval_seconds: f64,
    /// `INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS` — worker lease TTL.
    pub laya_lease_ttl_seconds: u64,
    /// `INFERENCE_ROUTER_LAYA_GUARD_MAX_PROMPT_TOKENS` — default per-class prompt guard (NULL in
    /// policy = guard off; config default is `None`).
    pub laya_guard_max_prompt_tokens: Option<i64>,
    /// `INFERENCE_ROUTER_LAYA_GUARD_MAX_COMPLETION_TOKENS` — default per-class completion guard.
    pub laya_guard_max_completion_tokens: Option<i64>,
    /// `INFERENCE_ROUTER_LAYA_GUARD_MAX_LAYA_LATENCY_MS` — default per-class Laya latency guard.
    pub laya_guard_max_laya_latency_ms: Option<i64>,
    /// `INFERENCE_ROUTER_VLLM_LICENCE_TOKEN` — bearer token for the pgx vLLM judge endpoint.
    pub vllm_licence_token: Option<LicenceToken>,
    /// `INFERENCE_ROUTER_INTERNAL_SECRET` — the six `/api/internal/*` reads' shared secret.
    pub private_api_secret: Option<String>,
    /// `INFERENCE_ROUTER_SECRET_KEK` — base64 32-byte KEK for tenant provider credentials.
    /// Absent means BYO provider writes are refused with 503; never logged.
    pub secret_kek: Option<SecretKek>,
    /// `INFERENCE_ROUTER_SECRET_KEK_ID` — the current key generation id (`kek:v<N>`); default
    /// `kek:v1`. New ciphertext is sealed under this generation.
    pub secret_kek_id: String,
    /// `INFERENCE_ROUTER_SECRET_KEK_PREVIOUS` — optional previous base64 32-byte KEK accepted
    /// for opening and lazily re-wrapped rows during a rotation.
    pub secret_kek_previous: Option<SecretKek>,
    /// `INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID` — previous key generation id; default `kek:v1`
    /// when `INFERENCE_ROUTER_SECRET_KEK_PREVIOUS` is set and this variable is absent.
    pub secret_kek_previous_id: Option<String>,
    /// `INFERENCE_ROUTER_BYO_BASE_URL_ALLOWLIST` — hosts (or host:port/origin) allowed to use
    /// plain http for a BYO provider base URL. Private/loopback hosts stay blocked.
    pub byo_base_url_allowlist: Vec<String>,
    /// `INFERENCE_ROUTER_INTERNAL_PUBLIC_HOST_SUFFIXES` — Host suffixes that mean the request
    /// came through the PUBLIC ingress; `/api/internal/*` answers 404 for them.
    pub public_host_suffixes: Vec<String>,
    /// `INFERENCE_ROUTER_KEYCLOAK_JWKS_URL` — verifies the service-account JWT on `/api/admin/*`.
    /// Unset makes the admin API answer 503 (fail closed).
    pub keycloak_jwks_url: Option<String>,
    /// `INFERENCE_ROUTER_PORTAL_JWKS_URL` — verifies the forwarded portal JWT. Unset falls back
    /// to `keycloak_jwks_url` (the reference's rule).
    pub portal_jwks_url: Option<String>,
    /// `INFERENCE_ROUTER_ADMIN_AZP_ALLOWLIST` — client ids (`azp`) whose service-account JWT may
    /// call `/api/admin/*`. Empty makes the admin API answer 503.
    pub admin_azp_allowlist: Vec<String>,
    /// `INFERENCE_ROUTER_ADMIN_JWT_ISSUERS` — optional `iss` allowlist for `/api/admin/*`.
    /// Empty means the issuer is not checked (the JWKS pins the realm).
    pub admin_jwt_issuers: Vec<String>,
    /// `INFERENCE_ROUTER_WHOAMI_RATE_LIMIT_PER_MINUTE` — per client host, per pod.
    pub whoami_rate_limit_per_minute: u32,
    /// `INFERENCE_CAPTURE_ALLOWED_CALLERS` — deliberately UNPREFIXED (the reference aliases it).
    /// `X-App-Id` values allowed to read a captured body; empty means every capture read is 403,
    /// which is the live deployment's state and the captured golden.
    pub inference_capture_allowed_callers: Vec<String>,
    /// `COMMERCIAL_PLATFORM_TENANT_IDS` — deliberately UNPREFIXED, matching the live manifest.
    pub commercial_platform_tenant_ids: Vec<String>,
    /// `AUTH_DELEGATING_SUBJECTS` — the FLEET's allowlist of subjects permitted to name another
    /// tenant via `X-Effective-Tenant-Id`. Deliberately UNPREFIXED: the same value is read by
    /// the modality gateway and mlx_backend, so one list serves every hop.
    pub auth_delegating_subjects: Vec<String>,
}

/// `INFERENCE_ROUTER_BUDGET_GATE_MODE`, exactly the reference's three states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateMode {
    Off,
    Shadow,
    Enforce,
}

impl GateMode {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "shadow" => Some(Self::Shadow),
            "enforce" => Some(Self::Enforce),
            _ => None,
        }
    }
}

/// `INFERENCE_ROUTER_POLICY_MODE`. `store` is the rollback position: the policy store and the
/// admin API are live, routing ignores policies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyMode {
    Off,
    Store,
    On,
}

impl PolicyMode {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "store" => Some(Self::Store),
            "on" => Some(Self::On),
            _ => None,
        }
    }
}

/// `INFERENCE_ROUTER_ROUTE_HINT`. `off` records nothing; `shadow` computes the deterministic
/// tier hint and records it beside the real choice; `enforce` additionally enables the guarded
/// deterministic-hint canary (default sample 0, so off until configured). Prompt length alone
/// never selects a provider (#2842): selection reads the hint only through
/// `route_hint::canary_selected`. An unknown value is a boot error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteHintMode {
    Off,
    Shadow,
    Enforce,
}

impl RouteHintMode {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "shadow" => Some(Self::Shadow),
            "enforce" => Some(Self::Enforce),
            _ => None,
        }
    }

    /// Whether any generic length-only routing may act on the hint. Always false: even in
    /// `enforce` mode the only path from hint to selection is the separately guarded
    /// `route_hint::canary_selected`, never a bare tier reroute (#2842).
    pub fn enforces(self) -> bool {
        false
    }
}

/// `INFERENCE_ROUTER_LAYA_MODE`. `off` (default) is the kill switch: no call, no row. `shadow`
/// records detached classifications and changes nothing. `enforce` arms the synchronous policy
/// gate; a policy row still in `off`/`shadow` leaves routing unchanged. An unknown value is a
/// boot error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayaMode {
    Off,
    Shadow,
    Enforce,
}

impl LayaMode {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "shadow" => Some(Self::Shadow),
            "enforce" => Some(Self::Enforce),
            _ => None,
        }
    }

    /// Whether the detached shadow observation is armed. True ONLY for `shadow`: `enforce` must
    /// not spawn a second, detached Laya call beside the synchronous gate.
    pub fn shadowing(self) -> bool {
        matches!(self, Self::Shadow)
    }

    /// Whether the synchronous policy gate may route requests.
    pub fn enforcing(self) -> bool {
        matches!(self, Self::Enforce)
    }
}

/// A bearer that must never reach `Debug` output — `Config` derives `Debug`, and a licence
/// token in a log line is a credential leak. Comparison is by value (the parser's tests compare
/// whole `Config`s).
#[derive(Clone, PartialEq, Eq)]
pub struct LicenceToken(String);

impl LicenceToken {
    pub fn new(raw: String) -> Self {
        Self(raw)
    }

    /// The wire value. Callers hand it to a request header only — never to a log.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for LicenceToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

/// A KEK that must never reach `Debug` output.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretKek(String);

impl SecretKek {
    pub fn new(raw: String) -> Self {
        Self(raw)
    }

    /// The base64 wire value. Callers hand it only to the sealer.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for SecretKek {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("BIND_ADDR is not a socket address: {0}")]
    InvalidBind(String),
    #[error("INFERENCE_ROUTER_PORT is not a port number: {0}")]
    InvalidPort(String),
    #[error("INFERENCE_ROUTER_METRICS_PORT is not a port number: {0}")]
    InvalidMetricsPort(String),
    #[error("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT is not a positive number of seconds: {0}")]
    InvalidSlotWait(String),
    #[error("INFERENCE_ROUTER_CHAIN_DEADLINE_SECONDS is not a finite number of seconds: {0}")]
    InvalidChainDeadline(String),
    #[error("INFERENCE_ROUTER_CHAIN_MIN_HOP_SECONDS is not a positive number of seconds: {0}")]
    InvalidChainMinHop(String),
    #[error("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS is not a number of milliseconds: {0}")]
    InvalidStreamGrace(String),
    #[error("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS is unusable: {0}")]
    StreamGraceTooShort(String),
    #[error("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS is not a positive number of milliseconds: {0}")]
    InvalidStreamKeepalive(String),
    #[error("INFERENCE_ROUTER_INTROSPECT_MODE is not one of off/observe/enforce: {0}")]
    InvalidIntrospectMode(String),
    #[error("INFERENCE_ROUTER_LICENSE_INTROSPECT_TIMEOUT is not a number of seconds: {0}")]
    InvalidIntrospectTimeout(String),
    #[error("INFERENCE_ROUTER_DATABASE_URL (or DATABASE_URL) is required to serve")]
    MissingDatabaseUrl,
    #[error("INFERENCE_ROUTER_BUDGET_GATE_MODE is not one of off/shadow/enforce: {0}")]
    InvalidBudgetGateMode(String),
    #[error("INFERENCE_ROUTER_PAID_ADDON_REQUIRED is not true or false: {0:?}")]
    InvalidPaidAddonRequired(String),
    #[error(
        "INFERENCE_ROUTER_PAID_SHUTDOWN_DRAIN_SECONDS is not a number of seconds above 0 and at most 840: {0}"
    )]
    InvalidPaidShutdownDrain(String),
    #[error("INFERENCE_ROUTER_POLICY_MODE is not one of off/store/on: {0}")]
    InvalidPolicyMode(String),
    #[error("INFERENCE_ROUTER_ROUTE_HINT is not one of off/shadow/enforce: {0}")]
    InvalidRouteHintMode(String),
    #[error("INFERENCE_ROUTER_ROUTE_HINT_SMALL_MAX_TOKENS is not a token count: {0}")]
    InvalidRouteHintSmallMaxTokens(String),
    #[error("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT is not 0..=100: {0}")]
    InvalidCanaryPercent(String),
    #[error("INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_PROMPT_TOKENS is not a positive integer: {0}")]
    InvalidCanaryMaxPromptTokens(String),
    #[error("INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_TOKENS is not a positive integer: {0}")]
    InvalidCanaryMaxTokens(String),
    #[error("INFERENCE_ROUTER_ROUTE_HINT_CANARY_TIMEOUT_MS is not a positive integer: {0}")]
    InvalidCanaryTimeout(String),
    #[error("INFERENCE_ROUTER_LAYA_MODE is not one of off/shadow/enforce: {0}")]
    InvalidLayaMode(String),
    #[error("INFERENCE_ROUTER_LAYA_TIMEOUT_MS is not a positive number of milliseconds: {0}")]
    InvalidLayaTimeout(String),
    #[error("INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS is not a positive number of milliseconds: {0}")]
    InvalidLayaSmallTimeout(String),
    #[error("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT is not 0..=100: {0}")]
    InvalidLayaSamplePercent(String),
    #[error("INFERENCE_ROUTER_LAYA_MAX_CONCURRENCY must be at least 1: {0}")]
    InvalidLayaConcurrency(String),
    #[error("INFERENCE_ROUTER_LAYA_MAX_STATE_CHARS must be at least 1: {0}")]
    InvalidLayaMaxStateChars(String),
    #[error(
        "INFERENCE_ROUTER_BUDGET_GATE_TIMEOUT_SECONDS is not a positive number of seconds: {0}"
    )]
    InvalidBudgetTimeout(String),
    #[error("INFERENCE_ROUTER_BUDGET_GATE_RESERVE_TTL_SECONDS is not 5..=600: {0}")]
    InvalidReserveTtl(String),
    #[error("INFERENCE_ROUTER_POLICY_CACHE_TTL_SECONDS is not a number in (0, 60]: {0}")]
    InvalidPolicyCacheTtl(String),
    #[error("INFERENCE_ROUTER_POLICY_EPOCH_POLL_SECONDS is not a number in (0, 5]: {0}")]
    InvalidPolicyEpochPoll(String),
    #[error("INFERENCE_ROUTER_WHOAMI_RATE_LIMIT_PER_MINUTE must be at least 1: {0}")]
    InvalidWhoamiRateLimit(String),
    #[error("INFERENCE_ROUTER_CATALOG_RELOAD_SECONDS is not a non-negative number of seconds: {0}")]
    InvalidCatalogReload(String),
    #[error("INFERENCE_ROUTER_BUDGET_GATE_BREAKER_THRESHOLD is not a whole number: {0}")]
    InvalidBudgetBreaker(String),
    #[error("INFERENCE_ROUTER_SCHEDULER_BREAKER_THRESHOLD is not a whole number: {0}")]
    InvalidSchedulerBreaker(String),
    #[error(
        "INFERENCE_ROUTER_SCHEDULER_BREAKER_COOLDOWN_SECONDS is not a positive number of seconds: {0}"
    )]
    InvalidSchedulerBreakerCooldown(String),
    #[error(
        "INFERENCE_ROUTER_BUDGET_GATE_BREAKER_COOLDOWN_SECONDS is not a positive number of seconds: {0}"
    )]
    InvalidBudgetBreakerCooldown(String),
    #[error("INFERENCE_ROUTER_LAYA_MIN_TOP_PROBABILITY is not a probability in [0, 1]: {0}")]
    InvalidLayaProbability(String),
    #[error("INFERENCE_ROUTER_LAYA_MIN_MARGIN is not a probability in [0, 1]: {0}")]
    InvalidLayaMargin(String),
    #[error("INFERENCE_ROUTER_LAYA_MAX_STATE_TOKENS must be at least 1: {0}")]
    InvalidLayaMaxStateTokens(String),
    #[error("INFERENCE_ROUTER_LAYA_HOLDOUT_PERCENT is not 0..=100: {0}")]
    InvalidLayaHoldoutPercent(String),
    #[error("INFERENCE_ROUTER_LAYA_BREAKER_FAILURES must be at least 1: {0}")]
    InvalidLayaBreakerFailures(String),
    #[error("INFERENCE_ROUTER_LAYA_BREAKER_COOLDOWN_MS must be at least 1: {0}")]
    InvalidLayaBreakerCooldown(String),
    #[error("INFERENCE_ROUTER_LAYA_RETENTION_DAYS must be at least 1: {0}")]
    InvalidLayaRetentionDays(String),
    #[error("INFERENCE_ROUTER_LAYA_QUALITY_SAMPLE_PERCENT is not 0..=100: {0}")]
    InvalidLayaQualitySamplePercent(String),
    #[error("INFERENCE_ROUTER_LAYA_JUDGE_TIMEOUT_MS is not a positive number of milliseconds: {0}")]
    InvalidLayaJudgeTimeout(String),
    #[error("INFERENCE_ROUTER_LAYA_JUDGE_MAX_CONCURRENCY must be at least 1: {0}")]
    InvalidLayaJudgeConcurrency(String),
    #[error(
        "INFERENCE_ROUTER_LAYA_JUDGE_INTERVAL_SECONDS is not a positive number of seconds: {0}"
    )]
    InvalidLayaJudgeInterval(String),
    #[error("INFERENCE_ROUTER_LAYA_JUDGE_BATCH_SIZE must be at least 1: {0}")]
    InvalidLayaJudgeBatchSize(String),
    #[error(
        "INFERENCE_ROUTER_LAYA_UPDATER_INTERVAL_SECONDS is not a positive number of seconds: {0}"
    )]
    InvalidLayaUpdaterInterval(String),
    #[error(
        "INFERENCE_ROUTER_LAYA_RETENTION_INTERVAL_SECONDS is not a positive number of seconds: {0}"
    )]
    InvalidLayaRetentionInterval(String),
    #[error("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS must be at least 1: {0}")]
    InvalidLayaLeaseTtl(String),
    #[error("INFERENCE_ROUTER_LAYA_GUARD_MAX_PROMPT_TOKENS must be at least 1: {0}")]
    InvalidLayaGuardMaxPromptTokens(String),
    #[error("INFERENCE_ROUTER_LAYA_GUARD_MAX_COMPLETION_TOKENS must be at least 1: {0}")]
    InvalidLayaGuardMaxCompletionTokens(String),
    #[error("INFERENCE_ROUTER_LAYA_GUARD_MAX_LAYA_LATENCY_MS must be at least 1: {0}")]
    InvalidLayaGuardMaxLayaLatencyMs(String),
    #[error(
        "INFERENCE_ROUTER_SECRET_KEK_ID or INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID is not a kek:v<N> key id: {0}"
    )]
    InvalidSecretKekKeyId(String),
    #[error("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID duplicates the current key id: {0}")]
    DuplicateSecretKekKeyId(String),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup<F>(lookup: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let bind = match non_empty(lookup("BIND_ADDR")) {
            Some(raw) => raw
                .parse()
                .map_err(|_| ConfigError::InvalidBind(raw.clone()))?,
            None => {
                let port = match non_empty(lookup("INFERENCE_ROUTER_PORT")) {
                    Some(raw) => raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidPort(raw.clone()))?,
                    None => DEFAULT_PORT,
                };
                SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))
            }
        };
        // The scrape listener's port. Absent or `0` is "off"; it is never the API port.
        let metrics_port: u16 = match non_empty(lookup("INFERENCE_ROUTER_METRICS_PORT")) {
            Some(raw) => raw
                .parse()
                .map_err(|_| ConfigError::InvalidMetricsPort(raw.clone()))?,
            None => 0,
        };

        // The live Secret supplies `INFERENCE_ROUTER_DATABASE_URL`; `DATABASE_URL` is the
        // workspace-wide name tests and local runs use. The service-specific one wins.
        let database_url = non_empty(lookup("INFERENCE_ROUTER_DATABASE_URL"))
            .or_else(|| non_empty(lookup("DATABASE_URL")));

        let providers_config_path = non_empty(lookup("INFERENCE_ROUTER_PROVIDERS_CONFIG_PATH"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(DEFAULT_PROVIDERS_CONFIG));

        let catalog_reload_seconds: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_CATALOG_RELOAD_SECONDS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidCatalogReload(raw.clone()))?,
                None => 10.0,
            };
        if !catalog_reload_seconds.is_finite() || catalog_reload_seconds < 0.0 {
            return Err(ConfigError::InvalidCatalogReload(
                catalog_reload_seconds.to_string(),
            ));
        }

        let environment = non_empty(lookup("INFERENCE_ROUTER_ENVIRONMENT"))
            .unwrap_or_else(|| "production".to_owned());

        // Mirrors the live service exactly (`src/main.py`): development, or an explicit
        // `ENABLE_DOCS=true`. The live deployment sets the latter, so `/openapi.json` is served.
        let docs_enabled = environment == "development"
            || non_empty(lookup("ENABLE_DOCS"))
                .is_some_and(|value| value.eq_ignore_ascii_case("true"));

        let provider_slot_wait_seconds: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidSlotWait(raw.clone()))?,
                None => 30.0,
            };
        if provider_slot_wait_seconds <= 0.0 || !provider_slot_wait_seconds.is_finite() {
            return Err(ConfigError::InvalidSlotWait(
                provider_slot_wait_seconds.to_string(),
            ));
        }

        // Cumulative chain budget: <= 0 disables it (the reference's one disable value); any
        // positive value must be finite and representable as a Duration. Default 300 s matches
        // the Python reference; the live deployment sets 1200.
        let chain_deadline_seconds: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_CHAIN_DEADLINE_SECONDS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidChainDeadline(raw.clone()))?,
                None => 300.0,
            };
        if !chain_deadline_seconds.is_finite()
            || (chain_deadline_seconds > 0.0
                && std::time::Duration::try_from_secs_f64(chain_deadline_seconds).is_err())
        {
            return Err(ConfigError::InvalidChainDeadline(
                chain_deadline_seconds.to_string(),
            ));
        }
        let chain_min_hop_seconds: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_CHAIN_MIN_HOP_SECONDS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidChainMinHop(raw.clone()))?,
                None => 60.0,
            };
        if chain_min_hop_seconds <= 0.0
            || !chain_min_hop_seconds.is_finite()
            || std::time::Duration::try_from_secs_f64(chain_min_hop_seconds).is_err()
        {
            return Err(ConfigError::InvalidChainMinHop(
                chain_min_hop_seconds.to_string(),
            ));
        }

        let scheduler_breaker_threshold: u32 =
            match non_empty(lookup("INFERENCE_ROUTER_SCHEDULER_BREAKER_THRESHOLD")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidSchedulerBreaker(raw.clone()))?,
                None => 3,
            };
        let scheduler_breaker_cooldown_seconds: f64 = match non_empty(lookup(
            "INFERENCE_ROUTER_SCHEDULER_BREAKER_COOLDOWN_SECONDS",
        )) {
            Some(raw) => raw
                .parse()
                .map_err(|_| ConfigError::InvalidSchedulerBreakerCooldown(raw.clone()))?,
            None => 30.0,
        };
        if !scheduler_breaker_cooldown_seconds.is_finite()
            || (scheduler_breaker_threshold > 0 && scheduler_breaker_cooldown_seconds <= 0.0)
        {
            return Err(ConfigError::InvalidSchedulerBreakerCooldown(
                scheduler_breaker_cooldown_seconds.to_string(),
            ));
        }

        let stream_headers_grace_ms: u64 =
            match non_empty(lookup("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidStreamGrace(raw.clone()))?,
                // The default adapts to a raised slot wait; only an EXPLICIT too-short value
                // is an error, so a fleet tuning the slot wait does not also have to tune this.
                None => (provider_slot_wait_seconds * 1000.0).ceil().max(35_000.0) as u64,
            };
        let stream_keepalive_ms: u64 =
            match non_empty(lookup("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidStreamKeepalive(raw.clone()))?,
                None => 10_000,
            };
        if stream_keepalive_ms == 0 {
            return Err(ConfigError::InvalidStreamKeepalive(
                stream_keepalive_ms.to_string(),
            ));
        }
        let slot_wait_ms = provider_slot_wait_seconds * 1000.0;
        if stream_headers_grace_ms != 0 && (stream_headers_grace_ms as f64) < slot_wait_ms {
            return Err(ConfigError::StreamGraceTooShort(format!(
                "{stream_headers_grace_ms} ms is below the {slot_wait_ms} ms provider slot wait; \
                 set 0 to disable the early flush"
            )));
        }

        let require_caller_license = non_empty(lookup("INFERENCE_ROUTER_REQUIRE_CALLER_LICENSE"))
            .is_some_and(|value| value.eq_ignore_ascii_case("true"));
        let introspect_mode = match non_empty(lookup("INFERENCE_ROUTER_INTROSPECT_MODE")) {
            Some(raw) => Mode::parse(&raw).ok_or(ConfigError::InvalidIntrospectMode(raw))?,
            None if require_caller_license => Mode::Enforce,
            None => Mode::Off,
        };
        let introspect_url =
            non_empty(lookup("INFERENCE_ROUTER_LICENSE_INTROSPECT_URL")).unwrap_or_default();
        let introspect_timeout_seconds: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_LICENSE_INTROSPECT_TIMEOUT")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidIntrospectTimeout(raw.clone()))?,
                None => 2.0,
            };
        let introspect_fail_open =
            non_empty(lookup("INFERENCE_ROUTER_LICENSE_INTROSPECT_FAIL_OPEN"))
                .is_none_or(|value| value.eq_ignore_ascii_case("true"));

        // The actor to stamp when a caller sends no `X-Actor-Id`: a service call has no human
        // behind it, so the acting principal is this service. No prefix here — the live
        // deployment sets the bare name, shared with the other emitters.
        let service_actor_id = non_empty(lookup("SERVICE_ACTOR_ID"));

        let metering_redis_url = non_empty(lookup("INFERENCE_ROUTER_METERING_REDIS_URL"));
        let metering_costs_enabled = non_empty(lookup("INFERENCE_ROUTER_METERING_COSTS_ENABLED"))
            .is_none_or(|value| value.eq_ignore_ascii_case("true"));
        // The reference default; the live deployment overrides it with `billing:costs`. A fresh
        // deploy must never write to the retired `metering:costs` name.
        let metering_costs_stream = non_empty(lookup("INFERENCE_ROUTER_METERING_COSTS_STREAM"))
            .unwrap_or_else(|| "improvement-loop:costs".to_owned());

        let budget_gate_mode = match non_empty(lookup("INFERENCE_ROUTER_BUDGET_GATE_MODE")) {
            Some(raw) => GateMode::parse(&raw).ok_or(ConfigError::InvalidBudgetGateMode(raw))?,
            // SPEC_V2 §7.5: a budget is enforced by default. `off` is an explicit operator
            // rollback (`INFERENCE_ROUTER_BUDGET_GATE_MODE=off`), never the absent-value state:
            // a deploy that forgets the variable must not silently run unbudgeted.
            None => GateMode::Enforce,
        };
        let budget_gate_billing_base_url = non_empty(lookup(
            "INFERENCE_ROUTER_BUDGET_GATE_BILLING_BASE_URL",
        ))
        .unwrap_or_else(|| "http://billing-service.billing.svc.cluster.local:8157".to_owned());
        let budget_gate_timeout_seconds: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_BUDGET_GATE_TIMEOUT_SECONDS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidBudgetTimeout(raw.clone()))?,
                None => 0.75,
            };
        if budget_gate_timeout_seconds <= 0.0 || !budget_gate_timeout_seconds.is_finite() {
            return Err(ConfigError::InvalidBudgetTimeout(
                budget_gate_timeout_seconds.to_string(),
            ));
        }
        let budget_gate_reserve_ttl_seconds: i64 =
            match non_empty(lookup("INFERENCE_ROUTER_BUDGET_GATE_RESERVE_TTL_SECONDS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidReserveTtl(raw.clone()))?,
                None => 60,
            };
        if !(5..=600).contains(&budget_gate_reserve_ttl_seconds) {
            return Err(ConfigError::InvalidReserveTtl(
                budget_gate_reserve_ttl_seconds.to_string(),
            ));
        }

        // Off until billing knows the `paid_only` scope and licences carry the add-on.
        // A misspelt value must not quietly open the shared budget to paid calls, so it is refused.
        let paid_addon_required = match lookup("INFERENCE_ROUTER_PAID_ADDON_REQUIRED") {
            None => false,
            Some(raw) if raw.eq_ignore_ascii_case("true") => true,
            Some(raw) if raw.eq_ignore_ascii_case("false") => false,
            Some(raw) => return Err(ConfigError::InvalidPaidAddonRequired(raw)),
        };

        let paid_shutdown_drain =
            match non_empty(lookup("INFERENCE_ROUTER_PAID_SHUTDOWN_DRAIN_SECONDS")) {
                Some(raw) => raw
                    .parse()
                    .ok()
                    .and_then(|seconds| std::time::Duration::try_from_secs_f64(seconds).ok())
                    .filter(|drain| !drain.is_zero() && *drain <= crate::paid_calls::SHUTDOWN_DRAIN)
                    .ok_or(ConfigError::InvalidPaidShutdownDrain(raw))?,
                None => crate::paid_calls::SHUTDOWN_DRAIN,
            };

        let budget_gate_breaker_threshold: u32 =
            match non_empty(lookup("INFERENCE_ROUTER_BUDGET_GATE_BREAKER_THRESHOLD")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidBudgetBreaker(raw.clone()))?,
                None => 5,
            };
        let budget_gate_breaker_cooldown_seconds: f64 = match non_empty(lookup(
            "INFERENCE_ROUTER_BUDGET_GATE_BREAKER_COOLDOWN_SECONDS",
        )) {
            Some(raw) => raw
                .parse()
                .map_err(|_| ConfigError::InvalidBudgetBreakerCooldown(raw.clone()))?,
            None => 30.0,
        };
        if !budget_gate_breaker_cooldown_seconds.is_finite()
            || (budget_gate_breaker_threshold > 0 && budget_gate_breaker_cooldown_seconds <= 0.0)
        {
            return Err(ConfigError::InvalidBudgetBreakerCooldown(
                budget_gate_breaker_cooldown_seconds.to_string(),
            ));
        }

        let policy_mode = match non_empty(lookup("INFERENCE_ROUTER_POLICY_MODE")) {
            Some(raw) => PolicyMode::parse(&raw).ok_or(ConfigError::InvalidPolicyMode(raw))?,
            None => PolicyMode::Off,
        };
        let policy_cache_ttl_seconds: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_POLICY_CACHE_TTL_SECONDS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidPolicyCacheTtl(raw.clone()))?,
                None => 15.0,
            };
        if policy_cache_ttl_seconds <= 0.0 || policy_cache_ttl_seconds > 60.0 {
            return Err(ConfigError::InvalidPolicyCacheTtl(
                policy_cache_ttl_seconds.to_string(),
            ));
        }
        let policy_epoch_poll_seconds: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_POLICY_EPOCH_POLL_SECONDS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidPolicyEpochPoll(raw.clone()))?,
                None => 5.0,
            };
        if policy_epoch_poll_seconds <= 0.0 || policy_epoch_poll_seconds > 5.0 {
            return Err(ConfigError::InvalidPolicyEpochPoll(
                policy_epoch_poll_seconds.to_string(),
            ));
        }
        // The route hint defaults off; an unknown mode is a boot error rather than a silent
        // downgrade. `enforce` only arms the separately guarded canary whose sample defaults 0.
        let route_hint_mode = match non_empty(lookup("INFERENCE_ROUTER_ROUTE_HINT")) {
            Some(raw) => {
                RouteHintMode::parse(&raw).ok_or(ConfigError::InvalidRouteHintMode(raw))?
            }
            None => RouteHintMode::Off,
        };
        let route_hint_small_max_tokens: u32 =
            match non_empty(lookup("INFERENCE_ROUTER_ROUTE_HINT_SMALL_MAX_TOKENS")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidRouteHintSmallMaxTokens(raw.clone()))?,
                None => 1500,
            };
        let route_hint_small_alias = non_empty(lookup("INFERENCE_ROUTER_ROUTE_HINT_SMALL_ALIAS"))
            .unwrap_or_else(|| "tier-low".to_owned());
        let route_hint_canary_percent: u8 =
            match non_empty(lookup("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT")) {
                Some(raw) => {
                    let value: u8 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidCanaryPercent(raw.clone()))?;
                    if value > 100 {
                        return Err(ConfigError::InvalidCanaryPercent(raw));
                    }
                    value
                }
                None => 0,
            };
        let route_hint_canary_tenant =
            non_empty(lookup("INFERENCE_ROUTER_ROUTE_HINT_CANARY_TENANT"))
                .unwrap_or_else(|| crate::route_hint::CANARY_DEFAULT_TENANT.to_owned());
        let route_hint_canary_provider =
            non_empty(lookup("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PROVIDER"))
                .unwrap_or_else(|| crate::route_hint::CANARY_DEFAULT_PROVIDER.to_owned());
        let route_hint_canary_max_prompt_tokens: i64 = match non_empty(lookup(
            "INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_PROMPT_TOKENS",
        )) {
            Some(raw) => {
                let value: i64 = raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidCanaryMaxPromptTokens(raw.clone()))?;
                if value < 1 {
                    return Err(ConfigError::InvalidCanaryMaxPromptTokens(raw));
                }
                value
            }
            None => crate::route_hint::CANARY_DEFAULT_MAX_PROMPT_TOKENS,
        };
        let route_hint_canary_max_tokens: u32 =
            match non_empty(lookup("INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_TOKENS")) {
                Some(raw) => {
                    let value: u32 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidCanaryMaxTokens(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidCanaryMaxTokens(raw));
                    }
                    value
                }
                None => crate::route_hint::CANARY_DEFAULT_MAX_COMPLETION_TOKENS,
            };
        let route_hint_canary_timeout_ms: u64 =
            match non_empty(lookup("INFERENCE_ROUTER_ROUTE_HINT_CANARY_TIMEOUT_MS")) {
                Some(raw) => {
                    let value: u64 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidCanaryTimeout(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidCanaryTimeout(raw));
                    }
                    value
                }
                None => crate::route_hint::CANARY_DEFAULT_TIMEOUT_MS,
            };
        // The Laya shadow is an observation, not a routing rule: absent means off, an unknown
        // mode is a boot error (`enforce` is not implemented on purpose), and a missing token is
        // legal — the observation is skipped, the request is untouched.
        let laya_mode = match non_empty(lookup("INFERENCE_ROUTER_LAYA_MODE")) {
            Some(raw) => LayaMode::parse(&raw).ok_or(ConfigError::InvalidLayaMode(raw))?,
            None => LayaMode::Off,
        };
        let laya_url = non_empty(lookup("INFERENCE_ROUTER_LAYA_URL"))
            .unwrap_or_else(|| "https://api.nonagentic.ai/laya".to_owned());
        let laya_model = non_empty(lookup("INFERENCE_ROUTER_LAYA_MODEL"))
            .unwrap_or_else(|| "jev-latest".to_owned());
        let laya_timeout_ms: u64 = match non_empty(lookup("INFERENCE_ROUTER_LAYA_TIMEOUT_MS")) {
            Some(raw) => {
                let value: u64 = raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidLayaTimeout(raw.clone()))?;
                if value == 0 {
                    return Err(ConfigError::InvalidLayaTimeout(raw));
                }
                value
            }
            None => 5000,
        };
        let laya_small_timeout_ms: u64 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS")) {
                Some(raw) => {
                    let value: u64 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaSmallTimeout(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaSmallTimeout(raw));
                    }
                    value
                }
                None => 15_000,
            };
        let laya_sample_percent: u8 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT")) {
                Some(raw) => {
                    let value: u8 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaSamplePercent(raw.clone()))?;
                    if value > 100 {
                        return Err(ConfigError::InvalidLayaSamplePercent(raw));
                    }
                    value
                }
                None => 100,
            };
        let laya_max_concurrency: usize =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_MAX_CONCURRENCY")) {
                Some(raw) => {
                    let value: usize = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaConcurrency(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaConcurrency(raw));
                    }
                    value
                }
                None => 2,
            };
        let laya_max_state_chars: usize =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_MAX_STATE_CHARS")) {
                Some(raw) => {
                    let value: usize = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaMaxStateChars(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaMaxStateChars(raw));
                    }
                    value
                }
                None => 6144,
            };
        let laya_max_state_tokens: usize =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_MAX_STATE_TOKENS")) {
                Some(raw) => {
                    let value: usize = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaMaxStateTokens(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaMaxStateTokens(raw));
                    }
                    value
                }
                None => 1536,
            };
        let laya_holdout_percent: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_HOLDOUT_PERCENT")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidLayaHoldoutPercent(raw.clone()))?,
                None => 2.0,
            };
        if !laya_holdout_percent.is_finite() || !(0.0..=100.0).contains(&laya_holdout_percent) {
            return Err(ConfigError::InvalidLayaHoldoutPercent(
                laya_holdout_percent.to_string(),
            ));
        }
        let laya_breaker_failures: u32 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_BREAKER_FAILURES")) {
                Some(raw) => {
                    let value: u32 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaBreakerFailures(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaBreakerFailures(raw));
                    }
                    value
                }
                None => 5,
            };
        let laya_breaker_cooldown_ms: u64 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_BREAKER_COOLDOWN_MS")) {
                Some(raw) => {
                    let value: u64 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaBreakerCooldown(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaBreakerCooldown(raw));
                    }
                    value
                }
                None => 30000,
            };
        let laya_retention_days: u32 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_RETENTION_DAYS")) {
                Some(raw) => {
                    let value: u32 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaRetentionDays(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaRetentionDays(raw));
                    }
                    value
                }
                None => 90,
            };
        let laya_min_top_probability: f64 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_MIN_TOP_PROBABILITY")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidLayaProbability(raw.clone()))?,
                None => 0.0,
            };
        if !laya_min_top_probability.is_finite() || !(0.0..=1.0).contains(&laya_min_top_probability)
        {
            return Err(ConfigError::InvalidLayaProbability(
                laya_min_top_probability.to_string(),
            ));
        }
        let laya_min_margin: f64 = match non_empty(lookup("INFERENCE_ROUTER_LAYA_MIN_MARGIN")) {
            Some(raw) => raw
                .parse()
                .map_err(|_| ConfigError::InvalidLayaMargin(raw.clone()))?,
            None => 0.0,
        };
        if !laya_min_margin.is_finite() || !(0.0..=1.0).contains(&laya_min_margin) {
            return Err(ConfigError::InvalidLayaMargin(laya_min_margin.to_string()));
        }
        let laya_licence_token =
            non_empty(lookup("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN")).map(LicenceToken::new);
        let laya_extra_ca_cert = non_empty(lookup("INFERENCE_ROUTER_EXTRA_CA_CERT"));
        let laya_small_provider = non_empty(lookup("INFERENCE_ROUTER_LAYA_SMALL_PROVIDER"))
            .unwrap_or_else(|| "pgx-local".to_owned());
        let laya_quality_sample_percent: u8 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_QUALITY_SAMPLE_PERCENT")) {
                Some(raw) => {
                    let value: u8 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaQualitySamplePercent(raw.clone()))?;
                    if value > 100 {
                        return Err(ConfigError::InvalidLayaQualitySamplePercent(raw));
                    }
                    value
                }
                None => 100,
            };
        // Default is loopback; the deployment sets INFERENCE_ROUTER_LAYA_JUDGE_URL to the
        // private pgx vLLM endpoint (this tree is public, so no estate hostname is written here).
        let laya_judge_url = non_empty(lookup("INFERENCE_ROUTER_LAYA_JUDGE_URL"))
            .unwrap_or_else(|| "http://127.0.0.1:8001/v1".to_owned());
        let laya_judge_model = non_empty(lookup("INFERENCE_ROUTER_LAYA_JUDGE_MODEL"))
            .unwrap_or_else(|| "local-llm".to_owned());
        let laya_judge_timeout_ms: u64 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_JUDGE_TIMEOUT_MS")) {
                Some(raw) => {
                    let value: u64 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaJudgeTimeout(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaJudgeTimeout(raw));
                    }
                    value
                }
                None => 20_000,
            };
        let laya_judge_max_concurrency: usize =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_JUDGE_MAX_CONCURRENCY")) {
                Some(raw) => {
                    let value: usize = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaJudgeConcurrency(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaJudgeConcurrency(raw));
                    }
                    value
                }
                None => 1,
            };
        let laya_judge_interval_seconds = positive_seconds(
            non_empty(lookup("INFERENCE_ROUTER_LAYA_JUDGE_INTERVAL_SECONDS")),
            ConfigError::InvalidLayaJudgeInterval,
            15.0,
        )?;
        let laya_judge_batch_size: i64 = positive_i64(
            non_empty(lookup("INFERENCE_ROUTER_LAYA_JUDGE_BATCH_SIZE")),
            ConfigError::InvalidLayaJudgeBatchSize,
        )?
        .unwrap_or(4);
        let laya_updater_interval_seconds = positive_seconds(
            non_empty(lookup("INFERENCE_ROUTER_LAYA_UPDATER_INTERVAL_SECONDS")),
            ConfigError::InvalidLayaUpdaterInterval,
            300.0,
        )?;
        let laya_retention_interval_seconds = positive_seconds(
            non_empty(lookup("INFERENCE_ROUTER_LAYA_RETENTION_INTERVAL_SECONDS")),
            ConfigError::InvalidLayaRetentionInterval,
            3600.0,
        )?;
        let laya_lease_ttl_seconds: u64 =
            match non_empty(lookup("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS")) {
                Some(raw) => {
                    let value: u64 = raw
                        .parse()
                        .map_err(|_| ConfigError::InvalidLayaLeaseTtl(raw.clone()))?;
                    if value == 0 {
                        return Err(ConfigError::InvalidLayaLeaseTtl(raw));
                    }
                    value
                }
                None => 120,
            };
        let laya_guard_max_prompt_tokens = positive_i64(
            non_empty(lookup("INFERENCE_ROUTER_LAYA_GUARD_MAX_PROMPT_TOKENS")),
            ConfigError::InvalidLayaGuardMaxPromptTokens,
        )?;
        let laya_guard_max_completion_tokens = positive_i64(
            non_empty(lookup("INFERENCE_ROUTER_LAYA_GUARD_MAX_COMPLETION_TOKENS")),
            ConfigError::InvalidLayaGuardMaxCompletionTokens,
        )?;
        let laya_guard_max_laya_latency_ms = positive_i64(
            non_empty(lookup("INFERENCE_ROUTER_LAYA_GUARD_MAX_LAYA_LATENCY_MS")),
            ConfigError::InvalidLayaGuardMaxLayaLatencyMs,
        )?;
        let vllm_licence_token =
            non_empty(lookup("INFERENCE_ROUTER_VLLM_LICENCE_TOKEN")).map(LicenceToken::new);

        let private_api_secret = non_empty(lookup("INFERENCE_ROUTER_INTERNAL_SECRET"));
        let secret_kek = non_empty(lookup("INFERENCE_ROUTER_SECRET_KEK")).map(SecretKek::new);
        let secret_kek_id = non_empty(lookup("INFERENCE_ROUTER_SECRET_KEK_ID"))
            .unwrap_or_else(|| crate::tenant_provider::KEY_ID.to_owned());
        validate_secret_kek_key_id(&secret_kek_id)?;
        let secret_kek_previous =
            non_empty(lookup("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS")).map(SecretKek::new);
        let secret_kek_previous_id =
            match non_empty(lookup("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID")) {
                Some(raw) => {
                    validate_secret_kek_key_id(&raw)?;
                    Some(raw)
                }
                None if secret_kek_previous.is_some() => {
                    Some(crate::tenant_provider::KEY_ID.to_owned())
                }
                None => None,
            };
        if let Some(previous_id) = &secret_kek_previous_id
            && previous_id == &secret_kek_id
        {
            return Err(ConfigError::DuplicateSecretKekKeyId(previous_id.clone()));
        }
        let byo_base_url_allowlist = comma_list(lookup("INFERENCE_ROUTER_BYO_BASE_URL_ALLOWLIST"));
        let public_host_suffixes =
            match non_empty(lookup("INFERENCE_ROUTER_INTERNAL_PUBLIC_HOST_SUFFIXES")) {
                Some(raw) => comma_list(Some(raw)),
                None => vec!["nonagentic.ai".to_owned()],
            };
        // The admin API's two token slots and its allowlists. The names are the live service's
        // (`Settings` uses `INFERENCE_ROUTER_` as the pydantic prefix), and the 503 body names
        // the FIELD names, exactly as the capture does.
        let keycloak_jwks_url = non_empty(lookup("INFERENCE_ROUTER_KEYCLOAK_JWKS_URL"));
        let portal_jwks_url = non_empty(lookup("INFERENCE_ROUTER_PORTAL_JWKS_URL"));
        let admin_azp_allowlist = comma_list(lookup("INFERENCE_ROUTER_ADMIN_AZP_ALLOWLIST"));
        let admin_jwt_issuers = comma_list(lookup("INFERENCE_ROUTER_ADMIN_JWT_ISSUERS"));
        let whoami_rate_limit_per_minute: u32 =
            match non_empty(lookup("INFERENCE_ROUTER_WHOAMI_RATE_LIMIT_PER_MINUTE")) {
                Some(raw) => raw
                    .parse()
                    .map_err(|_| ConfigError::InvalidWhoamiRateLimit(raw.clone()))?,
                None => 60,
            };
        if whoami_rate_limit_per_minute < 1 {
            return Err(ConfigError::InvalidWhoamiRateLimit(
                whoami_rate_limit_per_minute.to_string(),
            ));
        }
        let inference_capture_allowed_callers =
            comma_list(lookup("INFERENCE_CAPTURE_ALLOWED_CALLERS"));
        // UNPREFIXED in the live manifest (it is shared with the workers deployment), so it is
        // read unprefixed here too.
        let commercial_platform_tenant_ids = comma_list(lookup("COMMERCIAL_PLATFORM_TENANT_IDS"));
        // The reference normalises the allowlist to lower case and does NOT validate the entries
        // as UUIDs at boot: an unparsable entry simply never matches.
        let auth_delegating_subjects = comma_list(lookup("AUTH_DELEGATING_SUBJECTS"))
            .into_iter()
            .map(|subject| subject.to_ascii_lowercase())
            .collect();

        Ok(Self {
            bind,
            metrics_port,
            database_url,
            providers_config_path,
            catalog_reload_seconds,
            environment,
            docs_enabled,
            provider_slot_wait_seconds,
            chain_deadline_seconds,
            chain_min_hop_seconds,
            scheduler_breaker_threshold,
            scheduler_breaker_cooldown_seconds,
            stream_headers_grace_ms,
            stream_keepalive_ms,
            introspect_mode,
            introspect_url,
            introspect_timeout_seconds,
            introspect_fail_open,
            service_actor_id,
            metering_redis_url,
            metering_costs_enabled,
            metering_costs_stream,
            budget_gate_mode,
            budget_gate_billing_base_url,
            budget_gate_timeout_seconds,
            budget_gate_reserve_ttl_seconds,
            budget_gate_breaker_threshold,
            budget_gate_breaker_cooldown_seconds,
            paid_addon_required,
            paid_shutdown_drain,
            policy_mode,
            policy_cache_ttl_seconds,
            policy_epoch_poll_seconds,
            route_hint_mode,
            route_hint_small_max_tokens,
            route_hint_small_alias,
            route_hint_canary_percent,
            route_hint_canary_tenant,
            route_hint_canary_provider,
            route_hint_canary_max_prompt_tokens,
            route_hint_canary_max_tokens,
            route_hint_canary_timeout_ms,
            laya_mode,
            laya_url,
            laya_model,
            laya_timeout_ms,
            laya_small_timeout_ms,
            laya_sample_percent,
            laya_max_concurrency,
            laya_max_state_chars,
            laya_max_state_tokens,
            laya_holdout_percent,
            laya_breaker_failures,
            laya_breaker_cooldown_ms,
            laya_retention_days,
            laya_min_top_probability,
            laya_min_margin,
            laya_licence_token,
            laya_extra_ca_cert,
            laya_small_provider,
            laya_quality_sample_percent,
            laya_judge_url,
            laya_judge_model,
            laya_judge_timeout_ms,
            laya_judge_max_concurrency,
            laya_judge_interval_seconds,
            laya_judge_batch_size,
            laya_updater_interval_seconds,
            laya_retention_interval_seconds,
            laya_lease_ttl_seconds,
            laya_guard_max_prompt_tokens,
            laya_guard_max_completion_tokens,
            laya_guard_max_laya_latency_ms,
            vllm_licence_token,
            private_api_secret,
            secret_kek,
            secret_kek_id,
            secret_kek_previous,
            secret_kek_previous_id,
            byo_base_url_allowlist,
            public_host_suffixes,
            keycloak_jwks_url,
            portal_jwks_url,
            admin_azp_allowlist,
            admin_jwt_issuers,
            whoami_rate_limit_per_minute,
            inference_capture_allowed_callers,
            commercial_platform_tenant_ids,
            auth_delegating_subjects,
        })
    }

    /// The database URL, or a refusal that names the variable rather than its value.
    pub fn database_url(&self) -> Result<&str, ConfigError> {
        self.database_url
            .as_deref()
            .ok_or(ConfigError::MissingDatabaseUrl)
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}

fn validate_secret_kek_key_id(raw: &str) -> Result<(), ConfigError> {
    crate::tenant_provider::key_generation(raw)
        .map(|_| ())
        .map_err(|_| ConfigError::InvalidSecretKekKeyId(raw.to_owned()))
}

fn positive_seconds(
    raw: Option<String>,
    error: fn(String) -> ConfigError,
    default: f64,
) -> Result<f64, ConfigError> {
    match raw {
        Some(raw) => {
            let value: f64 = raw.parse().map_err(|_| error(raw.clone()))?;
            if !value.is_finite() || value <= 0.0 {
                return Err(error(raw));
            }
            Ok(value)
        }
        None => Ok(default),
    }
}

fn positive_i64(
    raw: Option<String>,
    error: fn(String) -> ConfigError,
) -> Result<Option<i64>, ConfigError> {
    match raw {
        None => Ok(None),
        Some(raw) => {
            let value: i64 = raw.parse().map_err(|_| error(raw.clone()))?;
            if value <= 0 {
                return Err(error(raw));
            }
            Ok(Some(value))
        }
    }
}

/// A comma-separated list, trimmed with blanks dropped — the reference's normalisation.
fn comma_list(value: Option<String>) -> Vec<String> {
    value
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|entry| !entry.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn parse(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect();
        Config::from_lookup(|key| map.get(key).cloned())
    }

    #[test]
    fn secret_kek_rotation_config_parses_current_and_previous() {
        use base64::Engine as _;
        let old = base64::engine::general_purpose::STANDARD.encode([7u8; 32]);
        let new = base64::engine::general_purpose::STANDARD.encode([9u8; 32]);

        // Default: a single kek:v1 generation, even without a KEK value.
        let defaults = parse(&[]).expect("defaults parse");
        assert_eq!(defaults.secret_kek_id, "kek:v1");
        assert_eq!(defaults.secret_kek, None);
        assert_eq!(defaults.secret_kek_previous, None);
        assert_eq!(defaults.secret_kek_previous_id, None);

        let single =
            parse(&[("INFERENCE_ROUTER_SECRET_KEK", old.as_str())]).expect("single generation");
        assert_eq!(single.secret_kek_id, "kek:v1");
        assert_eq!(
            single.secret_kek.as_ref().map(SecretKek::expose),
            Some(old.as_str())
        );
        assert!(single.secret_kek_previous.is_none());
        assert!(single.secret_kek_previous_id.is_none());

        // Configured rotation: current kek:v2 plus previous kek:v1, exposed to the sealer.
        let rotated = parse(&[
            ("INFERENCE_ROUTER_SECRET_KEK", new.as_str()),
            ("INFERENCE_ROUTER_SECRET_KEK_ID", "kek:v2"),
            ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS", old.as_str()),
            ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID", "kek:v1"),
        ])
        .expect("rotation parses");
        assert_eq!(rotated.secret_kek_id, "kek:v2");
        assert_eq!(rotated.secret_kek_previous_id.as_deref(), Some("kek:v1"));
        assert_eq!(
            rotated.secret_kek_previous.as_ref().map(SecretKek::expose),
            Some(old.as_str())
        );
        let sealer = crate::tenant_provider::Sealer::from_config(&rotated)
            .expect("sealer builds")
            .expect("sealer present");
        assert_eq!(sealer.current_key_id(), "kek:v2");
        let tenant = uuid::Uuid::parse_str("7c9e6679-7425-40de-944b-e07fc1f90ae7").expect("uuid");
        let (ciphertext, key_id) = sealer.seal(tenant, b"sk-rotated").expect("seal");
        assert!(!ciphertext.is_empty());
        assert_eq!(key_id, "kek:v2");

        // Previous id defaults to kek:v1 when the current id moved to kek:v2.
        let default_previous = parse(&[
            ("INFERENCE_ROUTER_SECRET_KEK", new.as_str()),
            ("INFERENCE_ROUTER_SECRET_KEK_ID", "kek:v2"),
            ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS", old.as_str()),
        ])
        .expect("default previous id");
        assert_eq!(
            default_previous.secret_kek_previous_id.as_deref(),
            Some("kek:v1")
        );

        // Malformed and duplicate key ids are refused at parse time.
        assert!(matches!(
            parse(&[
                ("INFERENCE_ROUTER_SECRET_KEK", new.as_str()),
                ("INFERENCE_ROUTER_SECRET_KEK_ID", "kek:two"),
            ]),
            Err(ConfigError::InvalidSecretKekKeyId(raw)) if raw == "kek:two"
        ));
        assert!(matches!(
            parse(&[
                ("INFERENCE_ROUTER_SECRET_KEK", new.as_str()),
                ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS", old.as_str()),
                ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID", "kek:0"),
            ]),
            Err(ConfigError::InvalidSecretKekKeyId(raw)) if raw == "kek:0"
        ));
        assert!(matches!(
            parse(&[
                ("INFERENCE_ROUTER_SECRET_KEK", old.as_str()),
                ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS", old.as_str()),
                ("INFERENCE_ROUTER_SECRET_KEK_PREVIOUS_ID", "kek:v1"),
            ]),
            Err(ConfigError::DuplicateSecretKekKeyId(raw)) if raw == "kek:v1"
        ));
    }

    #[test]
    fn defaults_match_the_live_service() {
        let config = parse(&[]).expect("defaults parse");
        assert_eq!(config.bind, SocketAddr::from((Ipv4Addr::UNSPECIFIED, 8150)));
        assert_eq!(config.database_url, None);
        assert_eq!(
            config.providers_config_path,
            PathBuf::from("/config/providers.yaml")
        );
        assert_eq!(config.environment, "production");
        assert!(!config.docs_enabled);
        assert_eq!(config.provider_slot_wait_seconds, 30.0);
        assert_eq!(config.chain_deadline_seconds, 300.0);
        assert_eq!(config.chain_min_hop_seconds, 60.0);
        assert_eq!(config.stream_headers_grace_ms, 35_000);
        assert_eq!(config.stream_keepalive_ms, 10_000);
    }

    #[test]
    fn the_stream_grace_default_follows_a_raised_slot_wait() {
        let config = parse(&[("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "45")])
            .expect("a raised slot wait must not require tuning a second knob");
        assert_eq!(config.stream_headers_grace_ms, 45_000);
    }

    #[test]
    fn a_short_stream_grace_is_rejected() {
        let error = parse(&[("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "1000")])
            .expect_err("a grace below the provider slot wait must not load");
        assert!(matches!(error, ConfigError::StreamGraceTooShort(_)));
        assert!(error.to_string().contains("30000"));
    }

    #[test]
    fn the_stream_grace_may_disable_the_early_flush() {
        let config = parse(&[("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "0")])
            .expect("0 is the documented off switch");
        assert_eq!(config.stream_headers_grace_ms, 0);
    }

    #[test]
    fn a_zero_stream_keepalive_is_rejected() {
        let error = parse(&[("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "0")])
            .expect_err("a zero cadence would panic the interval");
        assert!(matches!(error, ConfigError::InvalidStreamKeepalive(_)));
    }

    #[test]
    fn a_stream_grace_equal_to_the_slot_wait_is_accepted() {
        let config = parse(&[("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "30000")])
            .expect("the slot wait itself is the minimum");
        assert_eq!(config.stream_headers_grace_ms, 30_000);
    }

    #[test]
    fn the_delegating_subject_allowlist_is_unprefixed_and_normalised() {
        assert!(
            parse(&[])
                .expect("defaults")
                .auth_delegating_subjects
                .is_empty()
        );
        let config = parse(&[(
            "AUTH_DELEGATING_SUBJECTS",
            " 8382F0B3-C082-4F97-8D47-120CE5A18E05 ,, 01a0dd02-d324-77bb-acd8-7c31fb6e95ec ",
        )])
        .expect("allowlist parses");
        assert_eq!(
            config.auth_delegating_subjects,
            vec![
                "8382f0b3-c082-4f97-8d47-120ce5a18e05".to_owned(),
                "01a0dd02-d324-77bb-acd8-7c31fb6e95ec".to_owned(),
            ]
        );
        // A prefixed alias is not read: the deployment sets the fleet name only.
        assert!(
            parse(&[(
                "INFERENCE_ROUTER_AUTH_DELEGATING_SUBJECTS",
                "8382f0b3-c082-4f97-8d47-120ce5a18e05"
            )])
            .expect("prefixed name is simply unknown")
            .auth_delegating_subjects
            .is_empty()
        );
    }

    #[test]
    fn the_internal_guard_config_matches_the_live_defaults() {
        let config = parse(&[]).expect("defaults");
        assert_eq!(
            config.public_host_suffixes,
            vec!["nonagentic.ai".to_owned()]
        );
        assert_eq!(config.whoami_rate_limit_per_minute, 60);
        assert!(config.inference_capture_allowed_callers.is_empty());

        let configured = parse(&[
            (
                "INFERENCE_ROUTER_INTERNAL_PUBLIC_HOST_SUFFIXES",
                ".nonagentic.ai, merqi.nl",
            ),
            ("INFERENCE_ROUTER_WHOAMI_RATE_LIMIT_PER_MINUTE", "5"),
            ("INFERENCE_CAPTURE_ALLOWED_CALLERS", " fr , coding "),
        ])
        .expect("configured");
        assert_eq!(
            configured.public_host_suffixes,
            vec![".nonagentic.ai".to_owned(), "merqi.nl".to_owned()]
        );
        assert_eq!(configured.whoami_rate_limit_per_minute, 5);
        assert_eq!(
            configured.inference_capture_allowed_callers,
            vec!["fr".to_owned(), "coding".to_owned()]
        );

        assert_eq!(
            parse(&[("INFERENCE_ROUTER_WHOAMI_RATE_LIMIT_PER_MINUTE", "0")]),
            Err(ConfigError::InvalidWhoamiRateLimit("0".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_WHOAMI_RATE_LIMIT_PER_MINUTE", "soon")]),
            Err(ConfigError::InvalidWhoamiRateLimit("soon".to_owned()))
        );
    }

    #[test]
    fn the_admin_auth_settings_use_the_live_prefixed_names() {
        let defaults = parse(&[]).expect("defaults");
        assert_eq!(defaults.keycloak_jwks_url, None);
        assert_eq!(defaults.portal_jwks_url, None);
        assert!(defaults.admin_azp_allowlist.is_empty());
        assert!(defaults.admin_jwt_issuers.is_empty());

        let configured = parse(&[
            (
                "INFERENCE_ROUTER_KEYCLOAK_JWKS_URL",
                "https://auth.example/realms/portal/certs",
            ),
            (
                "INFERENCE_ROUTER_PORTAL_JWKS_URL",
                "https://auth.example/realms/portal/certs",
            ),
            (
                "INFERENCE_ROUTER_ADMIN_AZP_ALLOWLIST",
                "sa-a, sa-b ,,provisioning-sa",
            ),
            (
                "INFERENCE_ROUTER_ADMIN_JWT_ISSUERS",
                "https://auth.example/realms/portal",
            ),
        ])
        .expect("admin settings parse");
        assert_eq!(
            configured.keycloak_jwks_url.as_deref(),
            Some("https://auth.example/realms/portal/certs")
        );
        assert_eq!(
            configured.portal_jwks_url.as_deref(),
            Some("https://auth.example/realms/portal/certs")
        );
        assert_eq!(
            configured.admin_azp_allowlist,
            vec!["sa-a", "sa-b", "provisioning-sa"]
        );
        assert_eq!(
            configured.admin_jwt_issuers,
            vec!["https://auth.example/realms/portal"]
        );

        // The unprefixed FIELD name is not an environment variable: the live deployment sets the
        // prefixed name only (pydantic's `env_prefix`).
        assert!(
            parse(&[("KEYCLOAK_JWKS_URL", "https://auth.example/certs")])
                .expect("unknown names are ignored")
                .keycloak_jwks_url
                .is_none()
        );
    }

    #[test]
    fn the_introspection_mode_follows_the_live_rules() {
        assert_eq!(parse(&[]).expect("defaults").introspect_mode, Mode::Off);
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_REQUIRE_CALLER_LICENSE", "true")])
                .expect("legacy flag")
                .introspect_mode,
            Mode::Enforce
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_INTROSPECT_MODE", "observe")])
                .expect("mode")
                .introspect_mode,
            Mode::Observe
        );
        // The explicit mode wins over the legacy flag.
        assert_eq!(
            parse(&[
                ("INFERENCE_ROUTER_INTROSPECT_MODE", "off"),
                ("INFERENCE_ROUTER_REQUIRE_CALLER_LICENSE", "true")
            ])
            .expect("mode wins")
            .introspect_mode,
            Mode::Off
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_INTROSPECT_MODE", "sometimes")]),
            Err(ConfigError::InvalidIntrospectMode("sometimes".to_owned()))
        );
    }

    #[test]
    fn the_slot_wait_must_be_positive() {
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0")]),
            Err(ConfigError::InvalidSlotWait("0".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "soon")]),
            Err(ConfigError::InvalidSlotWait("soon".to_owned()))
        );
        assert!(parse(&[("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "45")]).is_ok());
    }

    #[test]
    fn the_chain_budget_parses_and_validates() {
        let live = parse(&[("INFERENCE_ROUTER_CHAIN_DEADLINE_SECONDS", "1200")])
            .expect("the live deployment value parses");
        assert_eq!(live.chain_deadline_seconds, 1200.0);
        assert_eq!(live.chain_min_hop_seconds, 60.0);

        // <= 0 disables the deadline; that is the one documented disable value.
        for raw in ["0", "-1", "-0.5"] {
            let disabled =
                parse(&[("INFERENCE_ROUTER_CHAIN_DEADLINE_SECONDS", raw)]).expect("<= 0 disables");
            assert!(disabled.chain_deadline_seconds <= 0.0);
        }
        // Non-finite and non-numeric values fail closed.
        for raw in ["soon", "NaN", "inf", "-inf"] {
            assert!(
                matches!(
                    parse(&[("INFERENCE_ROUTER_CHAIN_DEADLINE_SECONDS", raw)]),
                    Err(ConfigError::InvalidChainDeadline(_))
                ),
                "{raw} must be rejected"
            );
        }
        // The minimum viable hop must be positive and finite.
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_CHAIN_MIN_HOP_SECONDS", "0")]),
            Err(ConfigError::InvalidChainMinHop("0".to_owned()))
        );
        for raw in ["-5", "soon", "NaN", "inf"] {
            assert!(
                matches!(
                    parse(&[("INFERENCE_ROUTER_CHAIN_MIN_HOP_SECONDS", raw)]),
                    Err(ConfigError::InvalidChainMinHop(_))
                ),
                "{raw} must be rejected"
            );
        }
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_CHAIN_MIN_HOP_SECONDS", "0.25")])
                .expect("fractional seconds parse")
                .chain_min_hop_seconds,
            0.25
        );
    }

    #[test]
    fn bind_addr_wins_over_the_port() {
        let config = parse(&[
            ("BIND_ADDR", "127.0.0.1:9000"),
            ("INFERENCE_ROUTER_PORT", "7000"),
        ])
        .expect("BIND_ADDR parses");
        assert_eq!(config.bind, SocketAddr::from(([127, 0, 0, 1], 9000)));
    }

    #[test]
    fn port_is_read_when_bind_addr_is_absent() {
        let config = parse(&[("INFERENCE_ROUTER_PORT", "8151")]).expect("port parses");
        assert_eq!(config.bind, SocketAddr::from((Ipv4Addr::UNSPECIFIED, 8151)));
    }

    #[test]
    fn invalid_bind_and_port_fail_closed() {
        assert_eq!(
            parse(&[("BIND_ADDR", "not-a-socket")]),
            Err(ConfigError::InvalidBind("not-a-socket".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_PORT", "soon")]),
            Err(ConfigError::InvalidPort("soon".to_owned()))
        );
    }

    #[test]
    fn the_service_database_url_wins_over_the_workspace_one() {
        let config = parse(&[
            ("INFERENCE_ROUTER_DATABASE_URL", "postgres://service/db"),
            ("DATABASE_URL", "postgres://workspace/db"),
        ])
        .expect("both parse");
        assert_eq!(
            config.database_url.as_deref(),
            Some("postgres://service/db")
        );

        let workspace_only = parse(&[("DATABASE_URL", "postgres://workspace/db")]).expect("parses");
        assert_eq!(
            workspace_only.database_url.as_deref(),
            Some("postgres://workspace/db")
        );
    }

    #[test]
    fn blank_values_are_absent_not_empty() {
        let config = parse(&[("DATABASE_URL", "  ")]).expect("parses");
        assert_eq!(config.database_url, None);
        assert_eq!(config.environment, "production");
    }

    #[test]
    fn docs_follow_the_live_service_rule() {
        assert!(
            parse(&[("ENABLE_DOCS", "TRUE")])
                .expect("parses")
                .docs_enabled
        );
        assert!(
            parse(&[("INFERENCE_ROUTER_ENVIRONMENT", "development")])
                .expect("parses")
                .docs_enabled
        );
        assert!(
            !parse(&[("ENABLE_DOCS", "false")])
                .expect("parses")
                .docs_enabled
        );
    }

    #[test]
    fn write_path_defaults_are_the_fail_closed_rules() {
        let config = parse(&[]).expect("defaults parse");
        assert_eq!(config.metering_redis_url, None);
        assert!(config.metering_costs_enabled);
        assert_eq!(config.metering_costs_stream, "improvement-loop:costs");
        // SPEC_V2 §7.5: absent is enforce, not off. An explicit `off` is the rollback.
        assert_eq!(config.budget_gate_mode, GateMode::Enforce);
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_BUDGET_GATE_MODE", "off")])
                .expect("explicit off")
                .budget_gate_mode,
            GateMode::Off
        );
        assert_eq!(
            config.budget_gate_billing_base_url,
            "http://billing-service.billing.svc.cluster.local:8157"
        );
        assert_eq!(config.budget_gate_timeout_seconds, 0.75);
        assert_eq!(config.budget_gate_reserve_ttl_seconds, 60);
        assert_eq!(config.policy_mode, PolicyMode::Off);
        assert_eq!(config.policy_cache_ttl_seconds, 15.0);
        assert_eq!(config.policy_epoch_poll_seconds, 5.0);
        // The route hint is opt-in: absent is off, and the threshold/alias are the documented
        // defaults.
        assert_eq!(config.route_hint_mode, RouteHintMode::Off);
        assert_eq!(config.route_hint_small_max_tokens, 1500);
        assert_eq!(config.route_hint_small_alias, "tier-low");
        assert_eq!(config.private_api_secret, None);
        assert!(config.commercial_platform_tenant_ids.is_empty());
    }

    #[test]
    fn the_paid_addon_is_required_only_when_asked_for() {
        assert!(!parse(&[]).expect("defaults parse").paid_addon_required);
        for (raw, required) in [
            ("true", true),
            ("TRUE", true),
            ("false", false),
            ("False", false),
        ] {
            let config = parse(&[("INFERENCE_ROUTER_PAID_ADDON_REQUIRED", raw)]).expect("parses");
            assert_eq!(config.paid_addon_required, required, "{raw:?}");
        }
    }

    #[test]
    fn a_paid_addon_setting_that_is_not_true_or_false_stops_the_boot() {
        for raw in ["", " ", "1", "yes", "on", "ture", "true "] {
            let error = parse(&[("INFERENCE_ROUTER_PAID_ADDON_REQUIRED", raw)])
                .expect_err("not a boolean")
                .to_string();
            assert_eq!(
                error,
                format!("INFERENCE_ROUTER_PAID_ADDON_REQUIRED is not true or false: {raw:?}")
            );
        }
    }

    #[test]
    fn the_paid_shutdown_drain_is_a_number_of_seconds() {
        const KEY: &str = "INFERENCE_ROUTER_PAID_SHUTDOWN_DRAIN_SECONDS";
        let drain = |raw| parse(&[(KEY, raw)]).map(|config| config.paid_shutdown_drain);
        for (raw, seconds) in [("", 840), ("1", 1), ("840", 840)] {
            let expected = std::time::Duration::from_secs(seconds);
            assert_eq!(drain(raw).expect("parses"), expected, "{raw:?}");
        }
        // 0 would cut every open call at once, and above 840 a process is killed before it booked.
        for raw in ["soon", "-1", "inf", "NaN", "0", "0.0", "841"] {
            assert!(drain(raw).is_err(), "{raw}");
        }
    }

    #[test]
    fn the_route_hint_modes_parse_and_off_stays_off() {
        let shadow = parse(&[("INFERENCE_ROUTER_ROUTE_HINT", "shadow")]).expect("shadow parses");
        assert_eq!(shadow.route_hint_mode, RouteHintMode::Shadow);
        assert!(!shadow.route_hint_mode.enforces());
        assert_eq!(shadow.route_hint_small_max_tokens, 1500);
        let enforce = parse(&[("INFERENCE_ROUTER_ROUTE_HINT", "enforce")]).expect("enforce parses");
        assert_eq!(enforce.route_hint_mode, RouteHintMode::Enforce);
        // #2842: enforce is record-only; no mode may route by prompt length alone.
        assert!(!enforce.route_hint_mode.enforces());
        assert_eq!(
            parse(&[
                ("INFERENCE_ROUTER_ROUTE_HINT", "enforce"),
                ("INFERENCE_ROUTER_ROUTE_HINT_SMALL_MAX_TOKENS", "2500"),
            ])
            .expect("threshold parses")
            .route_hint_small_max_tokens,
            2500
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_ROUTE_HINT", "sometimes")]),
            Err(ConfigError::InvalidRouteHintMode("sometimes".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_ROUTE_HINT_SMALL_MAX_TOKENS", "many")]),
            Err(ConfigError::InvalidRouteHintSmallMaxTokens(
                "many".to_owned()
            ))
        );
    }

    /// @verify=layacap.config_defaults — the defaults carry the raised Laya state cap.
    #[test]
    fn defaults_carry_the_raised_laya_state_cap() {
        let config = parse(&[]).expect("defaults parse");
        assert_eq!(config.laya_max_state_chars, 6144);
        assert_eq!(config.laya_max_state_tokens, 1536);
        assert_eq!(
            config.laya_max_state_chars,
            config.laya_max_state_tokens * 4,
            "the raised char cap is the token quarter"
        );
    }

    #[test]
    fn the_laya_shadow_defaults_are_off_and_the_token_is_redacted() {
        let config = parse(&[]).expect("defaults parse");
        assert_eq!(config.laya_mode, LayaMode::Off);
        assert!(!config.laya_mode.shadowing());
        assert_eq!(config.laya_url, "https://api.nonagentic.ai/laya");
        assert_eq!(config.laya_model, "jev-latest");
        assert_eq!(config.laya_timeout_ms, 5000);
        assert_eq!(config.laya_small_timeout_ms, 15000);
        assert_eq!(config.laya_sample_percent, 100);
        assert_eq!(config.laya_max_concurrency, 2);
        assert_eq!(config.laya_max_state_chars, 6144);
        assert_eq!(config.laya_max_state_tokens, 1536);
        assert_eq!(config.laya_licence_token, None);
        assert_eq!(config.laya_extra_ca_cert, None);

        let shadow = parse(&[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "1500"),
            ("INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS", "18000"),
            ("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT", "0"),
            ("INFERENCE_ROUTER_LAYA_MAX_CONCURRENCY", "2"),
            ("INFERENCE_ROUTER_LAYA_MAX_STATE_CHARS", "2000"),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "secret-token-value"),
        ])
        .expect("shadow parses");
        assert_eq!(shadow.laya_mode, LayaMode::Shadow);
        assert!(shadow.laya_mode.shadowing());
        assert_eq!(shadow.laya_timeout_ms, 1500);
        assert_eq!(shadow.laya_small_timeout_ms, 18000);
        assert_eq!(shadow.laya_sample_percent, 0);
        assert_eq!(shadow.laya_max_concurrency, 2);
        assert_eq!(shadow.laya_max_state_chars, 2000);
        assert_eq!(
            shadow.laya_licence_token.as_ref().map(|t| t.expose()),
            Some("secret-token-value")
        );
        // The Config derives Debug, so a token that appears there is a leak in every log line
        // that prints the config. The redacting newtype is the only reason this holds.
        assert!(!format!("{shadow:?}").contains("secret-token-value"));
        assert!(format!("{shadow:?}").contains("<redacted>"));
    }

    #[test]
    fn the_laya_shadow_modes_and_bounds_are_boot_errors_when_invalid() {
        let enforce = parse(&[("INFERENCE_ROUTER_LAYA_MODE", "enforce")]).expect("enforce parses");
        assert_eq!(enforce.laya_mode, LayaMode::Enforce);
        assert!(enforce.laya_mode.enforcing());
        assert!(!enforce.laya_mode.shadowing());
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_LAYA_MODE", "sometimes")]),
            Err(ConfigError::InvalidLayaMode("sometimes".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_VLLM_LICENCE_TOKEN", "secret-vllm")])
                .expect("vllm token parses")
                .vllm_licence_token
                .as_ref()
                .map(|token| token.expose()),
            Some("secret-vllm")
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_LAYA_MODE", "enforce")])
                .expect("enforce")
                .laya_small_provider,
            "pgx-local"
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "0")]),
            Err(ConfigError::InvalidLayaTimeout("0".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS", "0")]),
            Err(ConfigError::InvalidLayaSmallTimeout("0".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS", "soon")]),
            Err(ConfigError::InvalidLayaSmallTimeout("soon".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT", "101")]),
            Err(ConfigError::InvalidLayaSamplePercent("101".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_LAYA_MAX_CONCURRENCY", "0")]),
            Err(ConfigError::InvalidLayaConcurrency("0".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_LAYA_MAX_STATE_CHARS", "0")]),
            Err(ConfigError::InvalidLayaMaxStateChars("0".to_owned()))
        );
    }

    #[test]
    fn the_live_deployments_write_path_values_parse() {
        let config = parse(&[
            (
                "INFERENCE_ROUTER_METERING_REDIS_URL",
                "redis://redis:6379/0",
            ),
            ("INFERENCE_ROUTER_METERING_COSTS_ENABLED", "false"),
            ("INFERENCE_ROUTER_METERING_COSTS_STREAM", "billing:costs"),
            ("INFERENCE_ROUTER_BUDGET_GATE_MODE", "enforce"),
            (
                "INFERENCE_ROUTER_BUDGET_GATE_BILLING_BASE_URL",
                "http://billing:8157",
            ),
            ("INFERENCE_ROUTER_CHAIN_DEADLINE_SECONDS", "1200"),
            ("INFERENCE_ROUTER_POLICY_MODE", "on"),
            ("INFERENCE_ROUTER_INTERNAL_SECRET", "synthetic"),
            ("COMMERCIAL_PLATFORM_TENANT_IDS", "a, b ,,c"),
        ])
        .expect("live values parse");
        assert_eq!(
            config.metering_redis_url.as_deref(),
            Some("redis://redis:6379/0")
        );
        assert!(!config.metering_costs_enabled);
        assert_eq!(config.metering_costs_stream, "billing:costs");
        assert_eq!(config.budget_gate_mode, GateMode::Enforce);
        assert_eq!(config.budget_gate_billing_base_url, "http://billing:8157");
        assert_eq!(config.chain_deadline_seconds, 1200.0);
        assert_eq!(config.chain_min_hop_seconds, 60.0);
        assert_eq!(config.policy_mode, PolicyMode::On);
        assert_eq!(config.private_api_secret.as_deref(), Some("synthetic"));
        // Blank and empty entries are dropped, spaces trimmed.
        assert_eq!(config.commercial_platform_tenant_ids, vec!["a", "b", "c"]);
    }

    #[test]
    fn the_write_path_options_fail_closed() {
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_BUDGET_GATE_MODE", "sometimes")]),
            Err(ConfigError::InvalidBudgetGateMode("sometimes".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_POLICY_MODE", "half")]),
            Err(ConfigError::InvalidPolicyMode("half".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_BUDGET_GATE_TIMEOUT_SECONDS", "0")]),
            Err(ConfigError::InvalidBudgetTimeout("0".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_BUDGET_GATE_RESERVE_TTL_SECONDS", "4")]),
            Err(ConfigError::InvalidReserveTtl("4".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_BUDGET_GATE_RESERVE_TTL_SECONDS", "601")]),
            Err(ConfigError::InvalidReserveTtl("601".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_POLICY_CACHE_TTL_SECONDS", "61")]),
            Err(ConfigError::InvalidPolicyCacheTtl("61".to_owned()))
        );
        assert_eq!(
            parse(&[("INFERENCE_ROUTER_POLICY_EPOCH_POLL_SECONDS", "6")]),
            Err(ConfigError::InvalidPolicyEpochPoll("6".to_owned()))
        );
        assert!(parse(&[("INFERENCE_ROUTER_BUDGET_GATE_MODE", "shadow")]).is_ok());
        assert!(parse(&[("INFERENCE_ROUTER_POLICY_MODE", "store")]).is_ok());
    }
}
