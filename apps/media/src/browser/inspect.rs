//! `media.inspect_app`: drive one real browser over a same-origin breadth-first crawl.
//!
//! The other browser capabilities drive a page the caller already knows (`render`, `produce`,
//! `record`). This one is discovery: start from one URL, follow same-origin links up to a page
//! budget, capture each page's screen, its headings and its motion, score each captured page's
//! accessibility with [`conveyor_analysis`], and hand back one deterministic ZIP. It is the crawl
//! half of the media group's app-inspection capability: the scoring is the analysis crate's, so a
//! page's number here is the same number a `site` run would report.
//!
//! The contract, in the words the caller depends on:
//!
//! - Only `http`/`https` absolute URLs are accepted; anything else is [`CapabilityError::Invalid`].
//! - `max_pages` defaults to ten and a larger request is clamped to fifty, never refused.
//! - The start page is load- or-die: if it does not load the crawl is useless, so the whole step is
//!   [`CapabilityError::Permanent`]. A later page that fails is recorded as a `failed` screen and
//!   the crawl continues, so one dead link degrades the result instead of losing it.
//! - The declared artefact is exactly `screenshots.zip`, written even for a one-page crawl.
//!
//! The browser is a real Chromium over CDP ([`Session`]); a box with no browser is a named
//! [`CapabilityError::Permanent`] pointing at `CHROME_BIN`, never a silent empty result.

use std::collections::{HashSet, VecDeque};
use std::fmt::Write as _;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_analysis::app::{HttpEvidence, PageEvidence, a11y};
use conveyor_analysis::model::{Category, Document};
use conveyor_analysis::rubric::Rubric;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use url::Url;

use crate::browser::cdp::Session;
use crate::browser::record;
use crate::common::{CapabilityError, Config};

/// The job kind this module implements.
pub const KIND: &str = "media.inspect_app";

/// The page budget when the caller does not ask for one.
const DEFAULT_MAX_PAGES: usize = 10;

/// The hard ceiling on a crawl regardless of the request. A larger `max_pages` is clamped here.
const MAX_MAX_PAGES: usize = 50;

/// The declared artefact name. The contract names it; the bytes may be larger or smaller.
const ARTEFACT: &str = "screenshots.zip";

/// Headings, form/media presence and every absolute link, read in the page's own JS context.
///
/// `Runtime.evaluate` runs this by value with the promise awaited, so a plain IIFE returning an
/// object is the whole protocol. Headings are trimmed and non-empty only; `a.href` is already
/// absolute, which spares the Rust side a base-URL join for the common case.
const META_JS: &str = r#"(() => {
  const headingText = (el) => (el.textContent || '').trim();
  const headings = Array.from(document.querySelectorAll('h1,h2,h3,h4,h5,h6'))
    .map(headingText)
    .filter((text) => text.length > 0);
  const links = Array.from(document.querySelectorAll('a[href]'))
    .map((a) => a.href)
    .filter((href) => href.length > 0);
  return {
    title: document.title ? document.title : null,
    headings,
    has_forms: document.forms.length > 0,
    has_media: document.querySelector('img,video,audio') !== null,
    links,
  };
})()"#;

/// One validated crawl request.
///
/// Parsing is the only place `params` is read, and it is pure, so the rules (scheme, default,
/// clamp) are exercised without a browser.
#[derive(Debug)]
struct Plan {
    /// The normalised start URL (fragment stripped).
    start: Url,
    /// How many pages the crawl may visit; `1..=MAX_MAX_PAGES`.
    max_pages: usize,
}

impl Plan {
    /// Parse `params`, accepting only `url` (http/https, required) and `max_pages` (optional).
    /// Unknown parameters are ignored: the action validates its own body, and a stray key here is
    /// not this module's to refuse.
    fn parse(params: &Value) -> Result<Self, CapabilityError> {
        let raw = params
            .get("url")
            .and_then(Value::as_str)
            .ok_or_else(|| CapabilityError::Invalid("url is required".to_string()))?;
        let mut start = Url::parse(raw).map_err(|error| {
            CapabilityError::Invalid(format!("url is not an absolute URL: {error}"))
        })?;
        if !matches!(start.scheme(), "http" | "https") {
            return Err(CapabilityError::Invalid(format!(
                "url scheme must be http or https, not {}",
                start.scheme()
            )));
        }
        if start.host_str().is_none() {
            return Err(CapabilityError::Invalid("url has no host".to_string()));
        }
        // A fragment never reaches the server, so two URLs differing only by `#frag` are the same
        // page. Normalising here keeps the screen id and the visited set honest.
        start.set_fragment(None);

        let requested = params
            .get("max_pages")
            .and_then(Value::as_u64)
            .map(|value| value as usize)
            .unwrap_or(DEFAULT_MAX_PAGES);
        // A request of zero would visit no page at all; the start page is mandatory, so the floor
        // is one. Anything above the ceiling is clamped, per the contract, not refused.
        let max_pages = requested.clamp(1, MAX_MAX_PAGES);

        Ok(Self { start, max_pages })
    }
}

