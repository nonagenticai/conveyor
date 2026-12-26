//! `media.qa_page` — browser QA over a stored dist document or a loopback base URL (CONTENT WP3,
//! conveyor#2942).
//!
//! The runner drives one Chromium over the existing CDP [`Session`] (and therefore under the
//! existing `LaunchLock`: one browser per pod). It accepts a page path set, a viewport matrix
//! and click-through expectations, and for every page × viewport pair records:
//!
//! * the HTTP status of the page navigation;
//! * console errors (`Runtime.consoleAPICalled`) and page errors (`Runtime.exceptionThrown`);
//! * failed network requests and failed assets (`Network.loadingFailed`, HTTP ≥ 400);
//! * horizontal overflow (`scrollWidth > clientWidth`);
//! * anchor (fragment) and internal-link targets;
//! * click-through assertions run with a real mouse click;
//! * legibility checks: body-text minimum font size (default 16px), clipped/ellipsis text, a label
//!   overlap heuristic and contrast where computable.
//!
//! The output is deterministic `report.json` plus `screenshots.zip` (stored-only ZIP32 with fixed
//! timestamps), each with a recorded sha256. `allow_network` defaults to `false`: a remote URL is
//! refused by name, a dist document is served from an ephemeral loopback listener, and Chromium's
//! host resolver is disabled for every host but loopback. Per-job page, viewport, click-through
//! and byte caps are enforced before work or before an artefact is written.
//!
//! [`Session`]: crate::browser::cdp::Session

use std::collections::BTreeSet;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use url::Url;

use crate::browser::cdp::Session;
use crate::common::{CapabilityError, Config, process};

/// The capability kind slug.
pub const KIND: &str = "media.qa_page";
/// The deterministic report artefact name.
pub const REPORT_NAME: &str = "report.json";
/// The screenshots archive artefact name.
pub const SCREENSHOTS_NAME: &str = "screenshots.zip";
/// The default body-text minimum font size, in CSS pixels.
pub const DEFAULT_MIN_BODY_FONT_PX: f64 = 16.0;
/// The lowest threshold a caller may request.
pub const MIN_BODY_FONT_PX: f64 = 8.0;
/// The highest threshold a caller may request.
pub const MAX_BODY_FONT_PX: f64 = 32.0;
/// The per-job page cap.
pub const MAX_PAGES: usize = 20;
/// The per-job viewport cap.
pub const MAX_VIEWPORTS: usize = 6;
/// The per-job click-through cap.
pub const MAX_CLICK_THROUGHS: usize = 20;
/// The largest inline/dist document accepted (kept under the runner ConfigMap limit).
pub const MAX_DIST_BYTES: usize = 384 * 1024;
/// The largest `report.json` accepted.
pub const MAX_REPORT_BYTES: usize = 4 * 1024 * 1024;
/// The largest `screenshots.zip` accepted.
pub const MAX_SCREENSHOTS_ZIP_BYTES: usize = 48 * 1024 * 1024;
/// The default viewport matrix when the caller names none.
pub const DEFAULT_VIEWPORTS: [(&str, u32, u32); 2] = [("desktop", 1440, 900), ("mobile", 390, 844)];
/// The smallest accepted viewport dimension.
pub const MIN_VIEWPORT_DIMENSION: u32 = 64;
/// The largest accepted viewport dimension.
pub const MAX_VIEWPORT_DIMENSION: u32 = 4096;
/// The blocking check ids the runner records, in report order.
pub const CHECK_IDS: [&str; 10] = [
    "http_status",
    "console_errors",
    "page_errors",
    "failed_requests",
    "failed_assets",
    "horizontal_overflow",
    "anchors",
    "internal_links",
    "click_through",
    "legibility",
];

/// One viewport in the matrix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Viewport {
    /// Stable name (`desktop`, `mobile`, …).
    pub name: String,
    /// Viewport width in CSS pixels.
    pub width: u32,
    /// Viewport height in CSS pixels.
    pub height: u32,
}

/// One click-through expectation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClickThrough {
    /// The page path the expectation starts on.
    pub page: String,
    /// The CSS selector to click.
    pub selector: String,
    /// The viewport name to use; absent means the first viewport in the matrix.
    pub viewport: Option<String>,
    /// The expected path (or absolute URL) after the click.
    pub expect_url: Option<String>,
    /// The expected visible text after the click.
    pub expect_text: Option<String>,
    /// The selector whose text must contain `expect_text`; absent means the body text.
    pub expect_selector: Option<String>,
}

#[derive(Debug)]
enum Source {
    BaseUrl {
        base: Url,
    },
    Dist {
        path: Option<String>,
        html: Option<String>,
    },
}

#[derive(Debug)]
struct Plan {
    source: Source,
    pages: Vec<String>,
    viewports: Vec<Viewport>,
    click_through: Vec<ClickThrough>,
    allow_network: bool,
    min_body_font_px: f64,
}

impl Plan {
    fn parse(params: &Value) -> Result<Self, CapabilityError> {
        let allow_network = params
            .get("allow_network")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let min_body_font_px = params
            .get("min_body_font_px")
            .and_then(Value::as_f64)
            .unwrap_or(DEFAULT_MIN_BODY_FONT_PX);
        if !min_body_font_px.is_finite()
            || !(MIN_BODY_FONT_PX..=MAX_BODY_FONT_PX).contains(&min_body_font_px)
        {
            return Err(CapabilityError::Invalid(format!(
                "min_body_font_px must be between {MIN_BODY_FONT_PX} and {MAX_BODY_FONT_PX}"
            )));
        }

        let raw_pages = match params.get("pages") {
            None | Some(Value::Null) => vec!["/".to_string()],
            Some(Value::Array(items)) => {
                let mut pages = Vec::with_capacity(items.len());
                for item in items {
                    let page = item.as_str().ok_or_else(|| {
                        CapabilityError::Invalid("pages entries must be strings".to_string())
                    })?;
                    pages.push(page.to_string());
                }
                pages
            }
            Some(_) => {
                return Err(CapabilityError::Invalid(
                    "pages must be an array of page paths".to_string(),
                ));
            }
        };
        if raw_pages.is_empty() {
            return Err(CapabilityError::Invalid(
                "pages must name at least one page path".to_string(),
            ));
        }
        if raw_pages.len() > MAX_PAGES {
            return Err(CapabilityError::refused(
                "page_cap_exceeded",
                format!(
                    "pages has {} entries, over the {MAX_PAGES}-page cap",
                    raw_pages.len()
                ),
            ));
        }
        let mut unique_pages = BTreeSet::new();
        for page in raw_pages {
            unique_pages.insert(validate_page_path(&page)?);
        }
        let pages: Vec<String> = unique_pages.into_iter().collect();

        let viewports = parse_viewports(params)?;
        let click_through = parse_click_through(params, &pages, &viewports)?;

        let base_url = params
            .get("base_url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let dist_path = params
            .get("dist")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let dist_html = params
            .get("dist_html")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty());
        let chosen = usize::from(base_url.is_some())
            + usize::from(dist_path.is_some())
            + usize::from(dist_html.is_some());
        if chosen != 1 {
            return Err(CapabilityError::Invalid(
                "pass exactly one of base_url, dist or dist_html".to_string(),
            ));
        }
        let source = if let Some(raw) = base_url {
            let base = Url::parse(raw).map_err(|error| {
                CapabilityError::Invalid(format!("base_url is not an absolute URL: {error}"))
            })?;
            if !matches!(base.scheme(), "http" | "https") {
                return Err(CapabilityError::Invalid(format!(
                    "base_url scheme must be http or https, not {}",
                    base.scheme()
                )));
            }
            if base.host_str().is_none() {
                return Err(CapabilityError::Invalid("base_url has no host".to_string()));
            }
            if !base.username().is_empty() || base.password().is_some() {
                return Err(CapabilityError::Invalid(
                    "base_url must not carry credentials".to_string(),
                ));
            }
            if !allow_network && !is_loopback_url(&base) {
                return Err(CapabilityError::refused(
                    "remote_url_not_allowed",
                    format!(
                        "remote URL {base:?} refused without allow_network=true; a media job has no egress by default"
                    ),
                ));
            }
            Source::BaseUrl { base }
        } else if let Some(path) = dist_path {
            validate_work_input("dist", path)?;
            Source::Dist {
                path: Some(path.to_string()),
                html: None,
            }
        } else {
            let html = dist_html.unwrap_or_default();
            if html.len() > MAX_DIST_BYTES {
                return Err(CapabilityError::refused(
                    "byte_cap_exceeded",
                    format!(
                        "dist_html is {} bytes, over the {MAX_DIST_BYTES}-byte cap",
                        html.len()
                    ),
                ));
            }
            Source::Dist {
                path: None,
                html: Some(html.to_string()),
            }
        };

        Ok(Self {
            source,
            pages,
            viewports,
            click_through,
            allow_network,
            min_body_font_px,
        })
    }
}

