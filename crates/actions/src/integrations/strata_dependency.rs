#![forbid(unsafe_code)]
//! The one uniform `strata_rag` / `strata_ingest` dependency rule (conveyor#3209 P2).
//!
//! Every conveyor call to either strata service resolves its destination and credential through
//! [`resolve_strata_dependency`]:
//!
//! * **URL** — the tenant's `tenant_service_endpoint` row `destination_url` when it is set,
//!   otherwise the deployment's standard-dependency environment variable
//!   (`CONVEYOR_EXTERNAL_STRATA_RAG_URL` / `CONVEYOR_EXTERNAL_STRATA_INGEST_URL`, with the
//!   established `CONVEYOR_STRATA_INGEST_URL` and `STRATA_*_URL` deployment aliases accepted after
//!   the catalogue's canonical name). The deployment variable is never a platform model fallback:
//!   strata is the standard dependency the contract names. Both the tenant row and the
//!   deployment fallback must satisfy the destination policy (HTTPS only; a plain-HTTP URL is
//!   refused `insecure_scheme`).
//! * **Token** — the tenant's sealed `<service>.token` secret when present (write-only, opened
//!   only for the call). When it is absent, only a deployment-URL destination may fall back to a
//!   cached short-lived licence bundle token minted through
//!   `conveyor_auth::licence::LicenceSyncClient::mint_bundle_token` for app `strata-rag` or
//!   `strata-ingest` with a 60-minute TTL. A tenant-chosen destination URL (the row's
//!   `destination_url`) never receives the deployment bundle token: with no tenant secret the
//!   resolution is a typed [`StrataDependencyError::TenantTokenMissing`]. A token-only override
//!   row pairs with the deployment URL and its tenant token.
//! * **Actor** — `X-Actor-Id` on `strata_rag` is the caller's non-nil subject uuid, else the
//!   deployment's `SERVICE_ACTOR_ID`; when neither exists the header is omitted.
//!
//! A mint/cache failure is a typed [`StrataDependencyError`], never a silent fallback to another
//! model or credential.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use chrono::{DateTime, Utc};
use conveyor_auth::LicenceSyncClient;
use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::service_endpoint::registry;
use crate::service_endpoint::service as catalogue;

/// The app id sent as `X-App-Id` on `strata_rag` calls.
pub const APP_ID: &str = "conveyor";
/// The deployment service actor used when the caller has no non-nil subject uuid.
pub const SERVICE_ACTOR_ENV: &str = "SERVICE_ACTOR_ID";
/// The lifetime of a minted licence bundle token: the licences mint caps bundle tokens at 60 min.
pub const BUNDLE_TOKEN_TTL_MINUTES: u32 = 60;
/// A cached minted token is reused only while more than this many seconds remain.
const CACHE_MIN_REMAINING_SECS: i64 = 60;

/// The two strata services.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StrataService {
    /// `strata_rag` (query, memory, retrieval).
    Rag,
    /// `strata_ingest` (document and source ingest).
    Ingest,
}

impl StrataService {
    /// The canonical catalogue key.
    pub fn key(self) -> &'static str {
        match self {
            StrataService::Rag => "strata_rag",
            StrataService::Ingest => "strata_ingest",
        }
    }

    /// The licences app key the bundle-token mint is metered against.
    pub fn app(self) -> &'static str {
        match self {
            StrataService::Rag => "strata-rag",
            StrataService::Ingest => "strata-ingest",
        }
    }

    /// The sealed tenant secret name (`<canonical>.token`).
    pub fn secret_name(self) -> String {
        catalogue::credential_name(self.key())
    }

    /// The canonical deployment environment variable (the catalogue's `env_var`).
    pub fn canonical_env(self) -> &'static str {
        match self {
            StrataService::Rag => "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
            StrataService::Ingest => "CONVEYOR_EXTERNAL_STRATA_INGEST_URL",
        }
    }

    /// Deployment environment variables accepted for the standard dependency, canonical first.
    pub fn env_vars(self) -> &'static [&'static str] {
        catalogue::strata_env_vars(self.key())
    }
}

/// Where the resolved destination URL came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UrlOrigin {
    /// The tenant's `tenant_service_endpoint` row.
    TenantRow,
    /// A deployment environment variable.
    Environment(&'static str),
}

/// Where the resolved bearer token came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenOrigin {
    /// The tenant's sealed `<service>.token` secret.
    TenantSecret,
    /// A cached minted licence bundle token.
    MintedBundleToken,
    /// The sealed secret a tool binding's `credential_alias` names.
    BoundAlias,
}

