#![forbid(unsafe_code)]
//! `analyse.environment` — the pure half of the demo-package environment probe (#2747).
//!
//! No clock, no network, no credential: the action in `conveyor-actions` owns the HTTP calls, the
//! sealed-secret reads and the document storage. This module holds the arithmetic and the
//! rendering rules that must be identical on every machine:
//!
//! * booking/queue window derivation and slot/queue evaluation;
//! * deterministic ids and content hashes are computed by the action (`sha2` lives there, not in
//!   this pure crate), so the rendering functions here return stable text for the same inputs;
//! * confirmation-link extraction and redaction, recipient-pattern matching;
//! * the secret/private-reference scan that runs before any document is stored;
//! * the environment descriptor JSON, accounts and prerequisites Markdown and the appended
//!   setup-log entry.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use chrono::{DateTime, Duration, SecondsFormat, Utc};
use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use url::Url;

/// The per-check states the probe reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CheckState {
    /// The check observed what the expectation asked for.
    Ok,
    /// The expected resource does not exist.
    Missing,
    /// The resource exists but does not match the expectation.
    Mismatch,
    /// The probe was refused (auth, transport, or a blocked dependency).
    Blocked,
    /// A credential or configuration the check needs is not configured.
    Unconfigured,
    /// The awaited real-world event (a confirmation email) has not happened yet.
    Pending,
}

impl CheckState {
    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Missing => "missing",
            Self::Mismatch => "mismatch",
            Self::Blocked => "blocked",
            Self::Unconfigured => "unconfigured",
            Self::Pending => "pending",
        }
    }

    /// Whether the state counts as a failure for the overall readiness verdict.
    pub fn is_failure(self) -> bool {
        matches!(
            self,
            Self::Missing | Self::Mismatch | Self::Blocked | Self::Unconfigured
        )
    }
}

impl std::fmt::Display for CheckState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// An action the probe lists but never performs: creating/confirming a booking or changing the
/// dispatch setting is the owner's gated act, not the probe's write.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OwnerAction {
    /// Deterministic id (`action-<key>`).
    pub id: String,
    /// The short vocabulary key (`create_booking`, `confirm_booking`, `set_dispatch`, ...).
    pub key: String,
    /// What the owner is asked to do.
    pub description: String,
    /// Always `true` — the action is gated on a human owner.
    pub gated: bool,
    /// Always `false` — the probe issued no such write.
    pub performed: bool,
}

impl OwnerAction {
    /// Build one gated, unperformed owner action.
    pub fn new(key: &str, description: impl Into<String>) -> Self {
        Self {
            id: format!("action-{key}"),
            key: key.to_owned(),
            description: description.into(),
            gated: true,
            performed: false,
        }
    }
}

/// The group window configuration the probe derives from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WindowConfig {
    /// Slot length in minutes.
    pub slot_minutes: u32,
    /// Minimum notice before a slot may be booked, in minutes.
    pub booking_notice_minutes: u32,
    /// How far ahead a slot may be booked, in days.
    pub horizon_days: u32,
    /// The instant the queue first becomes visible, RFC3339.
    pub queue_visible_from: String,
    /// Requests allowed per hour, when configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_hour: Option<u32>,
    /// Bookings allowed per email address, when configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_email_cap: Option<u32>,
    /// Whether a booking must be confirmed through the confirmation email.
    #[serde(default)]
    pub requires_confirmation: bool,
}

/// Why a window timestamp could not be evaluated.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum WindowError {
    /// A required timestamp is not valid RFC3339.
    #[error("{field} is not an RFC3339 timestamp")]
    InvalidTimestamp {
        /// The input field that failed to parse.
        field: &'static str,
    },
}

impl WindowError {
    /// The input field that failed to parse.
    pub fn field(&self) -> &'static str {
        match self {
            Self::InvalidTimestamp { field } => field,
        }
    }
}