fn validate_page_path(raw: &str) -> Result<String, CapabilityError> {
    if raw.is_empty() || raw.len() > 256 {
        return Err(CapabilityError::Invalid(
            "a page path must be 1-256 characters".to_string(),
        ));
    }
    if !raw.starts_with('/') {
        return Err(CapabilityError::Invalid(format!(
            "page path {raw:?} must start with /"
        )));
    }
    if raw.chars().any(|ch| ch.is_control() || ch.is_whitespace())
        || raw.contains('?')
        || raw.contains('#')
        || raw.contains('\\')
    {
        return Err(CapabilityError::Invalid(format!(
            "page path {raw:?} must be a plain path without query, fragment, backslash or whitespace"
        )));
    }
    let mut trimmed = raw.trim_end_matches('/');
    if trimmed.is_empty() {
        trimmed = "/";
    }
    if trimmed != "/" {
        for segment in trimmed.split('/').skip(1) {
            if segment.is_empty() || segment == "." || segment == ".." {
                return Err(CapabilityError::Invalid(format!(
                    "page path {raw:?} carries an empty, dot or parent segment"
                )));
            }
        }
    }
    Ok(trimmed.to_string())
}

fn validate_work_input(field: &str, value: &str) -> Result<(), CapabilityError> {
    let leaf = value.strip_prefix("inputs/").unwrap_or(value);
    if leaf.is_empty()
        || leaf.len() > 128
        || leaf == "."
        || leaf == ".."
        || !leaf
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
    {
        return Err(CapabilityError::Invalid(format!(
            "{field} must be a work-directory path like inputs/dist.html"
        )));
    }
    Ok(())
}

fn parse_viewports(params: &Value) -> Result<Vec<Viewport>, CapabilityError> {
    let raw = match params.get("viewports") {
        None | Some(Value::Null) => {
            return Ok(DEFAULT_VIEWPORTS
                .iter()
                .map(|(name, width, height)| Viewport {
                    name: (*name).to_string(),
                    width: *width,
                    height: *height,
                })
                .collect());
        }
        Some(Value::Array(items)) => items,
        Some(_) => {
            return Err(CapabilityError::Invalid(
                "viewports must be an array".to_string(),
            ));
        }
    };
    if raw.is_empty() {
        return Err(CapabilityError::Invalid(
            "viewports must name at least one viewport".to_string(),
        ));
    }
    if raw.len() > MAX_VIEWPORTS {
        return Err(CapabilityError::refused(
            "viewport_cap_exceeded",
            format!(
                "viewports has {} entries, over the {MAX_VIEWPORTS}-viewport cap",
                raw.len()
            ),
        ));
    }
    let mut names = BTreeSet::new();
    let mut out = Vec::with_capacity(raw.len());
    for item in raw {
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if name.is_empty()
            || name.len() > 32
            || !name
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
        {
            return Err(CapabilityError::Invalid(format!(
                "viewport name {name:?} must be 1-32 characters of [A-Za-z0-9_-]"
            )));
        }
        if !names.insert(name.clone()) {
            return Err(CapabilityError::Invalid(format!(
                "viewport name {name:?} appears twice"
            )));
        }
        let width = item
            .get("width")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| {
                CapabilityError::Invalid(format!("viewport {name:?} width must be an integer"))
            })?;
        let height = item
            .get("height")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| {
                CapabilityError::Invalid(format!("viewport {name:?} height must be an integer"))
            })?;
        for (field, value) in [("width", width), ("height", height)] {
            if !(MIN_VIEWPORT_DIMENSION..=MAX_VIEWPORT_DIMENSION).contains(&value) {
                return Err(CapabilityError::Invalid(format!(
                    "viewport {name:?} {field} must be between {MIN_VIEWPORT_DIMENSION} and {MAX_VIEWPORT_DIMENSION}"
                )));
            }
        }
        out.push(Viewport {
            name,
            width,
            height,
        });
    }
    out.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(out)
}

fn parse_click_through(
    params: &Value,
    pages: &[String],
    viewports: &[Viewport],
) -> Result<Vec<ClickThrough>, CapabilityError> {
    let raw = match params.get("click_through") {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(items)) => items,
        Some(_) => {
            return Err(CapabilityError::Invalid(
                "click_through must be an array".to_string(),
            ));
        }
    };
    if raw.len() > MAX_CLICK_THROUGHS {
        return Err(CapabilityError::refused(
            "click_through_cap_exceeded",
            format!(
                "click_through has {} entries, over the {MAX_CLICK_THROUGHS}-entry cap",
                raw.len()
            ),
        ));
    }
    let page_set: BTreeSet<&str> = pages.iter().map(String::as_str).collect();
    let viewport_set: BTreeSet<&str> = viewports.iter().map(|vp| vp.name.as_str()).collect();
    let mut out = Vec::with_capacity(raw.len());
    for (index, item) in raw.iter().enumerate() {
        let raw_page = item
            .get("page")
            .and_then(Value::as_str)
            .unwrap_or("/")
            .to_string();
        let page = validate_page_path(&raw_page).map_err(|error| {
            CapabilityError::Invalid(format!("click_through[{index}].page: {error}"))
        })?;
        if !page_set.contains(page.as_str()) {
            return Err(CapabilityError::Invalid(format!(
                "click_through[{index}].page {page:?} is not one of the declared pages"
            )));
        }
        let selector = item
            .get("selector")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if selector.is_empty() || selector.len() > 512 || selector.chars().any(char::is_control) {
            return Err(CapabilityError::Invalid(format!(
                "click_through[{index}].selector must be a non-empty selector up to 512 characters"
            )));
        }
        let viewport = item
            .get("viewport")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if let Some(name) = &viewport
            && !viewport_set.contains(name.as_str())
        {
            return Err(CapabilityError::Invalid(format!(
                "click_through[{index}].viewport {name:?} is not in the viewport matrix"
            )));
        }
        let expect_url = item
            .get("expect_url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if let Some(target) = &expect_url
            && !target.starts_with('/')
            && !(target.starts_with("http://") || target.starts_with("https://"))
        {
            return Err(CapabilityError::Invalid(format!(
                "click_through[{index}].expect_url must be an absolute path or http(s) URL"
            )));
        }
        let expect_text = item
            .get("expect_text")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map(str::to_owned);
        let expect_selector = item
            .get("expect_selector")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if expect_url.is_none() && expect_text.is_none() {
            return Err(CapabilityError::Invalid(format!(
                "click_through[{index}] needs expect_url or expect_text"
            )));
        }
        out.push(ClickThrough {
            page,
            selector,
            viewport,
            expect_url,
            expect_text,
            expect_selector,
        });
    }
    out.sort_by(|left, right| {
        left.page
            .cmp(&right.page)
            .then_with(|| left.viewport.cmp(&right.viewport))
            .then_with(|| left.selector.cmp(&right.selector))
    });
    Ok(out)
}