/// Where one strata call goes, and whether a minted licence envelope may go there.
pub(crate) struct StrataDestination {
    /// The base URL (no trailing slash).
    pub(crate) base_url: String,
    /// Where the URL came from.
    pub(crate) url_origin: UrlOrigin,
    /// Whether the URL is the deployment's standard dependency.
    pub(crate) accepts_minted_envelope: bool,
}

/// One resolved strata dependency. `Debug` redacts the token.
#[derive(Clone)]
pub struct StrataDependency {
    /// Which strata service.
    pub service: StrataService,
    /// The base URL (no trailing slash).
    pub base_url: String,
    /// The bearer token; never printed by `Debug`.
    pub token: String,
    /// Where the URL came from.
    pub url_origin: UrlOrigin,
    /// Where the token came from.
    pub token_origin: TokenOrigin,
    /// The `X-Actor-Id` value for `strata_rag`, when one resolved.
    pub actor: Option<Uuid>,
}

impl std::fmt::Debug for StrataDependency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StrataDependency")
            .field("service", &self.service)
            .field("base_url", &self.base_url)
            .field("token", &"<redacted>")
            .field("url_origin", &self.url_origin)
            .field("token_origin", &self.token_origin)
            .field("actor", &self.actor)
            .finish()
    }
}

/// Why a strata dependency could not be resolved.
#[derive(Debug, thiserror::Error)]
pub enum StrataDependencyError {
    /// No tenant row and no deployment URL configured (or a malformed one).
    #[error(
        "the {service} endpoint is not configured ({env} is unset or malformed; no tenant \
         override row exists)"
    )]
    Unconfigured {
        /// The canonical service key.
        service: &'static str,
        /// The canonical deployment environment variable.
        env: &'static str,
    },
    /// A configured URL is malformed.
    #[error("the {service} destination from the {origin} is malformed: {detail}")]
    InvalidDestination {
        /// The canonical service key.
        service: &'static str,
        /// `tenant row` or the environment variable name.
        origin: String,
        /// What was wrong.
        detail: String,
    },
    /// A tenant secret exists but is not a legal bearer token.
    #[error("the tenant {service} credential ({secret}) is not a legal bearer token: {detail}")]
    InvalidTenantToken {
        /// The canonical service key.
        service: &'static str,
        /// The sealed secret name (`<service>.token`).
        secret: String,
        /// What was wrong.
        detail: String,
    },
    /// No tenant secret exists and no bundle token could be minted because the mint is not
    /// configured.
    #[error(
        "this tenant has no {secret} secret and no licence bundle token is available: {detail}"
    )]
    TenantTokenMissing {
        /// The canonical service key.
        service: &'static str,
        /// The sealed secret name (`<service>.token`).
        secret: String,
        /// What was wrong.
        detail: String,
    },
    /// The licence bundle-token mint failed or returned an unusable token.
    #[error("the {service} licence bundle token mint failed (app {app}): {detail}")]
    MintFailed {
        /// The canonical service key.
        service: &'static str,
        /// The licences app key.
        app: &'static str,
        /// What failed; never carries a token.
        detail: String,
    },
    /// The database read failed.
    #[error("reading the {service} dependency failed: {detail}")]
    Database {
        /// The canonical service key.
        service: &'static str,
        /// The database error.
        detail: String,
    },
}

/// Resolve the non-nil subject uuid, else the configured deployment service actor.
pub fn resolve_actor(subject: Option<Uuid>) -> Option<Uuid> {
    if let Some(id) = subject.filter(|id| !id.is_nil()) {
        return Some(id);
    }
    std::env::var(SERVICE_ACTOR_ENV)
        .ok()
        .and_then(|raw| Uuid::parse_str(raw.trim()).ok())
        .filter(|id| !id.is_nil())
}

