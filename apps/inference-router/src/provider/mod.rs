//! The provider seam: one trait, one response envelope.
//!
//! The trait is object-safe on purpose (`BoxFuture`, not `async fn`) because the chain holds a
//! heterogeneous set of providers. It carries the verbatim upstream bytes alongside the parsed
//! response: the ledger's capture columns and parity evidence need what actually went on the wire,
//! not a re-serialization.

use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::time::Duration;

use crate::catalog::ProviderEntry;
use crate::contract::chunks::ChatCompletionChunk;
use crate::contract::schemas::{ChatCompletionRequest, ChatCompletionResponse};

pub mod anthropic;
pub mod openai;
pub mod progress;

type DnsError = Box<dyn std::error::Error + Send + Sync>;

/// Whether an address is loopback, private, link-local, metadata, multicast or otherwise not a
/// public internet destination. Shared by BYO save-time URL validation and connect-time DNS.
pub(crate) fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_multicast()
                || v4.is_broadcast()
                || octets[0] == 0
                || octets[0] >= 224
                || (octets[0] == 100 && (64..=127).contains(&octets[1]))
        }
        IpAddr::V6(v6) => {
            if v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (v6.segments()[0] & 0xfe00) == 0xfc00
                || (v6.segments()[0] & 0xffc0) == 0xfe80
            {
                return true;
            }
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_blocked_ip(IpAddr::V4(v4));
            }
            if let Some(v4) = v6.to_ipv4() {
                return is_blocked_ip(IpAddr::V4(v4));
            }
            false
        }
    }
}

/// Whether the address is a literal loopback address (IPv4, IPv6 or IPv4-mapped IPv6).
fn is_loopback_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback(),
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
        }
    }
}

#[cfg(any(test, debug_assertions))]
static ALLOW_LOOPBACK_FOR_TESTS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Explicit test-only hatch: allow a literal loopback BYO target in this test process so
/// integration tests can reach 127.0.0.1 stubs. It is compiled only in test/debug builds, is not
/// driven by any environment variable or configuration, and never relaxes private/link-local/
/// metadata (or hostname) blocks.
#[cfg(any(test, debug_assertions))]
#[doc(hidden)]
pub fn allow_loopback_targets_for_tests() {
    set_loopback_targets_allowed_for_tests(true);
}

/// Restore the loopback test hatch to a previous state; returns the state it replaced.
///
/// The hatch is process-wide, and the merged integration-test binary arms it in some tests for
/// their loopback stubs. A test that asserts literal loopback targets are refused toggles it off
/// for its own checks and restores the previous value afterwards.
#[cfg(any(test, debug_assertions))]
#[doc(hidden)]
pub fn set_loopback_targets_allowed_for_tests(allowed: bool) -> bool {
    ALLOW_LOOPBACK_FOR_TESTS.swap(allowed, std::sync::atomic::Ordering::SeqCst)
}

/// Undo the test-only hatch so a test that asserts literal loopback refusal is not affected by
/// another test in the same process that enabled it.
#[cfg(any(test, debug_assertions))]
#[doc(hidden)]
pub fn disallow_loopback_targets_for_tests() {
    ALLOW_LOOPBACK_FOR_TESTS.store(false, std::sync::atomic::Ordering::SeqCst);
}

fn loopback_targets_allowed_for_tests() -> bool {
    #[cfg(any(test, debug_assertions))]
    {
        ALLOW_LOOPBACK_FOR_TESTS.load(std::sync::atomic::Ordering::SeqCst)
    }
    #[cfg(not(any(test, debug_assertions)))]
    {
        false
    }
}

/// The scheme, host and port of a provider address, for telling two addresses apart.
pub(crate) fn origin_of(url: &str) -> Option<String> {
    let url = reqwest::Url::parse(url.trim()).ok()?;
    Some(url.origin().ascii_serialization())
}

/// The lower-case host of a provider address.
pub(crate) fn host_of(url: &str) -> Option<String> {
    let url = reqwest::Url::parse(url.trim()).ok()?;
    url.host_str().map(str::to_ascii_lowercase)
}

/// Reject a literal private/loopback/link-local/metadata host before constructing a BYO HTTP
/// client. Hyper's connector parses literal IPs directly and skips the DNS resolver, so the
/// connect-time resolver alone cannot cover a pre-existing or direct-DB row with a literal host.
fn reject_blocked_literal_target(
    identity: &str,
    base_url: &str,
    allow_loopback: bool,
) -> Result<(), BuildError> {
    let Some(host) = reqwest::Url::parse(base_url.trim())
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
    else {
        return Ok(());
    };
    let host = host
        .trim_matches(['[', ']'])
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let Ok(ip) = host.parse::<IpAddr>() else {
        return Ok(());
    };
    if !is_blocked_ip(ip) || (allow_loopback && is_loopback_ip(ip)) {
        return Ok(());
    }
    Err(BuildError::BlockedTarget {
        name: identity.to_owned(),
        host,
    })
}

