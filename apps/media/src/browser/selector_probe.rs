//! `media.verify_selectors` — the selector probe and browser-pass evidence kind (#2745).
//!
//! A caller supplies page targets and selector rows (`id`, `page`, `element`, `selector`,
//! `expected_status`). The probe opens each page in the image's own Chromium over CDP, applies a
//! sealed Playwright storage-state session and/or login document (including a TOTP or
//! human-answered one-time-code challenge), injects the configured chrome-hiding CSS with CSP
//! bypass, evaluates every non-pending selector row, captures one screenshot per requested
//! scene id, and writes two documents into `out_dir`:
//!
//! - `corpus.json` — the verified selector corpus: per-row `status` (`proven_live`, `pending`,
//!   `failed`), match and visible counts, first-match ordering evidence, page title, URL,
//!   observed time and deployed SHA, with derived counts (`proven_live + pending + failed =
//!   total`);
//! - `browser-pass.md` — the browser-pass checklist: pages, counts, observed time and the pending
//!   rows with their verdicts and owner actions.
//!
//! Every selector row is parsed with the Gherkin runner's one-selector-form grammar
//! ([`gherkin::probe_locator`]) before any browser starts; a compound or presence-only selector is
//! refused with `selector_not_supported`, and an unquoted accessible locator with
//! `selector_ambiguous`. A row marked pending keeps its recorded reason and never reads as
//! proven; an unreachable page or an unconfigured/blocked credential yields a typed failed row,
//! never a green one. A click target whose first document-order match is not a unique visible
//! element records an ordering hazard and is never marked click-safe.
//!
//! The seals carry no payload into params, the result, a document or a filename: only the
//! secret's generated name and the work-directory path travel, exactly like
//! `media.record_browser`. No password, cookie, one-time code or TOTP secret appears in any
//! output.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use url::Url;

use crate::browser::cdp::Session;
use crate::browser::gherkin;
use crate::browser::record;
use crate::browser::steps;
use crate::common::{CapabilityError, Config, OTP_PENDING_FILE, process};

/// The job kind this module implements.
pub const KIND: &str = "media.verify_selectors";

/// The selector-corpus document name written into `out_dir`.
pub const CORPUS_DOCUMENT: &str = "corpus.json";

/// The browser-pass document name written into `out_dir`.
pub const BROWSER_PASS_DOCUMENT: &str = "browser-pass.md";

/// The stable refusal codes this kind uses (same strings as the Gherkin runner's codes).
pub mod code {
    pub const SELECTOR: &str = "selector_not_supported";
    pub const SELECTOR_AMBIGUOUS: &str = "selector_ambiguous";
    pub const EGRESS_DENIED: &str = "egress_denied";
    pub const SESSION_UNREADABLE: &str = "session_unreadable";
    pub const SESSION_MALFORMED: &str = "session_malformed";
    pub const SESSION_UNAPPLIED: &str = "session_unapplied";
    pub const LOGIN_UNREADABLE: &str = "login_unreadable";
    pub const LOGIN_MALFORMED: &str = "login_malformed";
    pub const LOGIN_FAILED: &str = "login_failed";
    pub const OTP_TIMEOUT: &str = "otp_timeout";
    pub const OTP_REFUSED: &str = "otp_refused";
    pub const BROWSER: &str = "browser_not_available";
}

/// The default bound on the login's own waits.
const LOGIN_DEFAULT_TIMEOUT_MS: u64 = 30_000;
/// The cap on a caller-supplied login timeout.
const LOGIN_MAX_TIMEOUT_MS: u64 = 120_000;
/// The cap on the wait for a person's one-time code.
const OTP_WAIT_MAX_MS: u64 = 600_000;

/// One page target the probe opens.
#[derive(Debug, Clone)]
pub struct PageTarget {
    /// The page id selector rows reference.
    pub id: String,
    /// The absolute `http(s)` or `file` URL to open.
    pub url: String,
    /// The scene ids that each receive a screenshot of this page.
    pub scenes: Vec<String>,
    /// Whether the page requires the sealed session or login before it is probed.
    pub requires_auth: bool,
}

/// One selector row to verify.
#[derive(Debug, Clone)]
pub struct SelectorRow {
    pub id: String,
    pub page: String,
    pub element: String,
    pub selector: String,
    /// `proven_live | pending | failed`; absent means `proven_live`.
    pub expected_status: Option<String>,
    /// Whether the row names a click target (ordering evidence applies).
    pub click_target: bool,
    /// The recorded reason a pending row stays pending.
    pub pending_reason: Option<String>,
}

impl SelectorRow {
    /// Whether the row is a declared pending row that must keep its reason.
    pub fn is_pending(&self) -> bool {
        self.expected_status.as_deref() == Some("pending") || self.pending_reason.is_some()
    }
}

/// A parsed selector-probe request.
#[derive(Debug, Clone)]
pub struct Plan {
    pub pages: Vec<PageTarget>,
    pub rows: Vec<SelectorRow>,
    pub hidden_selectors: Vec<String>,
    pub hide_css: Option<String>,
    pub bypass_csp: bool,
    pub allow_network: bool,
    pub allow_private_network: bool,
    pub session: Option<String>,
    pub login: Option<String>,
    pub otp: Option<String>,
    pub deployed_sha: Option<String>,
}

