#![forbid(unsafe_code)]
//! Exact-host gating for the model-attribution headers (`X-Tenant-Id`, `X-Actor-Id`,
//! `X-Project-Id`) — conveyor#3769 P5/P7/P10.
//!
//! The inference-router books a cost event's tenant, actor and project from those headers. They
//! must reach the estate inference-router and **nothing else**: a tenant's BYO model endpoint
//! (including one registered with the `inference_router` api format) is a third-party host and
//! receives none of them.
//!
//! The gate is an exact match against the operator-configured internal router URL
//! (`CONVEYOR_INTERNAL_INFERENCE_ROUTER_URL`): plain `http`, an in-cluster Service host
//! (`*.svc.cluster.local`), no credentials, query or fragment, and at most one trailing root
//! dot stripped. There is no suffix, subdomain or first-label heuristic.
//!
//! The helper is pure: it reads the process environment for the configured URL and compares
//! parsed URLs. Tests that need a loopback stub open the debug-only loopback hatch
//! (`CONVEYOR_PROBE_ALLOW_LOOPBACK=1`), the same hatch the destination guard uses.

use conveyor_domain::TenantId;
use uuid::Uuid;

use crate::invoke::{ACTOR_HEADER, PROJECT_HEADER, TENANT_HEADER};

/// The operator-configured in-cluster inference-router base URL.
pub const INTERNAL_ROUTER_URL_ENV: &str = "CONVEYOR_INTERNAL_INFERENCE_ROUTER_URL";

/// One parsed destination with the host normalised (lower-case, at most one trailing dot
/// stripped) so the comparison is exact.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Destination {
    scheme: String,
    host: String,
    port: u16,
    path: String,
}

/// Lower-case a host and strip at most ONE trailing root dot; a double trailing dot is left in
/// place so it never equals a normalised estate host.
fn normalise_host(raw: &str) -> String {
    let mut host = raw.trim().to_ascii_lowercase();
    if host.ends_with('.') && !host.ends_with("..") {
        host.pop();
    }
    host
}

/// Parse a URL into the comparison form. Returns `None` for a malformed URL, credentials, a
/// query or a fragment, a non-http scheme or a double-dot/empty-label host.
fn parse_destination(raw: &str) -> Option<Destination> {
    let parsed = url::Url::parse(raw.trim()).ok()?;
    if parsed.scheme() != "http" {
        return None;
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return None;
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return None;
    }
    let host = normalise_host(parsed.host_str()?);
    if host.is_empty() || host.contains("..") || host.starts_with('.') || host.ends_with('.') {
        return None;
    }
    let port = parsed.port_or_known_default()?;
    let path = parsed.path().trim_end_matches('/').to_owned();
    Some(Destination {
        scheme: parsed.scheme().to_owned(),
        host,
        port,
        path,
    })
}

/// Whether `host` is a loopback test host admitted by the debug-only hatch (never in release).
fn test_host_allowed(host: &str) -> bool {
    #[cfg(any(test, debug_assertions))]
    {
        crate::service_endpoint::destination::loopback_hatch_enabled()
            && matches!(host, "127.0.0.1" | "localhost" | "::1" | "[::1]")
    }
    #[cfg(not(any(test, debug_assertions)))]
    {
        let _ = host;
        false
    }
}

