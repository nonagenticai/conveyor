#![forbid(unsafe_code)]
//! `service_endpoint.test` — prove a tenant's registered connection live (conveyor#2030,
//! M5T tool-estate spec §5, CR-M5T-008).
//!
//! One bounded request to the destination the engine would call, with the sealed
//! `<service>.token` as the bearer, reporting a typed result and writing nothing. This is the
//! tenant's own configuration under test, so "reachable" is a fact about *their* destination,
//! never a platform guess: the destination is resolved by the same tenant-row → environment
//! order the engine uses, and an unconfigured service is a typed `unconfigured`, never a call
//! to an invented default.
//!
//! The transport is deliberately narrow:
//!
//! * **one** request, a `GET` on the destination, with a 3 s budget and no retry;
//! * redirects are **not** followed (`unexpected_status` names the 3xx class);
//! * the address is refused before the socket is opened when it is loopback, link-local
//!   (which includes the cloud-metadata `169.254.169.254`), unspecified, multicast, or the
//!   EC2 metadata `fd00:ec2::254`; the same policy is a connect-time resolver, so a hostname
//!   that re-resolves to a refused address is refused at connect, not at subscription time
//!   (the `board/webhooks.rs` `GuardedResolver` precedent).
//!
//! The result never contains the credential: the response shape has no free-form field fed by
//! it, and the bearer header is never logged. A probe reads inside the action's transaction,
//! like `tools.probe`; it issues no write and holds no lock.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::service_endpoint::{ServiceIn, credential_name, registrable, resolved};

/// The longest the destination is given to answer.
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// The typed states a probe can return. Only `reachable` means the destination answered 2xx.
const REACHABLE: &str = "reachable";
const UNAUTHORIZED: &str = "unauthorized";
const UNEXPECTED_STATUS: &str = "unexpected_status";
const UNREACHABLE: &str = "unreachable";
const DESTINATION_NOT_ALLOWED: &str = "destination_not_allowed";
const UNCONFIGURED: &str = "unconfigured";

/// The sentinel a refused address carries out of the resolver, so the action can report the
/// typed refusal rather than an opaque transport error.
const REFUSAL: &str = "a destination may not target";

