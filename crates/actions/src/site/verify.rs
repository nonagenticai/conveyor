#![forbid(unsafe_code)]
//! `site.verify` — fetch a live site URL and assert the markers a published page must carry.
//!
//! `site.publish` renders every page with stable markers (`conveyor-plan-sha`, `conveyor-site`,
//! route and locale, and one `<section data-kind=…>` per section). This action is the read side:
//! it fetches the live URL, requires a 2xx response and refuses with `markers_missing` when any
//! marker is absent from the served document. A missing marker is a failure, never a pass.
//! The destination obeys the estate egress policy (loopback, link-local/metadata, unspecified
//! and multicast addresses are refused before the socket, and a connect-time resolver repeats
//! the check); redirects are not followed and the body is capped at 4 MiB.

use std::net::{IpAddr, Ipv6Addr};
use std::sync::Arc;
use std::time::Duration;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};

/// The per-request timeout; a hung site must not hold a job.
const TIMEOUT_SECS: u64 = 20;
/// The largest response body verification reads; a marker check needs the page, not a stream.
const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;
/// The sentinel a refused address carries out of the resolver.
const REFUSAL: &str = "a destination may not target";
/// The test-only escape hatch for the loopback stub; a deployed process never sets it.
const LOOPBACK_ENV: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// `site.verify` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiteVerifyIn {
    /// The live URL to fetch. Only `http://` and `https://` URLs are accepted.
    pub url: String,
    /// Literal markers the served document must contain (at least one, none empty).
    pub markers: Vec<String>,
}

/// One marker's result.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct MarkerCheckOut {
    /// The literal marker checked.
    pub marker: String,
    /// Whether the served document contained it.
    pub present: bool,
}

/// `site.verify` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct SiteVerifyOut {
    /// The URL fetched.
    pub url: String,
    /// The HTTP status the live URL answered.
    pub status: u16,
    /// `true` when the response was 2xx and every marker was present.
    pub verified: bool,
    /// Every marker and whether the served document carried it.
    pub markers: Vec<MarkerCheckOut>,
}

fn valid_url(url: &str) -> bool {
    if url.is_empty() || url.trim() != url {
        return false;
    }
    if url.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        return false;
    }
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    rest.is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'))
}