/// The full window derivation: arithmetic, verdicts and owner-gated actions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WindowEvaluation {
    /// Derived slot length.
    pub slot_minutes: u32,
    /// Derived booking notice.
    pub booking_notice_minutes: u32,
    /// Derived booking horizon.
    pub horizon_days: u32,
    /// Derived queue-visible-from instant (canonical UTC).
    pub queue_visible_from: String,
    /// Derived hourly request cap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_hour: Option<u32>,
    /// Derived per-email booking cap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_email_cap: Option<u32>,
    /// Whether confirmation is required before the booking is held.
    pub requires_confirmation: bool,
    /// The confirmation requirement in words.
    pub confirmation_requirement: String,
    /// Now + booking notice.
    pub earliest_bookable: String,
    /// Now + horizon.
    pub latest_bookable: String,
    /// Start of the queue window.
    pub queue_window_start: String,
    /// End of the queue window.
    pub queue_window_end: String,
    /// The candidate slot evaluated.
    pub candidate_slot: String,
    /// `inside_booking_window | before_booking_notice | beyond_horizon`.
    pub slot_verdict: String,
    /// Whether the candidate slot is bookable.
    pub slot_ready: bool,
    /// `inside_window | before_window | after_window`.
    pub queue_verdict: String,
    /// The instant the queue readiness was evaluated at.
    pub evaluated_at: String,
    /// `ready | not_ready | closed`.
    pub readiness: String,
    /// The arithmetic behind every derived value and verdict.
    pub arithmetic: Vec<String>,
    /// Owner-gated actions; none was performed.
    pub owner_actions: Vec<OwnerAction>,
}

/// Canonicalise an RFC3339 instant to UTC seconds (`2026-12-15T08:00:00Z`).
pub fn canonical_rfc3339(raw: &str) -> Option<String> {
    DateTime::parse_from_rfc3339(raw.trim()).ok().map(|value| {
        value
            .with_timezone(&Utc)
            .to_rfc3339_opts(SecondsFormat::Secs, true)
    })
}

fn parse_time(field: &'static str, raw: &str) -> Result<DateTime<Utc>, WindowError> {
    DateTime::parse_from_rfc3339(raw.trim())
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| WindowError::InvalidTimestamp { field })
}

