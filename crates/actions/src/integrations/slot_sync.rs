#![forbid(unsafe_code)]
//! Provider-slot sync: mirror the six canonical service registrations into strata
//! (conveyor#3209 P2; `docs/contracts/tenant-services/v1/catalogue.json` `slot_sync` is
//! authority).
//!
//! The six mappings are fixed:
//!
//! | conveyor service | strata owner | slot |
//! |---|---|---|
//! | `embedding` | `strata_rag` | `embed` |
//! | `reranker` | `strata_rag` | `rerank` |
//! | `llm_medium` | `strata_rag` | `chat` |
//! | `ocr` | `strata_ingest` | `ocr` |
//! | `vlm` | `strata_ingest` | `vision` |
//! | `asr` | `strata_ingest` | `transcribe` |
//!
//! Saving, clearing or deleting one of those `tenant_service_endpoint` rows enqueues a pending
//! `slot_sync_outbox` row (migration 0235 trigger). [`drain_pending`] pushes the provider set:
//! `GET /api/tenant/providers`, replace only the mapped capability (other tenant registrations
//! are preserved as strata reports them, without `api_key`), then `PUT /api/tenant/providers`.
//! A capability left out or `null` removes the tenant registration (a clear or delete sends
//! `null`). Because strata keeps a stored key only for the same `base_url`, `api_key` is sent
//! only when the token changed, the base URL changed, or the first push has no stored key to
//! preserve; an unchanged token omits `api_key` so strata keeps its stored secret.
//!
//! The target strata service's destination and bearer come from the same uniform dependency
//! rule as every other strata call ([`resolve_strata_dependency`]).

use std::net::IpAddr;

use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Map, Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::ingest::{Ingest, IngestError};
use crate::integrations::strata::{Strata, StrataError};
use crate::integrations::strata_dependency::{
    StrataDependencyError, StrataService, decode_bearer, is_minted_envelope,
    resolve_strata_dependency,
};
use crate::service_endpoint::registry::{self, EndpointRecord};
use crate::service_endpoint::service as catalogue;

/// The six source service keys whose registrations mirror into strata.
pub const SOURCE_SERVICES: [&str; 6] = ["embedding", "reranker", "llm_medium", "ocr", "vlm", "asr"];
/// The slot-sync secret field name in the strata provider body.
pub const SECRET_FIELD: &str = "api_key";
/// The strata_rag slots, in provider-set order.
pub const RAG_SLOTS: [&str; 3] = ["embed", "rerank", "chat"];
/// The strata_ingest slots, in provider-set order.
pub const INGEST_SLOTS: [&str; 3] = ["ocr", "vision", "transcribe"];

/// One source-service mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotMapping {
    /// The source canonical service key.
    pub source_service: &'static str,
    /// Which strata service owns the slot.
    pub owner_service: StrataService,
    /// The strata capability slot name.
    pub slot: &'static str,
}

/// The mapping for `service`, or `None` when it is not one of the six slot-synced services.
pub fn mapping(service: &str) -> Option<SlotMapping> {
    let (source_service, owner_service, slot) = match service {
        "embedding" => ("embedding", StrataService::Rag, "embed"),
        "reranker" => ("reranker", StrataService::Rag, "rerank"),
        "llm_medium" => ("llm_medium", StrataService::Rag, "chat"),
        "ocr" => ("ocr", StrataService::Ingest, "ocr"),
        "vlm" => ("vlm", StrataService::Ingest, "vision"),
        "asr" => ("asr", StrataService::Ingest, "transcribe"),
        _ => return None,
    };
    Some(SlotMapping {
        source_service,
        owner_service,
        slot,
    })
}

/// The slots a strata service holds, in provider-set order.
pub fn slots_for(service: StrataService) -> &'static [&'static str] {
    match service {
        StrataService::Rag => &RAG_SLOTS,
        StrataService::Ingest => &INGEST_SLOTS,
    }
}

/// The maximum character length of a stored or audited slot-sync error text.
pub const ERROR_TEXT_MAX_CHARS: usize = 512;

fn error_delimiter(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(
            ch,
            '"' | '\'' | ',' | ')' | ']' | '}' | ';' | '&' | '<' | '>' | '`'
        )
}