fn is_loopback_url(url: &Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        Some(url::Host::Ipv4(address)) => address.is_loopback(),
        Some(url::Host::Ipv6(address)) => address.is_loopback(),
        None => false,
    }
}

/// One ephemeral loopback listener that serves the stored dist document for the declared pages.
struct LocalDist {
    base_url: String,
    handle: tokio::task::JoinHandle<()>,
}

impl Drop for LocalDist {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

async fn serve_dist(html: String, pages: Vec<String>) -> Result<LocalDist, CapabilityError> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|error| {
            CapabilityError::Failed(format!("cannot bind the dist listener: {error}"))
        })?;
    let addr = listener.local_addr().map_err(|error| {
        CapabilityError::Failed(format!("cannot read the dist address: {error}"))
    })?;
    let handle = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let html = html.clone();
            let pages = pages.clone();
            tokio::spawn(async move {
                let mut buffer = [0u8; 4096];
                let read =
                    match tokio::time::timeout(Duration::from_secs(10), stream.read(&mut buffer))
                        .await
                    {
                        Ok(Ok(count)) => count,
                        _ => return,
                    };
                let request = String::from_utf8_lossy(&buffer[..read]);
                let target = request
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                let path = target.split(['?', '#']).next().unwrap_or("/").to_string();
                let normalized = if path == "/" {
                    "/".to_string()
                } else {
                    path.trim_end_matches('/').to_string()
                };
                let response = if normalized == "/favicon.ico" {
                    "HTTP/1.1 204 No Content\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
                        .to_string()
                } else if pages.iter().any(|page| page == &normalized) {
                    format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                        html.len(),
                        html
                    )
                } else {
                    let body = "<!doctype html><title>Not found</title>";
                    format!(
                        "HTTP/1.1 404 Not Found\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    )
                };
                let _ = stream.write_all(response.as_bytes()).await;
                let _ = stream.flush().await;
            });
        }
    });
    Ok(LocalDist {
        base_url: format!("http://{addr}"),
        handle,
    })
}

/// Run the browser QA over the plan and return the result document.
pub async fn qa_page(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let plan = Plan::parse(params)?;
    let chrome = crate::browser::record::chrome_binary().ok_or_else(|| {
        CapabilityError::Permanent(
            "no Chromium is installed: point CHROME_BIN at a Chrome or Chromium binary".to_string(),
        )
    })?;
    let chrome = chrome.to_string_lossy().into_owned();

    std::fs::create_dir_all(&config.work_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create the work directory: {error}"))
    })?;
    std::fs::create_dir_all(&config.out_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create the output directory: {error}"))
    })?;

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let profile = config
        .work_dir
        .join("chrome-profiles")
        .join(format!("qa-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&profile).map_err(|error| {
        CapabilityError::Failed(format!("cannot create the browser profile: {error}"))
    })?;

    let (base_url, source_json, _local_dist) = match &plan.source {
        Source::BaseUrl { base } => (
            base.clone(),
            json!({"kind": "base_url", "url": base.as_str()}),
            None,
        ),
        Source::Dist { path, html } => {
            let document = if let Some(path) = path {
                let resolved = process::resolve_input(&config.work_dir, path)?;
                let bytes = std::fs::read(&resolved).map_err(|error| {
                    CapabilityError::Invalid(format!("input {path:?} is not readable: {error}"))
                })?;
                if bytes.len() > MAX_DIST_BYTES {
                    return Err(CapabilityError::refused(
                        "byte_cap_exceeded",
                        format!(
                            "the dist document is {} bytes, over the {MAX_DIST_BYTES}-byte cap",
                            bytes.len()
                        ),
                    ));
                }
                String::from_utf8(bytes).map_err(|_| {
                    CapabilityError::Invalid("the dist document is not UTF-8 HTML".to_string())
                })?
            } else {
                html.clone().unwrap_or_default()
            };
            if document.trim().is_empty() {
                return Err(CapabilityError::Invalid(
                    "the dist document is empty".to_string(),
                ));
            }
            if document.len() > MAX_DIST_BYTES {
                return Err(CapabilityError::refused(
                    "byte_cap_exceeded",
                    format!(
                        "the dist document is {} bytes, over the {MAX_DIST_BYTES}-byte cap",
                        document.len()
                    ),
                ));
            }
            let sha256 = hex(&Sha256::digest(document.as_bytes()));
            let server = serve_dist(document, plan.pages.clone()).await?;
            let base = Url::parse(&server.base_url).map_err(|error| {
                CapabilityError::Failed(format!("cannot parse the dist listener URL: {error}"))
            })?;
            let source = json!({"kind": "dist", "dist_sha256": sha256});
            (base, source, Some(server))
        }
    };

    let mut headless_args: Vec<String> = vec![
        "--window-size=1280,720".to_string(),
        "--disable-background-networking".to_string(),
        "--disable-component-update".to_string(),
    ];
    if !plan.allow_network {
        headless_args.push(
            "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1, EXCLUDE localhost"
                .to_string(),
        );
    }
    let (child, mut session) = Session::launch(&chrome, &profile, &headless_args).await?;
    session.call("Network.enable", json!({})).await?;
    session.call("Runtime.enable", json!({})).await?;

    let outcome = crawl(&mut session, &plan, &base_url, source_json, config).await;

    drop(session);
    drop(child);
    let _ = std::fs::remove_dir_all(&profile);
    outcome
}