fn format_time(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// The owner-gated actions the booking/queue window evaluation lists without performing any.
pub fn window_owner_actions() -> Vec<OwnerAction> {
    vec![
        OwnerAction::new(
            "create_booking",
            "Create the demo booking in the product (owner-gated)",
        ),
        OwnerAction::new(
            "confirm_booking",
            "Confirm the booking through the confirmation email (owner-gated)",
        ),
        OwnerAction::new(
            "set_dispatch",
            "Set the demo dispatch setting (owner-gated)",
        ),
    ]
}

/// Derive the windows and evaluate a candidate slot and the current instant against them.
///
/// The arithmetic is reported verbatim so the readiness plan can be audited: the earliest
/// bookable instant is `now + booking_notice`, the latest is `now + horizon`, the queue window is
/// `[queue_visible_from .. queue_visible_from + horizon]` (so an evaluated instant can fall
/// before it, inside it or after it), and the candidate slot must sit inside
/// `[earliest .. latest]`.
pub fn evaluate_windows(
    config: &WindowConfig,
    candidate_slot: &str,
    now: &str,
) -> Result<WindowEvaluation, WindowError> {
    let now_dt = parse_time("now", now)?;
    let candidate = parse_time("candidate_slot", candidate_slot)?;
    let visible_from = parse_time("queue_visible_from", &config.queue_visible_from)?;

    let notice = Duration::minutes(i64::from(config.booking_notice_minutes));
    let horizon = Duration::days(i64::from(config.horizon_days));
    let earliest = now_dt + notice;
    let latest = now_dt + horizon;
    let queue_start = visible_from;
    let queue_end = visible_from + horizon;

    let slot_verdict = if candidate < earliest {
        "before_booking_notice"
    } else if candidate > latest {
        "beyond_horizon"
    } else {
        "inside_booking_window"
    };
    let slot_ready = slot_verdict == "inside_booking_window";

    let queue_verdict = if now_dt < queue_start {
        "before_window"
    } else if now_dt > queue_end {
        "after_window"
    } else {
        "inside_window"
    };
    let readiness = match queue_verdict {
        "before_window" => "not_ready",
        "after_window" => "closed",
        _ if slot_ready => "ready",
        _ => "not_ready",
    };
    let confirmation_requirement = if config.requires_confirmation {
        "confirmation required before the booking is held".to_owned()
    } else {
        "no confirmation required".to_owned()
    };

    let mut arithmetic = vec![
        format!("slot_length = {} minutes", config.slot_minutes),
        format!(
            "earliest_bookable = now({}) + booking_notice({}m) = {}",
            format_time(now_dt),
            config.booking_notice_minutes,
            format_time(earliest)
        ),
        format!(
            "latest_bookable = now({}) + horizon({}d) = {}",
            format_time(now_dt),
            config.horizon_days,
            format_time(latest)
        ),
        format!(
            "queue_window = [{} .. {}] (queue_visible_from .. queue_visible_from + horizon({}d))",
            format_time(queue_start),
            format_time(queue_end),
            config.horizon_days
        ),
        format!(
            "confirmation_required = {} ({})",
            config.requires_confirmation, confirmation_requirement
        ),
    ];
    match config.rate_limit_per_hour {
        Some(limit) => arithmetic.push(format!("rate_limit = {limit}/hour")),
        None => arithmetic.push("rate_limit = unconfigured".to_owned()),
    }
    match config.per_email_cap {
        Some(cap) => arithmetic.push(format!("per_email_cap = {cap}")),
        None => arithmetic.push("per_email_cap = unconfigured".to_owned()),
    }
    arithmetic.push(format!(
        "candidate_slot({}) vs [earliest_bookable({}), latest_bookable({})] => {}",
        format_time(candidate),
        format_time(earliest),
        format_time(latest),
        slot_verdict
    ));
    arithmetic.push(format!(
        "evaluated_at({}) vs queue_window[{}..{}] => {}",
        format_time(now_dt),
        format_time(queue_start),
        format_time(queue_end),
        queue_verdict
    ));
    arithmetic.push(format!(
        "readiness = {readiness} (slot_ready={slot_ready}, queue_verdict={queue_verdict})"
    ));

    Ok(WindowEvaluation {
        slot_minutes: config.slot_minutes,
        booking_notice_minutes: config.booking_notice_minutes,
        horizon_days: config.horizon_days,
        queue_visible_from: format_time(visible_from),
        rate_limit_per_hour: config.rate_limit_per_hour,
        per_email_cap: config.per_email_cap,
        requires_confirmation: config.requires_confirmation,
        confirmation_requirement,
        earliest_bookable: format_time(earliest),
        latest_bookable: format_time(latest),
        queue_window_start: format_time(queue_start),
        queue_window_end: format_time(queue_end),
        candidate_slot: format_time(candidate),
        slot_verdict: slot_verdict.to_owned(),
        slot_ready,
        queue_verdict: queue_verdict.to_owned(),
        evaluated_at: format_time(now_dt),
        readiness: readiness.to_owned(),
        arithmetic,
        owner_actions: window_owner_actions(),
    })
}

/// Replace every known secret literal in `input` with `[redacted]`.
///
/// Only non-trivial literals (trimmed length >= 3) are replaced so a two-character secret cannot
/// rewrite every word of the evidence.
pub fn redact(input: &str, secrets: &[String]) -> String {
    let mut text = input.to_owned();
    for secret in secrets {
        let trimmed = secret.trim();
        if trimmed.len() >= 3 && text.contains(trimmed) {
            text = text.replace(trimmed, "[redacted]");
        }
    }
    text
}

/// Collect every non-trivial string carried by a sealed secret's bytes.
///
/// A raw credential is the trimmed text; a JSON credential contributes each string value (never
/// the surrounding document), so any token, password, cookie or one-time secret inside it is
/// caught by the scan without re-emitting it.
pub fn secret_literals(bytes: &[u8]) -> Vec<String> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Vec::new();
    };
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut literals: Vec<String> = Vec::new();
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
        collect_strings(&value, &mut literals);
    } else {
        literals.push(trimmed.to_owned());
    }
    literals.retain(|item| item.trim().len() >= 3);
    literals.sort();
    literals.dedup();
    literals
}

fn collect_strings(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) => out.push(text.clone()),
        serde_json::Value::Array(items) => {
            for item in items {
                collect_strings(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            for item in map.values() {
                collect_strings(item, out);
            }
        }
        _ => {}
    }
}

/// One finding from the secret/private-reference scan. It never contains the secret value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ScanFinding {
    /// The document the finding was observed in.
    pub document: String,
    /// `secret` or `private_reference`.
    pub kind: String,
    /// A value-free description of what was found.
    pub detail: String,
}

/// The result of scanning rendered documents before anything is stored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ScanReport {
    /// True when no finding was observed.
    pub passed: bool,
    /// Every finding, in document order.
    pub findings: Vec<ScanFinding>,
    /// How many documents were scanned.
    pub scanned_documents: usize,
    /// Total UTF-8 bytes inspected.
    pub checked_bytes: usize,
}

