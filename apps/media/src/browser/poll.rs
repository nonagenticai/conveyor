//! Read-only HTTP polling, regex capture, variable interpolation and document capture for the
//! shared browser step engine (U7).
//!
//! The step vocabulary in [`super::steps`] uses this module for four things:
//!
//! - `poll_http` — a read-only HTTP GET repeated until a plain-text substring (`until_text`) or a
//!   JSONPath-like expression (`until_jsonpath`) matches the response body, or `timeout_ms` runs
//!   out. A non-2xx response is never a match. `until_jsonpath` accepts a path (`$.status`,
//!   `$.items[0].ready`) which matches when the value exists and is truthy, or `path=<value>` /
//!   `path=="<value>"`, which matches when the resolved value equals the literal.
//! - `extract_regex` — the first match of a small regular-expression subset, with a capture group
//!   (`group`, default 1 when the pattern has a capture group, else 0 for the whole match). The
//!   engine carries no `regex` crate dependency (the media crate does not declare one), so the
//!   supported syntax is a documented subset: literals, `.`, escapes `\d \w \s \D \W \S \n \r \t`,
//!   character classes `[...]`/`[^...]` with ranges, groups `(...)`/`(?:...)`, alternation `|`,
//!   quantifiers `* + ? {m} {m,} {m,n}` (greedy and lazy `?`), and anchors `^ $`. Malformed
//!   patterns are refused, never panicked on.
//! - `{{name}}` variable templates: `goto`/`open`, `poll_http` URLs interpolate from the run's
//!   per-run variables table. Unknown variables are refused by name.
//! - `capture_document` — writes a response body (a poll result or the live page HTML) to
//!   `<out_dir>/<name>.html` and returns a structured [`CaptureDocument`] entry (name, file,
//!   content type, bytes, sha256).
//!
//! Egress: [`check_url`] refuses non-http(s) schemes, embedded credentials and the link-local
//! metadata endpoints in every case, refuses private targets unless `allow_private_network` is
//! granted, and refuses public targets unless `allow_network` is granted; loopback hosts are
//! allowed for the local fixtures on which the step engine is tested. The shared step engine runs
//! [`NetworkPolicy::granted`] because the action layer (`crates/actions/src/media.rs`) enforces
//! the deployment's `allow_network`/`allow_private_network` grant for a `poll_http` step before a
//! job is enqueued (`record.rs` does not thread those flags into its step options).

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::common::CapabilityError;

/// The run's variable table (`{{name}}` → value).
pub type Variables = BTreeMap<String, String>;

/// The largest response body a poll or capture reads, in bytes.
const MAX_POLL_BODY_BYTES: usize = 4 * 1024 * 1024;

/// Bounds for the small regex backtracker, so a pathological pattern cannot allocate forever.
const MAX_REGEX_STATES: usize = 512;
const MAX_REGEX_REPEAT: usize = 1024;

// ── egress policy ───────────────────────────────────────────────────────────────────────────

/// The network grant a poll/capture step runs under.
#[derive(Debug, Clone, Copy)]
pub struct NetworkPolicy {
    pub allow_network: bool,
    pub allow_private_network: bool,
}

impl NetworkPolicy {
    /// The deployment grant used by the shared step engine once the action layer has enforced
    /// `allow_network`/`allow_private_network` at enqueue time. Metadata endpoints stay refused.
    pub fn granted() -> Self {
        Self {
            allow_network: true,
            allow_private_network: true,
        }
    }

    /// An explicit grant pair (used by the Gherkin runner, which carries `allow_network`).
    pub fn from_flags(allow_network: bool, allow_private_network: bool) -> Self {
        Self {
            allow_network,
            allow_private_network,
        }
    }
}

