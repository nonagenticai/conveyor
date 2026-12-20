#![forbid(unsafe_code)]
//! The service destination guard (conveyor#3209 P1; `destination-policy.json` is authority).
//!
//! This guard is deliberately separate from the webhook and source guards: it admits the
//! service-destination surface the tenant-services contract defines — HTTPS only; public unicast,
//! RFC1918, Tailscale CGNAT, IPv6 ULA, `*.internal` and `api.nonagentic.ai` — and refuses
//! loopback, link-local/metadata, the EC2 IPv6 metadata address, unspecified, multicast,
//! credentials in the URL and redirects. Refuse rules and URL checks run before allow rules, and
//! IPv4-mapped IPv6 addresses are evaluated as IPv4.
//!
//! The pure [`evaluate`] takes the initial resolution and an optional connect-time re-resolution
//! so the policy vectors (including DNS rebinding) are executable without a network. The
//! transport half lives in `probe.rs`, which resolves once, checks every address and pins the
//! request to checked addresses.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
#[cfg(any(test, debug_assertions))]
use std::sync::atomic::{AtomicBool, Ordering};

use url::Host as UrlHost;

const DESTINATION_POLICY_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/contracts/tenant-services/v1/destination-policy.json"
));

/// A policy refusal with the frozen reason code from `destination-policy.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The policy reason code (`loopback`, `link_local`, `dns_rebinding`, ...).
    pub reason_code: &'static str,
    /// Human-readable detail; never carries a credential.
    pub detail: String,
}

impl Refusal {
    /// Build a refusal from a frozen reason code.
    pub fn new(reason_code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            reason_code,
            detail: detail.into(),
        }
    }
}

/// The host of a parsed destination URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Host {
    /// A literal IPv4 or IPv6 address.
    Ip(IpAddr),
    /// A hostname, lower-cased.
    Domain(String),
}

/// A destination URL that passed the URL-level policy checks (scheme, userinfo, literal IP).
#[derive(Clone, Debug)]
pub struct CheckedUrl {
    /// The URL as supplied.
    pub raw: String,
    /// The parsed host.
    pub host: Host,
    /// The effective port (default 443 for https).
    pub port: u16,
}

fn refusal(reason_code: &'static str, detail: impl Into<String>) -> Refusal {
    Refusal::new(reason_code, detail)
}

/// Check one address against the refuse and allow rules.
///
/// Returns the allow reason code on success. Refuse rules run first; IPv4-mapped IPv6 is
/// evaluated as its IPv4 address.
pub fn check_ip(address: IpAddr) -> Result<&'static str, Refusal> {
    let address = match address {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => IpAddr::V6(v6),
        },
        other => other,
    };
    match address {
        IpAddr::V4(v4) => check_ipv4(v4),
        IpAddr::V6(v6) => check_ipv6(v6),
    }
}

fn check_ipv4(v4: Ipv4Addr) -> Result<&'static str, Refusal> {
    let octets = v4.octets();
    if octets[0] == 127 {
        return Err(refusal(
            "loopback",
            "address is 127.0.0.0/8, ::1 or an IPv4-mapped loopback",
        ));
    }
    if octets[0] == 169 && octets[1] == 254 {
        return Err(refusal(
            "link_local",
            "address is link-local (169.254.0.0/16 or fe80::/10), including 169.254.169.254",
        ));
    }
    if octets[0] == 0 {
        return Err(refusal("unspecified", "address is 0.0.0.0/8 or ::"));
    }
    if (224..=239).contains(&octets[0]) {
        return Err(refusal(
            "multicast",
            "address is IPv4 224.0.0.0/4 or IPv6 ff00::/8",
        ));
    }
    if octets[0] == 10
        || (octets[0] == 172 && (16..=31).contains(&octets[1]))
        || (octets[0] == 192 && octets[1] == 168)
    {
        return Ok("allowed_private_rfc1918");
    }
    if octets[0] == 100 && (64..=127).contains(&octets[1]) {
        return Ok("allowed_tailscale");
    }
    Ok("allowed_public_unicast")
}

fn check_ipv6(v6: Ipv6Addr) -> Result<&'static str, Refusal> {
    let segments = v6.segments();
    if v6.is_loopback() {
        return Err(refusal(
            "loopback",
            "address is 127.0.0.0/8, ::1 or an IPv4-mapped loopback",
        ));
    }
    if (segments[0] & 0xffc0) == 0xfe80 {
        return Err(refusal(
            "link_local",
            "address is link-local (169.254.0.0/16 or fe80::/10), including 169.254.169.254",
        ));
    }
    if v6 == Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254) {
        return Err(refusal("ipv6_metadata", "address is fd00:ec2::254"));
    }
    if v6.is_unspecified() {
        return Err(refusal("unspecified", "address is 0.0.0.0/8 or ::"));
    }
    if (segments[0] & 0xff00) == 0xff00 {
        return Err(refusal(
            "multicast",
            "address is IPv4 224.0.0.0/4 or IPv6 ff00::/8",
        ));
    }
    if (segments[0] & 0xfe00) == 0xfc00 {
        return Ok("allowed_ipv6_ula");
    }
    Ok("allowed_public_unicast")
}