async fn crawl(
    session: &mut Session,
    plan: &Plan,
    base_url: &Url,
    source_json: Value,
    config: &Config,
) -> Result<Value, CapabilityError> {
    let allowed_origin = base_url.origin().ascii_serialization();
    let mut pages_json: Vec<Value> = Vec::new();
    let mut screenshot_entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut total_screenshot_bytes: usize = 0;

    let mut views_checked: usize = 0;
    let mut status_bad: usize = 0;
    let mut console_error_count: usize = 0;
    let mut page_error_count: usize = 0;
    let mut failed_request_count: usize = 0;
    let mut failed_asset_count: usize = 0;
    let mut overflow_count: usize = 0;
    let mut broken_anchor_count: usize = 0;
    let mut broken_internal_count: usize = 0;
    let mut legibility_finding_count: usize = 0;
    let mut network_external = false;
    let mut min_font_observed: Option<f64> = None;

    for (page_index, page) in plan.pages.iter().enumerate() {
        let target = page_url(base_url, page)?;
        let target_string = target.as_str().to_string();
        let mut viewports_json: Vec<Value> = Vec::new();

        for (viewport_index, viewport) in plan.viewports.iter().enumerate() {
            views_checked += 1;
            session
                .call(
                    "Emulation.setDeviceMetricsOverride",
                    json!({
                        "width": viewport.width,
                        "height": viewport.height,
                        "deviceScaleFactor": 1,
                        "mobile": viewport.width < 600,
                    }),
                )
                .await?;
            session.clear_events();

            let mut console_errors: Vec<String> = Vec::new();
            let mut page_errors: Vec<String> = Vec::new();
            let mut failed_requests: Vec<Value> = Vec::new();
            let mut failed_assets: Vec<Value> = Vec::new();
            let mut page_info = Value::Null;
            let mut legibility_info = Value::Null;
            let mut navigation_ok = false;
            let mut legibility_eval_ok = false;

            match session.navigate(target.as_str()).await {
                Ok(()) => navigation_ok = true,
                Err(error) => page_errors.push(format!("navigation failed: {error}")),
            }
            let events = session.take_events();
            let net = consume_events(&events, &allowed_origin);
            let http_status: Option<u16> = net.doc_status;
            network_external |= net.network_external;
            console_errors.extend(net.console_errors);
            page_errors.extend(net.page_errors);
            failed_requests.extend(net.failed_requests);
            failed_assets.extend(net.failed_assets);

            if navigation_ok {
                match session.evaluate(PAGE_JS, "qa_page").await {
                    Ok(value) => page_info = value,
                    Err(error) => page_errors.push(format!("page inspection failed: {error}")),
                }
                match session.evaluate(LEGIBILITY_JS, "qa_page").await {
                    Ok(value) => {
                        legibility_info = value;
                        legibility_eval_ok = true;
                    }
                    Err(error) => {
                        page_errors.push(format!("legibility inspection failed: {error}"))
                    }
                }
            }

            let overflow = parse_overflow(&page_info);
            let links = parse_links(&page_info, page, &plan.pages, &target_string);
            let legibility =
                evaluate_legibility(&legibility_info, plan.min_body_font_px, legibility_eval_ok);

            console_errors.sort();
            page_errors.sort();
            sort_entries(&mut failed_requests);
            sort_entries(&mut failed_assets);

            let status_ok = http_status.is_some_and(|status| (200..400).contains(&status));
            if !status_ok {
                status_bad += 1;
            }
            console_error_count += console_errors.len();
            page_error_count += page_errors.len();
            failed_request_count += failed_requests.len();
            failed_asset_count += failed_assets.len();
            if overflow["overflow"] == json!(true) {
                overflow_count += 1;
            }
            broken_anchor_count += links.broken_anchors.len();
            broken_internal_count += links.broken_internal.len();
            legibility_finding_count += legibility.findings.len();
            if let Some(font) = legibility.min_font_px {
                min_font_observed = Some(match min_font_observed {
                    Some(current) => current.min(font),
                    None => font,
                });
            }

            let slug = page_slug(page);
            let entry_name = format!("screenshots/{slug}-{}.png", viewport.name);
            let shot_path = config
                .work_dir
                .join(format!("qa-shot-{page_index}-{viewport_index}.png"));
            let mut screenshot = Value::Null;
            match session.screenshot(&shot_path).await {
                Ok(()) => match std::fs::read(&shot_path) {
                    Ok(bytes) if !bytes.is_empty() => {
                        total_screenshot_bytes = total_screenshot_bytes.saturating_add(bytes.len());
                        if total_screenshot_bytes > MAX_SCREENSHOTS_ZIP_BYTES {
                            return Err(CapabilityError::refused(
                                "byte_cap_exceeded",
                                format!(
                                    "the captured screenshots are {total_screenshot_bytes} bytes, over the {MAX_SCREENSHOTS_ZIP_BYTES}-byte cap"
                                ),
                            ));
                        }
                        let sha256 = hex(&Sha256::digest(&bytes));
                        screenshot = json!({
                            "entry": entry_name,
                            "sha256": sha256,
                            "bytes": bytes.len(),
                        });
                        screenshot_entries.push((entry_name, bytes));
                    }
                    Ok(_) => page_errors.push("screenshot is empty".to_string()),
                    Err(error) => page_errors.push(format!("cannot read screenshot: {error}")),
                },
                Err(error) => page_errors.push(format!("screenshot failed: {error}")),
            }

            viewports_json.push(json!({
                "viewport": {
                    "name": viewport.name,
                    "width": viewport.width,
                    "height": viewport.height,
                },
                "http_status": http_status,
                "console_errors": console_errors,
                "page_errors": page_errors,
                "failed_requests": failed_requests,
                "failed_assets": failed_assets,
                "horizontal_overflow": overflow,
                "anchors": {
                    "ok": links.broken_anchors.is_empty(),
                    "entries": links.entries,
                    "broken": links.broken_anchors,
                },
                "internal_links": {
                    "ok": links.broken_internal.is_empty(),
                    "entries": links.internal_links,
                    "broken": links.broken_internal,
                },
                "legibility": {
                    "ok": legibility.ok,
                    "min_body_font_px": plan.min_body_font_px,
                    "min_observed_font_px": legibility.min_font_px,
                    "text_blocks": legibility.text_blocks,
                    "findings": legibility.findings,
                },
                "screenshot": screenshot,
            }));
        }
        pages_json.push(json!({
            "path": page,
            "url": target_string,
            "viewports": viewports_json,
        }));
    }

    let click_through = run_click_through(session, plan, base_url).await?;
    let click_total = click_through.len();
    let click_failed = click_through
        .iter()
        .filter(|entry| entry["ok"] != json!(true))
        .count();

    let checks = vec![
        check_json(
            "http_status",
            status_bad == 0,
            format!(
                "{status_bad} of {views_checked} page/viewport pairs returned a non-2xx/3xx status"
            ),
        ),
        check_json(
            "console_errors",
            console_error_count == 0,
            format!("{console_error_count} console error(s) recorded"),
        ),
        check_json(
            "page_errors",
            page_error_count == 0,
            format!("{page_error_count} page error(s) recorded"),
        ),
        check_json(
            "failed_requests",
            failed_request_count == 0,
            format!("{failed_request_count} failed network request(s) recorded"),
        ),
        check_json(
            "failed_assets",
            failed_asset_count == 0,
            format!("{failed_asset_count} failed asset(s) recorded"),
        ),
        check_json(
            "horizontal_overflow",
            overflow_count == 0,
            format!("{overflow_count} page/viewport pair(s) overflow horizontally"),
        ),
        check_json(
            "anchors",
            broken_anchor_count == 0,
            format!("{broken_anchor_count} broken anchor target(s)"),
        ),
        check_json(
            "internal_links",
            broken_internal_count == 0,
            format!("{broken_internal_count} broken internal link target(s)"),
        ),
        check_json(
            "click_through",
            click_failed == 0,
            format!("{click_failed} of {click_total} click-through assertion(s) failed"),
        ),
        check_json(
            "legibility",
            legibility_finding_count == 0,
            format!(
                "{legibility_finding_count} legibility finding(s) at {:.1}px minimum",
                plan.min_body_font_px
            ),
        ),
    ];
    let checks_passed = checks
        .iter()
        .filter(|check| check["ok"] == json!(true))
        .count();
    let blocking_failures = checks
        .iter()
        .filter(|check| check["ok"] == json!(false) && check["blocking"] == json!(true))
        .count();
    let status = if blocking_failures == 0 {
        "pass"
    } else {
        "fail"
    };

    screenshot_entries.sort_by(|left, right| left.0.cmp(&right.0));
    let zip_entries: Vec<(&str, &[u8])> = screenshot_entries
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let zip = conveyor_zipstore::archive(&zip_entries).map_err(|error| {
        CapabilityError::Failed(format!("cannot build {SCREENSHOTS_NAME}: {error}"))
    })?;
    if zip.len() > MAX_SCREENSHOTS_ZIP_BYTES {
        return Err(CapabilityError::refused(
            "byte_cap_exceeded",
            format!(
                "{SCREENSHOTS_NAME} is {} bytes, over the {MAX_SCREENSHOTS_ZIP_BYTES}-byte cap",
                zip.len()
            ),
        ));
    }
    let zip_sha = hex(&Sha256::digest(&zip));
    std::fs::write(config.out_dir.join(SCREENSHOTS_NAME), &zip).map_err(|error| {
        CapabilityError::Failed(format!("cannot write {SCREENSHOTS_NAME}: {error}"))
    })?;

    let viewports_json: Vec<Value> = plan
        .viewports
        .iter()
        .map(|viewport| {
            json!({
                "name": viewport.name,
                "width": viewport.width,
                "height": viewport.height,
            })
        })
        .collect();
    let summary = json!({
        "pages": plan.pages.len(),
        "viewports": plan.viewports.len(),
        "screenshots": screenshot_entries.len(),
        "checks_total": checks.len(),
        "checks_passed": checks_passed,
        "blocking_failures": blocking_failures,
        "click_through_total": click_total,
        "click_through_failed": click_failed,
        "min_observed_font_px": min_font_observed,
    });
    let report = json!({
        "schema": "content.qa_page_report/1",
        "kind": KIND,
        "source": source_json,
        "allow_network": plan.allow_network,
        "network_used": network_external,
        "min_body_font_px": plan.min_body_font_px,
        "viewports": viewports_json,
        "pages": pages_json,
        "click_through": click_through,
        "checks": checks,
        "status": status,
        "summary": summary,
        "artifacts": [{
            "name": SCREENSHOTS_NAME,
            "sha256": zip_sha,
            "bytes": zip.len(),
            "content_type": "application/zip",
        }],
    });
    let report_bytes = serde_json::to_vec_pretty(&report).map_err(|error| {
        CapabilityError::Failed(format!("cannot serialise {REPORT_NAME}: {error}"))
    })?;
    if report_bytes.len() > MAX_REPORT_BYTES {
        return Err(CapabilityError::refused(
            "byte_cap_exceeded",
            format!(
                "{REPORT_NAME} is {} bytes, over the {MAX_REPORT_BYTES}-byte cap",
                report_bytes.len()
            ),
        ));
    }
    let report_sha = hex(&Sha256::digest(&report_bytes));
    std::fs::write(config.out_dir.join(REPORT_NAME), &report_bytes)
        .map_err(|error| CapabilityError::Failed(format!("cannot write {REPORT_NAME}: {error}")))?;

    let mut result = report;
    result["report_sha256"] = json!(report_sha);
    result["screenshots_zip_sha256"] = json!(zip_sha);
    result["artifacts"] = json!([
        {
            "name": REPORT_NAME,
            "sha256": report_sha,
            "bytes": report_bytes.len(),
            "content_type": "application/json",
        },
        {
            "name": SCREENSHOTS_NAME,
            "sha256": zip_sha,
            "bytes": zip.len(),
            "content_type": "application/zip",
        },
    ]);
    Ok(result)
}