static SECRET_ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\b(password|passwd|secret|token|cookie|otp|authorization)\b\s*[:=]\s*["']?([^\s"'<>,;}\]]+)"#,
    )
    .expect("static secret-assignment regex")
});
static BEARER_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bbearer\s+([A-Za-z0-9._~+/=-]{8,})").expect("static bearer regex")
});
static HTTP_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)https?://[^\s"'<>()\[\]{}]+"#).expect("static url regex"));
static PRIVATE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(localhost|[a-z0-9][a-z0-9-]*\.(?:local|internal|home\.arpa))\b")
        .expect("static private-name regex")
});
static PRIVATE_IP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:\b(?:127\.0\.0\.1|0\.0\.0\.0|10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3}|169\.254\.\d{1,3}\.\d{1,3})\b|(?:^|[^0-9a-f:])::1(?:[^0-9a-f:]|$))",
    )
    .expect("static private-ip regex")
});

fn is_placeholder(value: &str) -> bool {
    let trimmed = value
        .trim()
        .trim_matches(|character| matches!(character, '"' | '\'' | '`'));
    let lowered = trimmed.to_ascii_lowercase();
    if lowered.is_empty() {
        return true;
    }
    if matches!(
        lowered.as_str(),
        "redacted"
            | "[redacted]"
            | "<redacted>"
            | "{redacted}"
            | "null"
            | "none"
            | "true"
            | "false"
            | "required"
            | "configured"
            | "unconfigured"
            | "missing"
            | "present"
            | "{token}"
            | "{ref}"
            | "/b/{token}"
            | "/b/m/{ref}"
    ) {
        return true;
    }
    (lowered.starts_with('{') && lowered.ends_with('}'))
        || (lowered.starts_with('<') && lowered.ends_with('>'))
        || (lowered.starts_with('[') && lowered.ends_with(']'))
}

fn secret_pattern_hit(text: &str) -> bool {
    for captures in SECRET_ASSIGNMENT.captures_iter(text) {
        if let Some(value) = captures.get(2)
            && !is_placeholder(value.as_str())
        {
            return true;
        }
    }
    for captures in BEARER_TOKEN.captures_iter(text) {
        if let Some(value) = captures.get(1)
            && !is_placeholder(value.as_str())
        {
            return true;
        }
    }
    false
}

fn private_reference_hit(text: &str) -> bool {
    for matched in HTTP_URL.find_iter(text) {
        let candidate = matched.as_str().trim_end_matches(['.', ',', ';', ':']);
        if let Ok(parsed) = Url::parse(candidate)
            && let Some(host) = parsed.host_str()
        {
            let host = host
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim_end_matches('.')
                .to_ascii_lowercase();
            if is_private_host(&host) {
                return true;
            }
        }
    }
    PRIVATE_NAME.is_match(text) || PRIVATE_IP.is_match(text)
}

/// Whether a lowercase host names a loopback, private, link-local or local-only destination.
///
/// Mirrors the media action's egress policy so the scan and the network gate agree.
pub fn is_private_host(host: &str) -> bool {
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(ip) => {
                ip.is_private()
                    || ip.is_loopback()
                    || ip.is_link_local()
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || ip.is_broadcast()
            }
            std::net::IpAddr::V6(ip) => {
                let segments = ip.segments();
                ip.is_loopback()
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || (segments[0] & 0xffc0) == 0xfe80
                    || (segments[0] & 0xfe00) == 0xfc00
            }
        };
    }
    host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".home.arpa")
        || host.ends_with(".in-addr.arpa")
        || host.ends_with(".ip6.arpa")
}

/// Scan rendered documents for sealed secret values, credential-like assignments and private
/// network references. Never echoes a secret in a finding.
pub fn scan_documents(documents: &[(&str, &str)], secrets: &[String]) -> ScanReport {
    let mut findings: Vec<ScanFinding> = Vec::new();
    let mut checked_bytes = 0usize;
    for &(name, text) in documents {
        checked_bytes += text.len();
        let mut secret_found = false;
        let mut private_found = false;
        for secret in secrets {
            let trimmed = secret.trim();
            if trimmed.len() >= 3 && text.contains(trimmed) {
                secret_found = true;
                break;
            }
        }
        if !secret_found && secret_pattern_hit(text) {
            secret_found = true;
        }
        if private_reference_hit(text) {
            private_found = true;
        }
        if secret_found {
            findings.push(ScanFinding {
                document: name.to_owned(),
                kind: "secret".to_owned(),
                detail: "contains a credential-like value or a named sealed credential".to_owned(),
            });
        }
        if private_found {
            findings.push(ScanFinding {
                document: name.to_owned(),
                kind: "private_reference".to_owned(),
                detail: "contains a private, loopback or link-local host reference".to_owned(),
            });
        }
        if findings.len() >= 50 {
            break;
        }
    }
    ScanReport {
        passed: findings.is_empty(),
        findings,
        scanned_documents: documents.len(),
        checked_bytes,
    }
}