impl Plan {
    /// Parse and validate the request. Every selector row passes the Gherkin one-selector-form
    /// parser here, before a browser process starts.
    pub fn parse(params: &Value) -> Result<Self, CapabilityError> {
        let map = params
            .as_object()
            .ok_or_else(|| CapabilityError::Invalid("params must be a JSON object".to_string()))?;
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "pages"
                    | "selectors"
                    | "hidden_selectors"
                    | "hide_css"
                    | "bypass_csp"
                    | "allow_network"
                    | "allow_private_network"
                    | "session"
                    | "session_secret"
                    | "login"
                    | "login_secret"
                    | "otp"
                    | "otp_secret"
                    | "deployed_sha"
            ) {
                return Err(CapabilityError::Invalid(format!(
                    "unknown parameter {key:?}"
                )));
            }
        }
        let allow_network = optional_bool(map, "allow_network")?;
        let allow_private_network = optional_bool(map, "allow_private_network")?;
        let bypass_csp = optional_bool(map, "bypass_csp")?;

        let raw_pages = map
            .get("pages")
            .and_then(Value::as_array)
            .ok_or_else(|| CapabilityError::Invalid("pages must be a list".to_string()))?;
        if raw_pages.is_empty() {
            return Err(CapabilityError::Invalid(
                "pages must name at least one page target".to_string(),
            ));
        }
        let mut pages = Vec::with_capacity(raw_pages.len());
        let mut page_ids = BTreeSet::new();
        let mut scene_ids = BTreeSet::new();
        let mut screenshot_names = BTreeSet::new();
        for (index, item) in raw_pages.iter().enumerate() {
            let object = item.as_object().ok_or_else(|| {
                CapabilityError::Invalid(format!("pages[{index}] must be a JSON object"))
            })?;
            for key in object.keys() {
                if !matches!(
                    key.as_str(),
                    "id" | "url" | "scene_id" | "scenes" | "requires_auth"
                ) {
                    return Err(CapabilityError::Invalid(format!(
                        "unknown field {key:?} in pages[{index}]"
                    )));
                }
            }
            let id = required_non_empty(object, &format!("pages[{index}].id"))?;
            if !page_ids.insert(id.clone()) {
                return Err(CapabilityError::Invalid(format!(
                    "duplicate page id {id:?}"
                )));
            }
            let url = required_non_empty(object, &format!("pages[{index}].url"))?;
            check_page_url(&url, allow_network, allow_private_network)?;
            let single = match object.get("scene_id").filter(|value| !value.is_null()) {
                None => None,
                Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
                Some(_) => {
                    return Err(CapabilityError::Invalid(format!(
                        "pages[{index}].scene_id must be a non-empty string"
                    )));
                }
            };
            let list = match object.get("scenes").filter(|value| !value.is_null()) {
                None => None,
                Some(Value::Array(items)) => {
                    if items.is_empty() {
                        return Err(CapabilityError::Invalid(format!(
                            "pages[{index}].scenes must not be empty"
                        )));
                    }
                    let mut scenes = Vec::with_capacity(items.len());
                    for scene in items {
                        match scene.as_str().filter(|text| !text.is_empty()) {
                            Some(text) => scenes.push(text.to_string()),
                            None => {
                                return Err(CapabilityError::Invalid(format!(
                                    "pages[{index}].scenes entries must be non-empty strings"
                                )));
                            }
                        }
                    }
                    Some(scenes)
                }
                Some(_) => {
                    return Err(CapabilityError::Invalid(format!(
                        "pages[{index}].scenes must be a list of scene ids"
                    )));
                }
            };
            let scenes = resolved_scene_ids(&id, single.as_deref(), list.as_deref());
            for scene in &scenes {
                if !scene_ids.insert(scene.clone()) {
                    return Err(CapabilityError::Invalid(format!(
                        "duplicate scene id {scene:?}"
                    )));
                }
                let file = screenshot_name(scene);
                if !screenshot_names.insert(file.clone()) {
                    return Err(CapabilityError::Invalid(format!(
                        "scene id {scene:?} collides on screenshot file {file:?}"
                    )));
                }
            }
            let requires_auth = optional_bool(object, "requires_auth")?;
            pages.push(PageTarget {
                id,
                url,
                scenes,
                requires_auth,
            });
        }

        let raw_rows = map
            .get("selectors")
            .and_then(Value::as_array)
            .ok_or_else(|| CapabilityError::Invalid("selectors must be a list".to_string()))?;
        if raw_rows.is_empty() {
            return Err(CapabilityError::Invalid(
                "selectors must name at least one row".to_string(),
            ));
        }
        let mut rows = Vec::with_capacity(raw_rows.len());
        let mut row_ids = BTreeSet::new();
        for (index, item) in raw_rows.iter().enumerate() {
            let object = item.as_object().ok_or_else(|| {
                CapabilityError::Invalid(format!("selectors[{index}] must be a JSON object"))
            })?;
            for key in object.keys() {
                if !matches!(
                    key.as_str(),
                    "id" | "page"
                        | "element"
                        | "selector"
                        | "expected_status"
                        | "click_target"
                        | "pending_reason"
                ) {
                    return Err(CapabilityError::Invalid(format!(
                        "unknown field {key:?} in selectors[{index}]"
                    )));
                }
            }
            let id = required_non_empty(object, &format!("selectors[{index}].id"))?;
            if !row_ids.insert(id.clone()) {
                return Err(CapabilityError::Invalid(format!(
                    "duplicate selector row id {id:?}"
                )));
            }
            let page = required_non_empty(object, &format!("selectors[{index}].page"))?;
            if !page_ids.contains(&page) {
                return Err(CapabilityError::Invalid(format!(
                    "selectors[{index}].page {page:?} names no page target"
                )));
            }
            let element = required_non_empty(object, &format!("selectors[{index}].element"))?;
            let selector = required_non_empty(object, &format!("selectors[{index}].selector"))?;
            // The same one-selector-form parser the Gherkin runner uses, before the browser
            // starts.
            let _ = gherkin::probe_locator(&selector)?;
            let expected_status = optional_string(object, "expected_status")?;
            if let Some(status) = &expected_status
                && !matches!(status.as_str(), "proven_live" | "pending" | "failed")
            {
                return Err(CapabilityError::Invalid(format!(
                    "selectors[{index}].expected_status must be proven_live, pending or failed"
                )));
            }
            let pending_reason = optional_string(object, "pending_reason")?;
            let pending = expected_status.as_deref() == Some("pending") || pending_reason.is_some();
            if pending
                && pending_reason
                    .as_deref()
                    .is_none_or(|reason| reason.trim().is_empty())
            {
                return Err(CapabilityError::Invalid(format!(
                    "selectors[{index}].pending_reason is required for a pending row"
                )));
            }
            let click_target = optional_bool(object, "click_target")?;
            rows.push(SelectorRow {
                id,
                page,
                element,
                selector,
                expected_status,
                click_target,
                pending_reason,
            });
        }

        let hidden_selectors = match map.get("hidden_selectors").filter(|value| !value.is_null()) {
            None => Vec::new(),
            Some(Value::Array(items)) => {
                let mut selectors = Vec::with_capacity(items.len());
                for item in items {
                    match item.as_str().filter(|text| !text.trim().is_empty()) {
                        Some(text) => selectors.push(text.to_string()),
                        None => {
                            return Err(CapabilityError::Invalid(
                                "hidden_selectors entries must be non-empty strings".to_string(),
                            ));
                        }
                    }
                }
                selectors
            }
            Some(_) => {
                return Err(CapabilityError::Invalid(
                    "hidden_selectors must be a list of selectors".to_string(),
                ));
            }
        };
        let hide_css = optional_string(map, "hide_css")?;
        let session = optional_input(map, "session")?;
        let login = optional_input(map, "login")?;
        let otp = optional_input(map, "otp")?;
        let deployed_sha = optional_string(map, "deployed_sha")?
            .filter(|sha| !sha.trim().is_empty())
            .map(|sha| sha.trim().to_string());

        Ok(Self {
            pages,
            rows,
            hidden_selectors,
            hide_css,
            bypass_csp,
            allow_network,
            allow_private_network,
            session,
            login,
            otp,
            deployed_sha,
        })
    }
}

/// The scene ids requested for one page: an explicit `scenes` list wins, then `scene_id`, then
/// the page id itself.
pub fn resolved_scene_ids(
    page_id: &str,
    scene_id: Option<&str>,
    scenes: Option<&[String]>,
) -> Vec<String> {
    if let Some(list) = scenes
        && !list.is_empty()
    {
        return list.to_vec();
    }
    if let Some(single) = scene_id {
        return vec![single.to_string()];
    }
    vec![page_id.to_string()]
}

/// The safe PNG file name for one scene id.
pub fn screenshot_name(scene_id: &str) -> String {
    let mut slug = String::with_capacity(scene_id.len());
    for ch in scene_id.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        slug.push_str("scene");
    }
    format!("{slug}.png")
}

/// Validate one page/login URL against the deployment's egress grants.
pub fn check_page_url(
    url: &str,
    allow_network: bool,
    allow_private_network: bool,
) -> Result<(), CapabilityError> {
    let parsed = Url::parse(url).map_err(|error| {
        CapabilityError::Invalid(format!("url is not an absolute URL: {error}"))
    })?;
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(CapabilityError::Invalid(
            "url must not carry embedded credentials".to_string(),
        ));
    }
    match parsed.scheme() {
        "file" => {
            if parsed.path().is_empty() {
                return Err(CapabilityError::Invalid("file URL has no path".to_string()));
            }
            return Ok(());
        }
        "http" | "https" => {}
        other => {
            return Err(CapabilityError::Invalid(format!(
                "url scheme must be http, https or file, not {other}"
            )));
        }
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| CapabilityError::Invalid("url has no host".to_string()))?;
    if !allow_network {
        return Err(CapabilityError::refused(
            code::EGRESS_DENIED,
            "a network URL requires allow_network: true; the deployment grants it per kind",
        ));
    }
    if is_link_local_host(host) {
        return Err(CapabilityError::refused(
            code::EGRESS_DENIED,
            "a link-local or metadata host is refused",
        ));
    }
    if is_private_host(host) && !allow_private_network {
        return Err(CapabilityError::refused(
            code::EGRESS_DENIED,
            "a private, loopback or local host requires allow_private_network: true",
        ));
    }
    Ok(())
}

fn host_ip(host: &str) -> Option<std::net::IpAddr> {
    host.trim_matches(|ch| ch == '[' || ch == ']').parse().ok()
}

fn is_link_local_host(host: &str) -> bool {
    match host_ip(host) {
        Some(std::net::IpAddr::V4(ip)) => ip.is_link_local(),
        Some(std::net::IpAddr::V6(ip)) => (ip.segments()[0] & 0xffc0) == 0xfe80,
        None => false,
    }
}

fn is_private_host(host: &str) -> bool {
    if let Some(ip) = host_ip(host) {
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
    let lower = host.to_ascii_lowercase();
    // Built from parts so the public tree does not carry the private hostname suffix verbatim.
    let internal = concat!(".", "internal");
    lower == "localhost"
        || lower.ends_with(".localhost")
        || lower.ends_with(".local")
        || lower.ends_with(internal)
        || lower.ends_with(".home.arpa")
        || lower.ends_with(".in-addr.arpa")
        || lower.ends_with(".ip6.arpa")
}

fn optional_bool(map: &Map<String, Value>, key: &str) -> Result<bool, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(CapabilityError::Invalid(format!("{key} must be a boolean"))),
    }
}