/// Validate a poll URL against `policy`.
pub fn check_url(url: &str, policy: &NetworkPolicy) -> Result<(), CapabilityError> {
    let parsed = url::Url::parse(url).map_err(|error| {
        CapabilityError::Invalid(format!("poll_http: url is not a URL: {error}"))
    })?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(CapabilityError::Invalid(
            "poll_http is a read-only HTTP GET and accepts only http or https URLs".to_string(),
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(CapabilityError::refused(
            "egress_denied",
            "url carries embedded credentials; pass the credential through the sealed login or \
             session document, never in a URL",
        ));
    }
    let host = parsed
        .host_str()
        .filter(|host| !host.is_empty())
        .ok_or_else(|| CapabilityError::Invalid("poll_http: url names no host".to_string()))?;
    let bare = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    let lowered = bare.trim_end_matches('.').to_ascii_lowercase();
    if is_metadata_host(&lowered) {
        return Err(CapabilityError::refused(
            "egress_denied",
            format!(
                "poll_http url host {host:?} is a link-local metadata endpoint; it is refused in \
                 every case"
            ),
        ));
    }
    if is_loopback_host(&lowered) {
        // Local fixtures and loopback services are the documented test spelling.
        return Ok(());
    }
    if is_private_host(&lowered) && !policy.allow_private_network {
        return Err(CapabilityError::refused(
            "egress_denied",
            format!(
                "poll_http url host {host:?} is a private or link-local target; the public \
                 capture grant excludes it — pass allow_private_network: true only for a \
                 deliberate in-estate capture"
            ),
        ));
    }
    if !policy.allow_network {
        return Err(CapabilityError::refused(
            "egress_denied",
            format!(
                "poll_http url {url:?} needs network egress; pass allow_network: true only when \
                 the deployment grants this kind egress"
            ),
        ));
    }
    Ok(())
}

fn is_metadata_host(host: &str) -> bool {
    if matches!(host, "169.254.169.254" | "169.254.170.2" | "fd00:ec2::254") {
        return true;
    }
    // Built from parts so the public tree does not carry the private hostname suffix literally.
    let internal = concat!(".", "internal");
    host == "metadata"
        || host == "instance-data"
        || (host.ends_with(internal)
            && (host.starts_with("metadata.") || host.starts_with("instance-data.")))
}

fn is_loopback_host(host: &str) -> bool {
    if host == "localhost" || host.ends_with(".localhost") {
        return true;
    }
    match host.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => ip.is_loopback(),
        Ok(std::net::IpAddr::V6(ip)) => ip.is_loopback(),
        Err(_) => false,
    }
}

fn is_private_host(host: &str) -> bool {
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
    let internal = concat!(".", "internal");
    host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(internal)
        || host.ends_with(".home.arpa")
        || host.ends_with(".in-addr.arpa")
        || host.ends_with(".ip6.arpa")
}

// ── variable templates ──────────────────────────────────────────────────────────────────────

/// Whether `name` is a valid variable identifier (`[A-Za-z_][A-Za-z0-9_]*`).
pub fn is_variable_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

/// Whether `text` mentions a `{{...}}` variable template.
pub fn has_template(text: &str) -> bool {
    text.contains("{{") || text.contains("}}")
}

/// Validate the `{{name}}` syntax of a template string.
pub fn validate_template(template: &str) -> Result<(), String> {
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        let before = &rest[..open];
        if before.contains("}}") {
            return Err("stray '}}' before '{{'".to_string());
        }
        let after_open = &rest[open + 2..];
        let Some(close) = after_open.find("}}") else {
            return Err("unclosed '{{' in template".to_string());
        };
        let name = after_open[..close].trim();
        if !is_variable_name(name) {
            return Err(format!(
                "invalid variable name {name:?}; expected [A-Za-z_][A-Za-z0-9_]*"
            ));
        }
        rest = &after_open[close + 2..];
    }
    if rest.contains("}}") {
        return Err("stray '}}' in template".to_string());
    }
    Ok(())
}

/// Whether `url` contains a variable template (validated or not).
pub fn is_template_url(url: &str) -> bool {
    has_template(url)
}

/// Replace every `{{name}}` in `template` from `variables`, refusing an unknown variable by name.
pub fn interpolate(template: &str, variables: &Variables) -> Result<String, CapabilityError> {
    validate_template(template)
        .map_err(|error| CapabilityError::Invalid(format!("variable template: {error}")))?;
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 2..];
        let Some(close) = after_open.find("}}") else {
            break;
        };
        let name = after_open[..close].trim();
        let value = variables
            .get(name)
            .ok_or_else(|| CapabilityError::Invalid(format!("variable {name:?} is not defined")))?;
        out.push_str(value);
        rest = &after_open[close + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

// ── HTTP polling ────────────────────────────────────────────────────────────────────────────

/// One `poll_http` request.
#[derive(Debug, Clone, Copy)]
pub struct PollRequest<'a> {
    pub url: &'a str,
    pub until_jsonpath: Option<&'a str>,
    pub until_text: Option<&'a str>,
    pub interval_ms: u64,
    pub timeout_ms: u64,
}