fn check_json(id: &str, ok: bool, detail: String) -> Value {
    json!({
        "id": id,
        "name": id,
        "ok": ok,
        "blocking": true,
        "detail": detail,
    })
}

fn page_url(base_url: &Url, page: &str) -> Result<Url, CapabilityError> {
    let joined = format!("{}{}", base_url.as_str().trim_end_matches('/'), page);
    Url::parse(&joined).map_err(|error| {
        CapabilityError::Invalid(format!("page path {page:?} does not form a URL: {error}"))
    })
}

fn page_slug(page: &str) -> String {
    if page == "/" {
        return "index".to_string();
    }
    let mut out = String::new();
    for ch in page.trim_start_matches('/').chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if ch == '/' || ch == '-' || ch == '_' {
            out.push('_');
        }
    }
    if out.is_empty() {
        "page".to_string()
    } else {
        out
    }
}

fn normalise_path(path: &str) -> String {
    let trimmed = path.split(['?', '#']).next().unwrap_or("/");
    let trimmed = trimmed.trim_end_matches('/');
    if trimmed.is_empty() {
        "/".to_string()
    } else if trimmed.starts_with('/') {
        trimmed.to_string()
    } else {
        format!("/{trimmed}")
    }
}

fn sort_entries(entries: &mut [Value]) {
    entries.sort_by(|left, right| {
        let key = |value: &Value| {
            (
                value
                    .get("url")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                value
                    .get("error")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                value.get("status").and_then(Value::as_u64).unwrap_or(0),
            )
        };
        key(left).cmp(&key(right))
    });
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

struct NetOutcome {
    doc_status: Option<u16>,
    console_errors: Vec<String>,
    page_errors: Vec<String>,
    failed_requests: Vec<Value>,
    failed_assets: Vec<Value>,
    network_external: bool,
}

fn consume_events(events: &[Value], allowed_origin: &str) -> NetOutcome {
    let mut outcome = NetOutcome {
        doc_status: None,
        console_errors: Vec::new(),
        page_errors: Vec::new(),
        failed_requests: Vec::new(),
        failed_assets: Vec::new(),
        network_external: false,
    };
    let mut requests: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    for event in events {
        let method = event.get("method").and_then(Value::as_str).unwrap_or("");
        let params = event.get("params").cloned().unwrap_or(Value::Null);
        match method {
            "Network.requestWillBeSent" => {
                let request_id = params.get("requestId").and_then(Value::as_str);
                let url = params.pointer("/request/url").and_then(Value::as_str);
                if let (Some(request_id), Some(url)) = (request_id, url) {
                    requests.insert(request_id.to_string(), url.to_string());
                }
            }
            "Network.responseReceived" => {
                let response = params.get("response").cloned().unwrap_or(Value::Null);
                let url = response
                    .get("url")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let status = response
                    .get("status")
                    .and_then(Value::as_u64)
                    .and_then(|value| u16::try_from(value).ok())
                    .unwrap_or(0);
                let resource_type = params
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("Other");
                if !url.is_empty() {
                    let origin = Url::parse(&url)
                        .ok()
                        .map(|url| url.origin().ascii_serialization());
                    if origin
                        .as_deref()
                        .is_some_and(|origin| origin != allowed_origin)
                    {
                        outcome.network_external = true;
                    }
                }
                if resource_type == "Document" {
                    outcome.doc_status = Some(status);
                }
                if status >= 400 && resource_type != "Document" {
                    let entry = json!({
                        "url": url,
                        "status": status,
                        "resource_type": resource_type,
                    });
                    if is_asset_type(resource_type) {
                        outcome.failed_assets.push(entry);
                    } else {
                        outcome.failed_requests.push(entry);
                    }
                }
            }
            "Network.loadingFailed" => {
                let canceled = params
                    .get("canceled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if canceled {
                    continue;
                }
                let request_id = params.get("requestId").and_then(Value::as_str);
                let url = request_id
                    .and_then(|request_id| requests.get(request_id))
                    .cloned()
                    .unwrap_or_default();
                let error = params
                    .get("errorText")
                    .and_then(Value::as_str)
                    .unwrap_or("load failed");
                let resource_type = params
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("Other");
                let entry = json!({
                    "url": url,
                    "error": error,
                    "resource_type": resource_type,
                });
                if is_asset_type(resource_type) {
                    outcome.failed_assets.push(entry);
                } else {
                    outcome.failed_requests.push(entry);
                }
            }
            "Runtime.consoleAPICalled" => {
                let kind = params.get("type").and_then(Value::as_str).unwrap_or("");
                if kind == "error" || kind == "assert" {
                    outcome.console_errors.push(console_text(&params));
                }
            }
            "Runtime.exceptionThrown" => {
                let details = params
                    .get("exceptionDetails")
                    .cloned()
                    .unwrap_or(Value::Null);
                let text = details
                    .pointer("/exception/description")
                    .and_then(Value::as_str)
                    .or_else(|| details.get("text").and_then(Value::as_str))
                    .unwrap_or("uncaught exception")
                    .to_string();
                outcome.page_errors.push(text);
            }
            _ => {}
        }
    }
    outcome
}

fn console_text(params: &Value) -> String {
    let mut parts = Vec::new();
    if let Some(args) = params.get("args").and_then(Value::as_array) {
        for arg in args {
            if let Some(text) = arg.get("value").and_then(Value::as_str) {
                parts.push(text.to_string());
            } else if let Some(value) = arg.get("value") {
                if value.is_number() || value.is_boolean() {
                    parts.push(value.to_string());
                }
            } else if let Some(description) = arg.get("description").and_then(Value::as_str) {
                parts.push(description.to_string());
            }
        }
    }
    if parts.is_empty() {
        "console error".to_string()
    } else {
        parts.join(" ")
    }
}

fn is_asset_type(resource_type: &str) -> bool {
    matches!(
        resource_type,
        "Script" | "Stylesheet" | "Image" | "Font" | "Media"
    )
}

fn parse_overflow(page_info: &Value) -> Value {
    let scroll_width = page_info
        .get("scroll_width")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let client_width = page_info
        .get("client_width")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let overflow = scroll_width > client_width + 1.0;
    let overflow_px = (scroll_width - client_width).max(0.0);
    json!({
        "overflow": overflow,
        "overflow_px": overflow_px,
        "scroll_width": scroll_width,
        "client_width": client_width,
    })
}

struct LinkResult {
    entries: Vec<Value>,
    broken_anchors: Vec<Value>,
    internal_links: Vec<Value>,
    broken_internal: Vec<Value>,
}

fn parse_links(
    page_info: &Value,
    current_page: &str,
    pages: &[String],
    current_url: &str,
) -> LinkResult {
    let page_set: BTreeSet<&str> = pages.iter().map(String::as_str).collect();
    let mut entries = Vec::new();
    let mut broken_anchors = Vec::new();
    let mut internal_links = Vec::new();
    let mut broken_internal = Vec::new();
    let raw_anchors = page_info
        .get("anchors")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for anchor in raw_anchors {
        let href = anchor
            .get("href")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let raw = anchor
            .get("raw")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let path = anchor
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let hash = anchor
            .get("hash")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let same_origin = anchor
            .get("same_origin")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let fragment_exists = anchor.get("fragment_exists").and_then(Value::as_bool);
        let text = anchor
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let normalised = normalise_path(&path);
        let mut status = "ok".to_string();
        if same_origin {
            if !hash.is_empty() && fragment_exists == Some(false) {
                status = "broken_anchor".to_string();
                broken_anchors.push(json!({
                    "href": href,
                    "raw": raw,
                    "hash": hash,
                    "text": text,
                    "reason": "target_missing",
                }));
            } else if normalised != normalise_path(current_page)
                && !(raw.starts_with('#') && normalised == normalise_path(current_page))
            {
                let entry = json!({
                    "href": href,
                    "path": normalised,
                    "text": text,
                });
                if page_set.contains(normalised.as_str()) {
                    internal_links.push(entry);
                } else {
                    status = "broken_internal_link".to_string();
                    let mut broken = entry;
                    broken["reason"] = json!("target_not_in_pages");
                    broken_internal.push(broken);
                }
            }
        } else if !href.is_empty() {
            status = "external".to_string();
        }
        if entries.len() < 200 {
            entries.push(json!({
                "href": href,
                "raw": raw,
                "path": normalised,
                "hash": hash,
                "same_origin": same_origin,
                "fragment_exists": fragment_exists,
                "text": text,
                "status": status,
                "page_url": current_url,
            }));
        }
    }
    LinkResult {
        entries,
        broken_anchors,
        internal_links,
        broken_internal,
    }
}

struct LegibilityResult {
    findings: Vec<Value>,
    min_font_px: Option<f64>,
    text_blocks: usize,
    ok: bool,
}

fn evaluate_legibility(
    legibility: &Value,
    min_body_font_px: f64,
    eval_ok: bool,
) -> LegibilityResult {
    let raw_blocks = legibility
        .get("blocks")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut findings: Vec<Value> = Vec::new();
    let mut min_font: Option<f64> = None;
    let mut rects: Vec<(usize, f64, f64, f64, f64, String, String)> = Vec::new();

    for (index, block) in raw_blocks.iter().enumerate() {
        let tag = block
            .get("tag")
            .and_then(Value::as_str)
            .unwrap_or("element")
            .to_string();
        let text = block
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let font_px = block.get("font_px").and_then(Value::as_f64).unwrap_or(0.0);
        let font_weight = block
            .get("font_weight")
            .and_then(Value::as_u64)
            .unwrap_or(400);
        let text_overflow = block
            .get("text_overflow")
            .and_then(Value::as_str)
            .unwrap_or("");
        let overflow_x = block
            .get("overflow_x")
            .and_then(Value::as_str)
            .unwrap_or("");
        let overflow_y = block
            .get("overflow_y")
            .and_then(Value::as_str)
            .unwrap_or("");
        let scroll_width = block
            .get("scroll_width")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let client_width = block
            .get("client_width")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let scroll_height = block
            .get("scroll_height")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let client_height = block
            .get("client_height")
            .and_then(Value::as_i64)
            .unwrap_or(0);

        if font_px > 0.0 {
            min_font = Some(match min_font {
                Some(current) => current.min(font_px),
                None => font_px,
            });
            if font_px + 0.01 < min_body_font_px {
                findings.push(json!({
                    "rule": "legibility.font_size",
                    "tag": tag,
                    "text": text,
                    "font_px": font_px,
                    "min_body_font_px": min_body_font_px,
                    "detail": format!("{tag} text is {font_px:.1}px, below the {min_body_font_px:.1}px minimum"),
                }));
            }
        }
        let clipped_x = (scroll_width > client_width + 1
            && matches!(overflow_x, "hidden" | "clip" | "auto" | "scroll"))
            || (text_overflow == "ellipsis" && scroll_width > client_width + 1);
        let clipped_y =
            scroll_height > client_height + 1 && matches!(overflow_y, "hidden" | "clip");
        if clipped_x || clipped_y {
            findings.push(json!({
                "rule": "legibility.clipped",
                "tag": tag,
                "text": text,
                "detail": format!(
                    "{tag} text is clipped (scroll {scroll_width}x{scroll_height} over client {client_width}x{client_height})"
                ),
            }));
        }
        if let Some(rect) = block.get("rect").and_then(Value::as_array)
            && rect.len() == 4
        {
            let values: Vec<f64> = rect.iter().filter_map(Value::as_f64).collect();
            if values.len() == 4 && values[2] > 0.0 && values[3] > 0.0 {
                rects.push((
                    index,
                    values[0],
                    values[1],
                    values[2],
                    values[3],
                    tag.clone(),
                    text.clone(),
                ));
            }
        }
        let color = block.get("color").and_then(Value::as_str).unwrap_or("");
        let background = block.get("background").and_then(Value::as_str);
        if let (Some(foreground), Some(background)) =
            (parse_rgb(color), background.and_then(parse_rgb))
        {
            let contrast = contrast_ratio(foreground, background);
            let large = font_px >= 24.0 || (font_px >= 18.66 && font_weight >= 700);
            let required = if large { 3.0 } else { 4.5 };
            if contrast < required {
                findings.push(json!({
                    "rule": "legibility.contrast",
                    "tag": tag,
                    "text": text,
                    "contrast": contrast,
                    "required": required,
                    "detail": format!("contrast {contrast:.2}:1 is below {required:.1}:1"),
                }));
            }
        }
    }

    // Label overlap heuristic: two text blocks whose intersection covers at least half of the
    // smaller block, unless one contains the other (normal ancestor/descendant layout).
    let considered = rects.len().min(400);
    for i in 0..considered {
        let (_, ax, ay, aw, ah, atag, atext) = &rects[i];
        let (ax, ay, aw, ah) = (*ax, *ay, *aw, *ah);
        for rect in rects.iter().take(considered).skip(i + 1) {
            let (_, bx, by, bw, bh, btag, btext) = rect;
            let (bx, by, bw, bh) = (*bx, *by, *bw, *bh);
            let ix = (ax + aw).min(bx + bw) - ax.max(bx);
            let iy = (ay + ah).min(by + bh) - ay.max(by);
            if ix <= 1.0 || iy <= 1.0 {
                continue;
            }
            let intersection = ix * iy;
            let area_a = aw * ah;
            let area_b = bw * bh;
            let min_area = area_a.min(area_b);
            if min_area <= 0.0 || intersection >= 0.95 * area_a || intersection >= 0.95 * area_b {
                continue;
            }
            if intersection >= 0.5 * min_area {
                findings.push(json!({
                    "rule": "legibility.overlap",
                    "tag": format!("{atag}/{btag}"),
                    "text": format!("{atext} | {btext}"),
                    "overlap_ratio": intersection / min_area,
                    "detail": format!("text blocks overlap ({}% of the smaller block)", ((intersection / min_area) * 100.0).round()),
                }));
            }
        }
    }

    findings.sort_by(|left, right| {
        let key = |value: &Value| {
            (
                value
                    .get("rule")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                value
                    .get("tag")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                value
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                value
                    .get("detail")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            )
        };
        key(left).cmp(&key(right))
    });
    findings.truncate(100);
    let ok = eval_ok && findings.is_empty();
    LegibilityResult {
        findings,
        min_font_px: min_font,
        text_blocks: raw_blocks.len(),
        ok,
    }
}

fn parse_rgb(value: &str) -> Option<(f64, f64, f64)> {
    let open = value.find('(')?;
    let close = value.find(')')?;
    let inner = value.get(open + 1..close)?;
    let parts: Vec<f64> = inner
        .split(',')
        .map(|part| part.trim().parse::<f64>().ok())
        .collect::<Option<Vec<f64>>>()?;
    if parts.len() < 3 {
        return None;
    }
    Some((
        parts[0].clamp(0.0, 255.0),
        parts[1].clamp(0.0, 255.0),
        parts[2].clamp(0.0, 255.0),
    ))
}

fn relative_luminance((r, g, b): (f64, f64, f64)) -> f64 {
    let channel = |value: f64| {
        let scaled = value / 255.0;
        if scaled <= 0.03928 {
            scaled / 12.92
        } else {
            ((scaled + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

fn contrast_ratio(foreground: (f64, f64, f64), background: (f64, f64, f64)) -> f64 {
    let left = relative_luminance(foreground);
    let right = relative_luminance(background);
    let (lighter, darker) = if left >= right {
        (left, right)
    } else {
        (right, left)
    };
    (lighter + 0.05) / (darker + 0.05)
}

async fn run_click_through(
    session: &mut Session,
    plan: &Plan,
    base_url: &Url,
) -> Result<Vec<Value>, CapabilityError> {
    let mut results = Vec::with_capacity(plan.click_through.len());
    for expectation in &plan.click_through {
        let viewport = expectation
            .viewport
            .as_deref()
            .and_then(|name| plan.viewports.iter().find(|vp| vp.name == name))
            .unwrap_or(&plan.viewports[0]);
        session
            .call(
                "Emulation.setDeviceMetricsOverride",
                json!({
                    "width": viewport.width,
                    "height": viewport.height,
                    "deviceScaleFactor": 1,
                    "mobile": viewport.width < 600,
                }),
            )
            .await?;
        session.clear_events();
        let target = page_url(base_url, &expectation.page)?;
        let mut ok = false;
        let detail: String;
        let mut observed_path = String::new();
        match session.navigate(target.as_str()).await {
            Err(error) => detail = format!("navigation failed: {error}"),
            Ok(()) => {
                let selector_literal = serde_json::to_string(&expectation.selector)
                    .unwrap_or_else(|_| "\"\"".to_string());
                let exists_expr = format!("document.querySelector({selector_literal}) !== null");
                let exists = session
                    .evaluate(&exists_expr, "click_through")
                    .await
                    .ok()
                    .and_then(|value| value.as_bool())
                    .unwrap_or(false);
                if !exists {
                    detail = format!("selector {:?} was not found", expectation.selector);
                } else if let Err(error) = session.click(&expectation.selector).await {
                    detail = format!("click failed: {error}");
                } else {
                    // A click that follows a link starts a navigation; wait (bounded) for the
                    // expected path and a complete document before reading the result.
                    if let Some(expected) = &expectation.expect_url {
                        let expected_path = if expected.starts_with("http://")
                            || expected.starts_with("https://")
                        {
                            Url::parse(expected)
                                .map(|url| normalise_path(url.path()))
                                .unwrap_or_else(|_| normalise_path(expected))
                        } else {
                            normalise_path(expected)
                        };
                        let started = Instant::now();
                        loop {
                            if let Ok(state) = session
                                .evaluate(
                                    "({ path: location.pathname, ready: document.readyState })",
                                    "click_through",
                                )
                                .await
                            {
                                let path = state
                                    .get("path")
                                    .and_then(Value::as_str)
                                    .map(normalise_path)
                                    .unwrap_or_else(|| "/".to_string());
                                let ready =
                                    state.get("ready").and_then(Value::as_str).unwrap_or("");
                                if path == expected_path && ready == "complete" {
                                    break;
                                }
                            }
                            if started.elapsed() >= Duration::from_secs(5) {
                                break;
                            }
                            tokio::time::sleep(Duration::from_millis(50)).await;
                        }
                    }
                    let selector_for_text = match &expectation.expect_selector {
                        Some(selector) => {
                            serde_json::to_string(selector).unwrap_or_else(|_| "null".to_string())
                        }
                        None => "null".to_string(),
                    };
                    let expression = CLICK_TEXT_JS.replace("__SELECTOR__", &selector_for_text);
                    let observed = session.evaluate(&expression, "click_through").await?;
                    observed_path = observed
                        .get("path")
                        .and_then(Value::as_str)
                        .map(normalise_path)
                        .unwrap_or_else(|| "/".to_string());
                    let found = observed
                        .get("found")
                        .and_then(Value::as_bool)
                        .unwrap_or(true);
                    let text = observed
                        .get("text")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let mut problems: Vec<String> = Vec::new();
                    if let Some(expected) = &expectation.expect_url {
                        let expected_path = if expected.starts_with("http://")
                            || expected.starts_with("https://")
                        {
                            Url::parse(expected)
                                .map(|url| normalise_path(url.path()))
                                .unwrap_or_else(|_| normalise_path(expected))
                        } else {
                            normalise_path(expected)
                        };
                        if observed_path != expected_path {
                            problems.push(format!(
                                "expected url {expected_path:?}, observed {observed_path:?}"
                            ));
                        }
                    }
                    if let Some(expected_text) = &expectation.expect_text {
                        if !found {
                            problems.push(format!(
                                "selector {:?} was not found after the click",
                                expectation.expect_selector
                            ));
                        } else if !text.contains(expected_text.as_str()) {
                            problems
                                .push(format!("expected text {expected_text:?} was not observed"));
                        }
                    }
                    if problems.is_empty() {
                        ok = true;
                        detail = "ok".to_string();
                    } else {
                        detail = problems.join("; ");
                    }
                }
            }
        }
        results.push(json!({
            "page": expectation.page,
            "viewport": viewport.name,
            "selector": expectation.selector,
            "expect_url": expectation.expect_url,
            "expect_text": expectation.expect_text,
            "expect_selector": expectation.expect_selector,
            "ok": ok,
            "observed_path": observed_path,
            "detail": detail,
        }));
    }
    Ok(results)
}

const PAGE_JS: &str = r##"(() => {
  const doc = document.documentElement;
  const body = document.body;
  const scrollWidth = Math.max(doc ? doc.scrollWidth : 0, body ? body.scrollWidth : 0);
  const clientWidth = Math.max(doc ? doc.clientWidth : 0, window.innerWidth || 0);
  const anchors = Array.from(document.querySelectorAll('a[href]')).map((a) => {
    const raw = a.getAttribute('href') || '';
    let resolved = null;
    try { resolved = new URL(a.href, location.href); } catch (e) { resolved = null; }
    let fragmentExists = null;
    if (resolved && resolved.hash && resolved.hash.length > 1) {
      let id = resolved.hash.slice(1);
      try { id = decodeURIComponent(id); } catch (e) {}
      fragmentExists = !!document.getElementById(id) || document.getElementsByName(id).length > 0;
    }
    return {
      raw,
      href: resolved ? resolved.href : raw,
      path: resolved ? resolved.pathname : '',
      hash: resolved ? resolved.hash : '',
      same_origin: resolved ? resolved.origin === location.origin : false,
      fragment_exists: fragmentExists,
      text: (a.textContent || '').trim().slice(0, 80),
    };
  });
  return {
    scroll_width: scrollWidth,
    client_width: clientWidth,
    inner_width: window.innerWidth || 0,
    anchors,
  };
})()"##;

const LEGIBILITY_JS: &str = r##"(() => {
  const blocks = [];
  const parseAlpha = (value) => {
    if (!value || value === 'transparent') return 0;
    const match = value.match(/rgba?\(([^)]+)\)/);
    if (!match) return 1;
    const parts = match[1].split(',').map((part) => part.trim());
    return parts.length >= 4 ? parseFloat(parts[3]) : 1;
  };
  const effectiveBackground = (element) => {
    let current = element;
    while (current && current.nodeType === 1) {
      const style = getComputedStyle(current);
      const image = style.backgroundImage || '';
      if (image !== 'none' && image.includes('gradient')) return null;
      const background = style.backgroundColor || '';
      if (parseAlpha(background) >= 0.99) return background;
      current = current.parentElement;
    }
    return 'rgb(255, 255, 255)';
  };
  const root = document.body || document.documentElement;
  if (!root) return { blocks };
  const nodes = root.querySelectorAll('*');
  for (const element of nodes) {
    const tag = element.tagName;
    if (tag === 'SCRIPT' || tag === 'STYLE' || tag === 'NOSCRIPT' || tag === 'TEMPLATE' || tag === 'SVG' || tag === 'PATH') continue;
    if (element.closest('svg')) continue;
    const style = getComputedStyle(element);
    if (style.display === 'none' || style.visibility === 'hidden' || parseFloat(style.opacity || '1') <= 0) continue;
    const rects = element.getClientRects();
    if (!rects || rects.length === 0) continue;
    const own = Array.from(element.childNodes)
      .filter((node) => node.nodeType === 3)
      .map((node) => node.textContent || '')
      .join(' ')
      .replace(/\s+/g, ' ')
      .trim();
    if (!own) continue;
    const rect = element.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) continue;
    const fontSize = parseFloat(style.fontSize) || 0;
    const fontWeight = style.fontWeight === 'bold' ? 700 : (parseInt(style.fontWeight || '400', 10) || 400);
    blocks.push({
      tag: tag.toLowerCase(),
      id: element.id || '',
      text: own.slice(0, 80),
      font_px: fontSize,
      font_weight: fontWeight,
      color: style.color || '',
      background: effectiveBackground(element),
      text_overflow: style.textOverflow || '',
      overflow_x: style.overflowX || '',
      overflow_y: style.overflowY || '',
      scroll_width: element.scrollWidth,
      client_width: element.clientWidth,
      scroll_height: element.scrollHeight,
      client_height: element.clientHeight,
      rect: [rect.left, rect.top, rect.width, rect.height],
    });
    if (blocks.length >= 2000) break;
  }
  return { blocks };
})()"##;