/// Parse and validate the URL shape, refusing credentials in the URL or a missing host.
fn parse_url(url: &str) -> Result<reqwest::Url, ActionError> {
    if !valid_url(url) {
        return Err(invalid(
            "url",
            "invalid_url",
            "the url is an http:// or https:// URL without whitespace",
        ));
    }
    let parsed = reqwest::Url::parse(url).map_err(|_| {
        invalid(
            "url",
            "invalid_url",
            "the url is an http:// or https:// URL without whitespace",
        )
    })?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(invalid(
            "url",
            "invalid_url",
            "the url is an http:// or https:// URL without whitespace",
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(invalid(
            "url",
            "invalid_url",
            "the url must not carry credentials",
        ));
    }
    let host = parsed.host_str().unwrap_or_default();
    if host.is_empty() {
        return Err(invalid("url", "invalid_url", "the url names no host"));
    }
    Ok(parsed)
}

/// Why an address may not be targeted, or `None` when it is allowed.
///
/// Same policy as the webhook and service-endpoint transports: loopback, unspecified, multicast,
/// link-local (including the cloud-metadata `169.254.169.254`) and the EC2 IPv6 metadata
/// address are refused. A deployed process never sets the loopback test hatch.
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

/// The test-only opening of loopback, mirroring the service-endpoint probe.
fn loopback_allowed() -> bool {
    std::env::var(LOOPBACK_ENV).is_ok_and(|value| value == "1")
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

/// Pre-flight: a literal address is checked as written; a name is resolved and every address is
/// checked before a socket is opened.
async fn check_destination(parsed: &reqwest::Url) -> Result<(), ActionError> {
    let host = parsed
        .host_str()
        .unwrap_or_default()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_owned();
    let port = parsed.port_or_known_default().unwrap_or(0);
    let refused = |reason: &str| {
        invalid(
            "url",
            "url_not_allowed",
            format!("the live URL targets a {reason} address"),
        )
    };
    match host.parse::<IpAddr>() {
        Ok(address) => {
            if let Some(reason) = address_refusal(address) {
                return Err(refused(reason));
            }
        }
        Err(_) => {
            let resolved = tokio::net::lookup_host((host.as_str(), port))
                .await
                .map_err(|error| {
                    ActionError::new(
                        502,
                        "site_unavailable",
                        format!("the live URL host could not be resolved: {error}"),
                    )
                })?;
            let mut any = false;
            for address in resolved {
                any = true;
                if let Some(reason) = address_refusal(address.ip()) {
                    return Err(refused(reason));
                }
            }
            if !any {
                return Err(ActionError::new(
                    502,
                    "site_unavailable",
                    "the live URL host resolved to no address",
                ));
            }
        }
    }
    Ok(())
}

fn validate_markers(markers: &[String]) -> Result<(), ActionError> {
    if markers.is_empty() {
        return Err(invalid(
            "markers",
            "required",
            "at least one marker is required",
        ));
    }
    for (index, marker) in markers.iter().enumerate() {
        if marker.is_empty() {
            return Err(invalid(
                &format!("markers[{index}]"),
                "invalid_marker",
                "a marker must not be empty",
            ));
        }
    }
    Ok(())
}

/// The markers absent from `body`, in the order they were given.
pub(crate) fn missing_markers(body: &[u8], markers: &[String]) -> Vec<String> {
    let text = String::from_utf8_lossy(body);
    markers
        .iter()
        .filter(|marker| !text.contains(marker.as_str()))
        .cloned()
        .collect()
}

async fn fetch(url: &reqwest::Url) -> Result<(u16, Vec<u8>), ActionError> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(TIMEOUT_SECS))
        // A redirect would move the fetch to a target the caller never named.
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(Arc::new(GuardedResolver))
        .build()
        .map_err(|error| {
            tracing::error!(%error, "site.verify: build the live client");
            ActionError::internal()
        })?;
    let mut response = client.get(url.clone()).send().await.map_err(|error| {
        if error.to_string().contains(REFUSAL) {
            ActionError::new(
                422,
                "url_not_allowed",
                format!("the live URL address was refused at connect: {error}"),
            )
        } else {
            ActionError::new(
                502,
                "site_unavailable",
                format!("the live URL could not be fetched: {error}"),
            )
        }
    })?;
    let status = response.status();
    if !status.is_success() {
        let detail = if status.is_redirection() {
            format!(
                "the live URL answered {}; a redirect is not followed",
                status.as_u16()
            )
        } else {
            format!("the live URL answered {}", status.as_u16())
        };
        return Err(ActionError::new(502, "site_unavailable", detail));
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| {
        ActionError::new(
            502,
            "site_unavailable",
            format!("the live response could not be read: {error}"),
        )
    })? {
        if body.len() + chunk.len() > MAX_BODY_BYTES {
            return Err(ActionError::new(
                502,
                "site_response_too_large",
                format!("the live response exceeds {MAX_BODY_BYTES} bytes"),
            ));
        }
        body.extend_from_slice(&chunk);
    }
    Ok((status.as_u16(), body))
}