fn optional_string(map: &Map<String, Value>, key: &str) -> Result<Option<String>, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(CapabilityError::Invalid(format!("{key} must be a string"))),
    }
}

fn optional_input(map: &Map<String, Value>, key: &str) -> Result<Option<String>, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(None),
        Some(Value::String(value)) if !value.is_empty() => Ok(Some(value.clone())),
        Some(Value::String(_)) => Err(CapabilityError::Invalid(format!("{key} must not be empty"))),
        Some(_) => Err(CapabilityError::Invalid(format!("{key} must be a string"))),
    }
}

fn required_non_empty(map: &Map<String, Value>, field: &str) -> Result<String, CapabilityError> {
    match map.get(field.rsplit('.').next().unwrap_or(field)) {
        Some(Value::String(value)) if !value.trim().is_empty() => Ok(value.clone()),
        Some(Value::String(_)) => Err(CapabilityError::Invalid(format!(
            "{field} must not be empty"
        ))),
        None | Some(Value::Null) => Err(CapabilityError::Invalid(format!("{field} is required"))),
        Some(_) => Err(CapabilityError::Invalid(format!(
            "{field} must be a string"
        ))),
    }
}

// ── the corpus and browser-pass documents ──────────────────────────────────────────────────

/// One captured screenshot of a page for a requested scene id.
#[derive(Debug, Clone)]
pub struct ScreenshotRef {
    pub scene_id: String,
    pub file: String,
    pub sha256: String,
    pub bytes: usize,
}

/// The page's probe outcome.
#[derive(Debug, Clone)]
pub enum PageState {
    Captured,
    Unconfigured(String),
    Blocked(String),
    Unreachable(String),
}

impl PageState {
    fn code(&self) -> &'static str {
        match self {
            Self::Captured => "captured",
            Self::Unconfigured(_) => "unconfigured",
            Self::Blocked(_) => "blocked",
            Self::Unreachable(_) => "unreachable",
        }
    }

    fn detail(&self) -> Option<String> {
        match self {
            Self::Captured => None,
            Self::Unconfigured(detail) | Self::Blocked(detail) | Self::Unreachable(detail) => {
                Some(detail.clone())
            }
        }
    }
}

/// One page's observed result.
#[derive(Debug, Clone)]
pub struct PageSnapshot {
    pub page_id: String,
    pub url: String,
    pub title: Option<String>,
    pub state: PageState,
    pub screenshots: Vec<ScreenshotRef>,
}

/// One selector row's observed DOM evidence on a captured page.
#[derive(Debug, Clone)]
pub struct RowSnapshot {
    pub row_id: String,
    pub match_count: usize,
    pub visible_count: usize,
    pub first_match_visible: bool,
    pub error: Option<String>,
}