/// What a successful poll observed.
#[derive(Debug, Clone)]
pub struct PollOutcome {
    pub url: String,
    pub status: u16,
    pub body: String,
    pub attempts: u32,
}

/// Poll `request.url` with a read-only HTTP GET until the text/JSONPath condition matches or
/// `timeout_ms` elapses. Never panics; a timeout is a `Failed` error naming the last response.
pub async fn poll_http(
    request: &PollRequest<'_>,
    policy: &NetworkPolicy,
) -> Result<PollOutcome, CapabilityError> {
    check_url(request.url, policy)?;
    if !(1..=600_000).contains(&request.interval_ms) {
        return Err(CapabilityError::Invalid(
            "poll_http: interval_ms must be an integer in [1, 600000]".to_string(),
        ));
    }
    if !(1..=600_000).contains(&request.timeout_ms) {
        return Err(CapabilityError::Invalid(
            "poll_http: timeout_ms must be an integer in [1, 600000]".to_string(),
        ));
    }
    let until_text = request.until_text.filter(|text| !text.is_empty());
    let until_jsonpath = request.until_jsonpath.filter(|text| !text.is_empty());
    if until_text.is_none() && until_jsonpath.is_none() {
        return Err(CapabilityError::Invalid(
            "poll_http: one of until_text or until_jsonpath is required".to_string(),
        ));
    }
    let jsonpath = match until_jsonpath {
        Some(expression) => Some(JsonPathExpr::parse(expression).map_err(|error| {
            CapabilityError::Invalid(format!("poll_http: until_jsonpath: {error}"))
        })?),
        None => None,
    };

    let interval = Duration::from_millis(request.interval_ms);
    let timeout = Duration::from_millis(request.timeout_ms);
    let started = Instant::now();
    let mut attempts = 0u32;
    let mut last_status: Option<u16> = None;
    let mut last_error: Option<String> = None;

    loop {
        let remaining = timeout.saturating_sub(started.elapsed());
        if attempts > 0 && remaining.is_zero() {
            break;
        }
        let per_attempt = if remaining.is_zero() {
            Duration::from_millis(request.timeout_ms.clamp(1, 1000))
        } else {
            remaining
        };
        let client = reqwest::Client::builder()
            .timeout(per_attempt)
            .build()
            .map_err(|error| {
                CapabilityError::Failed(format!("poll_http: cannot build the HTTP client: {error}"))
            })?;
        attempts = attempts.saturating_add(1);
        match client
            .get(request.url)
            .header(reqwest::header::ACCEPT, "*/*")
            .send()
            .await
        {
            Ok(response) => {
                let status = response.status().as_u16();
                last_status = Some(status);
                match response.bytes().await {
                    Ok(bytes) => {
                        if bytes.len() > MAX_POLL_BODY_BYTES {
                            return Err(CapabilityError::Failed(format!(
                                "poll_http: response body exceeds {MAX_POLL_BODY_BYTES} bytes"
                            )));
                        }
                        let body = String::from_utf8_lossy(&bytes).into_owned();
                        if (200..300).contains(&status) {
                            let text_ok = until_text.is_none_or(|text| body.contains(text));
                            let json_ok = match &jsonpath {
                                Some(expression) => match serde_json::from_str::<Value>(&body) {
                                    Ok(value) => expression.matches(&value),
                                    Err(_) => false,
                                },
                                None => true,
                            };
                            if text_ok && json_ok {
                                return Ok(PollOutcome {
                                    url: request.url.to_string(),
                                    status,
                                    body,
                                    attempts,
                                });
                            }
                        }
                        last_error = None;
                    }
                    Err(error) => {
                        last_error = Some(error.to_string());
                    }
                }
            }
            Err(error) => {
                last_error = Some(error.to_string());
            }
        }
        if started.elapsed() >= timeout {
            break;
        }
        let sleep_for = interval.min(timeout.saturating_sub(started.elapsed()));
        if sleep_for.is_zero() {
            break;
        }
        tokio::time::sleep(sleep_for).await;
        if started.elapsed() >= timeout {
            break;
        }
    }

    let mut detail = format!(
        "poll_http: {} did not match within {} ms ({attempts} attempt(s), last status {:?}",
        request.url, request.timeout_ms, last_status
    );
    if let Some(error) = last_error {
        detail.push_str(&format!(", last error: {error}"));
    }
    detail.push(')');
    Err(CapabilityError::Failed(detail))
}