/// A connect-time DNS resolver for BYO providers. A hostname is resolved through the system
/// resolver and refused if ANY address is loopback/private/link-local/metadata, so a public name
/// cannot land on an internal target (including after a DNS change). Literal IP hosts are checked
/// before client construction by `reject_blocked_literal_target`; if this resolver is ever asked
/// for one, the same guard applies.
struct PublicOnlyResolver;

impl reqwest::dns::Resolve for PublicOnlyResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let resolved = tokio::net::lookup_host((host.as_str(), 0)).await;
            let addrs: Vec<SocketAddr> = match resolved {
                Ok(addrs) => addrs.collect(),
                Err(error) => return Err(Box::new(error) as DnsError),
            };
            if addrs.is_empty() {
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("BYO host {host} resolved to no addresses"),
                )) as DnsError);
            }
            if let Some(blocked) = addrs.iter().find(|addr| is_blocked_ip(addr.ip())) {
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    format!(
                        "BYO host {host} resolves to a blocked address ({})",
                        blocked.ip()
                    ),
                )) as DnsError);
            }
            Ok(Box::new(addrs.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

/// Build the guarded HTTP client shared by BYO providers (no redirects, public DNS only).
/// Ambient proxy settings are ignored so a proxy cannot bypass the connect-time DNS guard.
pub(crate) fn byo_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(PublicOnlyResolver)
        .build()
        .expect("the BYO HTTP client configuration is valid")
}

/// Per-attempt dispatch options. Defaulted to the provider's own timeout and slot wait so
/// existing test fakes and the pinned path need no change.
#[derive(Clone, Copy, Debug, Default)]
pub struct AttemptOptions {
    /// Whole-attempt wall-clock budget (slot wait + upstream open/read/first chunk), or `None`
    /// to use the provider's own timeout. The router derives this from the cumulative chain
    /// deadline and the reservation for later hops.
    pub budget: Option<Duration>,
    /// Override the provider's configured concurrency-slot wait for this attempt.
    /// `Some(Duration::ZERO)` makes a saturated provider shed immediately as `queue_rejected`
    /// so the router can fail over promptly to a free later hop.
    pub slot_wait: Option<Duration>,
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A parsed chunk stream. Owned end to end: the upstream response and the frame buffer move
/// into it, so the caller keeps no borrow of the provider or the request.
pub type ChunkStream =
    Pin<Box<dyn futures_util::Stream<Item = Result<ChatCompletionChunk, UpstreamError>> + Send>>;

/// The exact request body sent upstream and the exact response body received.
#[derive(Debug, Clone)]
pub struct UpstreamBodies {
    pub request_text: String,
    pub response_text: String,
}

#[derive(Debug, Clone)]
pub struct UpstreamResponse {
    pub response: ChatCompletionResponse,
    pub bodies: UpstreamBodies,
}

#[derive(Debug, thiserror::Error)]
pub enum UpstreamError {
    /// IR itself was busy: the per-provider concurrency slot did not free in time.
    #[error("provider {provider} had no free slot within the wait budget")]
    QueueRejected { provider: String },
    #[error("provider {provider} answered HTTP {status}: {body}")]
    Status {
        provider: String,
        status: u16,
        body: String,
        /// The upstream's own `Retry-After`, in whole seconds (delay-seconds or HTTP-date).
        retry_after: Option<u64>,
    },
    /// The upstream's own 400: the request's fault, and its reason is passed through.
    #[error("provider {provider} rejected the request: {message}")]
    BadRequest { provider: String, message: String },
    #[error("provider {provider} is unreachable: {message}")]
    Transport { provider: String, message: String },
    /// The provider attempt exhausted its per-attempt / chain-deadline budget.
    #[error("provider {provider} timed out")]
    Timeout { provider: String },
    #[error("provider {provider} returned malformed JSON: {body}")]
    Malformed { provider: String, body: String },
    #[error("provider {provider} returned no usable content")]
    Empty { provider: String, body: String },
    /// The provider has no streaming implementation (test doubles).
    #[error("provider {provider} does not implement streaming")]
    Unsupported { provider: String },
}

/// How long a caller is told to wait after a queue shed, when the failure carries no hint of its
/// own. The slot wait is the server's; this is the pacing the caller can act on.
pub const SHED_RETRY_AFTER_SECS: u64 = 5;

impl UpstreamError {
    /// The `Retry-After` the caller should receive, in whole seconds.
    ///
    /// A queue shed means "the provider is saturated, come back": that always carries the shelf
    /// hint. An upstream status carries its own header (429/503); anything else has no pacing.
    pub fn retry_after(&self) -> Option<u64> {
        match self {
            Self::QueueRejected { .. } => Some(SHED_RETRY_AFTER_SECS),
            Self::Status { retry_after, .. } => *retry_after,
            _ => None,
        }
    }

    /// The provider says in its protocol that it is overloaded, so the model did not run: status
    /// 529, or the error type or code its documentation gives for that. A 502 or 503 without one
    /// can come from a gateway after the model worked, whatever its message says.
    ///
    /// - Anthropic: 529 `overloaded_error`, which can also come with a 503 or in a stream
    ///   (<https://platform.claude.com/docs/en/api/errors>).
    /// - OpenAI: 503 with the code `server_is_overloaded`
    ///   (<https://developers.openai.com/api/docs/guides/error-codes>).
    pub fn overloaded(&self) -> bool {
        let Self::Status { status, body, .. } = self else {
            return false;
        };
        if *status == 529 {
            return true;
        }
        let Ok(body) = serde_json::from_str::<serde_json::Value>(body) else {
            return false;
        };
        let error = &body["error"];
        error["type"] == "overloaded_error" || error["code"] == "server_is_overloaded"
    }

    /// The `X-IR-Error-Classification` value the live service returns.
    pub fn classification(&self) -> &'static str {
        match self {
            Self::QueueRejected { .. } => "queue_rejected",
            Self::Status { status, .. } => match status {
                400 => "upstream_400",
                401 | 403 => "upstream_auth",
                429 => "rate_limited",
                500..=599 => "upstream_5xx",
                _ => "upstream_error",
            },
            Self::BadRequest { .. } => "upstream_400",
            Self::Transport { .. } => "upstream_unreachable",
            Self::Timeout { .. } => "upstream_timeout",
            Self::Malformed { .. } => "malformed_json",
            Self::Empty { .. } => "upstream_empty_response",
            Self::Unsupported { .. } => "stream_unsupported",
        }
    }

    pub fn provider(&self) -> &str {
        match self {
            Self::QueueRejected { provider }
            | Self::Status { provider, .. }
            | Self::BadRequest { provider, .. }
            | Self::Transport { provider, .. }
            | Self::Timeout { provider }
            | Self::Malformed { provider, .. }
            | Self::Empty { provider, .. }
            | Self::Unsupported { provider } => provider,
        }
    }

    /// The operator-facing description the live service puts in a refusal
    /// (`describe_exception`): the reason, never empty.
    pub fn describe(&self) -> String {
        match self {
            Self::QueueRejected { provider } => {
                format!("{provider}: provider concurrency slot wait timed out")
            }
            Self::Status { status, body, .. } => {
                format!("HTTP {status}: {}", truncate(body, 500))
            }
            Self::BadRequest { message, .. } => message.clone(),
            Self::Transport { message, .. } => message.clone(),
            Self::Timeout { .. } => "provider attempt timed out".to_owned(),
            Self::Malformed { .. } => "malformed JSON from upstream".to_owned(),
            Self::Empty { .. } => "upstream returned empty choices".to_owned(),
            Self::Unsupported { .. } => "provider does not implement streaming".to_owned(),
        }
    }
}

/// A bounded, control-character-free rendering of an upstream body for an error message.
pub(crate) fn truncate_json(value: &serde_json::Value) -> String {
    truncate(&value.to_string(), 500)
}

fn truncate(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_owned();
    }
    let mut end = limit;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &text[..end])
}