const CLICK_TEXT_JS: &str = r##"(function() {
  const selector = __SELECTOR__;
  const node = selector ? document.querySelector(selector) : null;
  return {
    path: location.pathname,
    href: location.href,
    found: !selector || node !== null,
    text: node
      ? (node.innerText || node.textContent || '')
      : (document.body ? (document.body.innerText || document.body.textContent || '') : ''),
  };
})()"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_refuses_a_remote_url_without_allow_network() {
        let error = Plan::parse(&json!({"base_url": "https://example.com/"})).unwrap_err();
        assert!(
            error.to_string().contains("remote_url_not_allowed"),
            "{error}"
        );
    }

    #[test]
    fn plan_accepts_a_loopback_url() {
        let plan =
            Plan::parse(&json!({"base_url": "http://127.0.0.1:1234/", "pages": ["/", "/docs/"]}))
                .expect("loopback plan");
        assert_eq!(plan.pages, vec!["/".to_string(), "/docs".to_string()]);
        assert_eq!(plan.viewports.len(), 2);
        assert!(!plan.allow_network);
        assert_eq!(plan.min_body_font_px, DEFAULT_MIN_BODY_FONT_PX);
    }

    #[test]
    fn plan_enforces_the_page_and_viewport_caps() {
        let pages: Vec<String> = (0..=MAX_PAGES).map(|index| format!("/p{index}")).collect();
        let error = Plan::parse(&json!({"dist_html": "<p>x</p>", "pages": pages})).unwrap_err();
        assert!(error.to_string().contains("page_cap_exceeded"), "{error}");
        let viewports: Vec<Value> = (0..=MAX_VIEWPORTS)
            .map(|index| json!({"name": format!("v{index}"), "width": 800, "height": 600}))
            .collect();
        let error =
            Plan::parse(&json!({"dist_html": "<p>x</p>", "viewports": viewports})).unwrap_err();
        assert!(
            error.to_string().contains("viewport_cap_exceeded"),
            "{error}"
        );
    }

    #[test]
    fn contrast_is_computable_for_rgb() {
        let black = parse_rgb("rgb(0, 0, 0)").expect("rgb");
        let white = parse_rgb("rgb(255, 255, 255)").expect("rgb");
        assert!((contrast_ratio(black, white) - 21.0).abs() < 0.1);
    }
}