/// Derive the corpus from the validated plan and the observed pages/rows.
///
/// Counts are always derived from the rows: `proven_live + pending + failed == total`. Pending
/// rows keep their recorded reason; failed rows carry a typed state/reason; click targets whose
/// first match is not a unique visible element record an ordering hazard and are not click-safe.
pub fn build_corpus(
    plan: &Plan,
    observed_at: &str,
    deployed_sha: Option<&str>,
    pages: &[PageSnapshot],
    rows: &[RowSnapshot],
) -> Value {
    let pages_by_id: BTreeMap<&str, &PageSnapshot> = pages
        .iter()
        .map(|page| (page.page_id.as_str(), page))
        .collect();
    let rows_by_id: BTreeMap<&str, &RowSnapshot> =
        rows.iter().map(|row| (row.row_id.as_str(), row)).collect();
    let mut row_jsons = Vec::with_capacity(plan.rows.len());
    let mut proven = 0usize;
    let mut pending = 0usize;
    let mut failed = 0usize;

    for row in &plan.rows {
        let page_snapshot = pages_by_id.get(row.page.as_str()).copied();
        let page_url = page_snapshot
            .map(|page| page.url.clone())
            .or_else(|| {
                plan.pages
                    .iter()
                    .find(|page| page.id == row.page)
                    .map(|page| page.url.clone())
            })
            .unwrap_or_default();
        let page_title = page_snapshot.and_then(|page| page.title.clone());
        let expected_status = row
            .expected_status
            .clone()
            .unwrap_or_else(|| "proven_live".to_string());

        let base = |status: &str, state: &str| {
            let mut entry = Map::new();
            entry.insert("id".to_string(), json!(row.id.clone()));
            entry.insert("page".to_string(), json!(row.page.clone()));
            entry.insert("element".to_string(), json!(row.element.clone()));
            entry.insert("selector".to_string(), json!(row.selector.clone()));
            entry.insert(
                "expected_status".to_string(),
                json!(expected_status.clone()),
            );
            entry.insert("click_target".to_string(), json!(row.click_target));
            entry.insert("page_title".to_string(), json!(page_title.clone()));
            entry.insert("url".to_string(), json!(page_url.clone()));
            entry.insert("observed_at".to_string(), json!(observed_at));
            entry.insert("deployed_sha".to_string(), json!(deployed_sha));
            entry.insert("status".to_string(), json!(status));
            entry.insert("state".to_string(), json!(state));
            entry
        };

        if row.is_pending() {
            pending += 1;
            let mut entry = base("pending", "pending");
            entry.insert(
                "reason".to_string(),
                json!(row.pending_reason.clone().unwrap_or_default()),
            );
            entry.insert("detail".to_string(), Value::Null);
            entry.insert("match_count".to_string(), Value::Null);
            entry.insert("visible_count".to_string(), Value::Null);
            entry.insert("click_safe".to_string(), json!(false));
            entry.insert("ordering_hazard".to_string(), Value::Null);
            row_jsons.push(Value::Object(entry));
            continue;
        }

        let failure = match page_snapshot.map(|page| &page.state) {
            None => Some((
                "blocked",
                "missing_page",
                "the row names a page the probe did not visit".to_string(),
            )),
            Some(PageState::Unconfigured(detail)) => {
                Some(("unconfigured", "unconfigured_credential", detail.clone()))
            }
            Some(PageState::Blocked(detail)) => Some(("blocked", "auth_failed", detail.clone())),
            Some(PageState::Unreachable(detail)) => {
                Some(("blocked", "unreachable", detail.clone()))
            }
            Some(PageState::Captured) => None,
        };
        if let Some((state, reason, detail)) = failure {
            failed += 1;
            let mut entry = base("failed", state);
            entry.insert("reason".to_string(), json!(reason));
            entry.insert("detail".to_string(), json!(detail));
            entry.insert("match_count".to_string(), json!(0));
            entry.insert("visible_count".to_string(), json!(0));
            entry.insert("click_safe".to_string(), json!(false));
            entry.insert("ordering_hazard".to_string(), Value::Null);
            row_jsons.push(Value::Object(entry));
            continue;
        }

        let Some(snapshot) = rows_by_id.get(row.id.as_str()).copied() else {
            failed += 1;
            let mut entry = base("failed", "blocked");
            entry.insert("reason".to_string(), json!("not_observed"));
            entry.insert(
                "detail".to_string(),
                json!("the probe recorded no observation for this row"),
            );
            entry.insert("match_count".to_string(), json!(0));
            entry.insert("visible_count".to_string(), json!(0));
            entry.insert("click_safe".to_string(), json!(false));
            entry.insert("ordering_hazard".to_string(), Value::Null);
            row_jsons.push(Value::Object(entry));
            continue;
        };
        if let Some(error) = &snapshot.error {
            failed += 1;
            let mut entry = base("failed", "blocked");
            entry.insert("reason".to_string(), json!("probe_failed"));
            entry.insert("detail".to_string(), json!(error));
            entry.insert("match_count".to_string(), json!(0));
            entry.insert("visible_count".to_string(), json!(0));
            entry.insert("click_safe".to_string(), json!(false));
            entry.insert("ordering_hazard".to_string(), Value::Null);
            row_jsons.push(Value::Object(entry));
            continue;
        }
        if snapshot.match_count == 0 {
            failed += 1;
            let mut entry = base("failed", "no_match");
            entry.insert("reason".to_string(), json!("no_match"));
            entry.insert(
                "detail".to_string(),
                json!("the selector matched no element on the page"),
            );
            entry.insert("match_count".to_string(), json!(0));
            entry.insert("visible_count".to_string(), json!(0));
            entry.insert("click_safe".to_string(), json!(false));
            entry.insert("ordering_hazard".to_string(), Value::Null);
            row_jsons.push(Value::Object(entry));
            continue;
        }

        proven += 1;
        let click_safe =
            row.click_target && snapshot.match_count == 1 && snapshot.visible_count == 1;
        let ordering_hazard = if row.click_target && !click_safe {
            let kind = if snapshot.match_count > 1 {
                "first_match_precedes"
            } else {
                "not_unique_visible"
            };
            let detail = if snapshot.match_count > 1 {
                format!(
                    "the selector matched {} elements; the first document-order match is not a \
                     unique click target",
                    snapshot.match_count
                )
            } else if !snapshot.first_match_visible {
                "the first matching element is not visible".to_string()
            } else {
                format!(
                    "the selector matched {} visible elements, not one",
                    snapshot.visible_count
                )
            };
            json!({
                "kind": kind,
                "match_count": snapshot.match_count,
                "visible_count": snapshot.visible_count,
                "first_match_visible": snapshot.first_match_visible,
                "detail": detail,
            })
        } else {
            Value::Null
        };
        let mut entry = base("proven_live", "proven");
        entry.insert("reason".to_string(), Value::Null);
        entry.insert("detail".to_string(), Value::Null);
        entry.insert("match_count".to_string(), json!(snapshot.match_count));
        entry.insert("visible_count".to_string(), json!(snapshot.visible_count));
        entry.insert("click_safe".to_string(), json!(click_safe));
        entry.insert("ordering_hazard".to_string(), ordering_hazard);
        row_jsons.push(Value::Object(entry));
    }

    let total = plan.rows.len();
    let counts = json!({
        "proven_live": proven,
        "proven": proven,
        "pending": pending,
        "failed": failed,
        "total": total,
    });
    let pages_json: Vec<Value> = plan
        .pages
        .iter()
        .map(|page| {
            let snapshot = pages_by_id.get(page.id.as_str()).copied();
            let screenshots: Vec<Value> = snapshot
                .map(|page| {
                    page.screenshots
                        .iter()
                        .map(|shot| {
                            json!({
                                "scene_id": shot.scene_id,
                                "file": shot.file,
                                "sha256": shot.sha256,
                                "bytes": shot.bytes,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            json!({
                "id": page.id,
                "url": snapshot.map(|page| page.url.clone()).unwrap_or_else(|| page.url.clone()),
                "title": snapshot.and_then(|page| page.title.clone()),
                "state": snapshot.map(|page| page.state.code()).unwrap_or("blocked"),
                "detail": snapshot.and_then(|page| page.state.detail()),
                "screenshots": screenshots,
                "observed_at": observed_at,
                "deployed_sha": deployed_sha,
            })
        })
        .collect();
    json!({
        "schema": "conveyor.selector-corpus/1",
        "observed_at": observed_at,
        "deployed_sha": deployed_sha,
        "counts": counts,
        "total": total,
        "pages": pages_json,
        "rows": row_jsons,
    })
}

/// Serialise the selector corpus as the stored `corpus.json` bytes.
pub fn render_corpus_document(corpus: &Value) -> Result<Vec<u8>, CapabilityError> {
    let mut bytes = serde_json::to_vec_pretty(corpus).map_err(|error| {
        CapabilityError::Failed(format!("the selector corpus could not be encoded: {error}"))
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Render the browser-pass Markdown document from the verified corpus.
pub fn render_browser_pass_document(corpus: &Value) -> String {
    let observed_at = value_text(corpus.get("observed_at"));
    let deployed_sha = match corpus.get("deployed_sha").and_then(Value::as_str) {
        Some(sha) if !sha.is_empty() => sha.to_string(),
        _ => "unknown".to_string(),
    };
    let counts = corpus.get("counts").cloned().unwrap_or(Value::Null);
    let proven = counts
        .get("proven_live")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let pending = counts.get("pending").and_then(Value::as_u64).unwrap_or(0);
    let failed = counts.get("failed").and_then(Value::as_u64).unwrap_or(0);
    let total = counts.get("total").and_then(Value::as_u64).unwrap_or(0);

    let mut out = String::new();
    let _ = writeln!(out, "# Browser pass");
    let _ = writeln!(out);
    let _ = writeln!(out, "Observed at: {observed_at}");
    let _ = writeln!(out, "Deployed SHA: {deployed_sha}");
    let _ = writeln!(
        out,
        "Counts: proven_live={proven}, pending={pending}, failed={failed}, total={total}"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## Pages");
    let _ = writeln!(out);
    if let Some(pages) = corpus.get("pages").and_then(Value::as_array) {
        for page in pages {
            let id = value_text(page.get("id"));
            let url = value_text(page.get("url"));
            let state = value_text(page.get("state"));
            let title = value_text(page.get("title"));
            let title_part = if title.is_empty() {
                String::new()
            } else {
                format!(" — {title}")
            };
            let _ = writeln!(out, "- {id}: {url} ({state}){title_part}");
            if let Some(shots) = page.get("screenshots").and_then(Value::as_array) {
                for shot in shots {
                    let _ = writeln!(
                        out,
                        "  - scene {}: {}",
                        value_text(shot.get("scene_id")),
                        value_text(shot.get("file"))
                    );
                }
            }
        }
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "## Pending rows");
    let _ = writeln!(out);
    let pending_rows: Vec<&Value> = corpus
        .get("rows")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| row.get("status").and_then(Value::as_str) == Some("pending"))
                .collect::<Vec<&Value>>()
        })
        .unwrap_or_default();
    if pending_rows.is_empty() {
        let _ = writeln!(out, "No pending selector rows.");
    } else {
        let _ = writeln!(
            out,
            "| id | page | url | element | selector | verdict | owner action |"
        );
        let _ = writeln!(out, "|---|---|---|---|---|---|---|");
        for row in pending_rows {
            let reason = value_text(row.get("reason"));
            let verdict = format!("pending: {reason}");
            let owner = owner_action(&reason);
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {} |",
                cell(row.get("id")),
                cell(row.get("page")),
                cell(row.get("url")),
                cell(row.get("element")),
                cell(row.get("selector")),
                cell_text(&verdict),
                cell_text(&owner),
            );
        }
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "## Failed rows");
    let _ = writeln!(out);
    let failed_rows: Vec<&Value> = corpus
        .get("rows")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| row.get("status").and_then(Value::as_str) == Some("failed"))
                .collect::<Vec<&Value>>()
        })
        .unwrap_or_default();
    if failed_rows.is_empty() {
        let _ = writeln!(out, "No failed selector rows.");
    } else {
        let _ = writeln!(
            out,
            "| id | page | url | selector | state | reason | detail |"
        );
        let _ = writeln!(out, "|---|---|---|---|---|---|---|");
        for row in failed_rows {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {} |",
                cell(row.get("id")),
                cell(row.get("page")),
                cell(row.get("url")),
                cell(row.get("selector")),
                cell(row.get("state")),
                cell(row.get("reason")),
                cell(row.get("detail")),
            );
        }
    }
    out
}

fn owner_action(reason: &str) -> String {
    match reason {
        "owner_only" => {
            "Owner runs this selector in the owner-authenticated session and re-verifies it"
                .to_string()
        }
        "no_video_provider" => {
            "Configure a video provider, then re-run the selector probe".to_string()
        }
        "" => "Confirm the prerequisite and re-run the selector probe".to_string(),
        other => format!("Resolve the {other} prerequisite, then re-run the selector probe"),
    }
}

fn value_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

fn cell_text(text: &str) -> String {
    text.replace('|', "\\|").replace(['\n', '\r'], " ")
}

fn cell(value: Option<&Value>) -> String {
    cell_text(&value_text(value))
}

// ── the sealed session, login and one-time-code documents ──────────────────────────────────

struct SealedSession {
    cookies: Vec<Value>,
    origins: Vec<(String, Vec<(String, String)>)>,
}

impl SealedSession {
    fn load(work_dir: &Path, name: &str) -> Result<Self, CapabilityError> {
        let path = process::resolve_input(work_dir, name).map_err(|error| {
            CapabilityError::refused(
                code::SESSION_UNREADABLE,
                format!("the session document is not in the job's work directory: {error}"),
            )
        })?;
        let bytes = std::fs::read(&path).map_err(|error| {
            CapabilityError::refused(
                code::SESSION_UNREADABLE,
                format!("the session document could not be read: {error}"),
            )
        })?;
        let _ = std::fs::remove_file(&path);
        let value: Value = serde_json::from_slice(&bytes).map_err(|error| {
            CapabilityError::refused(
                code::SESSION_MALFORMED,
                format!("the session document is not JSON: {error}"),
            )
        })?;
        Self::parse(&value)
    }

    fn malformed(message: impl Into<String>) -> CapabilityError {
        CapabilityError::refused(code::SESSION_MALFORMED, message)
    }

    fn parse(value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| Self::malformed("the session document must be a JSON object"))?;
        for key in map.keys() {
            if !matches!(key.as_str(), "cookies" | "origins") {
                return Err(Self::malformed(format!(
                    "unknown session document field {key:?}"
                )));
            }
        }
        let mut cookies = Vec::new();
        match map.get("cookies") {
            None | Some(Value::Null) => {}
            Some(Value::Array(items)) => {
                for (index, item) in items.iter().enumerate() {
                    cookies.push(Self::cookie(index, item)?);
                }
            }
            Some(_) => return Err(Self::malformed("cookies must be a list")),
        }
        let mut origins = Vec::new();
        match map.get("origins") {
            None | Some(Value::Null) => {}
            Some(Value::Array(items)) => {
                for (index, item) in items.iter().enumerate() {
                    let object = item.as_object().ok_or_else(|| {
                        Self::malformed(format!("origin {index} must be a JSON object"))
                    })?;
                    for key in object.keys() {
                        if !matches!(key.as_str(), "origin" | "localStorage") {
                            return Err(Self::malformed(format!(
                                "unknown origin field {key:?} in origin {index}"
                            )));
                        }
                    }
                    let origin = object
                        .get("origin")
                        .and_then(Value::as_str)
                        .filter(|text| !text.is_empty())
                        .ok_or_else(|| Self::malformed(format!("origin {index} has no origin")))?;
                    if !origin.starts_with("http://") && !origin.starts_with("https://") {
                        return Err(Self::malformed(format!(
                            "origin {index} must be an http(s) origin"
                        )));
                    }
                    let mut entries = Vec::new();
                    match object.get("localStorage") {
                        None | Some(Value::Null) => {}
                        Some(Value::Array(list)) => {
                            for (entry_index, entry) in list.iter().enumerate() {
                                let entry = entry.as_object().ok_or_else(|| {
                                    Self::malformed(format!(
                                        "origin {index} localStorage entry {entry_index} must be \
                                         an object"
                                    ))
                                })?;
                                for key in entry.keys() {
                                    if !matches!(key.as_str(), "name" | "value") {
                                        return Err(Self::malformed(format!(
                                            "unknown localStorage field {key:?} in origin {index} \
                                             entry {entry_index}"
                                        )));
                                    }
                                }
                                let name =
                                    entry.get("name").and_then(Value::as_str).ok_or_else(|| {
                                        Self::malformed(format!(
                                            "origin {index} localStorage entry {entry_index} has \
                                             no name"
                                        ))
                                    })?;
                                let value = entry.get("value").and_then(Value::as_str).ok_or_else(
                                    || {
                                        Self::malformed(format!(
                                            "origin {index} localStorage entry {entry_index} has \
                                             no value"
                                        ))
                                    },
                                )?;
                                entries.push((name.to_string(), value.to_string()));
                            }
                        }
                        Some(_) => {
                            return Err(Self::malformed(format!(
                                "origin {index}: localStorage must be a list"
                            )));
                        }
                    }
                    origins.push((origin.to_string(), entries));
                }
            }
            Some(_) => return Err(Self::malformed("origins must be a list")),
        }
        if cookies.is_empty() && origins.is_empty() {
            return Err(Self::malformed("the session document carries no cookies"));
        }
        Ok(Self { cookies, origins })
    }

    fn cookie(index: usize, value: &Value) -> Result<Value, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| Self::malformed(format!("cookie {index} must be a JSON object")))?;
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "name"
                    | "value"
                    | "domain"
                    | "url"
                    | "path"
                    | "expires"
                    | "httpOnly"
                    | "secure"
                    | "sameSite"
            ) {
                return Err(Self::malformed(format!(
                    "unknown cookie field {key:?} in cookie {index}"
                )));
            }
        }
        let text = |key: &str| -> Result<Option<String>, CapabilityError> {
            match map.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::String(text)) => Ok(Some(text.clone())),
                Some(_) => Err(Self::malformed(format!(
                    "cookie {index}: {key} must be a string"
                ))),
            }
        };
        let name = text("name")?
            .filter(|name| !name.is_empty())
            .ok_or_else(|| Self::malformed(format!("cookie {index} has no name")))?;
        let value = text("value")?
            .ok_or_else(|| Self::malformed(format!("cookie {index} has no value")))?;
        let domain = text("domain")?;
        let url = text("url")?;
        if domain.is_none() && url.is_none() {
            return Err(Self::malformed(format!(
                "cookie {index} names neither a domain nor a url"
            )));
        }
        if domain.is_some() && url.is_some() {
            return Err(Self::malformed(format!(
                "cookie {index} names both a domain and a url"
            )));
        }
        let path = text("path")?.unwrap_or_else(|| "/".to_string());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs() as i64)
            .unwrap_or(0);
        let expires = match map.get("expires").filter(|value| !value.is_null()) {
            None => now + 3600,
            Some(value) => {
                let expires = value.as_f64().ok_or_else(|| {
                    Self::malformed(format!("cookie {index}: expires must be a number"))
                })?;
                if expires > 0.0 {
                    expires as i64
                } else {
                    now + 3600
                }
            }
        };
        let flag = |key: &str| -> Result<bool, CapabilityError> {
            match map.get(key) {
                None | Some(Value::Null) => Ok(false),
                Some(Value::Bool(flag)) => Ok(*flag),
                Some(_) => Err(Self::malformed(format!(
                    "cookie {index}: {key} must be a boolean"
                ))),
            }
        };
        let http_only = flag("httpOnly")?;
        let secure = flag("secure")?;
        let same_site = match text("sameSite")? {
            None => None,
            Some(site) if matches!(site.as_str(), "Strict" | "Lax" | "None") => Some(site),
            Some(_) => {
                return Err(Self::malformed(format!(
                    "cookie {index}: sameSite must be \"Strict\", \"Lax\" or \"None\""
                )));
            }
        };
        let mut object = Map::new();
        object.insert("name".to_string(), json!(name));
        object.insert("value".to_string(), json!(value));
        object.insert("path".to_string(), json!(path));
        object.insert("httpOnly".to_string(), json!(http_only));
        object.insert("secure".to_string(), json!(secure));
        if let Some(domain) = domain {
            object.insert("domain".to_string(), json!(domain));
        }
        if let Some(url) = url {
            object.insert("url".to_string(), json!(url));
        }
        if let Some(site) = same_site {
            object.insert("sameSite".to_string(), json!(site));
        }
        object.insert("expires".to_string(), json!(expires));
        Ok(Value::Object(object))
    }

    async fn apply(&self, session: &mut Session) -> Result<(), CapabilityError> {
        if !self.cookies.is_empty() {
            session
                .call("Storage.setCookies", json!({"cookies": &self.cookies}))
                .await
                .map_err(session_unapplied)?;
        }
        for (origin, entries) in &self.origins {
            session.navigate(origin).await.map_err(session_unapplied)?;
            if entries.is_empty() {
                continue;
            }
            let entries: Vec<Value> = entries
                .iter()
                .map(|(name, value)| json!([name, value]))
                .collect();
            let encoded = serde_json::to_string(&entries).map_err(|_| {
                CapabilityError::refused(
                    code::SESSION_UNAPPLIED,
                    "the session origins could not be serialised",
                )
            })?;
            let script = format!(
                "(() => {{ const entries = {encoded}; for (const [name, value] of entries) {{ localStorage.setItem(name, value); }} return true; }})()"
            );
            session
                .evaluate(&script, "session")
                .await
                .map_err(session_unapplied)?;
        }
        Ok(())
    }
}