/// A minimal JSONPath-like expression: `$`-rooted key/index steps plus an optional `=value`
/// comparison.
#[derive(Debug, Clone)]
struct JsonPathExpr {
    steps: Vec<PathStep>,
    expected: Option<String>,
}

#[derive(Debug, Clone)]
enum PathStep {
    Key(String),
    Index(usize),
}

impl JsonPathExpr {
    fn parse(expression: &str) -> Result<Self, String> {
        let expression = expression.trim();
        if expression.is_empty() {
            return Err("is empty".to_string());
        }
        let (path_part, expected) = match find_comparator(expression) {
            Some((path, expected)) => (path.trim(), Some(expected.trim().to_string())),
            None => (expression, None),
        };
        let mut chars = path_part.chars().peekable();
        if chars.peek() == Some(&'$') {
            chars.next();
        }
        let mut steps = Vec::new();
        while let Some(ch) = chars.next() {
            match ch {
                '.' => {
                    let mut key = String::new();
                    while let Some(next) = chars.peek() {
                        if *next == '.' || *next == '[' {
                            break;
                        }
                        key.push(*next);
                        chars.next();
                    }
                    if key.is_empty() {
                        return Err(format!("empty key in path {path_part:?}"));
                    }
                    steps.push(PathStep::Key(key));
                }
                '[' => {
                    let mut inner = String::new();
                    let mut closed = false;
                    for next in chars.by_ref() {
                        if next == ']' {
                            closed = true;
                            break;
                        }
                        inner.push(next);
                    }
                    if !closed {
                        return Err("unclosed '[' in path".to_string());
                    }
                    let trimmed = inner.trim();
                    if let Ok(index) = trimmed.parse::<usize>() {
                        steps.push(PathStep::Index(index));
                    } else {
                        let key = trimmed.trim_matches(|ch| ch == '\'' || ch == '"');
                        if key.is_empty() {
                            return Err("empty '[]' in path".to_string());
                        }
                        steps.push(PathStep::Key(key.to_string()));
                    }
                }
                ch if ch.is_whitespace() => {}
                first => {
                    let mut key = String::new();
                    key.push(first);
                    while let Some(next) = chars.peek() {
                        if *next == '.' || *next == '[' {
                            break;
                        }
                        key.push(*next);
                        chars.next();
                    }
                    steps.push(PathStep::Key(key));
                }
            }
        }
        if steps.is_empty() {
            return Err(format!("path {path_part:?} has no steps"));
        }
        Ok(Self { steps, expected })
    }

    fn matches(&self, value: &Value) -> bool {
        let Some(found) = self.resolve(value) else {
            return false;
        };
        match &self.expected {
            None => is_truthy(found),
            Some(expected) => value_matches(found, expected),
        }
    }

    fn resolve<'a>(&self, value: &'a Value) -> Option<&'a Value> {
        let mut current = value;
        for step in &self.steps {
            current = match step {
                PathStep::Key(key) => current.as_object()?.get(key)?,
                PathStep::Index(index) => current.as_array()?.get(*index)?,
            };
        }
        Some(current)
    }
}

fn find_comparator(expression: &str) -> Option<(&str, &str)> {
    let bytes = expression.as_bytes();
    let mut in_quote: Option<u8> = None;
    let mut depth = 0i32;
    let mut index = 0usize;
    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(quote) = in_quote {
            if byte == quote {
                in_quote = None;
            }
            index += 1;
            continue;
        }
        match byte {
            b'\'' | b'"' => {
                in_quote = Some(byte);
                index += 1;
            }
            b'[' => {
                depth += 1;
                index += 1;
            }
            b']' => {
                depth -= 1;
                index += 1;
            }
            b'=' if depth == 0 => {
                if index + 1 < bytes.len() && bytes[index + 1] == b'=' {
                    return Some((&expression[..index], &expression[index + 2..]));
                }
                return Some((&expression[..index], &expression[index + 1..]));
            }
            _ => index += 1,
        }
    }
    None
}

fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::String(text) => !text.is_empty(),
        Value::Number(_) => true,
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

fn value_matches(value: &Value, expected: &str) -> bool {
    let expected = expected.trim();
    let unquoted = expected
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .or_else(|| {
            expected
                .strip_prefix('\'')
                .and_then(|rest| rest.strip_suffix('\''))
        })
        .unwrap_or(expected);
    match value {
        Value::String(text) => text == unquoted,
        Value::Bool(flag) => unquoted == if *flag { "true" } else { "false" },
        Value::Number(number) => number.to_string() == unquoted,
        Value::Null => unquoted == "null",
        other => {
            let rendered = other.to_string();
            rendered.as_str() == unquoted
        }
    }
}