/// Why a provider could not be constructed at boot.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("provider '{name}' is enabled but has no endpoint")]
    MissingEndpoint { name: String },
    #[error("provider '{name}' needs ${variable}, which is unset or blank")]
    MissingCredential { name: String, variable: String },
    #[error("provider '{name}' uses a protocol this build does not serve: {protocol:?}")]
    UnsupportedProtocol {
        name: String,
        protocol: crate::catalog::Protocol,
    },
    #[error("provider '{name}' declares an unsupported BYO protocol: {protocol:?}")]
    UnsupportedByoProtocol { name: String, protocol: String },
    #[error("provider '{name}' has invalid BYO params: {message}")]
    InvalidParams { name: String, message: String },
    #[error(
        "provider '{name}' base_url host '{host}' is a loopback, private, link-local or metadata address"
    )]
    BlockedTarget { name: String, host: String },
}

pub trait Provider: Send + Sync {
    fn name(&self) -> &str;
    /// One non-streaming completion. `model_override` is the provider's upstream id when the
    /// caller named an alias of this provider; `None` means "use the provider's default model".
    fn complete<'a>(
        &'a self,
        request: &'a ChatCompletionRequest,
        model_override: Option<&'a str>,
    ) -> BoxFuture<'a, Result<UpstreamResponse, UpstreamError>>;

    /// Open one streamed completion and return its parsed chunk stream.
    ///
    /// The future resolves once the upstream has answered with a success status; an open
    /// failure is this future's error, and a failure before the first chunk is the stream's
    /// first item. The router reads one chunk before it decides the attempt served, so a
    /// provider that accepts the connection and then errors still fails over exactly as the
    /// reference does.
    fn stream<'a>(
        &'a self,
        request: &'a ChatCompletionRequest,
        model_override: Option<&'a str>,
    ) -> BoxFuture<'a, Result<ChunkStream, UpstreamError>>;

    /// Non-streaming dispatch with per-attempt budget/slot-wait options.
    ///
    /// The default keeps every existing implementor source-compatible: it honours a zero slot
    /// wait as an immediate `queue_rejected` when the provider reports saturation, and otherwise
    /// delegates to [`Provider::complete`]. The router wraps the call in an absolute deadline
    /// timer regardless, so deadline enforcement does not depend on the provider
    /// implementation.
    fn complete_attempt<'a>(
        &'a self,
        request: &'a ChatCompletionRequest,
        model_override: Option<&'a str>,
        options: AttemptOptions,
    ) -> BoxFuture<'a, Result<UpstreamResponse, UpstreamError>> {
        if options.slot_wait == Some(Duration::ZERO) && self.available_slots() == Some(0) {
            let provider = self.name().to_owned();
            return Box::pin(async move { Err(UpstreamError::QueueRejected { provider }) });
        }
        self.complete(request, model_override)
    }

    /// Streaming dispatch with per-attempt budget/slot-wait options; see
    /// [`Provider::complete_attempt`].
    fn stream_attempt<'a>(
        &'a self,
        request: &'a ChatCompletionRequest,
        model_override: Option<&'a str>,
        options: AttemptOptions,
    ) -> BoxFuture<'a, Result<ChunkStream, UpstreamError>> {
        if options.slot_wait == Some(Duration::ZERO) && self.available_slots() == Some(0) {
            let provider = self.name().to_owned();
            return Box::pin(async move { Err(UpstreamError::QueueRejected { provider }) });
        }
        self.stream(request, model_override)
    }

    /// Free execution slots right now; `None` when the provider has no concurrency bound.
    ///
    /// A snapshot, not a reservation: selection reads it to avoid deliberately adding work to a
    /// backend whose slot is already taken (the hinted small tier is a serial engine behind
    /// `max_concurrent: 1`). The real bound stays the slot semaphore at dispatch.
    fn available_slots(&self) -> Option<usize> {
        None
    }

    /// A non-blocking snapshot of capacity, free slots, waiters and passive health.
    ///
    /// Defaulted so providers and test fakes with no concurrency bound keep compiling; it must
    /// never block, and routing must never read it (it is observability only).
    fn status(&self) -> ProviderStatus {
        ProviderStatus {
            capacity: None,
            available_slots: self.available_slots(),
            waiters: 0,
            success_total: 0,
            error_total: 0,
        }
    }
}

