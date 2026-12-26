#![forbid(unsafe_code)]
//! The webscraper's read actions (T14, SPEC_V2 §11.2/§11.9; ADR 0006 §4, ADR 0007).
//!
//! `apps/research` is two binaries with two destinations. This module declares the **scraper**
//! (`conveyor-research`) only: its two POST operations, `/api/scrape/url` and `/api/scrape/bulk`,
//! are static-path calls with no authentication, which is exactly what the external engine can
//! dispatch.
//!
//! The **media** binary (`conveyor-research-media`) is declared by
//! [`crate::integrations::media_discovery`], not here, and the split is by destination rather than
//! by preference: two binaries, two toolkits.
//!
//! What remains true of the media surface is *only* the path shape. The media service takes the
//! tenant's `media_discovery.token` bearer in `X-Tenant-Id` (or `Authorization`) since #688,
//! which is exactly what the engine sends for the canonical BYO service
//! (`apps/research/src/media/tenant.rs:71-95`, `crates/actions/src/invoke.rs`), so the auth
//! objection that once stood in this comment is no longer accurate. The by-id
//! operations (`/api/items/{item_id}`, `/api/collections/{collection_id}`,
//! `/api/score/report/{session_id}`) still cannot be declared: `HandlerRef` has no path templating
//! and a GET carries no body. They stay provenance `DROP` until the service serves body-carrying
//! POST reads (#1674).
//!
//! Every input is the app's own request body, closed at the top level: an unknown field is a
//! `422` from the engine's schema validation before any call reaches the service. The app
//! validates the same constraints again (a required URL, the scraper enum, the timeout), so the
//! declaration and the implementation cannot drift silently.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::Duration;

use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;

use crate::ActionRegistration;
use crate::invoke::ActionError;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Confirm, Effect, HandlerRef, Schema, SchemaRef,
    Scope, Tenancy,
};

/// Every scraper read carries the integrations read scope.
const READ: &[Scope] = &[Scope::IntegrationsRead];

/// The service alias; its base URL is `CONVEYOR_EXTERNAL_WEBSCRAPER_URL`.
const SERVICE: &str = "webscraper";

/// The upstream document, passed through unchanged.
///
/// The conveyor does not re-model another service's answer: it validates nothing, rewrites
/// nothing and stores nothing. A typed copy would drift the day the service adds a field.
fn passthrough_output() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The webscraper's document, passed through unchanged.",
        "additionalProperties": true
    })
}

/// Build one read spec. The input is the operation's own request body.
const fn spec(
    name: &'static str,
    path: &'static str,
    timeout_ms: u32,
    input: fn() -> Schema,
) -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed(name),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(input),
        output: SchemaRef::Compiled(passthrough_output),
        scopes: Cow::Borrowed(READ),
        idempotent: true,
        timeout_ms,
        effect: Effect::Read,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(SERVICE),
            method: Cow::Borrowed("POST"),
            path: Cow::Borrowed(path),
            auth: None,
            auth_optional: false,
            upload: None,
        },
    }
}

/// `POST /api/scrape/url` (the app's `ScrapeRequest`).
///
/// The nested extraction/virtual-scroll/auth documents are the app's own shapes: they are passed
/// through as JSON so this declaration cannot freeze a configuration the app evolves, while the
/// top-level field set stays closed.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub(crate) struct ScrapeIn {
    /// The page to fetch.
    url: String,
    /// `playwright | scrapy | httpx | curl_cffi | auto`; the app defaults to `auto`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scraper_type: Option<String>,
    /// Render JavaScript before extracting; the app defaults to false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    javascript_enabled: Option<bool>,
    /// The fetch timeout in seconds; the app defaults to 30.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    timeout: Option<f64>,
    /// Wait for this selector before extracting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wait_for_selector: Option<String>,
    /// `load | domcontentloaded | networkidle | commit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wait_until: Option<String>,
    /// Capture a screenshot with the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    screenshot: Option<bool>,
    /// The viewport width; the app defaults to 1920.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    viewport_width: Option<u32>,
    /// The viewport height; the app defaults to 1080.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    viewport_height: Option<u32>,
    /// A custom user agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_agent: Option<String>,
    /// Extra request headers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    headers: Option<BTreeMap<String, String>>,
    /// Request cookies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cookies: Option<BTreeMap<String, String>>,
    /// A query that selects the links to follow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    link_query: Option<String>,
    /// Rank links by their relevance score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sort_links_by_score: Option<bool>,
    /// Use the stealth profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stealth: Option<bool>,
    /// Delay between requests, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    delay: Option<f64>,
    /// Download the page's images.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    download_images: Option<bool>,
    /// The app's `ExtractionSchema` document (baseSelector, name, fields).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    extraction_schema: Option<serde_json::Value>,
    /// Bypass the cache for this request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    no_cache: Option<bool>,
    /// The app's `VirtualScrollConfig` document (container_selector, scroll_count, scroll_by, wait_ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    virtual_scroll: Option<serde_json::Value>,
    /// The app's `AuthConfig` document (credential_id, login_url, selectors, type, wait_timeout_ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    auth_config: Option<serde_json::Value>,
    /// The app brief's review lens, carried with an inspect request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    review_lens: Option<String>,
    /// Competitor URLs from the app brief, carried with an inspect request.
    #[serde(default)]
    competitor_urls: Vec<String>,
}