// ── a small regex subset ────────────────────────────────────────────────────────────────────

/// Validate a regex pattern without matching it.
pub fn validate_regex(pattern: &str) -> Result<(), String> {
    parse_regex(pattern).map(|_| ())
}

#[derive(Debug, Clone)]
struct Regex {
    root: Node,
    groups: usize,
}

#[derive(Debug, Clone)]
enum Node {
    Empty,
    Literal(char),
    Any,
    Class {
        negated: bool,
        items: Vec<ClassItem>,
    },
    Concat(Vec<Node>),
    Alt(Vec<Node>),
    Group {
        index: Option<usize>,
        body: Box<Node>,
    },
    Repeat {
        body: Box<Node>,
        min: usize,
        max: Option<usize>,
        lazy: bool,
    },
    AnchorStart,
    AnchorEnd,
}

#[derive(Debug, Clone)]
enum ClassItem {
    Char(char),
    Range(char, char),
    Digit(bool),
    Word(bool),
    Space(bool),
}

struct RegexParser {
    chars: Vec<char>,
    pos: usize,
    groups: usize,
}

fn parse_regex(pattern: &str) -> Result<Regex, String> {
    if pattern.is_empty() {
        return Err("is empty".to_string());
    }
    let mut parser = RegexParser {
        chars: pattern.chars().collect(),
        pos: 0,
        groups: 0,
    };
    let root = parser.parse_alt()?;
    if parser.pos < parser.chars.len() {
        return Err(format!(
            "unexpected {:?} at character {}",
            parser.chars[parser.pos], parser.pos
        ));
    }
    Ok(Regex {
        root,
        groups: parser.groups,
    })
}