/// Whether `host` is a one-or-more-label in-cluster Service hostname (`*.svc.cluster.local`).
fn is_cluster_service_host(host: &str) -> bool {
    let Some(prefix) = host.strip_suffix(".svc.cluster.local") else {
        return false;
    };
    !prefix.is_empty()
        && prefix.split('.').all(|label| {
            !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// Validate the configured internal router URL. The error names the variable; it never echoes
/// a secret (the URL is configuration, not a credential, and carries none by rule).
pub fn validate_internal_router_url(raw: &str) -> Result<String, String> {
    let parsed = url::Url::parse(raw.trim())
        .map_err(|_| format!("{INTERNAL_ROUTER_URL_ENV} must be an absolute http URL"))?;
    if parsed.scheme() != "http" {
        return Err(format!(
            "{INTERNAL_ROUTER_URL_ENV} must be an http URL (the in-cluster Service is plain HTTP; \
             the public gateway is https)"
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(format!(
            "{INTERNAL_ROUTER_URL_ENV} must not carry credentials"
        ));
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(format!(
            "{INTERNAL_ROUTER_URL_ENV} must not carry a query or a fragment"
        ));
    }
    let raw_host = parsed
        .host_str()
        .ok_or_else(|| format!("{INTERNAL_ROUTER_URL_ENV} must name a host"))?;
    let host = normalise_host(raw_host);
    if host.is_empty() || host.contains("..") || host.starts_with('.') || host.ends_with('.') {
        return Err(format!(
            "{INTERNAL_ROUTER_URL_ENV} must name a valid in-cluster Service host"
        ));
    }
    if !is_cluster_service_host(&host) && !test_host_allowed(&host) {
        return Err(format!(
            "{INTERNAL_ROUTER_URL_ENV} must name an in-cluster Service (*.svc.cluster.local) \
             so attribution headers never leave the mesh"
        ));
    }
    let path = parsed.path().trim_end_matches('/').to_owned();
    let mut normalised = parsed;
    normalised.set_path(&path);
    if normalised.host_str().is_some_and(|h| h != host) {
        normalised
            .set_host(Some(&host))
            .map_err(|_| format!("{INTERNAL_ROUTER_URL_ENV} has an invalid host"))?;
    }
    Ok(normalised.to_string())
}

/// The configured internal router URL, validated; `Ok(None)` when unset.
pub fn internal_inference_router_url() -> Result<Option<String>, String> {
    match std::env::var(INTERNAL_ROUTER_URL_ENV)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
    {
        None => Ok(None),
        Some(raw) => validate_internal_router_url(&raw).map(Some),
    }
}

/// Whether `destination` is the exact configured estate inference-router endpoint.
///
/// Exact scheme/host/effective-port match against the validated internal router URL, and a
/// path on the router API or its `/inference-router` route — never a suffix, subdomain or
/// first-label match.
pub fn estate_router_destination(destination: &str) -> bool {
    let Ok(Some(internal)) = internal_inference_router_url() else {
        return false;
    };
    is_estate_router_destination(destination, &internal)
}

/// [`estate_router_destination`] against a caller-supplied validated internal URL.
pub fn is_estate_router_destination(destination: &str, internal_url: &str) -> bool {
    let (Some(dest), Some(internal)) = (
        parse_destination(destination),
        parse_destination(internal_url),
    ) else {
        return false;
    };
    if dest.scheme != internal.scheme || dest.host != internal.host || dest.port != internal.port {
        return false;
    }
    // The allowed paths beneath the configured base: the router's own `/api/...` endpoints and
    // the `/inference-router` gateway route. A wrong path receives no attribution.
    let base = internal.path.as_str();
    let relative = if base.is_empty() {
        dest.path.as_str()
    } else if dest.path == base {
        return true;
    } else if let Some(rest) = dest.path.strip_prefix(base) {
        if !rest.starts_with('/') {
            return false;
        }
        rest
    } else {
        return false;
    };
    relative == "/inference-router"
        || relative.starts_with("/inference-router/")
        || relative == "/api"
        || relative.starts_with("/api/")
}

/// Whether a stored destination is an estate inference-router entry point that should be
/// called at the operator's internal URL (conveyor#3769 P5/P10). A tenant-chosen BYO host is
/// never one.
pub fn is_estate_router_entry(destination: &str) -> bool {
    let Ok(Some(internal)) = internal_inference_router_url() else {
        return false;
    };
    if is_estate_router_destination(destination, &internal) {
        return true;
    }
    let Ok(url) = url::Url::parse(destination.trim()) else {
        return false;
    };
    let host = normalise_host(url.host_str().unwrap_or(""));
    if host == "inference-router.internal" {
        return true;
    }
    host == "api.nonagentic.ai"
        && (url.path() == "/inference-router" || url.path().starts_with("/inference-router/"))
}

/// The base URL an `inference_router`-format destination should call: the operator's internal
/// router URL when configured and the stored destination is an estate router entry point.
pub fn internal_router_base(destination: &str, api_format: &str) -> Option<String> {
    if api_format != "inference_router" {
        return None;
    }
    let internal = internal_inference_router_url().ok().flatten()?;
    (is_estate_router_destination(destination, &internal) || is_estate_router_entry(destination))
        .then_some(internal)
}

/// The model-attribution headers for one destination.
///
/// Returns `X-Tenant-Id`, `X-Actor-Id` (when an actor is known) and `X-Project-Id` only when
/// `destination` is the exact estate inference-router host; every other destination (a BYO
/// `service_endpoint`, a third-party model provider) receives none of them.
pub fn attribution_headers(
    destination: &str,
    tenant: TenantId,
    actor: Option<Uuid>,
    project: Uuid,
) -> Vec<(&'static str, String)> {
    if !estate_router_destination(destination) {
        return Vec::new();
    }
    let mut headers = vec![(TENANT_HEADER, tenant.to_string())];
    if let Some(actor) = actor.filter(|id| !id.is_nil()) {
        headers.push((ACTOR_HEADER, actor.to_string()));
    }
    headers.push((PROJECT_HEADER, project.to_string()));
    headers
}

/// The client for the operator-configured internal inference-router: operator config, not
/// tenant input, so no destination policy applies — but redirects are still refused and ambient
/// proxies are ignored.
pub fn internal_router_client(
    timeout: Option<std::time::Duration>,
) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none());
    if let Some(timeout) = timeout {
        builder = builder.timeout(timeout);
    }
    builder.build().map_err(|error| error.to_string())
}

/// The internal-router probe URL: the configured internal origin's `/health` path, never the
/// `/api/health` path (the estate router serves health at its origin) — conveyor#3769 P10.2.
pub fn internal_health_url(internal: &str) -> Option<String> {
    let mut url = url::Url::parse(internal.trim()).ok()?;
    url.set_path("/health");
    url.set_query(None);
    url.set_fragment(None);
    Some(url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_normalisation_strips_at_most_one_trailing_dot() {
        assert_eq!(
            normalise_host("Router.Svc.Cluster.Local."),
            "router.svc.cluster.local"
        );
        assert_eq!(
            normalise_host("router.svc.cluster.local.."),
            "router.svc.cluster.local.."
        );
        assert_eq!(normalise_host("router"), "router");
    }

    #[test]
    fn the_internal_url_validation_is_strict() {
        assert!(
            validate_internal_router_url("https://router.router.svc.cluster.local:8150").is_err()
        );
        assert!(
            validate_internal_router_url("http://inference-router.conveyor.svc.cluster.local:8150")
                .is_ok()
        );
        assert!(
            validate_internal_router_url("http://api.example.com/inference-router").is_err(),
            "a public host is refused"
        );
        assert!(
            validate_internal_router_url("http://user:pass@router.router.svc.cluster.local:8150")
                .is_err()
        );
        assert!(
            validate_internal_router_url("http://router.router.svc.cluster.local:8150?x=1")
                .is_err()
        );
        assert!(validate_internal_router_url("http://router..svc.cluster.local").is_err());
    }

    #[test]
    fn the_estate_path_gate_is_exact() {
        let internal = "http://inference-router.conveyor.svc.cluster.local:8150/inference-router";
        assert!(is_estate_router_destination(
            "http://inference-router.conveyor.svc.cluster.local:8150/inference-router/api/chat/completions",
            internal
        ));
        // A wrong path on the exact host gets nothing.
        assert!(!is_estate_router_destination(
            "http://inference-router.conveyor.svc.cluster.local:8150/admin",
            internal
        ));
        // A spoofed host, a suffix, a subdomain and a double dot get nothing.
        for spoof in [
            "http://evil.inference-router.conveyor.svc.cluster.local:8150/inference-router/api/chat/completions",
            "http://inference-router.conveyor.svc.cluster.local.evil.example:8150/inference-router/api/chat/completions",
            "http://inference-router..conveyor.svc.cluster.local:8150/inference-router/api/chat/completions",
            "http://inference-router.conveyor.svc.cluster.local:8151/inference-router/api/chat/completions",
        ] {
            assert!(!is_estate_router_destination(spoof, internal), "{spoof}");
        }
    }
}