/// Extract the first confirmation link carrying a `/b/` path from an email HTML body.
pub fn extract_confirmation_link(html: &str) -> Option<String> {
    static CONFIRM_LINK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"https?://[^"'\s<>]+/b/[A-Za-z0-9_-]+(?:/[A-Za-z0-9_-]+)*"#)
            .expect("static confirmation-link regex")
    });
    CONFIRM_LINK.find(html).map(|found| {
        found
            .as_str()
            .trim_end_matches(['.', ',', ';', '"', '\''])
            .to_owned()
    })
}

/// Redact the secret token in a `/b/{token}` or `/b/m/{ref}` link, keeping the rest of its path.
pub fn redact_confirmation_link(link: &str) -> String {
    let Some(index) = link.find("/b/") else {
        return link.to_owned();
    };
    let prefix = &link[..index + 3];
    let rest = &link[index + 3..];
    if let Some(after_m) = rest.strip_prefix("m/") {
        let end = after_m
            .find(|character: char| {
                !(character.is_ascii_alphanumeric() || character == '_' || character == '-')
            })
            .unwrap_or(after_m.len());
        if end > 0 {
            return format!("{prefix}m/{{ref}}{}", &after_m[end..]);
        }
    }
    let end = rest
        .find(|character: char| {
            !(character.is_ascii_alphanumeric() || character == '_' || character == '-')
        })
        .unwrap_or(rest.len());
    if end > 0 {
        format!("{prefix}{{token}}{}", &rest[end..])
    } else {
        link.to_owned()
    }
}

/// Whether an address matches a recipient pattern: exact (case-insensitive), `*` wildcard glob,
/// or a plain substring when no wildcard is present.
pub fn recipient_matches(pattern: &str, address: &str) -> bool {
    let pattern = pattern.trim().to_ascii_lowercase();
    let address = address.trim().to_ascii_lowercase();
    if pattern.is_empty() {
        return false;
    }
    if pattern == address {
        return true;
    }
    if pattern.contains('*') {
        return glob_match(&pattern, &address);
    }
    address.contains(&pattern)
}

/// Whether `text` matches `pattern`, where `*` stands for any run of characters and `?` for one.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut star_text = 0usize;
    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some(p);
            star_text = t;
            p += 1;
        } else if let Some(star_index) = star {
            p = star_index + 1;
            star_text += 1;
            t = star_text;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == '*' {
        p += 1;
    }
    p == pattern.len()
}

/// The exact RFC 2606 reserved domains accepted for probe email addresses.
pub const RESERVED_PROBE_DOMAINS: [&str; 3] = ["example.com", "example.net", "example.org"];

/// The RFC 2606 reserved top-level domains accepted for probe email addresses.
pub const RESERVED_PROBE_TLDS: [&str; 4] = ["invalid", "test", "example", "localhost"];

/// The accepted reserved probe domains, named in every `probe_email_not_reserved` detail.
pub const RESERVED_PROBE_DOMAINS_HINT: &str =
    "example.com, example.net, example.org, or any .invalid, .test, .example or .localhost host";

/// Normalise an email domain: trim, lowercase, strip at most one trailing dot and require valid
/// ASCII labels. Returns `None` for an empty, non-ASCII or malformed domain.
pub fn normalise_probe_domain(domain: &str) -> Option<String> {
    let trimmed = domain.trim();
    if trimmed.is_empty() || !trimmed.is_ascii() {
        return None;
    }
    let stripped = trimmed.strip_suffix('.').unwrap_or(trimmed);
    if stripped.is_empty() || stripped.ends_with('.') || stripped.len() > 253 {
        return None;
    }
    let lowered = stripped.to_ascii_lowercase();
    for label in lowered.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return None;
        }
    }
    Some(lowered)
}

/// Whether `domain` is an RFC 2606 reserved test domain: exactly `example.com`, `example.net`
/// or `example.org`, or any host under the `.invalid`, `.test`, `.example` or `.localhost` TLD.
pub fn is_reserved_probe_domain(domain: &str) -> bool {
    let Some(normalised) = normalise_probe_domain(domain) else {
        return false;
    };
    if RESERVED_PROBE_DOMAINS.contains(&normalised.as_str()) {
        return true;
    }
    normalised
        .rsplit('.')
        .next()
        .is_some_and(|label| RESERVED_PROBE_TLDS.contains(&label))
}