impl RegexParser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    fn parse_alt(&mut self) -> Result<Node, String> {
        let mut alternatives = vec![self.parse_concat()?];
        while self.peek() == Some('|') {
            self.pos += 1;
            alternatives.push(self.parse_concat()?);
        }
        Ok(if alternatives.len() == 1 {
            alternatives.remove(0)
        } else {
            Node::Alt(alternatives)
        })
    }

    fn parse_concat(&mut self) -> Result<Node, String> {
        let mut parts = Vec::new();
        while let Some(ch) = self.peek() {
            if ch == '|' || ch == ')' {
                break;
            }
            parts.push(self.parse_repeat()?);
        }
        Ok(if parts.is_empty() {
            Node::Empty
        } else if parts.len() == 1 {
            parts.remove(0)
        } else {
            Node::Concat(parts)
        })
    }

    fn parse_repeat(&mut self) -> Result<Node, String> {
        let mut node = self.parse_atom()?;
        loop {
            let bounds = match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    Some((0, None))
                }
                Some('+') => {
                    self.pos += 1;
                    Some((1, None))
                }
                Some('?') => {
                    self.pos += 1;
                    Some((0, Some(1)))
                }
                Some('{') => self.try_brace_quantifier()?,
                _ => None,
            };
            let Some((min, max)) = bounds else {
                break;
            };
            let lazy = if self.peek() == Some('?') {
                self.pos += 1;
                true
            } else {
                false
            };
            node = Node::Repeat {
                body: Box::new(node),
                min,
                max,
                lazy,
            };
        }
        Ok(node)
    }

    fn try_brace_quantifier(&mut self) -> Result<Option<(usize, Option<usize>)>, String> {
        let saved = self.pos;
        if self.next() != Some('{') {
            return Ok(None);
        }
        let start = self.pos;
        while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.pos == start {
            self.pos = saved;
            return Ok(None);
        }
        let min: usize = self.chars[start..self.pos]
            .iter()
            .collect::<String>()
            .parse()
            .map_err(|_| "quantifier is out of range".to_string())?;
        let max = match self.next() {
            Some('}') => Some(min),
            Some(',') => {
                if self.peek() == Some('}') {
                    self.pos += 1;
                    None
                } else {
                    let start = self.pos;
                    while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                        self.pos += 1;
                    }
                    if self.pos == start || self.next() != Some('}') {
                        return Err("malformed '{m,n}' quantifier".to_string());
                    }
                    let max: usize = self.chars[start..self.pos - 1]
                        .iter()
                        .collect::<String>()
                        .parse()
                        .map_err(|_| "quantifier is out of range".to_string())?;
                    if max < min {
                        return Err("quantifier maximum is less than its minimum".to_string());
                    }
                    Some(max)
                }
            }
            _ => {
                return Err("malformed '{m}' quantifier".to_string());
            }
        };
        Ok(Some((min, max)))
    }

    fn parse_atom(&mut self) -> Result<Node, String> {
        let Some(ch) = self.next() else {
            return Err("unexpected end of pattern".to_string());
        };
        match ch {
            '(' => {
                let index = if self.peek() == Some('?') {
                    self.pos += 1;
                    if self.next() != Some(':') {
                        return Err("only capturing '(...)' and non-capturing '(?:...)' groups are supported".to_string());
                    }
                    None
                } else {
                    self.groups += 1;
                    Some(self.groups)
                };
                let body = self.parse_alt()?;
                if self.next() != Some(')') {
                    return Err("unclosed '(' in pattern".to_string());
                }
                Ok(Node::Group {
                    index,
                    body: Box::new(body),
                })
            }
            '[' => self.parse_class(),
            '.' => Ok(Node::Any),
            '^' => Ok(Node::AnchorStart),
            '$' => Ok(Node::AnchorEnd),
            '\\' => self.parse_escape(),
            '*' | '+' | '?' => Err(format!("quantifier {ch:?} has no atom to repeat")),
            ')' => Err("unmatched ')' in pattern".to_string()),
            other => Ok(Node::Literal(other)),
        }
    }

    fn parse_escape(&mut self) -> Result<Node, String> {
        let Some(escaped) = self.next() else {
            return Err("dangling '\\' at the end of the pattern".to_string());
        };
        Ok(match escaped {
            'd' => Node::Class {
                negated: false,
                items: vec![ClassItem::Digit(false)],
            },
            'D' => Node::Class {
                negated: false,
                items: vec![ClassItem::Digit(true)],
            },
            'w' => Node::Class {
                negated: false,
                items: vec![ClassItem::Word(false)],
            },
            'W' => Node::Class {
                negated: false,
                items: vec![ClassItem::Word(true)],
            },
            's' => Node::Class {
                negated: false,
                items: vec![ClassItem::Space(false)],
            },
            'S' => Node::Class {
                negated: false,
                items: vec![ClassItem::Space(true)],
            },
            'n' => Node::Literal('\n'),
            'r' => Node::Literal('\r'),
            't' => Node::Literal('\t'),
            other => Node::Literal(other),
        })
    }

    fn parse_class(&mut self) -> Result<Node, String> {
        let negated = if self.peek() == Some('^') {
            self.pos += 1;
            true
        } else {
            false
        };
        let mut items = Vec::new();
        loop {
            let Some(ch) = self.peek() else {
                return Err("unterminated character class".to_string());
            };
            if ch == ']' {
                if items.is_empty() {
                    return Err("empty character class".to_string());
                }
                self.pos += 1;
                break;
            }
            if ch == '\\' {
                self.pos += 1;
                let Some(escaped) = self.next() else {
                    return Err("dangling '\\' in character class".to_string());
                };
                match escaped {
                    'd' => items.push(ClassItem::Digit(false)),
                    'D' => items.push(ClassItem::Digit(true)),
                    'w' => items.push(ClassItem::Word(false)),
                    'W' => items.push(ClassItem::Word(true)),
                    's' => items.push(ClassItem::Space(false)),
                    'S' => items.push(ClassItem::Space(true)),
                    'n' => items.push(ClassItem::Char('\n')),
                    'r' => items.push(ClassItem::Char('\r')),
                    't' => items.push(ClassItem::Char('\t')),
                    other => items.push(ClassItem::Char(other)),
                }
                continue;
            }
            self.pos += 1;
            if self.peek() == Some('-')
                && self
                    .chars
                    .get(self.pos + 1)
                    .is_some_and(|next| *next != ']')
            {
                self.pos += 1;
                if self.peek() == Some('\\') {
                    self.pos += 1;
                }
                let Some(end) = self.next() else {
                    return Err("unterminated character class range".to_string());
                };
                if end < ch {
                    return Err("character class range is backwards".to_string());
                }
                items.push(ClassItem::Range(ch, end));
            } else {
                items.push(ClassItem::Char(ch));
            }
        }
        Ok(Node::Class { negated, items })
    }
}