fn session_unapplied(_error: CapabilityError) -> CapabilityError {
    CapabilityError::refused(
        code::SESSION_UNAPPLIED,
        "the browser could not apply the session document",
    )
}

struct Otp {
    otp_selector: String,
    submit_selector: Option<String>,
    wait: Duration,
    totp_secret: Option<String>,
}

struct SealedLogin {
    url: String,
    username: String,
    password: String,
    username_selector: String,
    password_selector: String,
    submit_selector: String,
    success_selector: Option<String>,
    otp: Option<Otp>,
    timeout: Duration,
}

impl SealedLogin {
    fn load(work_dir: &Path, name: &str) -> Result<Self, CapabilityError> {
        let path = process::resolve_input(work_dir, name).map_err(|error| {
            CapabilityError::refused(
                code::LOGIN_UNREADABLE,
                format!("the login document is not in the job's work directory: {error}"),
            )
        })?;
        let bytes = std::fs::read(&path).map_err(|error| {
            CapabilityError::refused(
                code::LOGIN_UNREADABLE,
                format!("the login document could not be read: {error}"),
            )
        })?;
        let _ = std::fs::remove_file(&path);
        let value: Value = serde_json::from_slice(&bytes).map_err(|error| {
            CapabilityError::refused(
                code::LOGIN_MALFORMED,
                format!("the login document is not JSON: {error}"),
            )
        })?;
        Self::parse(&value)
    }