/// The normalised domain of one concrete email address (`local@domain`); `None` when the value
/// is not a single concrete address (empty, wildcard, whitespace, or malformed domain).
pub fn exact_address_domain(address: &str) -> Option<String> {
    let trimmed = address.trim();
    if trimmed.is_empty() || trimmed.contains('*') || trimmed.chars().any(char::is_whitespace) {
        return None;
    }
    let (local, domain) = trimmed.rsplit_once('@')?;
    if local.is_empty() || domain.is_empty() {
        return None;
    }
    normalise_probe_domain(domain)
}

/// How one `mailpit.recipient` value is classified by the reserved-domain guard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeRecipient {
    /// A single concrete address carrying this normalised domain.
    Exact(String),
    /// A wildcard or substring pattern; allowed only behind a reserved `run_address`.
    Pattern,
    /// An address-like value (`local@...`, no wildcard) whose domain is malformed or non-ASCII.
    Invalid,
}

/// Classify a `mailpit.recipient` value as a concrete address or a wildcard/substring pattern.
pub fn classify_probe_recipient(pattern: &str) -> ProbeRecipient {
    let trimmed = pattern.trim();
    if let Some(domain) = exact_address_domain(trimmed) {
        return ProbeRecipient::Exact(domain);
    }
    if trimmed.contains('@') && !trimmed.contains('*') {
        return ProbeRecipient::Invalid;
    }
    ProbeRecipient::Pattern
}

/// The package fields every emitted environment document carries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PackageFields {
    /// The demo package name.
    pub package: String,
    /// The package version.
    pub version: String,
    /// The public target URL (a private host fails the document scan).
    pub target_url: String,
    /// The deployed revision SHA.
    pub deployed_sha: String,
    /// The environment label, when one is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// Extra package metadata; values are scanned for secrets and private references.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

/// One check line in the emitted documents.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DocumentCheck {
    /// The check name.
    pub name: String,
    /// The check state (`ok`, `missing`, `mismatch`, `blocked`, `unconfigured`, `pending`).
    pub state: String,
    /// The observed evidence.
    pub evidence: String,
    /// The owner action the check asks for, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_action: Option<String>,
}

/// One account line in the accounts checklist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AccountLine {
    /// The account username.
    pub username: String,
    /// The account check state.
    pub state: String,
    /// Observed roles.
    #[serde(default)]
    pub roles: Vec<String>,
    /// Observed groups.
    #[serde(default)]
    pub groups: Vec<String>,
    /// Observed attributes.
    #[serde(default)]
    pub attributes: BTreeMap<String, String>,
    /// The owner action, when the account is missing or mismatched.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_action: Option<String>,
}

/// Everything the pure document renderer needs; assembled by the action from the probe result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DocumentInput {
    /// Package identity fields.
    pub package: PackageFields,
    /// The probe timestamp, canonical UTC.
    pub generated_at: String,
    /// Every check, in report order.
    pub checks: Vec<DocumentCheck>,
    /// The accounts checklist lines.
    pub accounts: Vec<AccountLine>,
    /// Owner-gated actions; none is performed by the probe.
    pub owner_actions: Vec<OwnerAction>,
    /// Section summaries (`overall`, `identity`, `mailpit`, `windows`).
    #[serde(default)]
    pub summary: BTreeMap<String, String>,
}

/// One rendered document's deterministic digest, embedded in the descriptor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DocumentDigest {
    /// The document name (`accounts.md`, ...).
    pub name: String,
    /// The deterministic content id (`accounts-<hash prefix>`).
    pub id: String,
    /// The sha256 hex of the document bytes.
    pub content_hash: String,
    /// The document byte length.
    pub byte_size: usize,
}

fn md_cell(value: &str) -> String {
    value
        .replace('|', "\\|")
        .replace(['\r', '\n'], " ")
        .trim()
        .to_owned()
}

fn format_list(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_owned()
    } else {
        values.join(", ")
    }
}