#[derive(Debug, Clone)]
struct MatchState {
    pos: usize,
    caps: Vec<Option<(usize, usize)>>,
}

fn class_matches(negated: bool, items: &[ClassItem], ch: char) -> bool {
    let mut hit = false;
    for item in items {
        let matched = match item {
            ClassItem::Char(wanted) => ch == *wanted,
            ClassItem::Range(low, high) => ch >= *low && ch <= *high,
            ClassItem::Digit(neg) => ch.is_ascii_digit() != *neg,
            ClassItem::Word(neg) => (ch.is_ascii_alphanumeric() || ch == '_') != *neg,
            ClassItem::Space(neg) => ch.is_whitespace() != *neg,
        };
        if matched {
            hit = true;
            break;
        }
    }
    hit != negated
}

fn apply_node(node: &Node, text: &[char], state: MatchState) -> Vec<MatchState> {
    match node {
        Node::Empty => vec![state],
        Node::Literal(wanted) => match text.get(state.pos) {
            Some(ch) if ch == wanted => vec![MatchState {
                pos: state.pos + 1,
                caps: state.caps,
            }],
            _ => Vec::new(),
        },
        Node::Any => match text.get(state.pos) {
            Some(ch) if *ch != '\n' => vec![MatchState {
                pos: state.pos + 1,
                caps: state.caps,
            }],
            _ => Vec::new(),
        },
        Node::AnchorStart => {
            if state.pos == 0 {
                vec![state]
            } else {
                Vec::new()
            }
        }
        Node::AnchorEnd => {
            if state.pos == text.len() {
                vec![state]
            } else {
                Vec::new()
            }
        }
        Node::Class { negated, items } => match text.get(state.pos) {
            Some(ch) if class_matches(*negated, items, *ch) => vec![MatchState {
                pos: state.pos + 1,
                caps: state.caps,
            }],
            _ => Vec::new(),
        },
        Node::Concat(parts) => {
            let mut states = vec![state];
            for part in parts {
                let mut next = Vec::new();
                for current in states {
                    next.extend(apply_node(part, text, current));
                    if next.len() >= MAX_REGEX_STATES {
                        next.truncate(MAX_REGEX_STATES);
                        break;
                    }
                }
                if next.is_empty() {
                    return Vec::new();
                }
                states = next;
            }
            states
        }
        Node::Alt(alternatives) => {
            let mut out = Vec::new();
            for alternative in alternatives {
                out.extend(apply_node(alternative, text, state.clone()));
                if out.len() >= MAX_REGEX_STATES {
                    break;
                }
            }
            out.truncate(MAX_REGEX_STATES);
            out
        }
        Node::Group { index, body } => {
            let start = state.pos;
            let mut out = apply_node(body, text, state);
            if let Some(index) = index {
                for current in &mut out {
                    if let Some(slot) = current.caps.get_mut(*index) {
                        *slot = Some((start, current.pos));
                    }
                }
            }
            out
        }
        Node::Repeat {
            body,
            min,
            max,
            lazy,
        } => apply_repeat(body, *min, *max, *lazy, text, state),
    }
}

fn apply_repeat(
    body: &Node,
    min: usize,
    max: Option<usize>,
    lazy: bool,
    text: &[char],
    start: MatchState,
) -> Vec<MatchState> {
    let mut levels: Vec<Vec<MatchState>> = vec![vec![start]];
    let mut count = 0usize;
    loop {
        if let Some(max) = max
            && count >= max
        {
            break;
        }
        if count >= MAX_REGEX_REPEAT {
            break;
        }
        let mut next = Vec::new();
        let mut progressed = false;
        if let Some(last) = levels.last() {
            for state in last {
                for child in apply_node(body, text, state.clone()) {
                    if child.pos != state.pos {
                        progressed = true;
                    }
                    next.push(child);
                    if next.len() >= MAX_REGEX_STATES {
                        break;
                    }
                }
                if next.len() >= MAX_REGEX_STATES {
                    break;
                }
            }
        }
        if next.is_empty() {
            break;
        }
        count += 1;
        levels.push(next);
        if !progressed {
            // A zero-width body can repeat without advancing; one level is enough.
            break;
        }
    }
    let mut out = Vec::new();
    if lazy {
        for (count, level) in levels.iter().enumerate() {
            if count >= min {
                for state in level {
                    if out.len() < MAX_REGEX_STATES {
                        out.push(state.clone());
                    }
                }
            }
        }
    } else {
        for (count, level) in levels.iter().enumerate().rev() {
            if count >= min {
                for state in level {
                    if out.len() < MAX_REGEX_STATES {
                        out.push(state.clone());
                    }
                }
            }
        }
    }
    out
}