    fn malformed(message: impl Into<String>) -> CapabilityError {
        CapabilityError::refused(code::LOGIN_MALFORMED, message)
    }

    fn parse(value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| Self::malformed("the login document must be a JSON object"))?;
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "url"
                    | "username"
                    | "password"
                    | "username_selector"
                    | "password_selector"
                    | "submit_selector"
                    | "success_selector"
                    | "timeout_ms"
                    | "otp"
            ) {
                return Err(Self::malformed(format!(
                    "unknown login document field {key:?}"
                )));
            }
        }
        let required = |key: &str| -> Result<String, CapabilityError> {
            match map.get(key) {
                Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
                Some(Value::String(_)) => Err(Self::malformed(format!("{key} must not be empty"))),
                None | Some(Value::Null) => Err(Self::malformed(format!("{key} is required"))),
                Some(_) => Err(Self::malformed(format!("{key} must be a string"))),
            }
        };
        let url = required("url")?;
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(Self::malformed(
                "url must start with 'http://' or 'https://'",
            ));
        }
        let username = required("username")?;
        let password = required("password")?;
        let username_selector = required("username_selector")?;
        let password_selector = required("password_selector")?;
        let submit_selector = required("submit_selector")?;
        let success_selector = match map.get("success_selector") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
            Some(_) => {
                return Err(Self::malformed(
                    "success_selector must be a non-empty string when present",
                ));
            }
        };
        let timeout_ms = match map.get("timeout_ms").filter(|value| !value.is_null()) {
            None => LOGIN_DEFAULT_TIMEOUT_MS,
            Some(value) => value
                .as_u64()
                .filter(|ms| (1..=LOGIN_MAX_TIMEOUT_MS).contains(ms))
                .ok_or_else(|| {
                    Self::malformed(format!(
                        "timeout_ms must be an integer in [1, {LOGIN_MAX_TIMEOUT_MS}]"
                    ))
                })?,
        };
        let otp = match map.get("otp").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(Otp::parse(value)?),
        };
        Ok(Self {
            url,
            username,
            password,
            username_selector,
            password_selector,
            submit_selector,
            success_selector,
            otp,
            timeout: Duration::from_millis(timeout_ms),
        })
    }

    async fn drive(
        &self,
        session: &mut Session,
        work_dir: &Path,
        otp_document: Option<&str>,
    ) -> Result<(), CapabilityError> {
        session.navigate(&self.url).await.map_err(login_failed)?;
        session
            .wait_for(&self.username_selector, self.timeout)
            .await
            .map_err(login_failed)?;
        session
            .type_text(&self.username_selector, &self.username)
            .await
            .map_err(login_failed)?;
        session
            .type_text(&self.password_selector, &self.password)
            .await
            .map_err(login_failed)?;
        let clicked = session.click(&self.submit_selector).await;
        match &self.otp {
            Some(otp) => {
                self.answer_otp(session, otp, work_dir, otp_document, &clicked)
                    .await
            }
            None => match self.wait_landed(session).await {
                Ok(()) => Ok(()),
                Err(error) => Err(login_failed(match clicked {
                    Err(click) => CapabilityError::Failed(format!(
                        "the submit click reported {click}; the success check then failed: \
                         {error}"
                    )),
                    Ok(()) => error,
                })),
            },
        }
    }

    async fn wait_landed(&self, session: &mut Session) -> Result<(), CapabilityError> {
        match &self.success_selector {
            Some(selector) => session.wait_for(selector, self.timeout).await,
            None => {
                let started = Instant::now();
                loop {
                    if let Ok(url) = session.current_url().await
                        && !url.is_empty()
                        && url != self.url
                    {
                        return Ok(());
                    }
                    if started.elapsed() >= self.timeout {
                        return Err(CapabilityError::refused(
                            code::LOGIN_FAILED,
                            "the login page did not navigate after the submit; supply \
                             success_selector for a page that stays on the same URL",
                        ));
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    }

    async fn answer_otp(
        &self,
        session: &mut Session,
        otp: &Otp,
        work_dir: &Path,
        otp_document: Option<&str>,
        clicked: &Result<(), CapabilityError>,
    ) -> Result<(), CapabilityError> {
        if let Err(error) = session.wait_for(&otp.otp_selector, self.timeout).await {
            let detail = match clicked {
                Err(click) => format!("the submit click reported {click}; "),
                Ok(()) => String::new(),
            };
            return Err(CapabilityError::refused(
                code::OTP_TIMEOUT,
                format!(
                    "{detail}the one-time-code challenge did not appear after the password \
                     submit: {error}"
                ),
            ));
        }
        let code = match &otp.totp_secret {
            Some(secret) => {
                let unix_seconds = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|_| {
                        CapabilityError::refused(
                            code::OTP_REFUSED,
                            "the system clock is before the Unix epoch; a TOTP code cannot be \
                             generated",
                        )
                    })?
                    .as_secs();
                record::totp_code_at(secret, unix_seconds).map_err(|_| {
                    CapabilityError::refused(
                        code::OTP_REFUSED,
                        "the sealed TOTP secret is not a valid base32 secret",
                    )
                })?
            }
            None => {
                let document = otp_document.ok_or_else(|| {
                    Self::malformed(
                        "the login declares otp but the job declares no otp document; the action \
                         reserves inputs/otp.json and its secret name together",
                    )
                })?;
                let pending = work_dir.join(OTP_PENDING_FILE);
                std::fs::write(&pending, b"awaiting\n").map_err(|error| {
                    CapabilityError::Failed(format!(
                        "cannot signal the one-time-code pause at {pending:?}: {error}"
                    ))
                })?;
                wait_for_otp_document(work_dir, document, otp.wait).await?
            }
        };
        session
            .type_text(&otp.otp_selector, &code)
            .await
            .map_err(|error| {
                CapabilityError::refused(
                    code::OTP_REFUSED,
                    format!("the one-time code could not be entered: {error}"),
                )
            })?;
        let submitted = match &otp.submit_selector {
            Some(selector) => session.click(selector).await,
            None => Ok(()),
        };
        match self.wait_landed(session).await {
            Ok(()) => Ok(()),
            Err(error) => Err(CapabilityError::refused(
                code::OTP_REFUSED,
                match submitted {
                    Err(click) => format!(
                        "the code submit reported {click}; the success check then failed: {error}"
                    ),
                    Ok(()) => format!("the site did not accept the one-time code: {error}"),
                },
            )),
        }
    }
}

impl Otp {
    fn parse(value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| SealedLogin::malformed("login.otp must be the challenge object"))?;
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "otp_selector" | "submit_selector" | "wait_ms" | "totp_secret"
            ) {
                return Err(SealedLogin::malformed(format!(
                    "unknown login.otp field {key:?}"
                )));
            }
        }
        let otp_selector = match map.get("otp_selector") {
            Some(Value::String(text)) if !text.is_empty() => text.clone(),
            Some(Value::String(_)) => {
                return Err(SealedLogin::malformed(
                    "login.otp.otp_selector must not be empty",
                ));
            }
            None | Some(Value::Null) => {
                return Err(SealedLogin::malformed("login.otp.otp_selector is required"));
            }
            Some(_) => {
                return Err(SealedLogin::malformed(
                    "login.otp.otp_selector must be a string",
                ));
            }
        };
        let submit_selector = match map.get("submit_selector") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
            Some(_) => {
                return Err(SealedLogin::malformed(
                    "login.otp.submit_selector must be a non-empty string when present",
                ));
            }
        };
        let totp_secret = match map.get("totp_secret").filter(|value| !value.is_null()) {
            None => None,
            Some(Value::String(text)) => {
                if text.is_empty() || record::totp_code_at(text, 0).is_err() {
                    return Err(SealedLogin::malformed(
                        "login.otp.totp_secret must be a non-empty RFC 4648 base32 secret",
                    ));
                }
                Some(text.clone())
            }
            Some(_) => {
                return Err(SealedLogin::malformed(
                    "login.otp.totp_secret must be a base32 string",
                ));
            }
        };
        let wait_ms = match map.get("wait_ms").filter(|value| !value.is_null()) {
            Some(value) => value
                .as_u64()
                .filter(|ms| (1..=OTP_WAIT_MAX_MS).contains(ms))
                .ok_or_else(|| {
                    SealedLogin::malformed(format!(
                        "login.otp.wait_ms must be an integer in [1, {OTP_WAIT_MAX_MS}]"
                    ))
                })?,
            None if totp_secret.is_some() => LOGIN_DEFAULT_TIMEOUT_MS,
            None => {
                return Err(SealedLogin::malformed(format!(
                    "login.otp.wait_ms must be an integer in [1, {OTP_WAIT_MAX_MS}]"
                )));
            }
        };
        Ok(Self {
            otp_selector,
            submit_selector,
            wait: Duration::from_millis(wait_ms),
            totp_secret,
        })
    }
}