fn strip_url_userinfo(chars: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == ':' && i + 2 < chars.len() && chars[i + 1] == '/' && chars[i + 2] == '/' {
            out.push(':');
            out.push('/');
            out.push('/');
            let start = i + 3;
            let mut end = start;
            while end < chars.len() && !error_delimiter(chars[end]) {
                end += 1;
            }
            let authority_end = (start..end)
                .find(|&k| matches!(chars[k], '/' | '?' | '#'))
                .unwrap_or(end);
            if let Some(at) = (start..authority_end).rev().find(|&k| chars[k] == '@') {
                i = at + 1;
            } else {
                i = start;
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn strip_bearer_tokens(chars: &[char]) -> Vec<char> {
    let lower: Vec<char> = chars.iter().map(|c| c.to_ascii_lowercase()).collect();
    let word: Vec<char> = "bearer".chars().collect();
    let mut out = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        let end = i + word.len();
        let boundary = (i == 0 || !chars[i - 1].is_ascii_alphanumeric())
            && end <= chars.len()
            && (end == chars.len()
                || (!chars[end].is_ascii_alphanumeric() && !matches!(chars[end], '_' | '-')));
        if boundary && lower[i..end] == word[..] {
            out.extend_from_slice(&chars[i..i + word.len()]);
            let mut k = i + word.len();
            while k < chars.len() && chars[k].is_whitespace() {
                k += 1;
            }
            let value_start = k;
            while k < chars.len() && !error_delimiter(chars[k]) {
                k += 1;
            }
            if k > value_start {
                let value: String = chars[value_start..k].iter().collect();
                if value == "[redacted" {
                    out.extend_from_slice(&chars[i..k]);
                } else {
                    out.push(' ');
                    out.extend("[redacted]".chars());
                }
                i = k;
            } else {
                i += word.len();
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn strip_secret_assignments(chars: &[char]) -> Vec<char> {
    const KEYS: [&str; 12] = [
        "authorization",
        "access_token",
        "refresh_token",
        "credentials",
        "credential",
        "api_key",
        "api-key",
        "apikey",
        "password",
        "passwd",
        "secret",
        "token",
    ];
    let mut out = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_alphanumeric() || (i > 0 && chars[i - 1].is_ascii_alphanumeric()) {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let mut matched: Option<(usize, usize)> = None;
        for key in KEYS {
            let key_chars: Vec<char> = key.chars().collect();
            let end = i + key_chars.len();
            if end > chars.len() {
                continue;
            }
            let eq = chars[i..end]
                .iter()
                .zip(key_chars.iter())
                .all(|(a, b)| a.to_ascii_lowercase() == *b);
            if !eq {
                continue;
            }
            let after_ok = end == chars.len()
                || (!chars[end].is_ascii_alphanumeric() && !matches!(chars[end], '_' | '-'));
            if !after_ok {
                continue;
            }
            let mut k = end;
            while k < chars.len() && chars[k].is_whitespace() {
                k += 1;
            }
            if k < chars.len() && matches!(chars[k], '"' | '\'') {
                k += 1;
                while k < chars.len() && chars[k].is_whitespace() {
                    k += 1;
                }
            }
            if k < chars.len() && matches!(chars[k], ':' | '=') {
                matched = Some((end, k + 1));
                break;
            }
        }
        if let Some((_, mut k)) = matched {
            while k < chars.len() && chars[k].is_whitespace() {
                k += 1;
            }
            if k < chars.len() && matches!(chars[k], '"' | '\'') {
                k += 1;
            }
            let value_start = k;
            while k < chars.len() && !error_delimiter(chars[k]) {
                k += 1;
            }
            if k > value_start {
                let value: String = chars[value_start..k].iter().collect();
                if value != "[redacted" {
                    out.extend_from_slice(&chars[i..value_start]);
                    out.extend("[redacted]".chars());
                    i = k;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn strip_secret_tokens(chars: &[char]) -> Vec<char> {
    const PREFIXES: [&str; 8] = [
        "github_pat_",
        "xoxb-",
        "xoxp-",
        "ghp_",
        "gho_",
        "tok-",
        "sk-",
        "pk-",
    ];
    let token_char = |ch: char| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.');
    let mut out = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        let boundary =
            i == 0 || (!chars[i - 1].is_ascii_alphanumeric() && !matches!(chars[i - 1], '_' | '-'));
        if boundary {
            let mut matched: Option<usize> = None;
            for prefix in PREFIXES {
                let prefix_chars: Vec<char> = prefix.chars().collect();
                let end = i + prefix_chars.len();
                if end <= chars.len()
                    && chars[i..end]
                        .iter()
                        .zip(prefix_chars.iter())
                        .all(|(a, b)| a == b)
                {
                    matched = Some(end);
                    break;
                }
            }
            if matched.is_none()
                && i + 3 <= chars.len()
                && chars[i] == 'e'
                && chars[i + 1] == 'y'
                && chars[i + 2] == 'J'
            {
                matched = Some(i + 3);
            }
            if let Some(prefix_end) = matched {
                let mut k = prefix_end;
                while k < chars.len() && token_char(chars[k]) {
                    k += 1;
                }
                if k >= prefix_end + 4 {
                    out.extend("[redacted]".chars());
                    i = k;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Sanitise a slot-sync failure string before it is stored on the outbox row or copied into the
/// replay audit payload.
///
/// Strips URL userinfo (`scheme://user:pass@host`), bearer credentials, values assigned to
/// secret-looking keys (`api_key=...`, `"token": "..."`) and common prefixed secret tokens
/// (`sk-`, `tok-`, `ghp_`, JWT shape), then caps the result at [`ERROR_TEXT_MAX_CHARS`]. The
/// stored value is therefore never the raw upstream body.
pub fn sanitize_error_text(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let chars = strip_url_userinfo(&chars);
    let chars = strip_bearer_tokens(&chars);
    let chars = strip_secret_assignments(&chars);
    let chars = strip_secret_tokens(&chars);
    if chars.len() <= ERROR_TEXT_MAX_CHARS {
        return chars.into_iter().collect();
    }
    let mut capped: String = chars
        .into_iter()
        .take(ERROR_TEXT_MAX_CHARS.saturating_sub(1))
        .collect();
    capped.push('…');
    capped
}

/// SHA-256 fingerprint of a token, first 16 hex characters. Never reversible and safe to store.
pub fn token_fingerprint(token: &str) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;
    let digest = Sha256::digest(token.as_bytes());
    let mut out = String::with_capacity(16);
    for byte in digest.iter().take(8) {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// The strata dialect for one source service and catalogue format.
fn strata_dialect(service: &str, api_format: Option<&str>) -> Result<&'static str, SlotSyncError> {
    let format = api_format
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            catalogue::lookup(service)
                .and_then(|found| found.default_format())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    match (service, format.as_str()) {
        ("embedding", "openai_embeddings") => Ok("openai"),
        ("reranker", "cohere_rerank") => Ok("cohere"),
        // Strata chat posts `{base_url}/chat/completions` (OpenAI dialect). Any other chat
        // format is skipped before this point by [`slot_skip_reason`], never mapped.
        ("llm_medium", "openai_chat") => Ok("openai"),
        ("vlm", "openai_chat") => Ok("openai"),
        ("ocr", "/v1/ocr") => Ok("mistral"),
        ("asr", "/v1/audio/transcriptions") => Ok("openai"),
        _ => Err(SlotSyncError::UnsupportedDialect {
            service: service.to_owned(),
            api_format: format,
        }),
    }
}

/// Why a provider-slot sync could not complete. No variant carries a token.
#[derive(Debug, thiserror::Error)]
pub enum SlotSyncError {
    /// The database read/write failed.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    /// The service is not one of the six slot-synced keys.
    #[error("{0:?} is not a provider-slot service")]
    UnknownService(String),
    /// A configured registration names no model.
    #[error("the {service} registration names no model")]
    MissingModel {
        /// The source service key.
        service: String,
    },
    /// The catalogue format has no strata dialect for this slot.
    #[error("the {service} format {api_format:?} has no strata provider dialect")]
    UnsupportedDialect {
        /// The source service key.
        service: String,
        /// The registration's format.
        api_format: String,
    },
    /// The tenant's source token is not a legal `api_key`.
    #[error("the {service} token is not a legal api_key: {detail}")]
    InvalidToken {
        /// The source service key.
        service: String,
        /// What was wrong (never the token).
        detail: String,
    },
    /// The source token is a deployment-minted licence envelope, which slot sync never pushes.
    #[error("the {service} token is not a legal api_key: {detail}")]
    MintedToken {
        /// The source service key.
        service: String,
        /// What was wrong (never the token).
        detail: String,
    },
    /// The source token could not be opened.
    #[error("reading the {service} token failed: {detail}")]
    Secret {
        /// The source service key.
        service: String,
        /// The store error.
        detail: String,
    },
    /// The target strata dependency could not be resolved.
    #[error(transparent)]
    Dependency(#[from] StrataDependencyError),
    /// The resolved target base URL was not a legal URL.
    #[error("the {service} destination {base_url:?} is not a legal URL")]
    InvalidBaseUrl {
        /// The target strata service key.
        service: &'static str,
        /// The rejected URL.
        base_url: String,
    },
    /// A `strata_rag` provider call failed.
    #[error("strata_rag provider sync failed: {0}")]
    Strata(String),
    /// A `strata_ingest` provider call failed.
    #[error("strata_ingest provider sync failed: {0}")]
    Ingest(String),
}

impl From<StrataError> for SlotSyncError {
    fn from(error: StrataError) -> Self {
        SlotSyncError::Strata(error.to_string())
    }
}

impl From<IngestError> for SlotSyncError {
    fn from(error: IngestError) -> Self {
        SlotSyncError::Ingest(error.to_string())
    }
}

/// What one slot push did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotSyncOutcome {
    /// The source canonical service key.
    pub service: String,
    /// The target strata service (`strata_rag` / `strata_ingest`).
    pub owner: &'static str,
    /// The target capability slot.
    pub slot: &'static str,
    /// True when the push removed the tenant registration (`null`).
    pub cleared: bool,
    /// True when the PUT body carried `api_key`.
    pub api_key_sent: bool,
    /// True when slot sync skipped the row because strata cannot hold it (no call was made).
    pub skipped: bool,
    /// Why the row was skipped; never a token.
    pub skip_reason: Option<String>,
}

/// Whether `address` is public unicast, aligned with the destination policy's refuse rules
/// (`destination::check_ip`): only the `allowed_public_unicast` verdict counts.
///
/// Strata only holds public unicast destinations, so platform-internal, private, loopback,
/// link-local, multicast, reserved/documentation/benchmarking/broadcast and IPv6 ULA/compat/
/// Teredo/6to4/site-local addresses are all non-public here. IPv4-mapped IPv6 is evaluated as
/// IPv4 and NAT64 `64:ff9b::/96` as its embedded IPv4 address.
fn is_public_unicast(address: IpAddr) -> bool {
    matches!(
        crate::service_endpoint::destination::check_ip(address),
        Ok("allowed_public_unicast")
    )
}

/// Resolve a hostname to its addresses. A test-only override (debug builds) maps `host=ip[,ip]`
/// through `CONVEYOR_SLOT_SYNC_TEST_DNS` so the resolved-address skip is deterministic offline.
/// Resolution errors or a timeout return `None`: an unresolvable host is not classified
/// non-public here and is left to strata.
async fn resolve_host(host: &str, port: u16) -> Option<Vec<IpAddr>> {
    #[cfg(any(test, debug_assertions))]
    if let Some(addresses) = test_dns_override(host) {
        return Some(addresses);
    }
    let resolved = tokio::time::timeout(
        std::time::Duration::from_secs(2),
        tokio::net::lookup_host((host, port)),
    )
    .await
    .ok()?
    .ok()?;
    Some(resolved.map(|socket| socket.ip()).collect())
}

#[cfg(any(test, debug_assertions))]
fn test_dns_override(host: &str) -> Option<Vec<IpAddr>> {
    let spec = std::env::var("CONVEYOR_SLOT_SYNC_TEST_DNS").ok()?;
    for entry in spec.split(';') {
        let Some((name, addresses)) = entry.split_once('=') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case(host) {
            continue;
        }
        let parsed: Vec<IpAddr> = addresses
            .split(',')
            .filter_map(|part| part.trim().parse::<IpAddr>().ok())
            .collect();
        if !parsed.is_empty() {
            return Some(parsed);
        }
    }
    None
}

/// The estate's own GPU gateway. strata accepts exactly this host over https (its
/// `trusted_provider_hosts`), although it can resolve to a non-public address.
const PLATFORM_GATEWAY_HOST: &str = "api.nonagentic.ai";

/// Whether `url` is an ordinary provider at the estate gateway: https, exactly
/// [`PLATFORM_GATEWAY_HOST`], the default port and no userinfo.
fn is_platform_gateway_url(url: &url::Url) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some(PLATFORM_GATEWAY_HOST)
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

/// Whether a registration's destination is the estate gateway ([`is_platform_gateway_url`]).
fn is_platform_gateway_row(row: &EndpointRecord) -> bool {
    row.destination_url
        .as_deref()
        .and_then(|raw| url::Url::parse(raw.trim()).ok())
        .is_some_and(|url| is_platform_gateway_url(&url))
}

/// Classify a registration before any strata call: `Some(reason)` when strata cannot hold it
/// and the sync must be skipped (conveyor#3533 P1).
///
/// The estate gateway ([`is_platform_gateway_url`]) is an ordinary provider: its host is neither
/// refused nor resolved. Skipped: that host in any other form (http, another port, a trailing
/// root dot); bare `internal`, `*.internal`, `*.cluster.local`, `*.local`,
/// `localhost`, `*.localhost`; a non-public IP literal (aligned with the destination policy's
/// refuse rules); a hostname resolving to any non-public address; and a chat-slot registration
/// whose format is not `openai_chat` (strata chat posts `{base_url}/chat/completions`).
async fn slot_skip_reason(mapping: SlotMapping, row: &EndpointRecord) -> Option<String> {
    if let Some(raw) = row
        .destination_url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        && let Ok(parsed) = url::Url::parse(raw)
        && !is_platform_gateway_url(&parsed)
        && let Some(host) = parsed.host()
    {
        match host {
            url::Host::Ipv4(v4) => {
                if !is_public_unicast(IpAddr::V4(v4)) {
                    return Some(format!(
                        "non_public_destination: host {v4} is not a public unicast address"
                    ));
                }
            }
            url::Host::Ipv6(v6) => {
                if !is_public_unicast(IpAddr::V6(v6)) {
                    return Some(format!(
                        "non_public_destination: host {v6} is not a public unicast address"
                    ));
                }
            }
            url::Host::Domain(domain) => {
                let normalized = domain.trim_end_matches('.').to_ascii_lowercase();
                if normalized == PLATFORM_GATEWAY_HOST {
                    // Never the released `platform_internal_destination` prefix: that one is
                    // re-enqueued by `requeue_released_skips`.
                    return Some(format!(
                        "platform_gateway_url_not_https_default: host {PLATFORM_GATEWAY_HOST} is \
                         synced to strata only as https on the default port"
                    ));
                }
                if normalized == "internal"
                    || normalized == "localhost"
                    || normalized.ends_with(".localhost")
                    || normalized.ends_with(".internal")
                    || normalized.ends_with(".cluster.local")
                    || normalized.ends_with(".local")
                {
                    return Some(format!(
                        "internal_destination: host {normalized} is internal and cannot be synced \
                         to strata"
                    ));
                }
                let port = parsed.port_or_known_default().unwrap_or(443);
                if let Some(addresses) = resolve_host(&normalized, port).await
                    && let Some(non_public) = addresses
                        .into_iter()
                        .find(|address| !is_public_unicast(*address))
                {
                    return Some(format!(
                        "non_public_resolved_address: host {normalized} resolved to non-public \
                         address {non_public}"
                    ));
                }
            }
        }
    }
    let format = row
        .api_format
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            catalogue::lookup(mapping.source_service)
                .and_then(|found| found.default_format())
                .map(str::to_owned)
        });
    if mapping.slot == "chat" && format.as_deref() != Some("openai_chat") {
        return Some(format!(
            "unsupported_chat_format: api_format {:?} has no strata chat dialect; strata chat \
             posts {{base_url}}/chat/completions",
            format.unwrap_or_default()
        ));
    }
    None
}

/// One failed slot push in a drain pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotSyncFailure {
    /// The source canonical service key.
    pub service: String,
    /// The failure text (never a token).
    pub error: String,
}

/// The result of one drain pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotSyncBatch {
    /// The successful pushes.
    pub outcomes: Vec<SlotSyncOutcome>,
    /// The pushes that failed (their outbox rows are marked `failed`).
    pub failed: Vec<SlotSyncFailure>,
}

/// The built slot entry plus the state to record after a successful PUT.
struct BuiltSlot {
    entry: Option<Value>,
    api_key_sent: bool,
    cleared: bool,
    token_fpr: Option<String>,
    base_url: Option<String>,
    dialect: Option<String>,
    model: Option<String>,
}

fn cleared_slot() -> BuiltSlot {
    BuiltSlot {
        entry: None,
        api_key_sent: false,
        cleared: true,
        token_fpr: None,
        base_url: None,
        dialect: None,
        model: None,
    }
}

fn build_slot(
    mapping: SlotMapping,
    row: Option<&EndpointRecord>,
    token: Option<&str>,
    state: Option<&store::slot_sync::SlotSyncState>,
    current_slot: Option<&Value>,
) -> Result<BuiltSlot, SlotSyncError> {
    let Some(row) = row else {
        return Ok(cleared_slot());
    };
    let base_url = row
        .destination_url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.trim_end_matches('/').to_owned());
    let token = token.map(str::trim).filter(|value| !value.is_empty());
    let (Some(base_url), Some(token)) = (base_url, token) else {
        return Ok(cleared_slot());
    };
    let model = row
        .model
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| SlotSyncError::MissingModel {
            service: mapping.source_service.to_owned(),
        })?;
    let dialect = strata_dialect(mapping.source_service, row.api_format.as_deref())?;
    let fingerprint = token_fingerprint(token);

    let state_matches = state.is_some_and(|state| {
        state.pushed_token_fpr.as_deref() == Some(fingerprint.as_str())
            && state.pushed_base_url.as_deref() == Some(base_url.as_str())
    });
    // Strata's current entry for the slot must actually hold this tenant's registration (same
    // base URL, tenant source, stored key). Matching local state is not proof (conveyor#3533 P2):
    // when strata has lost it, re-send `api_key` so the registration is restored.
    let strata_has_registration = current_slot.is_some_and(|capability| {
        capability.get("source").and_then(Value::as_str) == Some("tenant")
            && capability.get("has_api_key").and_then(Value::as_bool) == Some(true)
            && capability
                .get("base_url")
                .and_then(Value::as_str)
                .map(|url| url.trim().trim_end_matches('/') == base_url.as_str())
                .unwrap_or(false)
    });
    let include_api_key = if state.is_some() {
        !(state_matches && strata_has_registration)
    } else {
        // First sync against a strata that already holds the same tenant registration keeps
        // its stored secret and omits `api_key`.
        !strata_has_registration
    };

    let mut object = Map::new();
    object.insert("base_url".to_owned(), Value::String(base_url.clone()));
    object.insert("dialect".to_owned(), Value::String(dialect.to_owned()));
    object.insert("model".to_owned(), Value::String(model.to_owned()));
    object.insert("regions".to_owned(), json!(["eu"]));
    object.insert("zdr".to_owned(), json!(true));
    if mapping.owner_service == StrataService::Rag && mapping.slot == "embed" {
        let dims = row
            .settings
            .as_ref()
            .and_then(|settings| settings.get("dimensions"))
            .and_then(Value::as_i64)
            .unwrap_or(1024);
        object.insert("dims".to_owned(), json!(dims));
    }
    if include_api_key {
        object.insert(SECRET_FIELD.to_owned(), json!(token));
    }
    Ok(BuiltSlot {
        entry: Some(Value::Object(object)),
        api_key_sent: include_api_key,
        cleared: false,
        token_fpr: Some(fingerprint),
        base_url: Some(base_url),
        dialect: Some(dialect.to_owned()),
        model: Some(model.to_owned()),
    })
}

fn kept_input(service: StrataService, capability: Option<&Value>) -> Value {
    let Some(capability) =
        capability.filter(|value| value.get("source").and_then(Value::as_str) == Some("tenant"))
    else {
        return Value::Null;
    };
    let fields: &[&str] = match service {
        StrataService::Rag => &[
            "base_url",
            "dialect",
            "model",
            "model_id",
            "dims",
            "regions",
            "zdr",
            "timeout_ms",
            "concurrency",
            "thinking",
            "temperature",
        ],
        StrataService::Ingest => &[
            "base_url",
            "dialect",
            "model",
            "model_id",
            "regions",
            "zdr",
            "timeout_ms",
            "concurrency",
        ],
    };
    let mut object = Map::new();
    for field in fields {
        if let Some(value) = capability.get(*field).filter(|value| !value.is_null()) {
            object.insert((*field).to_owned(), value.clone());
        }
    }
    Value::Object(object)
}

fn build_put_body(mapping: SlotMapping, current: &Value, entry: Option<&Value>) -> Value {
    let mut body = Map::new();
    for slot in slots_for(mapping.owner_service) {
        let value = if *slot == mapping.slot {
            entry.cloned().unwrap_or(Value::Null)
        } else {
            kept_input(mapping.owner_service, current.get(*slot))
        };
        body.insert((*slot).to_owned(), value);
    }
    Value::Object(body)
}

async fn read_source_token(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<Option<String>, SlotSyncError> {
    let name = catalogue::credential_name(service);
    match store::secret::open_named_tx(&mut *conn, tenant, &name).await {
        Ok(bytes) => {
            // Slot sync pushes a tenant BYO `api_key`, never a deployment minted licence envelope.
            let minted = is_minted_envelope(&bytes);
            decode_bearer(bytes, &name, false)
                .map(Some)
                .map_err(|detail| {
                    let service = service.to_owned();
                    if minted {
                        SlotSyncError::MintedToken { service, detail }
                    } else {
                        SlotSyncError::InvalidToken { service, detail }
                    }
                })
        }
        Err(store::secret::SecretError::NotFound) => Ok(None),
        Err(error) => Err(SlotSyncError::Secret {
            service: service.to_owned(),
            detail: error.to_string(),
        }),
    }
}

fn skipped_outcome(mapping: SlotMapping, reason: String) -> SlotSyncOutcome {
    SlotSyncOutcome {
        service: mapping.source_service.to_owned(),
        owner: mapping.owner_service.key(),
        slot: mapping.slot,
        cleared: false,
        api_key_sent: false,
        skipped: true,
        skip_reason: Some(reason),
    }
}

async fn sync_service_in_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
    actor: Option<Uuid>,
) -> Result<SlotSyncOutcome, SlotSyncError> {
    let mapping =
        mapping(service).ok_or_else(|| SlotSyncError::UnknownService(service.to_owned()))?;
    store::slot_sync::lock_owner_tx(&mut *conn, tenant, mapping.owner_service.key()).await?;

    let row = registry::read_row(&mut *conn, tenant, service).await?;
    // Classify before reading the token or calling strata: a destination strata cannot hold
    // (platform-internal, internal, non-public literal or resolved address) or a non-OpenAI chat
    // format is skipped without any providers GET/PUT and without failing the outbox row.
    if let Some(record) = row.as_ref()
        && let Some(reason) = slot_skip_reason(mapping, record).await
    {
        return Ok(skipped_outcome(mapping, reason));
    }
    let token = match read_source_token(&mut *conn, tenant, service).await {
        // The deployment mints this credential for its own calls to the gateway and refreshes it
        // on a schedule: there is no tenant key to push, and that is not a failure.
        Err(SlotSyncError::MintedToken { .. })
            if row.as_ref().is_some_and(is_platform_gateway_row) =>
        {
            return Ok(skipped_outcome(
                mapping,
                format!(
                    "minted_credential: the {service} token is minted by the deployment; strata \
                     needs the tenant's own token"
                ),
            ));
        }
        other => other?,
    };
    let state = store::slot_sync::read_state_tx(&mut *conn, tenant, service).await?;
    let dependency =
        resolve_strata_dependency(&mut *conn, tenant, mapping.owner_service, actor).await?;

    let built = match mapping.owner_service {
        StrataService::Rag => {
            let client = Strata::from_base(&dependency.base_url)
                .ok_or_else(|| SlotSyncError::InvalidBaseUrl {
                    service: mapping.owner_service.key(),
                    base_url: dependency.base_url.clone(),
                })?
                .with_actor(dependency.actor);
            let current = client
                .providers_get(&dependency.token, tenant)
                .await
                .map_err(|error| SlotSyncError::Strata(error.to_string()))?;
            let built = build_slot(
                mapping,
                row.as_ref(),
                token.as_deref(),
                state.as_ref(),
                current.get(mapping.slot),
            )?;
            let body = build_put_body(mapping, &current, built.entry.as_ref());
            client
                .providers_put(&dependency.token, tenant, &body)
                .await
                .map_err(|error| SlotSyncError::Strata(error.to_string()))?;
            built
        }
        StrataService::Ingest => {
            let client = Ingest::from_base(&dependency.base_url).ok_or_else(|| {
                SlotSyncError::InvalidBaseUrl {
                    service: mapping.owner_service.key(),
                    base_url: dependency.base_url.clone(),
                }
            })?;
            let current = client
                .providers_get(&dependency.token)
                .await
                .map_err(|error| SlotSyncError::Ingest(error.to_string()))?;
            let built = build_slot(
                mapping,
                row.as_ref(),
                token.as_deref(),
                state.as_ref(),
                current.get(mapping.slot),
            )?;
            let body = build_put_body(mapping, &current, built.entry.as_ref());
            client
                .providers_put(&dependency.token, &body)
                .await
                .map_err(|error| SlotSyncError::Ingest(error.to_string()))?;
            built
        }
    };

    if built.cleared {
        store::slot_sync::clear_state_tx(&mut *conn, tenant, service).await?;
    } else {
        store::slot_sync::write_state_tx(
            &mut *conn,
            tenant,
            service,
            built.token_fpr.as_deref(),
            built.base_url.as_deref(),
            built.dialect.as_deref(),
            built.model.as_deref(),
        )
        .await?;
    }
    Ok(SlotSyncOutcome {
        service: service.to_owned(),
        owner: mapping.owner_service.key(),
        slot: mapping.slot,
        cleared: built.cleared,
        api_key_sent: built.api_key_sent,
        skipped: false,
        skip_reason: None,
    })
}

/// Push one service's current registration to strata in a short scoped transaction.
pub async fn push_service(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    service: &str,
    actor: Option<Uuid>,
) -> Result<SlotSyncOutcome, SlotSyncError> {
    let mut tx = store::begin_scoped(pool, tenant).await?;
    let outcome = sync_service_in_tx(&mut tx, tenant, service, actor).await?;
    tx.commit().await?;
    Ok(outcome)
}

/// Re-enqueue the registrations whose latest push was skipped only because the estate gateway
/// was refused as `platform_internal_destination`. Nothing writes that reason any more, so a
/// service is enqueued once and its next outcome replaces the reason. Returns how many services
/// were enqueued.
pub async fn requeue_released_skips(
    pool: &sqlx::PgPool,
    tenant: TenantId,
) -> Result<usize, SlotSyncError> {
    let mut tx = store::begin_scoped(pool, tenant).await?;
    let services =
        store::slot_sync::requeue_skipped_tx(&mut tx, tenant, "platform_internal_destination")
            .await?;
    tx.commit().await?;
    Ok(services.len())
}

/// Drain every pending slot-sync outbox row for `tenant`.
///
/// Each pending row is processed in its own scoped transaction: success marks it `succeeded`
/// and records the last-pushed state; failure marks it `failed` with the typed error text and
/// continues to the next row. The row is claimed with `FOR UPDATE SKIP LOCKED` and each owner's
/// provider-set push takes a per-tenant owner advisory lock, so concurrent drainers (another
/// server replica, an operator call, or the periodic drainer) never duplicate a push or lose a
/// concurrent slot update.
pub async fn drain_pending(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    actor: Option<Uuid>,
) -> Result<SlotSyncBatch, SlotSyncError> {
    let mut batch = SlotSyncBatch::default();
    loop {
        let mut tx = store::begin_scoped(pool, tenant).await?;
        let Some(row) = store::slot_sync::next_pending_tx(&mut tx, tenant).await? else {
            let _ = tx.rollback().await;
            break;
        };
        match sync_service_in_tx(&mut tx, tenant, &row.service, actor).await {
            Ok(outcome) => {
                if outcome.skipped {
                    let reason = outcome.skip_reason.as_deref().unwrap_or("skipped");
                    store::slot_sync::mark_skipped_tx(&mut tx, tenant, row.id, reason).await?;
                } else {
                    store::slot_sync::mark_succeeded_tx(&mut tx, tenant, row.id).await?;
                }
                tx.commit().await?;
                batch.outcomes.push(outcome);
            }
            Err(error) => {
                // The stored row and the batch carry only the sanitised, length-capped text:
                // StrataError::Refused/Server embeds the raw upstream body and InvalidBaseUrl
                // embeds the URL, either of which can carry a bearer or userinfo.
                let message = sanitize_error_text(&error.to_string());
                store::slot_sync::mark_failed_tx(&mut tx, tenant, row.id, &message).await?;
                tx.commit().await?;
                batch.failed.push(SlotSyncFailure {
                    service: row.service,
                    error: message,
                });
            }
        }
    }
    Ok(batch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_mappings_are_exact() {
        for (service, owner, slot) in [
            ("embedding", StrataService::Rag, "embed"),
            ("reranker", StrataService::Rag, "rerank"),
            ("llm_medium", StrataService::Rag, "chat"),
            ("ocr", StrataService::Ingest, "ocr"),
            ("vlm", StrataService::Ingest, "vision"),
            ("asr", StrataService::Ingest, "transcribe"),
        ] {
            let found = mapping(service).expect(service);
            assert_eq!(found.owner_service, owner, "{service}");
            assert_eq!(found.slot, slot, "{service}");
        }
        assert!(mapping("tts").is_none());
        assert_eq!(SOURCE_SERVICES.len(), 6);
    }

    /// @verify=TSPG.1.4 — only https on the default port with exactly the gateway host qualifies.
    #[test]
    fn only_https_on_the_default_port_is_the_platform_gateway() {
        for (raw, expected) in [
            ("https://api.nonagentic.ai/embedding/v1", true),
            ("https://API.nonagentic.ai:443/ocr/v1", true),
            ("http://api.nonagentic.ai/embedding/v1", false),
            ("https://api.nonagentic.ai:8443/embedding/v1", false),
            ("https://api.nonagentic.ai./embedding/v1", false),
            ("https://user:pw@api.nonagentic.ai/embedding/v1", false),
            ("https://evil.api.nonagentic.ai/embedding/v1", false),
            ("https://api.nonagentic.ai.evil.example/v1", false),
            ("https://xapi.nonagentic.ai/embedding/v1", false),
        ] {
            let url = url::Url::parse(raw).expect(raw);
            assert_eq!(is_platform_gateway_url(&url), expected, "{raw}");
        }
    }

    #[test]
    fn dialects_follow_the_catalogue_formats() {
        assert_eq!(
            strata_dialect("embedding", Some("openai_embeddings")).unwrap(),
            "openai"
        );
        assert_eq!(
            strata_dialect("reranker", Some("cohere_rerank")).unwrap(),
            "cohere"
        );
        assert_eq!(
            strata_dialect("llm_medium", Some("openai_chat")).unwrap(),
            "openai"
        );
        // `inference_router` has no strata chat dialect: slot sync skips it before the dialect
        // lookup (conveyor#3533 P1) instead of mapping it to OpenAI.
        assert!(strata_dialect("llm_medium", Some("inference_router")).is_err());
        assert_eq!(
            strata_dialect("vlm", Some("openai_chat")).unwrap(),
            "openai"
        );
        assert_eq!(strata_dialect("ocr", Some("/v1/ocr")).unwrap(), "mistral");
        assert_eq!(
            strata_dialect("asr", Some("/v1/audio/transcriptions")).unwrap(),
            "openai"
        );
        assert!(strata_dialect("llm_medium", Some("anthropic_messages")).is_err());
    }

    #[test]
    fn the_put_body_keeps_other_tenant_registrations_without_api_key() {
        let mapping = mapping("embedding").unwrap();
        let current = json!({
            "embed": {"source": "unconfigured"},
            "rerank": {
                "source": "tenant", "base_url": "https://rerank.example/v1", "dialect": "cohere",
                "model": "rerank-v3", "regions": ["eu"], "zdr": true, "timeout_ms": 10000,
                "has_api_key": true, "updated_at": "t0"
            },
            "chat": {"source": "default", "dialect": "openai", "model": "local"}
        });
        let entry = json!({
            "base_url": "https://embed.example/v1", "dialect": "openai", "model": "m",
            "regions": ["eu"], "zdr": true, "dims": 1024
        });
        let body = build_put_body(mapping, &current, Some(&entry));
        assert_eq!(body["embed"], entry);
        assert_eq!(
            body["rerank"],
            json!({
                "base_url": "https://rerank.example/v1", "dialect": "cohere",
                "model": "rerank-v3", "regions": ["eu"], "zdr": true, "timeout_ms": 10000
            })
        );
        assert!(body["rerank"].get("api_key").is_none());
        assert_eq!(body["chat"], Value::Null);
    }

    #[test]
    fn clearing_sends_null_and_forgets_other_slots_that_are_not_tenant() {
        let mapping = mapping("ocr").unwrap();
        let current = json!({
            "ocr": {"source": "tenant", "base_url": "https://ocr.example/v1", "dialect": "mistral",
                    "model": "m", "regions": ["eu"], "zdr": true, "has_api_key": true},
            "vision": {"source": "unconfigured"},
            "transcribe": {"source": "tenant", "base_url": "https://asr.example/v1",
                           "dialect": "openai", "model": "w", "regions": ["eu"], "zdr": true,
                           "has_api_key": true}
        });
        let body = build_put_body(mapping, &current, None);
        assert_eq!(body["ocr"], Value::Null);
        assert_eq!(body["vision"], Value::Null);
        assert_eq!(body["transcribe"]["base_url"], "https://asr.example/v1");
        assert!(body["transcribe"].get("api_key").is_none());
    }

    #[test]
    fn the_fingerprint_is_stable_and_short() {
        let a = token_fingerprint("sk-secret");
        assert_eq!(a, token_fingerprint("sk-secret"));
        assert_ne!(a, token_fingerprint("sk-other"));
        assert_eq!(a.len(), 16);
    }

    #[test]
    fn the_sanitiser_strips_secrets_userinfo_and_caps_length() {
        let raw = "strata_rag failed: 500 {\"error\":\"Bearer sk-live-abc123\",\
                   \"url\":\"https://user:supersecret@strata.example/v1?api_key=tok-xyz\"}";
        let clean = sanitize_error_text(raw);
        assert!(!clean.contains("sk-live-abc123"), "{clean}");
        assert!(!clean.contains("supersecret"), "{clean}");
        assert!(!clean.contains("user:"), "{clean}");
        assert!(!clean.contains("tok-xyz"), "{clean}");
        assert!(!clean.contains("api_key=tok-xyz"), "{clean}");
        assert!(clean.contains("strata.example"), "{clean}");
        assert!(clean.contains("[redacted]"), "{clean}");

        let long = format!("failure {}", "x".repeat(2_000));
        let capped = sanitize_error_text(&long);
        assert_eq!(capped.chars().count(), ERROR_TEXT_MAX_CHARS);
        assert!(capped.ends_with('…'));

        assert_eq!(
            sanitize_error_text("the strata service is unavailable: 503"),
            "the strata service is unavailable: 503"
        );
    }
}