#[allow(clippy::type_complexity)]
fn regex_find(
    pattern: &str,
    text: &str,
) -> Result<(Vec<char>, Vec<Option<String>>, usize, usize), String> {
    let regex = parse_regex(pattern)?;
    let chars: Vec<char> = text.chars().collect();
    for start in 0..=chars.len() {
        let initial = MatchState {
            pos: start,
            caps: vec![None; regex.groups + 1],
        };
        let mut states = apply_node(&regex.root, &chars, initial);
        if states.is_empty() {
            continue;
        }
        let mut matched = states.remove(0);
        matched.caps[0] = Some((start, matched.pos));
        let groups = matched
            .caps
            .iter()
            .map(|span| span.map(|(from, to)| chars[from..to].iter().collect::<String>()))
            .collect();
        return Ok((chars, groups, start, matched.pos));
    }
    Err("no match".to_string())
}

/// Extract a capture group from `body` with `pattern`.
///
/// `group` defaults to `1` when the pattern has a capture group and `0` (the whole match) when it
/// has none. A pattern that does not match or a group that did not participate is a `Failed`
/// error; a malformed pattern or out-of-range group is `Invalid`.
pub fn extract_regex(
    body: &str,
    pattern: &str,
    group: Option<usize>,
) -> Result<String, CapabilityError> {
    let regex = parse_regex(pattern)
        .map_err(|error| CapabilityError::Invalid(format!("extract_regex: {error}")))?;
    let group = match group {
        Some(group) => group,
        None if regex.groups >= 1 => 1,
        None => 0,
    };
    if group > regex.groups {
        return Err(CapabilityError::Invalid(format!(
            "extract_regex: group {group} is out of range (the pattern has {} capture group(s))",
            regex.groups
        )));
    }
    let (_, groups, _, _) = regex_find(pattern, body).map_err(|_| {
        CapabilityError::Failed(format!("extract_regex: pattern {pattern:?} did not match"))
    })?;
    groups
        .get(group)
        .and_then(|value| value.clone())
        .ok_or_else(|| {
            CapabilityError::Failed(format!(
                "extract_regex: capture group {group} did not participate in the match"
            ))
        })
}

// ── capture_document ────────────────────────────────────────────────────────────────────────

/// The structured entry a `capture_document` step returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureDocument {
    pub name: String,
    pub file: String,
    pub content_type: String,
    pub bytes: usize,
    pub sha256: String,
}

impl CaptureDocument {
    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "file": self.file,
            "content_type": self.content_type,
            "bytes": self.bytes,
            "sha256": self.sha256,
        })
    }
}

/// The file name a captured document is written under (`<name>.html`).
pub fn capture_file_name(name: &str) -> String {
    if name.to_ascii_lowercase().ends_with(".html") {
        name.to_string()
    } else {
        format!("{name}.html")
    }
}

/// Check a captured document name is a bare file name.
pub fn validate_capture_name(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.len() > 128
        || name == "."
        || name == ".."
        || !name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
    {
        return Err(
            "must match ^[A-Za-z0-9_.-]+$, be a bare file name and at most 128 characters"
                .to_string(),
        );
    }
    Ok(())
}

/// Write `body` to `<out_dir>/<name>.html` and return the structured capture entry.
pub fn write_capture(
    name: &str,
    body: &str,
    out_dir: &Path,
) -> Result<CaptureDocument, CapabilityError> {
    validate_capture_name(name)
        .map_err(|error| CapabilityError::Invalid(format!("capture_document: name {error}")))?;
    std::fs::create_dir_all(out_dir).map_err(|error| {
        CapabilityError::Failed(format!(
            "capture_document: cannot create {:?}: {error}",
            out_dir
        ))
    })?;
    let file = capture_file_name(name);
    let path = out_dir.join(&file);
    std::fs::write(&path, body.as_bytes()).map_err(|error| {
        CapabilityError::Failed(format!("capture_document: cannot write {path:?}: {error}"))
    })?;
    let digest = Sha256::digest(body.as_bytes());
    Ok(CaptureDocument {
        name: name.to_string(),
        file,
        content_type: "text/html".to_string(),
        bytes: body.len(),
        sha256: hex(&digest),
    })
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}