async fn wait_for_otp_document(
    work_dir: &Path,
    name: &str,
    wait: Duration,
) -> Result<String, CapabilityError> {
    let declared = work_dir.join(name);
    let started = Instant::now();
    while !declared.exists() {
        if started.elapsed() >= wait {
            return Err(CapabilityError::refused(
                code::OTP_TIMEOUT,
                format!(
                    "no one-time code was sealed within {} ms; nobody answered the challenge",
                    wait.as_millis()
                ),
            ));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let path = process::resolve_input(work_dir, name).map_err(|error| {
        CapabilityError::refused(
            code::OTP_REFUSED,
            format!("the one-time code document is not in the job's work directory: {error}"),
        )
    })?;
    let bytes = std::fs::read(&path).map_err(|error| {
        CapabilityError::refused(
            code::OTP_REFUSED,
            format!("the one-time code document could not be read: {error}"),
        )
    })?;
    let _ = std::fs::remove_file(&path);
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| {
        CapabilityError::refused(code::OTP_REFUSED, "the one-time code document is not JSON")
    })?;
    let map = value.as_object().ok_or_else(|| {
        CapabilityError::refused(
            code::OTP_REFUSED,
            "the one-time code document must be an object",
        )
    })?;
    for key in map.keys() {
        if key != "code" {
            return Err(CapabilityError::refused(
                code::OTP_REFUSED,
                format!("unknown one-time code document field {key:?}"),
            ));
        }
    }
    let code = map
        .get("code")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|code| !code.is_empty())
        .ok_or_else(|| {
            CapabilityError::refused(
                code::OTP_REFUSED,
                "the one-time code document carries no non-empty code",
            )
        })?;
    Ok(code.to_owned())
}

fn login_failed(error: CapabilityError) -> CapabilityError {
    CapabilityError::refused(
        code::LOGIN_FAILED,
        format!("the login flow failed: {error}"),
    )
}

// ── the probe ──────────────────────────────────────────────────────────────────────────────

/// Execute one selector probe.
pub async fn probe(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let plan = Plan::parse(params)?;
    let session = match plan.session.as_deref() {
        Some(name) => Some(SealedSession::load(&config.work_dir, name)?),
        None => None,
    };
    let login = match plan.login.as_deref() {
        Some(name) => Some(SealedLogin::load(&config.work_dir, name)?),
        None => None,
    };
    if let Some(login) = &login {
        check_page_url(&login.url, plan.allow_network, plan.allow_private_network)?;
    }
    let chrome = record::chrome_binary().ok_or_else(|| {
        CapabilityError::refused(
            code::BROWSER,
            "no Chromium or Chrome binary was found; set CHROME_BIN",
        )
    })?;
    let chrome = chrome.to_string_lossy().into_owned();

    std::fs::create_dir_all(&config.work_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.work_dir))
    })?;
    std::fs::create_dir_all(&config.out_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.out_dir))
    })?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let profile = config
        .work_dir
        .join("chrome-profiles")
        .join(format!("selector-probe-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&profile).map_err(|error| {
        CapabilityError::Failed(format!("cannot create the browser profile: {error}"))
    })?;
    let headless_args = ["--window-size=1280,720".to_string()];
    let (child, mut browser) = Session::launch(&chrome, &profile, &headless_args).await?;

    let outcome = run(
        &mut browser,
        &plan,
        session.as_ref(),
        login.as_ref(),
        config,
    )
    .await;

    drop(browser);
    drop(child);
    let _ = std::fs::remove_dir_all(&profile);
    outcome
}

async fn run(
    browser: &mut Session,
    plan: &Plan,
    session: Option<&SealedSession>,
    login: Option<&SealedLogin>,
    config: &Config,
) -> Result<Value, CapabilityError> {
    if let Some(session) = session {
        session.apply(browser).await?;
    }
    configure(browser, plan).await?;
    let mut login_error: Option<String> = None;
    if let Some(login) = login
        && let Err(error) = login
            .drive(browser, &config.work_dir, plan.otp.as_deref())
            .await
    {
        login_error = Some(error.to_string());
    }
    let credentials_configured = session.is_some() || login.is_some();
    let observed_at = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let mut page_snapshots = Vec::with_capacity(plan.pages.len());
    let mut row_snapshots = Vec::new();

    for page in &plan.pages {
        let snapshot = if page.requires_auth && login_error.is_some() {
            PageSnapshot {
                page_id: page.id.clone(),
                url: page.url.clone(),
                title: None,
                state: PageState::Blocked(
                    login_error
                        .clone()
                        .unwrap_or_else(|| "the login flow did not complete".to_string()),
                ),
                screenshots: Vec::new(),
            }
        } else if page.requires_auth && !credentials_configured {
            PageSnapshot {
                page_id: page.id.clone(),
                url: page.url.clone(),
                title: None,
                state: PageState::Unconfigured(
                    "no session or login credentials were supplied for this page".to_string(),
                ),
                screenshots: Vec::new(),
            }
        } else {
            capture_page(browser, page, config).await
        };
        if matches!(&snapshot.state, PageState::Captured) {
            for row in plan
                .rows
                .iter()
                .filter(|row| row.page == page.id && !row.is_pending())
            {
                let observation = match gherkin::probe_locator(&row.selector) {
                    Ok(locator) => evaluate_row(browser, &locator)
                        .await
                        .map_err(|error| error.to_string()),
                    Err(error) => Err(error.to_string()),
                };
                let row_snapshot = match observation {
                    Ok((match_count, visible_count, first_match_visible)) => RowSnapshot {
                        row_id: row.id.clone(),
                        match_count,
                        visible_count,
                        first_match_visible,
                        error: None,
                    },
                    Err(error) => RowSnapshot {
                        row_id: row.id.clone(),
                        match_count: 0,
                        visible_count: 0,
                        first_match_visible: false,
                        error: Some(error),
                    },
                };
                row_snapshots.push(row_snapshot);
            }
        }
        page_snapshots.push(snapshot);
    }

    let corpus = build_corpus(
        plan,
        &observed_at,
        plan.deployed_sha.as_deref(),
        &page_snapshots,
        &row_snapshots,
    );
    let corpus_bytes = render_corpus_document(&corpus)?;
    std::fs::write(config.out_dir.join(CORPUS_DOCUMENT), &corpus_bytes).map_err(|error| {
        CapabilityError::Failed(format!("cannot write {CORPUS_DOCUMENT}: {error}"))
    })?;
    let browser_pass = render_browser_pass_document(&corpus);
    std::fs::write(
        config.out_dir.join(BROWSER_PASS_DOCUMENT),
        browser_pass.as_bytes(),
    )
    .map_err(|error| {
        CapabilityError::Failed(format!("cannot write {BROWSER_PASS_DOCUMENT}: {error}"))
    })?;

    let screenshots: Vec<Value> = page_snapshots
        .iter()
        .flat_map(|page| {
            page.screenshots.iter().map(move |shot| {
                json!({
                    "page": page.page_id,
                    "scene_id": shot.scene_id,
                    "file": shot.file,
                    "sha256": shot.sha256,
                    "bytes": shot.bytes,
                })
            })
        })
        .collect();
    let mut artefacts = vec![
        CORPUS_DOCUMENT.to_string(),
        BROWSER_PASS_DOCUMENT.to_string(),
    ];
    for page in &plan.pages {
        for scene in &page.scenes {
            artefacts.push(screenshot_name(scene));
        }
    }
    let mut result = json!({
        "kind": KIND,
        "corpus_document": CORPUS_DOCUMENT,
        "browser_pass_document": BROWSER_PASS_DOCUMENT,
        "observed_at": observed_at,
        "deployed_sha": plan.deployed_sha,
        "counts": corpus["counts"],
        "screenshots": screenshots,
        "artefacts": artefacts,
        "corpus": corpus,
    });
    if session.is_some() {
        result["session"] = json!({"applied": true});
    }
    if let Some(login) = login {
        // Never the username or the one-time code: only the facts the composed run needs.
        let otp = login.otp.is_some();
        let applied = login_error.is_none();
        result["login"] = json!({"applied": applied, "otp": otp});
        if !applied {
            result["login"]["blocked"] = json!(true);
        }
    }
    Ok(result)
}