/// Decode a sealed token: a raw bearer or a minted JSON envelope (`{"token": "..."}`).
/// Returns the trimmed legal bearer, or a human-readable reason (never the value).
///
/// A `source:"licences"` minted envelope is accepted only when `allow_minted_envelope` is
/// true (the resolved destination is the deployment standard-dependency URL); any other
/// destination requires a raw tenant bearer.
pub fn decode_bearer(
    bytes: Vec<u8>,
    label: &str,
    allow_minted_envelope: bool,
) -> Result<String, String> {
    let raw = String::from_utf8(bytes).map_err(|_| format!("{label} is not UTF-8"))?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("{label} is empty"));
    }
    let candidate = if trimmed.starts_with('{') {
        let document = serde_json::from_str::<serde_json::Value>(trimmed)
            .map_err(|_| format!("{label} is not a valid JSON envelope"))?;
        let source = document.get("source").and_then(serde_json::Value::as_str);
        if source == Some("licences") && !allow_minted_envelope {
            return Err(format!(
                "{label} is a minted licence envelope; it is valid only for the deployment \
                 standard-dependency URL, and a tenant-chosen destination requires a raw tenant \
                 bearer"
            ));
        }
        document
            .get("token")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| format!("{label} envelope carries no token"))?
            .to_owned()
    } else {
        trimmed.to_owned()
    };
    if candidate.is_empty() || !candidate.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(format!(
            "{label} must be printable ASCII with no whitespace"
        ));
    }
    Ok(candidate)
}

/// Resolve one strata service's destination, credential and actor for `tenant`.
///
/// `subject` is the caller's subject uuid when the invocation has one; a non-nil value wins over
/// the configured `SERVICE_ACTOR_ID`. The URL is resolved first because it decides whom a
/// credential may be sent to: a tenant-chosen destination (`UrlOrigin::TenantRow`) may only carry
/// that tenant's sealed `<service>.token` and is refused with `TenantTokenMissing` when absent —
/// the deployment's minted bundle token is NEVER sent to a tenant-chosen host. Only the
/// deployment's own standard-dependency URL (`UrlOrigin::Environment`) may fall back to the minted
/// bundle token. A token-only override row therefore pairs with the deployment URL and its tenant
/// token wins over the mint.
pub async fn resolve_strata_dependency(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: StrataService,
    subject: Option<Uuid>,
) -> Result<StrataDependency, StrataDependencyError> {
    let StrataDestination {
        base_url,
        url_origin,
        accepts_minted_envelope,
    } = resolve_strata_destination(&mut *conn, tenant, service).await?;
    let allow_mint = matches!(&url_origin, UrlOrigin::Environment(_));
    let (token, token_origin) = resolve_token(
        &mut *conn,
        tenant,
        service,
        allow_mint,
        accepts_minted_envelope,
    )
    .await?;
    Ok(StrataDependency {
        service,
        base_url,
        token,
        url_origin,
        token_origin,
        actor: resolve_actor(subject),
    })
}

/// Resolve one strata service's destination alone, for a caller that brings its own credential.
pub(crate) async fn resolve_strata_destination(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: StrataService,
) -> Result<StrataDestination, StrataDependencyError> {
    let (base_url, url_origin) = resolve_base_url(&mut *conn, tenant, service).await?;
    let accepts_minted_envelope = matches!(&url_origin, UrlOrigin::Environment(_))
        || crate::service_endpoint::service::is_deployment_standard_destination(
            service.key(),
            &base_url,
        );
    Ok(StrataDestination {
        base_url,
        url_origin,
        accepts_minted_envelope,
    })
}

async fn resolve_token(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: StrataService,
    allow_mint: bool,
    allow_minted_envelope: bool,
) -> Result<(String, TokenOrigin), StrataDependencyError> {
    let secret = service.secret_name();
    match conveyor_store::secret::open_named_tx(&mut *conn, tenant, &secret).await {
        Ok(bytes) => {
            let token = decode_bearer(bytes, &secret, allow_minted_envelope).map_err(|detail| {
                StrataDependencyError::InvalidTenantToken {
                    service: service.key(),
                    secret: secret.clone(),
                    detail,
                }
            })?;
            Ok((token, TokenOrigin::TenantSecret))
        }
        Err(conveyor_store::secret::SecretError::NotFound) if !allow_mint => {
            Err(StrataDependencyError::TenantTokenMissing {
                service: service.key(),
                secret,
                detail: "the tenant destination override requires this tenant's own sealed \
                         credential; the deployment licence bundle token is never sent to a \
                         tenant-chosen host"
                    .to_owned(),
            })
        }
        Err(conveyor_store::secret::SecretError::NotFound) => {
            let token = mint_cached(tenant, service).await.map_err(|detail| {
                if detail.starts_with("missing:") {
                    StrataDependencyError::TenantTokenMissing {
                        service: service.key(),
                        secret: secret.clone(),
                        detail: detail.trim_start_matches("missing:").to_owned(),
                    }
                } else {
                    StrataDependencyError::MintFailed {
                        service: service.key(),
                        app: service.app(),
                        detail,
                    }
                }
            })?;
            Ok((token, TokenOrigin::MintedBundleToken))
        }
        Err(error) => Err(StrataDependencyError::Database {
            service: service.key(),
            detail: error.to_string(),
        }),
    }
}