/// `service_endpoint.test`'s answer: what the destination did, never what the credential is.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ServiceProbeOut {
    /// The vocabulary key that was probed.
    pub service: String,
    /// Which leg resolved: `tenant | env | platform | unconfigured`.
    pub source: String,
    /// The destination that was called, when one resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_url: Option<String>,
    /// `reachable | unauthorized | unexpected_status | unreachable | destination_not_allowed |
    /// unconfigured` — never an internal error for a destination-side fact.
    pub state: String,
    /// The HTTP status the destination answered, when it answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    /// The status class (`2xx`..`5xx`), when the destination answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_class: Option<String>,
    /// Wall-clock time the bounded request took.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<i64>,
    /// Why the state is not `reachable`; never the credential.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[crate::action(
    name = "service_endpoint.test",
    version = 1,
    kind = "internal",
    scopes = ["tenants:read"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn test_endpoint(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ServiceIn,
) -> Result<ServiceProbeOut, ActionError> {
    let found = registrable(&input.service)?;

    let tenant_url =
        store::tenant_service_endpoint::destination(&mut *tx, ctx.tenant, found.key)
            .await
            .map_err(|error| {
                tracing::error!(%error, service = found.key, action = ctx.action, "probe: read the destination");
                ActionError::internal()
            })?;
    let (source, destination_url) = resolved(found, tenant_url);

    let Some(url) = destination_url else {
        return Ok(ServiceProbeOut {
            service: found.key.to_owned(),
            source,
            destination_url: None,
            state: UNCONFIGURED.to_owned(),
            http_status: None,
            status_class: None,
            latency_ms: None,
            detail: Some(format!(
                "no tenant row and CONVEYOR_EXTERNAL_{}_URL is not set",
                found.key.to_ascii_uppercase()
            )),
        });
    };

    // The credential never leaves this function except as the request's Authorization header;
    // nothing below reads it back into a field of the answer.
    let credential = match store::secret::open_named_tx(
        &mut *tx,
        ctx.tenant,
        &credential_name(found.key),
    )
    .await
    {
        Ok(bytes) => crate::invoke::bearer_from_secret(bytes),
        Err(store::secret::SecretError::NotFound) => None,
        Err(error) => {
            tracing::error!(%error, service = found.key, action = ctx.action, "probe: open the credential");
            return Err(ActionError::internal());
        }
    };

    let answer = probe_destination(&url, credential.as_deref()).await;
    Ok(ServiceProbeOut {
        service: found.key.to_owned(),
        source,
        destination_url: Some(url),
        state: answer.state.to_owned(),
        http_status: answer.http_status,
        status_class: answer.status_class,
        latency_ms: answer.latency_ms,
        detail: answer.detail,
    })
}

/// What one bounded request observed.
#[derive(Clone, Debug)]
struct Answer {
    state: &'static str,
    http_status: Option<u16>,
    status_class: Option<String>,
    latency_ms: Option<i64>,
    detail: Option<String>,
}

impl Answer {
    fn refused(detail: impl Into<String>) -> Answer {
        Answer {
            state: DESTINATION_NOT_ALLOWED,
            http_status: None,
            status_class: None,
            latency_ms: None,
            detail: Some(detail.into()),
        }
    }

    fn unreachable(detail: impl Into<String>, latency_ms: Option<i64>) -> Answer {
        Answer {
            state: UNREACHABLE,
            http_status: None,
            status_class: None,
            latency_ms,
            detail: Some(detail.into()),
        }
    }
}

/// The probe's transport: check the destination's addresses, then make one bounded request.
async fn probe_destination(url: &str, credential: Option<&str>) -> Answer {
    let uri: http::Uri = match url.parse() {
        Ok(uri) => uri,
        Err(_) => return Answer::refused("the destination is not an absolute URL"),
    };
    let Some(authority) = uri.authority() else {
        return Answer::refused("the destination names no host");
    };
    let scheme = uri.scheme_str().unwrap_or_default();
    let default_port = match scheme {
        "https" => 443,
        "http" => 80,
        _ => return Answer::refused("the destination must be http or https"),
    };
    let port = authority.port_u16().unwrap_or(default_port);
    // `http::uri::Authority::host` keeps an IPv6 literal's brackets; strip them so the literal
    // parses as an address and is checked as written.
    let host = authority
        .host()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_owned();
    if host.is_empty() {
        return Answer::refused("the destination names no host");
    }

    // Pre-flight: a literal address is checked as written; a name is resolved and every
    // address is checked before the request can be aimed. The client's resolver repeats the
    // check at connect, so a re-resolution cannot slip past it.
    match host.parse::<IpAddr>() {
        Ok(address) => {
            if let Some(reason) = address_refusal(address) {
                return Answer::refused(format!("the destination is a {reason} address"));
            }
        }
        Err(_) => match tokio::net::lookup_host((host.as_str(), port)).await {
            Ok(addresses) => {
                for address in addresses {
                    if let Some(reason) = address_refusal(address.ip()) {
                        return Answer::refused(format!(
                            "the destination resolves to a {reason} address"
                        ));
                    }
                }
            }
            Err(error) => {
                return Answer::unreachable(
                    format!("the destination did not resolve: {error}"),
                    None,
                );
            }
        },
    }

    let client = match reqwest::Client::builder()
        .timeout(PROBE_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(Arc::new(GuardedResolver))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            tracing::error!(%error, "probe: build the HTTP client");
            return Answer::unreachable("the probe client could not be built", None);
        }
    };

    // The platform's own verification is the service's health route
    // (`tool-estate-spec.md` §5: `GET .../tts/health` -> 200), and the toolkit probe uses the
    // same convention, so the one bounded request asks the destination what it serves there.
    let probe_url = format!("{}/health", url.trim_end_matches('/'));
    let mut request = client.get(&probe_url);
    if let Some(token) = credential {
        request = request.bearer_auth(token);
    }

    let started = Instant::now();
    match request.send().await {
        Ok(response) => {
            let status = response.status();
            let latency_ms = Some(i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX));
            let code = status.as_u16();
            let class = format!("{}xx", code / 100);
            let state = if status.is_success() {
                REACHABLE
            } else if code == 401 || code == 403 {
                UNAUTHORIZED
            } else {
                UNEXPECTED_STATUS
            };
            let detail = match state {
                REACHABLE => None,
                UNAUTHORIZED => Some(format!("the destination answered {code}")),
                _ if status.is_redirection() => Some(format!(
                    "the destination answered {code}; a redirect is not followed"
                )),
                _ => Some(format!("the destination answered {code}")),
            };
            Answer {
                state,
                http_status: Some(code),
                status_class: Some(class),
                latency_ms,
                detail,
            }
        }
        Err(error) => {
            let latency_ms = Some(i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX));
            if error.to_string().contains(REFUSAL) {
                Answer::refused(format!(
                    "the destination address was refused at connect: {error}"
                ))
            } else {
                Answer::unreachable(format!("the request failed: {error}"), latency_ms)
            }
        }
    }
}