/// Fetch a live URL and assert every marker is present.
#[crate::action(
    name = "site.verify",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn site_verify(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: SiteVerifyIn,
) -> Result<HandlerOutput<SiteVerifyOut>, ActionError> {
    let parsed = parse_url(&input.url)?;
    validate_markers(&input.markers)?;
    check_destination(&parsed).await?;

    let (status, body) = fetch(&parsed).await?;
    let missing = missing_markers(&body, &input.markers);
    if !missing.is_empty() {
        return Err(ActionError::new(
            422,
            "markers_missing",
            format!(
                "{} of {} marker(s) missing at {}: {}",
                missing.len(),
                input.markers.len(),
                input.url,
                missing.join(", ")
            ),
        ));
    }
    let checks = input
        .markers
        .iter()
        .map(|marker| MarkerCheckOut {
            marker: marker.clone(),
            present: true,
        })
        .collect();
    Ok(HandlerOutput::ok(SiteVerifyOut {
        url: input.url,
        status,
        verified: true,
        markers: checks,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::site::plan::{LocaleRowIn, PageIn, SectionIn, SitePlanIn};

    #[test]
    fn only_http_urls_without_whitespace_are_accepted() {
        assert!(valid_url("https://example.test/en/index.html"));
        assert!(valid_url("http://127.0.0.1:8080/"));
        assert!(!valid_url(""));
        assert!(!valid_url("ftp://example.test/"));
        assert!(!valid_url("https://example.test/a b"));
        assert!(!valid_url(" https://example.test/"));
        assert!(!valid_url("https:///path"));
        let credentials = parse_url("https://user:pass@example.test/").expect_err("no userinfo");
        assert_eq!(credentials.errors[0].code, "invalid_url");
        parse_url("https://example.test/en/index.html").expect("a plain https URL");
    }

    #[test]
    fn forbidden_addresses_are_refused() {
        for address in [
            "127.0.0.1",
            "169.254.169.254",
            "0.0.0.0",
            "224.0.0.1",
            "::1",
            "fd00:ec2::254",
            "::ffff:127.0.0.1",
        ] {
            assert!(
                address_refusal(address.parse().expect("ip")).is_some(),
                "{address} must be refused"
            );
        }
        for address in ["10.1.2.3", "172.16.5.9", "203.0.113.5", "fd00::1"] {
            assert_eq!(
                address_refusal(address.parse().expect("ip")),
                None,
                "{address} stays allowed"
            );
        }
    }

    #[tokio::test]
    async fn a_loopback_or_metadata_destination_is_refused_at_preflight() {
        for url in [
            "http://127.0.0.1:8080/en/index.html",
            "http://169.254.169.254/latest/meta-data/",
            "http://[::1]/",
            "http://0.0.0.0/",
            "http://[fd00:ec2::254]/",
        ] {
            let parsed = parse_url(url).expect("syntax");
            let error = check_destination(&parsed)
                .await
                .expect_err("a forbidden destination is refused");
            assert_eq!(error.status, 422, "{url}");
            assert_eq!(error.errors[0].code, "url_not_allowed", "{url}");
        }
        let allowed = parse_url("https://10.1.2.3/page").expect("syntax");
        check_destination(&allowed).await.expect("a public address");
    }

    #[test]
    fn an_empty_marker_list_or_marker_is_refused() {
        let empty_list = validate_markers(&[]).expect_err("no markers");
        assert_eq!(empty_list.code, "action-invalid-input");
        assert_eq!(empty_list.errors[0].code, "required");
        let empty_marker = validate_markers(&["ok".to_owned(), String::new()])
            .expect_err("an empty marker is always present");
        assert_eq!(empty_marker.errors[0].field, "markers[1]");
        assert_eq!(empty_marker.errors[0].code, "invalid_marker");
        validate_markers(&["ok".to_owned()]).expect("a non-empty marker");
    }

    #[test]
    fn missing_markers_names_only_the_absent_ones() {
        let body = b"<meta name=\"conveyor-plan-sha\" content=\"abc\"><section data-kind=\"hero\">";
        let markers = vec![
            "conveyor-plan-sha".to_owned(),
            "data-kind=\"hero\"".to_owned(),
            "data-kind=\"faq\"".to_owned(),
        ];
        assert_eq!(
            missing_markers(body, &markers),
            vec!["data-kind=\"faq\"".to_owned()]
        );
    }

    #[test]
    fn the_rendered_publish_markers_satisfy_the_matcher() {
        let snapshot = SitePlanIn {
            site: "care-bus".to_owned(),
            pages: vec![PageIn {
                path: "/".to_owned(),
                sections: vec![SectionIn {
                    kind: "hero".to_owned(),
                    props: Default::default(),
                }],
                locales: vec![LocaleRowIn {
                    locale: "en".to_owned(),
                    title: "Home".to_owned(),
                }],
            }],
        };
        let planned = crate::site::plan::plan(&snapshot).expect("plan");
        let rendered = crate::site::publish::render_plan(&snapshot, &planned).expect("render");
        let markers = vec![
            format!("content=\"{}\"", planned.plan_sha),
            "conveyor-site".to_owned(),
            "data-kind=\"hero\"".to_owned(),
        ];
        assert!(missing_markers(&rendered[0].bytes, &markers).is_empty());
        let absent = vec!["data-kind=\"faq\"".to_owned()];
        assert_eq!(missing_markers(&rendered[0].bytes, &absent), absent);
    }
}