async fn resolve_base_url(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: StrataService,
) -> Result<(String, UrlOrigin), StrataDependencyError> {
    let record = registry::read_row(&mut *conn, tenant, service.key())
        .await
        .map_err(|error| StrataDependencyError::Database {
            service: service.key(),
            detail: error.to_string(),
        })?;
    let tenant_url = record
        .and_then(|row| row.destination_url)
        .map(|url| url.trim().to_owned())
        .filter(|url| !url.is_empty());
    let (candidate, origin) = match tenant_url {
        Some(url) => (url, UrlOrigin::TenantRow),
        None => {
            let found = service.env_vars().iter().find_map(|name| {
                std::env::var(*name)
                    .ok()
                    .map(|value| value.trim().to_owned())
                    .filter(|value| !value.is_empty())
                    .map(|value| (value, *name))
            });
            match found {
                Some((value, name)) => (value, UrlOrigin::Environment(name)),
                None => {
                    return Err(StrataDependencyError::Unconfigured {
                        service: service.key(),
                        env: service.canonical_env(),
                    });
                }
            }
        }
    };
    validate_base_url(service, &candidate, &origin)?;
    Ok((candidate.trim_end_matches('/').to_owned(), origin))
}

fn validate_base_url(
    service: StrataService,
    raw: &str,
    origin: &UrlOrigin,
) -> Result<(), StrataDependencyError> {
    let invalid = |detail: String| StrataDependencyError::InvalidDestination {
        service: service.key(),
        origin: match origin {
            UrlOrigin::TenantRow => "tenant row".to_owned(),
            UrlOrigin::Environment(name) => (*name).to_owned(),
        },
        detail,
    };
    let parsed = url::Url::parse(raw).map_err(|error| invalid(format!("invalid_url: {error}")))?;
    if parsed.host_str().is_none() {
        return Err(invalid("invalid_url: the URL names no host".to_owned()));
    }
    // The destination policy applies to every destination, including the deployment
    // standard-dependency URL: HTTPS only (no plain-HTTP exemption). The test-only loopback
    // hatch admits a plain-HTTP loopback stub compiled into debug/test builds only.
    if crate::service_endpoint::destination::loopback_hatch_enabled() && is_loopback_host(&parsed) {
        return Ok(());
    }
    crate::service_endpoint::destination::check_url(raw)
        .map_err(|refusal| invalid(format!("{}: {}", refusal.reason_code, refusal.detail)))?;
    Ok(())
}

/// Whether `parsed` names a loopback host (127.0.0.0/8, ::1, or localhost).
fn is_loopback_host(parsed: &url::Url) -> bool {
    match parsed.host() {
        Some(url::Host::Ipv4(v4)) => v4.is_loopback(),
        Some(url::Host::Ipv6(v6)) => v6.is_loopback(),
        Some(url::Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        None => false,
    }
}

/// One cached minted token.
#[derive(Clone, Debug)]
struct CachedMintedToken {
    token: String,
    expires_at: DateTime<Utc>,
}

fn cache() -> &'static Mutex<HashMap<String, CachedMintedToken>> {
    static CACHE: OnceLock<Mutex<HashMap<String, CachedMintedToken>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Clear the in-process minted-token cache (tests that swap the licences service).
#[doc(hidden)]
pub fn clear_minted_token_cache() {
    cache()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clear();
}

fn cache_key(tenant: TenantId, service: StrataService) -> String {
    format!("{}:{}", tenant.as_uuid(), service.app())
}

fn cached_token(tenant: TenantId, service: StrataService) -> Option<String> {
    let key = cache_key(tenant, service);
    let guard = cache()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let entry = guard.get(&key)?;
    if (entry.expires_at - Utc::now()).num_seconds() > CACHE_MIN_REMAINING_SECS {
        Some(entry.token.clone())
    } else {
        None
    }
}

fn cache_token(tenant: TenantId, service: StrataService, token: String, expires_at: DateTime<Utc>) {
    let key = cache_key(tenant, service);
    let mut guard = cache()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    guard.insert(key, CachedMintedToken { token, expires_at });
}

/// Return a cached minted bundle token or mint one now.
///
/// The `Err` string is either `missing:<detail>` (no mint is configured, which callers surface as
/// a missing tenant credential) or a mint failure detail (a typed dependency outage).
async fn mint_cached(tenant: TenantId, service: StrataService) -> Result<String, String> {
    if let Some(token) = cached_token(tenant, service) {
        return Ok(token);
    }
    let base = std::env::var("LICENCES_BASE_URL")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let Some(base) = base else {
        return Err(
            "missing:LICENCES_BASE_URL is not configured, so no licence bundle token can be minted"
                .to_owned(),
        );
    };
    let client = licence_client(&base)?;
    let minted = client
        .mint_bundle_token(tenant, service.app(), BUNDLE_TOKEN_TTL_MINUTES)
        .await
        .map_err(|error| format!("the licences bundle-token mint failed: {error}"))?;
    let token = minted.token.trim().to_owned();
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err("the licences mint returned an unusable token".to_owned());
    }
    let expires_at = DateTime::parse_from_rfc3339(minted.expires_at.trim())
        .map(|at| at.with_timezone(&Utc))
        .map_err(|error| format!("the licences mint returned an unreadable expires_at: {error}"))?;
    cache_token(tenant, service, token.clone(), expires_at);
    Ok(token)
}