fn format_attributes(attributes: &BTreeMap<String, String>) -> String {
    if attributes.is_empty() {
        "-".to_owned()
    } else {
        attributes
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// Render `accounts.md` for the environment package.
pub fn render_accounts(input: &DocumentInput) -> String {
    let package = &input.package;
    let mut out = String::new();
    out.push_str("# Demo accounts\n\n");
    out.push_str(&format!(
        "- Package: {} ({})\n- Target: {}\n- Deployed SHA: {}\n- Generated at: {}\n",
        package.package,
        package.version,
        package.target_url,
        package.deployed_sha,
        input.generated_at
    ));
    if let Some(environment) = &package.environment {
        out.push_str(&format!("- Environment: {environment}\n"));
    }
    out.push_str("\n## Accounts\n\n");
    if input.accounts.is_empty() {
        out.push_str("No accounts were checked.\n");
    } else {
        out.push_str("| User | State | Roles | Groups | Attributes | Owner action |\n");
        out.push_str("|---|---|---|---|---|---|\n");
        for account in &input.accounts {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} |\n",
                md_cell(&account.username),
                md_cell(&account.state),
                md_cell(&format_list(&account.roles)),
                md_cell(&format_list(&account.groups)),
                md_cell(&format_attributes(&account.attributes)),
                md_cell(account.owner_action.as_deref().unwrap_or("-")),
            ));
        }
    }
    out
}

/// Render `prerequisites.md` for the environment package.
pub fn render_prerequisites(input: &DocumentInput) -> String {
    let package = &input.package;
    let mut out = String::new();
    out.push_str("# Environment prerequisites\n\n");
    out.push_str(&format!(
        "- Package: {} ({})\n- Target: {}\n- Deployed SHA: {}\n- Generated at: {}\n",
        package.package,
        package.version,
        package.target_url,
        package.deployed_sha,
        input.generated_at
    ));
    if let Some(environment) = &package.environment {
        out.push_str(&format!("- Environment: {environment}\n"));
    }
    out.push_str("\n## Checks\n\n");
    if input.checks.is_empty() {
        out.push_str("No checks were run.\n");
    } else {
        out.push_str("| Check | State | Evidence | Owner action |\n");
        out.push_str("|---|---|---|---|\n");
        for check in &input.checks {
            out.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                md_cell(&check.name),
                md_cell(&check.state),
                md_cell(&check.evidence),
                md_cell(check.owner_action.as_deref().unwrap_or("-")),
            ));
        }
    }
    out.push_str("\n## Owner-gated actions\n\n");
    if input.owner_actions.is_empty() {
        out.push_str("No owner-gated actions.\n");
    } else {
        for action in &input.owner_actions {
            out.push_str(&format!(
                "- [ ] `{}` — {} (gated={}, performed={})\n",
                action.key, action.description, action.gated, action.performed
            ));
        }
    }
    out
}

/// Render the appended `setup-log.md` entry, preserving any existing log body.
pub fn render_setup_log(
    input: &DocumentInput,
    accounts_hash: &str,
    prerequisites_hash: &str,
    existing: Option<&str>,
) -> String {
    let package = &input.package;
    let mut entry = String::new();
    entry.push_str(&format!(
        "## {} — environment probe ({} @ {})\n\n",
        input.generated_at, package.package, package.deployed_sha
    ));
    entry.push_str(&format!("- Target: {}\n", package.target_url));
    entry.push_str(&format!("- Package version: {}\n", package.version));
    if let Some(environment) = &package.environment {
        entry.push_str(&format!("- Environment: {environment}\n"));
    }
    if let Some(overall) = input.summary.get("overall") {
        entry.push_str(&format!("- Overall: {overall}\n"));
    }
    let ok = input
        .checks
        .iter()
        .filter(|check| check.state == "ok")
        .count();
    let not_ok = input.checks.len().saturating_sub(ok);
    entry.push_str(&format!(
        "- Checks: {} total, {} ok, {} not ok\n",
        input.checks.len(),
        ok,
        not_ok
    ));
    if input.owner_actions.is_empty() {
        entry.push_str("- Owner actions: none\n");
    } else {
        let keys: Vec<String> = input
            .owner_actions
            .iter()
            .map(|action| format!("{} (gated, not performed)", action.key))
            .collect();
        entry.push_str(&format!("- Owner actions: {}\n", keys.join(", ")));
    }
    entry.push_str(&format!(
        "- Document hashes: accounts={accounts_hash}, prerequisites={prerequisites_hash}\n"
    ));
    match existing.map(str::trim).filter(|text| !text.is_empty()) {
        Some(previous) => format!("{previous}\n\n{entry}"),
        None => entry,
    }
}