/// Validate a destination URL's shape against the policy's URL-level rules.
///
/// HTTPS only, no credentials in the URL, a host is required, a literal IP is checked now, and
/// `localhost` / `*.localhost` are refused as loopback without a DNS lookup. A hostname's
/// addresses are resolved and checked by the caller before any socket is opened.
pub fn check_url(raw: &str) -> Result<CheckedUrl, Refusal> {
    if raw.trim().is_empty() || raw.trim() != raw || raw.chars().any(char::is_whitespace) {
        return Err(refusal(
            "invalid_url",
            "the destination must be an absolute URL with no whitespace",
        ));
    }
    let after_scheme = raw.split_once("://").map(|(_, rest)| rest).unwrap_or("");
    let authority = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    if authority.contains('@') {
        return Err(refusal(
            "credentials_in_url",
            "URL carries userinfo; credentials belong only in the write-only token field",
        ));
    }
    let parsed = url::Url::parse(raw)
        .map_err(|_| refusal("invalid_url", "the destination is not an absolute URL"))?;
    if parsed.scheme() != "https" {
        return Err(refusal("insecure_scheme", "URL scheme is not https"));
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(refusal(
            "invalid_url",
            "the destination base URL must not carry a query or fragment",
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(refusal(
            "credentials_in_url",
            "URL carries userinfo; credentials belong only in the write-only token field",
        ));
    }
    let host = match parsed.host() {
        Some(UrlHost::Ipv4(address)) => Host::Ip(IpAddr::V4(address)),
        Some(UrlHost::Ipv6(address)) => Host::Ip(IpAddr::V6(address)),
        Some(UrlHost::Domain(domain)) => {
            let lower = domain.to_ascii_lowercase();
            if lower.is_empty() {
                return Err(refusal("invalid_url", "the destination names no host"));
            }
            if lower == "localhost" || lower.ends_with(".localhost") {
                return Err(refusal(
                    "loopback",
                    "address is 127.0.0.0/8, ::1 or an IPv4-mapped loopback",
                ));
            }
            Host::Domain(lower)
        }
        None => return Err(refusal("invalid_url", "the destination names no host")),
    };
    if let Host::Ip(address) = &host {
        check_ip(*address)?;
    }
    let port = parsed.port_or_known_default().unwrap_or(443);
    Ok(CheckedUrl {
        raw: raw.to_owned(),
        host,
        port,
    })
}

/// Evaluate a destination against the policy for an initial resolution and an optional
/// connect-time re-resolution.
///
/// URL checks and address refuse rules run before any host allow reason. When both resolutions
/// are supplied and the connect-time address is refused, the verdict is `dns_rebinding` (the
/// initial address passed, so the change is the provider's DNS path).
pub fn evaluate(
    url: &str,
    initial: &[IpAddr],
    connect: Option<&[IpAddr]>,
) -> Result<&'static str, Refusal> {
    let checked = check_url(url)?;
    let mut initial_ips: Vec<IpAddr> = initial.to_vec();
    if initial_ips.is_empty()
        && let Host::Ip(address) = &checked.host
    {
        initial_ips.push(*address);
    }
    if initial_ips.is_empty() {
        return Err(refusal(
            "invalid_url",
            "the destination host was not resolved",
        ));
    }
    for address in &initial_ips {
        check_ip(*address)?;
    }
    if let Some(connect_ips) = connect {
        for address in connect_ips {
            if let Err(reason) = check_ip(*address) {
                return Err(refusal(
                    "dns_rebinding",
                    format!(
                        "address changed between resolution and connect and the connect address \
                         is refused ({})",
                        reason.reason_code
                    ),
                ));
            }
        }
    }
    if let Host::Domain(domain) = &checked.host {
        if domain == "api.nonagentic.ai" {
            return Ok("allowed_api_nonagentic");
        }
        if domain.ends_with(".internal") {
            return Ok("allowed_internal_suffix");
        }
    }
    let sample = initial_ips
        .first()
        .copied()
        .or_else(|| connect.and_then(|addresses| addresses.first().copied()))
        .ok_or_else(|| refusal("invalid_url", "the destination host has no address"))?;
    check_ip(sample)
}

/// The environment variable opening loopback for local test stubs.
///
/// Compiled in only for test / debug builds (`cfg(test)` or `debug_assertions`), so a released
/// binary cannot be made to bypass the strict loopback refusal by setting it.
#[cfg(any(test, debug_assertions))]
pub(crate) const LOOPBACK_HATCH_ENV: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";

#[cfg(any(test, debug_assertions))]
static TEST_LOOPBACK: AtomicBool = AtomicBool::new(false);

/// Open the loopback hatch for tests without an `unsafe` environment write.
#[cfg(any(test, debug_assertions))]
pub fn allow_loopback_for_tests() {
    TEST_LOOPBACK.store(true, Ordering::SeqCst);
}

/// Whether the test/local-build loopback hatch is open.
///
/// A release build (no `debug_assertions`) always answers `false`: the runtime environment cannot
/// open loopback there.
pub(crate) fn loopback_hatch_enabled() -> bool {
    #[cfg(any(test, debug_assertions))]
    {
        TEST_LOOPBACK.load(Ordering::SeqCst)
            || std::env::var(LOOPBACK_HATCH_ENV).is_ok_and(|value| value == "1")
    }
    #[cfg(not(any(test, debug_assertions)))]
    {
        false
    }
}

/// The policy's redirect rule: a 3xx answer is a refusal, never followed.
pub fn redirect_refusal(status: u16) -> Option<Refusal> {
    (300..400).contains(&status).then(|| {
        refusal(
            "redirect_not_allowed",
            "destination answered a 3xx; redirects are not followed",
        )
    })
}

/// The frozen destination policy document, parsed for tests and diagnostics.
pub fn policy_document() -> serde_json::Value {
    serde_json::from_str(DESTINATION_POLICY_JSON)
        .expect("the frozen destination policy JSON parses")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_ips(value: Option<&serde_json::Value>) -> Vec<IpAddr> {
        value
            .and_then(serde_json::Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(|raw| raw.parse::<IpAddr>().expect("a policy address"))
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn the_destination_policy_bytes_are_pinned() {
        assert_eq!(
            crate::spec::sha256_hex(DESTINATION_POLICY_JSON.as_bytes()),
            "bf1d9082552955492bfe56c9337a523827de2ac1bf3d7702491f6e7170f729b4"
        );
    }

    #[test]
    fn every_destination_policy_vector_matches() {
        let document = policy_document();
        let vectors = document["vectors"]
            .as_array()
            .expect("the policy carries vectors");
        assert!(!vectors.is_empty());
        for vector in vectors {
            let id = vector["id"].as_str().expect("vector id");
            let expected = vector["expected"].as_str().expect("vector expected");
            let reason = vector["reason_code"].as_str().expect("vector reason_code");
            let url = vector["url"].as_str().expect("vector url");
            if let Some(status) = vector
                .get("response_status")
                .and_then(serde_json::Value::as_u64)
            {
                let redirect = redirect_refusal(status as u16)
                    .unwrap_or_else(|| panic!("{id}: a {status} answer must be refused"));
                assert_eq!(redirect.reason_code, reason, "{id}");
                continue;
            }
            let initial = parse_ips(vector.get("resolved_addresses_initial"));
            let connect = vector
                .get("resolved_addresses_connect")
                .map(|_| parse_ips(vector.get("resolved_addresses_connect")));
            let result = evaluate(url, &initial, connect.as_deref());
            match expected {
                "allow" => match result {
                    Ok(got) => assert_eq!(got, reason, "{id}: {url} allowed for the wrong reason"),
                    Err(refused) => panic!("{id}: {url} must be allowed as {reason}: {refused:?}"),
                },
                "refuse" => match result {
                    Err(refused) => assert_eq!(
                        refused.reason_code, reason,
                        "{id}: {url} refused for the wrong reason: {refused:?}"
                    ),
                    Ok(got) => panic!("{id}: {url} must be refused as {reason}, got {got}"),
                },
                other => panic!("{id}: unknown expected verdict {other}"),
            }
        }
    }

    #[test]
    fn the_policy_document_pins_the_guard_rules() {
        let document = policy_document();
        assert_eq!(document["policy"]["scheme"], "https_only");
        assert_eq!(document["policy"]["credentials_in_url"], "refuse");
        assert_eq!(document["policy"]["redirects"], "refuse_never_follow");
        assert_eq!(
            document["policy"]["separate_from"],
            serde_json::json!(["webhook_guard", "source_guard"])
        );
    }

    #[test]
    fn loopback_and_metadata_are_refused_as_their_own_vectors() {
        assert_eq!(
            evaluate(
                "https://127.0.0.1/v1",
                &["127.0.0.1".parse().unwrap()],
                None
            )
            .unwrap_err()
            .reason_code,
            "loopback"
        );
        assert_eq!(
            evaluate(
                "https://rebind.example.com/v1",
                &["93.184.216.34".parse().unwrap()],
                Some(&["169.254.169.254".parse().unwrap()]),
            )
            .unwrap_err()
            .reason_code,
            "dns_rebinding"
        );
        assert_eq!(
            evaluate("https://[fd00:ec2::254]/v1", &[], None)
                .unwrap_err()
                .reason_code,
            "ipv6_metadata"
        );
    }
}