/// A passive, non-blocking snapshot of one provider's capacity and health.
///
/// Routing deliberately does not read this: selection keeps consulting
/// [`Provider::available_slots`] only. The snapshot is for observability surfaces that must
/// never wait on a provider slot or change selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProviderStatus {
    /// Configured concurrency ceiling (`ProviderEntry::max_concurrent`); `None` when unbounded.
    pub capacity: Option<usize>,
    /// Free execution slots at the moment of the snapshot; `None` when unbounded.
    pub available_slots: Option<usize>,
    /// Callers currently waiting to acquire a slot.
    pub waiters: usize,
    /// Completed attempts observed since boot (passive, best effort).
    pub success_total: u64,
    /// Failed attempts observed since boot (passive, best effort).
    pub error_total: u64,
}

/// The bearer an entry is called with, or `None` to send none.
fn entry_api_key(entry: &ProviderEntry) -> Result<Option<String>, BuildError> {
    if let Some(key) = entry
        .overlay
        .as_ref()
        .and_then(|overlay| overlay.api_key.clone())
    {
        return Ok(Some(key));
    }
    match (&entry.api_key_env, &entry.upstream_auth_env) {
        // A priced provider's key: absent or blank means "send no bearer", exactly as the
        // live service treats an unset `api_key_env`.
        (Some(variable), _) => Ok(std::env::var(variable).ok().filter(|v| !v.is_empty())),
        // Owner-hardware credential: there is no unauthenticated fallback.
        (None, Some(variable)) => {
            let value = std::env::var(variable).unwrap_or_default();
            if value.trim().is_empty() {
                return Err(BuildError::MissingCredential {
                    name: entry.name.clone(),
                    variable: variable.clone(),
                });
            }
            Ok(Some(value))
        }
        (None, None) => Ok(None),
    }
}