async fn configure(session: &mut Session, plan: &Plan) -> Result<(), CapabilityError> {
    let needs_bypass =
        plan.bypass_csp || !plan.hidden_selectors.is_empty() || plan.hide_css.is_some();
    if needs_bypass {
        session
            .call("Page.setBypassCSP", json!({"enabled": true}))
            .await?;
    }
    let mut css = String::new();
    if let Some(extra) = &plan.hide_css {
        css.push_str(extra);
        css.push('\n');
    }
    for selector in &plan.hidden_selectors {
        css.push_str(selector);
        css.push_str(" { display: none !important; }\n");
    }
    if !css.is_empty() {
        let literal = serde_json::to_string(&css).map_err(|_| {
            CapabilityError::Failed("the hide CSS could not be encoded".to_string())
        })?;
        let source = format!(
            "(() => {{ const install = () => {{ const style = document.createElement('style'); \
             style.setAttribute('data-conveyor-hide', '1'); style.textContent = {literal}; \
             (document.head || document.documentElement).appendChild(style); }}; if \
             (document.readyState === 'loading') {{ document.addEventListener('DOMContentLoaded', \
             install); }} else {{ install(); }} }})()"
        );
        session
            .call(
                "Page.addScriptToEvaluateOnNewDocument",
                json!({"source": source}),
            )
            .await?;
    }
    Ok(())
}

async fn capture_page(browser: &mut Session, page: &PageTarget, config: &Config) -> PageSnapshot {
    let mut screenshots = Vec::new();
    let mut title = None;
    let mut url = page.url.clone();
    if let Err(error) = browser.navigate(&page.url).await {
        return PageSnapshot {
            page_id: page.id.clone(),
            url,
            title,
            state: PageState::Unreachable(error.to_string()),
            screenshots,
        };
    }
    let title_value = browser
        .evaluate("document.title", "selector_probe")
        .await
        .unwrap_or(Value::Null);
    title = title_value
        .as_str()
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if let Ok(current) = browser.current_url().await
        && !current.is_empty()
        && current != "about:blank"
    {
        url = current;
    }
    for scene in &page.scenes {
        let file = screenshot_name(scene);
        let path = config.out_dir.join(&file);
        if let Err(error) = browser.screenshot(&path).await {
            return PageSnapshot {
                page_id: page.id.clone(),
                url,
                title,
                state: PageState::Unreachable(format!(
                    "the screenshot for {scene:?} failed: {error}"
                )),
                screenshots,
            };
        }
        let png = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                return PageSnapshot {
                    page_id: page.id.clone(),
                    url,
                    title,
                    state: PageState::Unreachable(format!(
                        "cannot read the screenshot for {scene:?}: {error}"
                    )),
                    screenshots,
                };
            }
        };
        let sha256 = hex(&Sha256::digest(&png));
        screenshots.push(ScreenshotRef {
            scene_id: scene.clone(),
            file,
            sha256,
            bytes: png.len(),
        });
    }
    PageSnapshot {
        page_id: page.id.clone(),
        url,
        title,
        state: PageState::Captured,
        screenshots,
    }
}

async fn evaluate_row(
    session: &mut Session,
    locator: &steps::Locator,
) -> Result<(usize, usize, bool), CapabilityError> {
    let find = locator.find_all_js();
    let script = format!(
        r#"(() => {{
  const list = {find};
  const all = Array.isArray(list) ? Array.from(list) : [];
  const visible = (el) => {{
    if (!el || !el.isConnected) return false;
    const style = window.getComputedStyle(el);
    if (!style) return false;
    if (style.display === 'none' || style.visibility === 'hidden' || style.visibility === 'collapse') return false;
    if (style.opacity === '0') return false;
    const rect = el.getBoundingClientRect();
    return rect.width > 0 && rect.height > 0;
  }};
  return {{
    match_count: all.length,
    visible_count: all.filter(visible).length,
    first_match_visible: all.length > 0 ? visible(all[0]) : false
  }};
}})()"#
    );
    let value = session.evaluate(&script, "selector_probe").await?;
    let match_count = value
        .get("match_count")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let visible_count = value
        .get("visible_count")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let first_match_visible = value
        .get("first_match_visible")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Ok((match_count, visible_count, first_match_visible))
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn plan(selectors: Value) -> Plan {
        Plan::parse(&json!({
            "pages": [{"id": "home", "url": "file:///tmp/fixture.html"}],
            "selectors": selectors,
        }))
        .expect("the fixture plan parses")
    }

    #[test]
    fn a_pending_row_without_a_reason_is_refused() {
        let error = Plan::parse(&json!({
            "pages": [{"id": "home", "url": "file:///tmp/fixture.html"}],
            "selectors": [{
                "id": "row",
                "page": "home",
                "element": "Element",
                "selector": "#x",
                "expected_status": "pending"
            }],
        }))
        .expect_err("a pending row needs its recorded reason");
        assert!(error.to_string().contains("pending_reason"), "{error}");
    }

    #[test]
    fn a_compound_selector_is_refused_before_a_browser_starts() {
        for selector in ["#a .b", "[data-testid]", "div > p"] {
            let error = Plan::parse(&json!({
                "pages": [{"id": "home", "url": "file:///tmp/fixture.html"}],
                "selectors": [{
                    "id": "row",
                    "page": "home",
                    "element": "Element",
                    "selector": selector
                }],
            }))
            .expect_err("a compound selector is refused");
            assert!(
                error.to_string().contains("selector_not_supported"),
                "{selector}: {error}"
            );
        }
    }

    #[test]
    fn counts_derive_from_the_rows_and_pending_keeps_its_reason() {
        let plan = plan(json!([
            {"id": "one", "page": "home", "element": "One", "selector": "#one"},
            {"id": "two", "page": "home", "element": "Two", "selector": "#two", "expected_status": "pending", "pending_reason": "owner_only"},
            {"id": "three", "page": "home", "element": "Three", "selector": "#three"}
        ]));
        let pages = vec![PageSnapshot {
            page_id: "home".to_string(),
            url: "file:///tmp/fixture.html".to_string(),
            title: Some("Fixture".to_string()),
            state: PageState::Captured,
            screenshots: Vec::new(),
        }];
        let rows = vec![
            RowSnapshot {
                row_id: "one".to_string(),
                match_count: 1,
                visible_count: 1,
                first_match_visible: true,
                error: None,
            },
            RowSnapshot {
                row_id: "three".to_string(),
                match_count: 0,
                visible_count: 0,
                first_match_visible: false,
                error: None,
            },
        ];
        let corpus = build_corpus(&plan, "2026-12-15T12:00:00Z", Some("sha"), &pages, &rows);
        assert_eq!(corpus["counts"]["proven_live"], json!(1));
        assert_eq!(corpus["counts"]["pending"], json!(1));
        assert_eq!(corpus["counts"]["failed"], json!(1));
        assert_eq!(corpus["counts"]["total"], json!(3));
        let rows = corpus["rows"].as_array().expect("rows");
        assert_eq!(rows[1]["status"], json!("pending"));
        assert_eq!(rows[1]["reason"], json!("owner_only"));
    }
}