/// One page's row in `screens`. `screen_id` is the normalised URL; a failed page keeps its slot so
/// the crawl's shape and the navigation graph still line up.
struct Screen {
    screen_id: String,
    url: String,
    title: Option<String>,
    headings: Vec<String>,
    has_forms: bool,
    has_media: bool,
    accessibility_score: Option<i64>,
    screenshot_entry: Option<String>,
    screenshot_sha256: Option<String>,
    screenshot_bytes: Option<usize>,
    status: &'static str,
}

/// A successful capture: its screen row, the absolute links found on it, and the PNG bytes under
/// their zip entry name.
struct Captured {
    screen: Screen,
    links: Vec<Url>,
    png: Option<(String, Vec<u8>)>,
}

/// A followed link, kept as an edge until the crawl ends so truncated links can be dropped.
struct Edge {
    from_screen: String,
    to_screen: String,
    action: &'static str,
}

/// Crawl `plan.start` breadth-first over one origin and return the result object.
///
/// The caller owns the browser's lifetime; this function only uses the already-launched session.
pub async fn inspect(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let plan = Plan::parse(params)?;

    // A browser is not optional. The refusal names the override so an operator can fix the box
    // rather than wonder why the crawl returned nothing.
    let chrome = record::chrome_binary().ok_or_else(|| {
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

    // A fresh profile per crawl: a reused profile carries cookies and a cache that would make one
    // crawl's screens depend on another's. The pid and clock keep concurrent crawls apart.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let profile = config
        .work_dir
        .join("chrome-profiles")
        .join(format!("inspect-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&profile).map_err(|error| {
        CapabilityError::Failed(format!("cannot create the browser profile: {error}"))
    })?;

    let headless_args = ["--window-size=1280,720".to_string()];
    let (child, mut session) = Session::launch(&chrome, &profile, &headless_args).await?;

    let outcome = crawl(&mut session, &plan, config).await;

    // End the browser before removing its profile, then remove the profile best-effort: a failed
    // cleanup must never turn a completed crawl into an error.
    drop(session);
    drop(child);
    let _ = std::fs::remove_dir_all(&profile);

    outcome
}

/// The crawl proper, separated so profile cleanup in [`inspect`] runs on both success and error.
async fn crawl(
    session: &mut Session,
    plan: &Plan,
    config: &Config,
) -> Result<Value, CapabilityError> {
    let start_origin = plan.start.origin();

    let mut screens: Vec<Screen> = Vec::new();
    let mut captured_pngs: Vec<(String, Vec<u8>)> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<Url> = VecDeque::new();

    seen.insert(plan.start.as_str().to_string());
    queue.push_back(plan.start.clone());

    while let Some(url) = queue.pop_front() {
        if screens.len() >= plan.max_pages {
            break;
        }
        let index = screens.len();
        match capture_page(session, &url, index, &config.work_dir).await {
            Ok(captured) => {
                let Captured { screen, links, png } = captured;
                screens.push(screen);
                if let Some(png) = png {
                    captured_pngs.push(png);
                }
                let from = url.as_str().to_string();
                for link in links {
                    if link.origin() != start_origin {
                        continue;
                    }
                    if seen.insert(link.as_str().to_string()) {
                        edges.push(Edge {
                            from_screen: from.clone(),
                            to_screen: link.as_str().to_string(),
                            action: "link",
                        });
                        queue.push_back(link);
                    }
                }
            }
            Err(error) => {
                if index == 0 {
                    // Without the start page there is nothing to crawl; retrying will not help.
                    return Err(CapabilityError::Permanent(format!(
                        "the start page {} did not load: {error}",
                        plan.start
                    )));
                }
                // One dead link must not sink the crawl: record the screen as failed and move on.
                screens.push(failed_screen(&url));
            }
        }
    }

    // The ZIP is written even for a single page: the artefact name is part of the contract, and a
    // one-entry archive is still an archive.
    let entries: Vec<(&str, &[u8])> = captured_pngs
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let archive = conveyor_zipstore::archive(&entries)
        .map_err(|error| CapabilityError::Failed(format!("cannot build {ARTEFACT}: {error}")))?;
    std::fs::write(config.out_dir.join(ARTEFACT), archive)
        .map_err(|error| CapabilityError::Failed(format!("cannot write {ARTEFACT}: {error}")))?;

    let screens_json: Vec<Value> = screens
        .iter()
        .map(|screen| {
            json!({
                "screen_id": screen.screen_id,
                "url": screen.url,
                "title": screen.title,
                "headings": screen.headings,
                "has_forms": screen.has_forms,
                "has_media": screen.has_media,
                "accessibility_score": screen.accessibility_score,
                "screenshot_entry": screen.screenshot_entry,
                "screenshot_sha256": screen.screenshot_sha256,
                "screenshot_bytes": screen.screenshot_bytes,
                "status": screen.status,
            })
        })
        .collect();

    // An edge whose far end was enqueued but truncated by the page budget never became a screen;
    // keep the graph to the pages actually present.
    let visited: HashSet<&str> = screens
        .iter()
        .map(|screen| screen.screen_id.as_str())
        .collect();
    let graph: Vec<Value> = edges
        .iter()
        .filter(|edge| {
            visited.contains(edge.from_screen.as_str()) && visited.contains(edge.to_screen.as_str())
        })
        .map(|edge| {
            json!({
                "from_screen": edge.from_screen,
                "to_screen": edge.to_screen,
                "action": edge.action,
            })
        })
        .collect();

    let screenshots_captured = screens
        .iter()
        .filter(|screen| screen.screenshot_entry.is_some())
        .count();
    let scored: Vec<i64> = screens
        .iter()
        .filter_map(|screen| screen.accessibility_score)
        .collect();
    let overall = if scored.is_empty() {
        Value::Null
    } else {
        let mean = scored.iter().sum::<i64>() as f64 / scored.len() as f64;
        json!(mean.round() as i64)
    };
    let degraded = screens.iter().any(|screen| screen.status == "failed");

    Ok(json!({
        "start_url": plan.start.as_str(),
        "max_pages": plan.max_pages,
        "screens_discovered": screens.len(),
        "screenshots_captured": screenshots_captured,
        "overall_accessibility_score": overall,
        "screens": screens_json,
        "navigation_graph": graph,
        "artifacts_degraded": degraded,
        "artefact": ARTEFACT,
        "error": Value::Null,
    }))
}

/// Navigate to one page and capture everything the result needs: DOM, metadata, screenshot and
/// score. Any step failing is the page's failure, which the caller either promotes (start page) or
/// records as `failed`.
async fn capture_page(
    session: &mut Session,
    url: &Url,
    index: usize,
    work_dir: &Path,
) -> Result<Captured, CapabilityError> {
    session.navigate(url.as_str()).await?;
    let html = session.dump_dom().await?;
    let meta = session.evaluate(META_JS, "inspect").await?;

    let title = meta
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_string);
    let headings = string_list(&meta, "headings");
    let has_forms = meta
        .get("has_forms")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let has_media = meta
        .get("has_media")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    // Links are already absolute (`a.href`), but joining against the page's own URL is the robust
    // path and collapses any relative survivor the same way the browser would.
    let links: Vec<Url> = string_list(&meta, "links")
        .iter()
        .filter_map(|href| url.join(href).ok())
        .map(normalise)
        .collect();

    let entry = format!("screen-{index}.png");
    let path = work_dir.join(&entry);
    session.screenshot(&path).await?;
    let png = std::fs::read(&path).map_err(|error| {
        CapabilityError::Failed(format!("cannot read the screenshot for {url}: {error}"))
    })?;
    let sha256 = hex(&Sha256::digest(&png));
    let bytes = png.len();

    // Score through the analysis crate so this number is the same the `site` capability reports.
    let score = {
        let document = Document::new(url.as_str(), html);
        let evidence = PageEvidence::new(document, HttpEvidence::default());
        let findings = a11y::scan(&evidence);
        Rubric::default().category_score(&findings, Category::Accessibility)
    };
    let accessibility_score = (score.round() as i64).clamp(0, 100);

    Ok(Captured {
        screen: Screen {
            screen_id: url.as_str().to_string(),
            url: url.as_str().to_string(),
            title,
            headings,
            has_forms,
            has_media,
            accessibility_score: Some(accessibility_score),
            screenshot_entry: Some(entry.clone()),
            screenshot_sha256: Some(sha256),
            screenshot_bytes: Some(bytes),
            status: "captured",
        },
        links,
        png: Some((entry, png)),
    })
}

/// A page that failed after the start: it keeps its slot and its identity but carries no capture.
fn failed_screen(url: &Url) -> Screen {
    Screen {
        screen_id: url.as_str().to_string(),
        url: url.as_str().to_string(),
        title: None,
        headings: Vec::new(),
        has_forms: false,
        has_media: false,
        accessibility_score: None,
        screenshot_entry: None,
        screenshot_sha256: None,
        screenshot_bytes: None,
        status: "failed",
    }
}

/// Strip the fragment: two URLs equal but for `#frag` are one page.
fn normalise(mut url: Url) -> Url {
    url.set_fragment(None);
    url
}

/// Pull a string array out of the metadata object, tolerating a missing or non-array field.
fn string_list(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Lowercase hex, matching the other artifacts' digest spelling.
fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn plan_refuses_a_non_http_scheme() {
        let error = Plan::parse(&json!({ "url": "file:///etc/passwd" })).unwrap_err();
        assert!(matches!(error, CapabilityError::Invalid(_)));
    }

    #[test]
    fn plan_defaults_to_ten_pages() {
        let plan = Plan::parse(&json!({ "url": "https://example.com/" })).unwrap();
        assert_eq!(plan.max_pages, DEFAULT_MAX_PAGES);
    }

    #[test]
    fn plan_clamps_a_large_page_request_to_fifty() {
        let plan = Plan::parse(&json!({ "url": "https://example.com/", "max_pages": 99 })).unwrap();
        assert_eq!(plan.max_pages, MAX_MAX_PAGES);
    }
}