/// Render `environment.json` (pretty JSON) with package fields, timestamps, checks, accounts,
/// owner actions and the rendered documents' digests.
pub fn render_descriptor(
    input: &DocumentInput,
    documents: &[DocumentDigest],
) -> Result<String, serde_json::Error> {
    let package = &input.package;
    let value = serde_json::json!({
        "package": &package.package,
        "version": &package.version,
        "environment": package.environment.as_deref(),
        "target_url": &package.target_url,
        "deployed_sha": &package.deployed_sha,
        "generated_at": &input.generated_at,
        "metadata": &package.metadata,
        "checks": &input.checks,
        "accounts": &input.accounts,
        "owner_actions": &input.owner_actions,
        "summary": &input.summary,
        "documents": documents,
    });
    serde_json::to_string_pretty(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_derive_earliest_latest_and_readiness() {
        let config = WindowConfig {
            slot_minutes: 30,
            booking_notice_minutes: 120,
            horizon_days: 14,
            queue_visible_from: "2026-12-16T09:00:00Z".to_owned(),
            rate_limit_per_hour: Some(6),
            per_email_cap: Some(2),
            requires_confirmation: true,
        };
        let inside = evaluate_windows(&config, "2026-12-17T09:00:00Z", "2026-12-16T09:30:00Z")
            .expect("valid windows");
        assert_eq!(inside.earliest_bookable, "2026-12-16T11:30:00Z");
        assert_eq!(inside.latest_bookable, "2026-12-30T09:30:00Z");
        assert_eq!(inside.queue_verdict, "inside_window");
        assert_eq!(inside.readiness, "ready");
        assert!(inside.owner_actions.iter().all(|action| !action.performed));

        let before = evaluate_windows(&config, "2026-12-17T09:00:00Z", "2026-12-16T08:30:00Z")
            .expect("valid windows");
        assert_eq!(before.queue_verdict, "before_window");
        assert_eq!(before.readiness, "not_ready");
    }

    #[test]
    fn scan_catches_credentials_and_private_hosts() {
        let report = scan_documents(
            &[(
                "descriptor.json",
                r#"{"note":"admin password=Hunter2-Real","host":"http://127.0.0.1/x"}"#,
            )],
            &[],
        );
        assert!(!report.passed);
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.kind == "secret")
        );
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.kind == "private_reference")
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !finding.detail.contains("Hunter2-Real"))
        );
    }

    #[test]
    fn recipient_patterns_and_links_are_handled() {
        assert!(recipient_matches(
            "demo.burger+*@example.org",
            "demo.burger+1797321732@example.org"
        ));
        assert!(!recipient_matches(
            "demo.burger+*@example.org",
            "other@example.org"
        ));
        let html = r#"<a href="https://demo.example/b/AbCdEf1234567890/confirm">Confirm</a>"#;
        let link = extract_confirmation_link(html).expect("a confirmation link");
        assert_eq!(link, "https://demo.example/b/AbCdEf1234567890/confirm");
        assert_eq!(
            redact_confirmation_link(&link),
            "https://demo.example/b/{token}/confirm"
        );
    }

    #[test]
    fn reserved_probe_domains_normalise_and_classify() {
        assert_eq!(
            normalise_probe_domain(" Example.ORG ").as_deref(),
            Some("example.org")
        );
        assert_eq!(
            normalise_probe_domain("probe.test.").as_deref(),
            Some("probe.test")
        );
        assert_eq!(normalise_probe_domain("example.com.."), None);
        assert_eq!(normalise_probe_domain("ü.example.org"), None);
        assert!(is_reserved_probe_domain("example.com"));
        assert!(is_reserved_probe_domain("example.net"));
        assert!(is_reserved_probe_domain("example.org"));
        assert!(is_reserved_probe_domain("run.probe.test"));
        assert!(is_reserved_probe_domain("probe.invalid"));
        assert!(is_reserved_probe_domain("probe.example"));
        assert!(is_reserved_probe_domain("probe.localhost"));
        assert!(!is_reserved_probe_domain("a-real-company.com"));
        assert!(!is_reserved_probe_domain(
            "example.com.evil.test.example.org.evil.com"
        ));
        assert_eq!(
            classify_probe_recipient("adele@a-real-company.com"),
            ProbeRecipient::Exact("a-real-company.com".to_owned())
        );
        assert_eq!(
            classify_probe_recipient("demo.burger+*@example.org"),
            ProbeRecipient::Pattern
        );
        assert_eq!(classify_probe_recipient("*"), ProbeRecipient::Pattern);
        assert_eq!(
            classify_probe_recipient("run@ü.example.org"),
            ProbeRecipient::Invalid
        );
        assert_eq!(
            classify_probe_recipient("x@example.com.."),
            ProbeRecipient::Invalid
        );
    }
}