/// Build the trait object for an enabled catalog entry.
pub fn build(
    entry: &ProviderEntry,
    slot_wait: std::time::Duration,
) -> Result<Box<dyn Provider>, BuildError> {
    match entry.protocol {
        crate::catalog::Protocol::Openai => {
            Ok(Box::new(openai::OpenAiProvider::new(entry, slot_wait)?))
        }
        crate::catalog::Protocol::Anthropic if entry.overlay.is_some() => {
            let endpoint = entry
                .endpoint
                .clone()
                .ok_or_else(|| BuildError::MissingEndpoint {
                    name: entry.name.clone(),
                })?;
            Ok(Box::new(anthropic::AnthropicProvider::new(
                entry.name.clone(),
                endpoint,
                entry_api_key(entry)?,
                entry.model.clone(),
                Duration::from_secs_f64(entry.timeout),
                entry.max_concurrent,
                slot_wait,
            )?))
        }
        other => Err(BuildError::UnsupportedProtocol {
            name: entry.name.clone(),
            protocol: other,
        }),
    }
}

/// Build a tenant BYO provider for `protocol` with an already-decrypted key.
///
/// The name is the ledger/provider identity (`byo:<credential_id>`). `params` carries optional
/// non-secret knobs: `timeout` (seconds), `max_concurrent`.
pub fn build_byo(
    identity: &str,
    protocol: &str,
    base_url: &str,
    api_key: Option<String>,
    default_model: &str,
    params: &serde_json::Value,
    slot_wait: Duration,
) -> Result<Box<dyn Provider>, BuildError> {
    reject_blocked_literal_target(identity, base_url, loopback_targets_allowed_for_tests())?;
    let some_key = api_key
        .filter(|key| !key.trim().is_empty())
        .ok_or_else(|| BuildError::MissingCredential {
            name: identity.to_owned(),
            variable: "api_key".to_owned(),
        })?;
    let timeout = match params.get("timeout") {
        None | Some(serde_json::Value::Null) => Duration::from_secs(600),
        Some(value) => match value.as_f64() {
            Some(seconds) if seconds.is_finite() && seconds > 0.0 => {
                Duration::from_secs_f64(seconds)
            }
            _ => {
                return Err(BuildError::InvalidParams {
                    name: identity.to_owned(),
                    message: "timeout must be a positive number of seconds".to_owned(),
                });
            }
        },
    };
    let max_concurrent = match params.get("max_concurrent") {
        None | Some(serde_json::Value::Null) => None,
        Some(value) => match value.as_u64() {
            Some(count) if count >= 1 => Some(count as usize),
            _ => {
                return Err(BuildError::InvalidParams {
                    name: identity.to_owned(),
                    message: "max_concurrent must be a positive integer".to_owned(),
                });
            }
        },
    };
    match protocol.trim().to_ascii_lowercase().as_str() {
        "openai" => Ok(Box::new(openai::OpenAiProvider::new_byo(
            identity.to_owned(),
            base_url.to_owned(),
            Some(some_key),
            default_model.to_owned(),
            timeout,
            max_concurrent,
            slot_wait,
        )?)),
        "anthropic" => Ok(Box::new(anthropic::AnthropicProvider::new(
            identity.to_owned(),
            base_url.to_owned(),
            Some(some_key),
            default_model.to_owned(),
            timeout,
            max_concurrent,
            slot_wait,
        )?)),
        other => Err(BuildError::UnsupportedByoProtocol {
            name: identity.to_owned(),
            protocol: other.to_owned(),
        }),
    }
}