fn licence_client(base: &str) -> Result<LicenceSyncClient, String> {
    let id = std::env::var("BUNDLE_MINTER_CLIENT_ID")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let secret = std::env::var("BUNDLE_MINTER_CLIENT_SECRET")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let token_url = std::env::var("SERVICE_TOKEN_URL")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    match (id, secret, token_url) {
        (None, None, None) => LicenceSyncClient::new(base)
            .map_err(|error| format!("building the licences client failed: {error}")),
        (Some(id), Some(secret), Some(token_url)) => {
            let credentials = conveyor_auth::ClientCredentials::new(&token_url, &id, &secret)
                .map_err(|error| format!("bundle minter credentials are unusable: {error}"))?;
            LicenceSyncClient::with_credentials(base, credentials)
                .map_err(|error| format!("building the licences client failed: {error}"))
        }
        _ => Err("bundle minter credential is incomplete \
                  (BUNDLE_MINTER_CLIENT_ID, BUNDLE_MINTER_CLIENT_SECRET and SERVICE_TOKEN_URL \
                  must be set together)"
            .to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_service_names_its_key_app_secret_and_environment() {
        assert_eq!(StrataService::Rag.key(), "strata_rag");
        assert_eq!(StrataService::Rag.app(), "strata-rag");
        assert_eq!(StrataService::Rag.secret_name(), "strata_rag.token");
        assert_eq!(
            StrataService::Rag.env_vars()[0],
            "CONVEYOR_EXTERNAL_STRATA_RAG_URL"
        );
        assert_eq!(StrataService::Ingest.key(), "strata_ingest");
        assert_eq!(StrataService::Ingest.app(), "strata-ingest");
        assert_eq!(StrataService::Ingest.secret_name(), "strata_ingest.token");
        assert_eq!(
            StrataService::Ingest.env_vars()[0],
            "CONVEYOR_EXTERNAL_STRATA_INGEST_URL"
        );
    }

    #[test]
    fn a_bearer_is_raw_or_minted_envelope_and_never_whitespace() {
        assert_eq!(
            decode_bearer(b"  tok-1 \n".to_vec(), "strata_rag.token", false).expect("raw"),
            "tok-1"
        );
        assert_eq!(
            decode_bearer(
                br#"{"token":"minted-1","expires_at":"2030-01-01T00:00:00Z"}"#.to_vec(),
                "strata_rag.token",
                false
            )
            .expect("envelope without source"),
            "minted-1"
        );
        // A `source:"licences"` envelope is refused for a non-deployment destination and
        // accepted for the deployment standard-dependency URL.
        let minted =
            br#"{"token":"minted-1","expires_at":"2030-01-01T00:00:00Z","source":"licences"}"#
                .to_vec();
        assert!(decode_bearer(minted.clone(), "strata_rag.token", false).is_err());
        assert_eq!(
            decode_bearer(minted, "strata_rag.token", true).expect("minted deployment envelope"),
            "minted-1"
        );
        assert!(decode_bearer(b"tok with space".to_vec(), "strata_rag.token", false).is_err());
        assert!(decode_bearer(b"   ".to_vec(), "strata_rag.token", false).is_err());
    }

    #[test]
    fn a_non_nil_subject_wins_over_a_service_actor() {
        let subject = Uuid::from_u128(7);
        assert_eq!(resolve_actor(Some(subject)), Some(subject));
        assert_ne!(resolve_actor(Some(Uuid::nil())), Some(Uuid::nil()));
    }
}