pub(crate) fn scrape_input() -> Schema {
    schemars::schema_for!(ScrapeIn)
}

/// `POST /api/scrape/bulk` (the app's `BulkScrapeRequest`).
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct BulkIn {
    /// The pages to fetch.
    urls: Vec<String>,
    /// `playwright | scrapy | httpx | curl_cffi | auto`; the app defaults to `auto`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scraper_type: Option<String>,
    /// Render JavaScript before extracting; the app defaults to false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    javascript_enabled: Option<bool>,
    /// The fetch timeout in seconds; the app defaults to 30.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    timeout: Option<f64>,
    /// Follow links found on each page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    follow_links: Option<bool>,
    /// The crawl depth when following links; the app defaults to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max_depth: Option<u32>,
    /// Restrict the crawl to these domains.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allowed_domains: Option<Vec<String>>,
    /// A query that selects the links to follow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    link_query: Option<String>,
    /// Rank links by their relevance score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sort_links_by_score: Option<bool>,
    /// Delay between requests, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    delay: Option<f64>,
    /// Download each page's images.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    download_images: Option<bool>,
    /// The app's `ExtractionSchema` document (baseSelector, name, fields).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    extraction_schema: Option<serde_json::Value>,
    /// Capture a screenshot with each page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    screenshot: Option<bool>,
    /// Use the stealth profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stealth: Option<bool>,
    /// The app's `VirtualScrollConfig` document (container_selector, scroll_count, scroll_by, wait_ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    virtual_scroll: Option<serde_json::Value>,
    /// Wait for this selector before extracting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wait_for_selector: Option<String>,
    /// `load | domcontentloaded | networkidle | commit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wait_until: Option<String>,
    /// The app's `AuthConfig` document (credential_id, login_url, selectors, type, wait_timeout_ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    auth_config: Option<serde_json::Value>,
}

fn bulk_input() -> Schema {
    schemars::schema_for!(BulkIn)
}

/// `webscraper.scrape_url` — fetch one page and return its text, links and extracted data.
fn scrape_url() -> ActionSpec {
    spec(
        "webscraper.scrape_url",
        "/api/scrape/url",
        120_000,
        scrape_input,
    )
}
inventory::submit! { ActionRegistration::new(scrape_url) }

/// `webscraper.scrape_bulk` — fetch a set of pages, optionally following links.
fn scrape_bulk() -> ActionSpec {
    spec(
        "webscraper.scrape_bulk",
        "/api/scrape/bulk",
        300_000,
        bulk_input,
    )
}
inventory::submit! { ActionRegistration::new(scrape_bulk) }

// ── the scraper transport used by the analysis actions ───────────────────────────────────

/// The webscraper service's base URL for this tenant: the tenant's registered destination first,
/// then `CONVEYOR_EXTERNAL_WEBSCRAPER_URL`. `None` when neither is configured.
pub(crate) async fn webscraper_base(conn: &mut PgConnection, tenant: TenantId) -> Option<String> {
    let registered =
        conveyor_store::tenant_service_endpoint::destination(&mut *conn, tenant, SERVICE)
            .await
            .map_err(|error| {
                tracing::warn!(%error, service = SERVICE, "read the tenant webscraper destination");
            })
            .ok()
            .flatten();
    registered.or_else(|| crate::invoke::service_url(SERVICE))
}

/// One page the webscraper read: its HTML and the URL the response finally came from.
pub(crate) struct ScrapedPage {
    /// The page's HTML.
    pub html: String,
    /// The final URL after redirects; the requested URL when the response names none.
    pub final_url: String,
}

/// Fetch one page through the webscraper (`POST /api/scrape/url`) and return its HTML.
pub(crate) async fn scrape_html(
    base: &str,
    request: &Value,
    action: &str,
) -> Result<String, ActionError> {
    Ok(scrape_page(base, request, action).await?.html)
}