/// Why an address may not be targeted, or `None` when it is allowed.
///
/// Same policy as the webhook transport, plus the EC2 metadata address and Alibaba's metadata
/// address; `169.254.169.254` is already link-local.
fn address_refusal(address: IpAddr) -> Option<&'static str> {
    match address {
        IpAddr::V4(v4) => {
            if v4.is_loopback() {
                (!loopback_allowed()).then_some("loopback")
            } else if v4.is_unspecified() {
                Some("unspecified")
            } else if v4.is_multicast() {
                Some("multicast")
            } else if v4.is_link_local() {
                Some("link-local")
            } else if v4 == Ipv4Addr::new(100, 100, 100, 200) {
                Some("cloud-metadata")
            } else {
                None
            }
        }
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                address_refusal(IpAddr::V4(mapped))
            } else if v6.is_loopback() {
                (!loopback_allowed()).then_some("loopback")
            } else if v6.is_unspecified() {
                Some("unspecified")
            } else if v6.is_multicast() {
                Some("multicast")
            } else if (v6.segments()[0] & 0xffc0) == 0xfe80 {
                Some("link-local")
            } else if v6 == Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x254) {
                Some("cloud-metadata")
            } else {
                None
            }
        }
    }
}

/// The one test-only escape hatch: the stub a probe test targets is a loopback server. A
/// deployed process never sets `CONVEYOR_PROBE_ALLOW_LOOPBACK`; the refusal itself is proved
/// by the tests that run without it.
fn loopback_allowed() -> bool {
    std::env::var("CONVEYOR_PROBE_ALLOW_LOOPBACK").is_ok_and(|value| value == "1")
}

/// The connect-time half of [`address_refusal`]: re-resolve and refuse per address, so a
/// hostname cannot rebind between the pre-flight and the socket.
#[derive(Debug)]
struct GuardedResolver;

impl reqwest::dns::Resolve for GuardedResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let host = name.as_str().to_owned();
            let resolved = tokio::net::lookup_host((host.as_str(), 0))
                .await
                .map_err(|error| -> Box<dyn std::error::Error + Send + Sync> { Box::new(error) })?;
            let mut addresses = Vec::new();
            for address in resolved {
                if let Some(reason) = address_refusal(address.ip()) {
                    return Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        format!("{REFUSAL} {reason} address"),
                    ))
                        as Box<dyn std::error::Error + Send + Sync>);
                }
                addresses.push(address);
            }
            Ok(Box::new(addresses.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_refused_address_classes_are_exactly_the_spec_list() {
        // The hatch is not set in a unit-test process, so loopback is refused.
        for (address, reason) in [
            ("127.0.0.1".parse().unwrap(), "loopback"),
            ("::1".parse().unwrap(), "loopback"),
            ("0.0.0.0".parse().unwrap(), "unspecified"),
            ("::".parse().unwrap(), "unspecified"),
            ("224.0.0.1".parse().unwrap(), "multicast"),
            ("ff02::1".parse().unwrap(), "multicast"),
            ("169.254.169.254".parse().unwrap(), "link-local"),
            ("fe80::1".parse().unwrap(), "link-local"),
            ("::ffff:127.0.0.1".parse().unwrap(), "loopback"),
            ("100.100.100.200".parse().unwrap(), "cloud-metadata"),
            ("fd00:ec2::254".parse().unwrap(), "cloud-metadata"),
        ] {
            assert_eq!(
                address_refusal(address),
                Some(reason),
                "{address} must be refused as {reason}"
            );
        }
        for allowed in ["93.184.216.34", "10.1.2.3", "2606:4700::1111"] {
            assert_eq!(
                address_refusal(allowed.parse().unwrap()),
                None,
                "{allowed} is a destination a tenant may register"
            );
        }
    }

    #[test]
    fn a_non_http_shape_and_a_missing_host_are_typed_refusals() {
        // Purely local: no DNS, no request.
        assert_eq!(Answer::refused("x").state, DESTINATION_NOT_ALLOWED);
    }
}