/// Fetch one page through the webscraper (`POST /api/scrape/url`) and return its HTML and final URL.
///
/// The request is the scraper's own `ScrapeRequest` document. Neither the request (which may
/// carry an auth header or cookie) nor the upstream response body is echoed in any error, so a
/// credential can never leak through a refusal. The transport owns its timeout and error mapping.
pub(crate) async fn scrape_page(
    base: &str,
    request: &Value,
    action: &str,
) -> Result<ScrapedPage, ActionError> {
    let endpoint = format!("{}/api/scrape/url", base.trim_end_matches('/'));
    let http = crate::integrations::research_evidence::research_http(Duration::from_secs(60));
    let response = http
        .post(&endpoint)
        .json(request)
        .send()
        .await
        .map_err(|error| {
            if error.is_timeout() {
                ActionError::new(
                    504,
                    "webscraper-timeout",
                    format!("{action}: the webscraper did not answer within its timeout"),
                )
            } else {
                ActionError::upstream_unreachable(SERVICE)
            }
        })?;
    let status = response.status();
    if !status.is_success() {
        let code = status.as_u16();
        if status.is_client_error() {
            return Err(ActionError::new(
                code,
                "webscraper-refused",
                format!("{action}: the webscraper refused the page read (HTTP {code})"),
            ));
        }
        return Err(ActionError::upstream_failed(SERVICE, code));
    }
    let body: Value = response
        .json()
        .await
        .map_err(|_| ActionError::upstream_failed(SERVICE, 502))?;
    if body.get("error").is_some_and(|error| !error.is_null())
        || body.get("status").and_then(Value::as_str) == Some("failed")
    {
        return Err(ActionError::new(
            502,
            "webscraper-fetch-failed",
            format!("{action}: the webscraper reported a failed page read"),
        ));
    }
    let html = body
        .get("html_content")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let final_url = body
        .get("final_url")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            body.get("url")
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
        })
        .or_else(|| request.get("url").and_then(Value::as_str))
        .unwrap_or_default()
        .to_owned();
    Ok(ScrapedPage { html, final_url })
}

/// One `name=value` pair from a `Set-Cookie` header value or a `Cookie` header element.
fn cookie_pair(raw: &str) -> Option<(String, String)> {
    let first = raw.split(';').next()?.trim();
    let (name, value) = first.split_once('=')?;
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    Some((name.to_owned(), value.trim().to_owned()))
}

/// Parse a `Cookie` header value (`a=1; b=2`) into the webscraper's cookie map.
pub(crate) fn parse_cookie_header(header: &str) -> BTreeMap<String, String> {
    let mut cookies = BTreeMap::new();
    for part in header.split(';') {
        if let Some((name, value)) = cookie_pair(part) {
            cookies.insert(name, value);
        }
    }
    cookies
}

/// Authenticate against a login endpoint before a protected page is read.
///
/// Sends the form-encoded credentials only to `login_url` and returns the `Set-Cookie` pairs the
/// answer carries. The response body is never read or logged, and an error names only the status.
pub(crate) async fn login_cookies(
    login_url: &str,
    username: Option<&str>,
    password: &str,
    action: &str,
) -> Result<BTreeMap<String, String>, ActionError> {
    let mut form: BTreeMap<String, String> = BTreeMap::new();
    if let Some(username) = username {
        form.insert("username".to_owned(), username.to_owned());
    }
    form.insert("password".to_owned(), password.to_owned());
    let http = crate::integrations::research_evidence::research_http(Duration::from_secs(30));
    let response = http
        .post(login_url)
        .form(&form)
        .send()
        .await
        .map_err(|error| {
            if error.is_timeout() {
                ActionError::new(
                    504,
                    "auth-login-timeout",
                    format!("{action}: the login endpoint did not answer within its timeout"),
                )
            } else {
                ActionError::new(
                    502,
                    "auth-login-failed",
                    format!("{action}: the login endpoint could not be reached"),
                )
            }
        })?;
    let status = response.status();
    if !status.is_success() {
        return Err(ActionError::new(
            502,
            "auth-login-failed",
            format!(
                "{action}: the login endpoint refused the authentication request (HTTP {})",
                status.as_u16()
            ),
        ));
    }
    let mut cookies = BTreeMap::new();
    for value in response.headers().get_all("set-cookie").iter() {
        if let Ok(raw) = value.to_str()
            && let Some((name, cookie_value)) = cookie_pair(raw)
        {
            cookies.insert(name, cookie_value);
        }
    }
    Ok(cookies)
}
