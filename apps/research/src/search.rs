//! `POST /api/search` — a non-contract extension: one query against DuckDuckGo's
//! HTML endpoint, parsed into titled http(s) results.
//!
//! This is deliberately NOT part of the captured webscraper contract (`ROUTES`
//! and `openapi()` stay exactly the six captured operations). It is the estate's
//! reusable "search the web" primitive for callers that already reach this
//! service: query in, bounded result list out, nothing else.
//!
//! The fetch goes through the same SSRF-guarded `fetch::fetch_page` as a scrape,
//! so the configured endpoint obeys the same address rules and body cap, and it
//! can be pointed at a local fixture in tests via `SEARCH_BASE_URL`.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::fetch::{FetchOptions, fetch_form_post};

/// The DuckDuckGo HTML endpoint. `q` is appended by [`search_web`].
pub const DEFAULT_SEARCH_BASE_URL: &str = "https://html.duckduckgo.com/html/";
/// Longest accepted query, in characters.
pub const MAX_QUERY_CHARS: usize = 200;
/// Results returned when the caller does not name a limit.
pub const DEFAULT_LIMIT: usize = 5;
/// Hard ceiling on results per request.
pub const MAX_LIMIT: usize = 10;

const SEARCH_TIMEOUT_SECONDS: f64 = 10.0;
const MAX_SEARCH_BYTES: usize = 1_000_000;
const CACHE_TTL: Duration = Duration::from_secs(300);
const MAX_CACHE_ENTRIES: usize = 100;
const MAX_TITLE_CHARS: usize = 200;
const MAX_SNIPPET_CHARS: usize = 300;
// DuckDuckGo serves the HTML result list to a desktop browser UA (the same
// value the specralabs DuckDuckGo client uses); a bare bot UA can get an empty
// or challenge page.
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

#[derive(Debug, Clone, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponse {
    pub query: String,
    pub engine: String,
    pub results: Vec<SearchResult>,
}

#[derive(Debug)]
pub enum SearchError {
    /// The upstream engine answered with a non-200 status.
    Upstream(String),
    /// The fetch itself failed (transport, timeout, blocked address, body cap).
    Fetch(String),
}

impl std::fmt::Display for SearchError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Upstream(message) | Self::Fetch(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for SearchError {}

/// Trim and bound the query, and resolve the limit to 1..=MAX_LIMIT.
pub fn validate(query: &str, limit: Option<usize>) -> Result<(String, usize), String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Err("query: must not be empty".to_string());
    }
    if trimmed.chars().count() > MAX_QUERY_CHARS {
        return Err(format!(
            "query: is longer than {MAX_QUERY_CHARS} characters"
        ));
    }
    let resolved = match limit {
        None => DEFAULT_LIMIT,
        Some(0) => return Err(format!("limit: must be between 1 and {MAX_LIMIT}")),
        Some(value) if value > MAX_LIMIT => {
            return Err(format!("limit: must be between 1 and {MAX_LIMIT}"));
        }
        Some(value) => value,
    };
    Ok((trimmed.to_string(), resolved))
}

/// Parse the DuckDuckGo HTML result list into deduplicated http(s) results.
///
/// Each `div.result` block carries one `a.result__a` link and one
/// `.result__snippet`; links may be relative protocol links through
/// `duckduckgo.com/l/?uddg=<encoded target>`. Anything that does not resolve to
/// an http(s) URL is skipped, never emitted as a broken result.
pub fn parse_results(html: &str, limit: usize) -> Vec<SearchResult> {
    let document = Html::parse_document(html);
    let block_selector = Selector::parse("div.result").expect("static selector");
    let link_selector = Selector::parse("a.result__a, a.result__url").expect("static selector");
    let snippet_selector = Selector::parse(".result__snippet").expect("static selector");

    let mut results: Vec<SearchResult> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for block in document.select(&block_selector) {
        if results.len() >= limit {
            break;
        }
        let Some(anchor) = block.select(&link_selector).next() else {
            continue;
        };
        let title = collapse(&anchor.text().collect::<Vec<_>>().join(" "));
        if title.is_empty() {
            continue;
        }
        let Some(href) = anchor.value().attr("href") else {
            continue;
        };
        let Some(url) = decode_href(href) else {
            continue;
        };
        if !seen.insert(url.clone()) {
            continue;
        }
        let snippet = block
            .select(&snippet_selector)
            .next()
            .map(|element| collapse(&element.text().collect::<Vec<_>>().join(" ")))
            .unwrap_or_default();
        results.push(SearchResult {
            title: truncate(&title, MAX_TITLE_CHARS),
            url,
            snippet: truncate(&snippet, MAX_SNIPPET_CHARS),
        });
    }

    // A layout without `div.result` blocks still exposes the anchors; keep the
    // titles and URLs rather than returning nothing for a markup tweak.
    if results.is_empty() {
        for anchor in document.select(&link_selector) {
            if results.len() >= limit {
                break;
            }
            let title = collapse(&anchor.text().collect::<Vec<_>>().join(" "));
            let Some(href) = anchor.value().attr("href") else {
                continue;
            };
            let Some(url) = decode_href(href) else {
                continue;
            };
            if title.is_empty() || !seen.insert(url.clone()) {
                continue;
            }
            results.push(SearchResult {
                title: truncate(&title, MAX_TITLE_CHARS),
                url,
                snippet: String::new(),
            });
        }
    }

    results
}

/// Resolve a result href to an absolute http(s) URL, unwrapping DuckDuckGo's
/// `/l/?uddg=` redirector. Returns `None` for anything else.
fn decode_href(href: &str) -> Option<String> {
    let trimmed = href.trim();
    if trimmed.is_empty() {
        return None;
    }
    let absolute = if let Some(rest) = trimmed.strip_prefix("//") {
        format!("https://{rest}")
    } else {
        trimmed.to_string()
    };
    let parsed = Url::parse(&absolute).ok()?;
    let target =
        if is_duckduckgo(&parsed) && (parsed.path().starts_with("/l/") || parsed.path() == "/l") {
            parsed
                .query_pairs()
                .find(|(name, _)| name == "uddg" || name == "u")
                .map(|(_, value)| value.into_owned())?
        } else {
            absolute
        };
    let target_url = Url::parse(&target).ok()?;
    if !matches!(target_url.scheme(), "http" | "https") {
        return None;
    }
    target_url.host_str()?;
    if is_duckduckgo(&target_url) {
        return None;
    }
    Some(target_url.to_string())
}

fn is_duckduckgo(url: &Url) -> bool {
    url.host_str()
        .map(|host| {
            let host = host.to_ascii_lowercase();
            host == "duckduckgo.com" || host.ends_with(".duckduckgo.com")
        })
        .unwrap_or(false)
}

fn collapse(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_string()
    } else {
        value.chars().take(max).collect()
    }
}

type SearchCache = HashMap<String, (Instant, Vec<SearchResult>)>;

fn cache() -> &'static Mutex<SearchCache> {
    static CACHE: OnceLock<Mutex<SearchCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cache_get(key: &str) -> Option<Vec<SearchResult>> {
    let guard = cache().lock().ok()?;
    let (at, results) = guard.get(key)?;
    if at.elapsed() < CACHE_TTL {
        Some(results.clone())
    } else {
        None
    }
}

fn cache_put(key: String, results: Vec<SearchResult>) {
    let Ok(mut guard) = cache().lock() else {
        return;
    };
    guard.retain(|_, (at, _)| at.elapsed() < CACHE_TTL);
    if guard.len() >= MAX_CACHE_ENTRIES
        && let Some(oldest) = guard
            .iter()
            .min_by_key(|(_, (at, _))| *at)
            .map(|(key, _)| key.clone())
    {
        guard.remove(&oldest);
    }
    guard.insert(key, (Instant::now(), results));
}

/// One query against `base_url` (the DuckDuckGo HTML endpoint by default).
/// Successful answers are cached for five minutes per (query, limit).
pub async fn search_web(
    query: &str,
    limit: usize,
    base_url: &str,
    allowed_hosts: &[String],
) -> Result<SearchResponse, SearchError> {
    let cache_key = format!("{}|{}", query.to_ascii_lowercase(), limit);
    if let Some(results) = cache_get(&cache_key) {
        return Ok(SearchResponse {
            query: query.to_string(),
            engine: "duckduckgo".to_string(),
            results,
        });
    }

    let url = Url::parse(base_url)
        .map_err(|error| SearchError::Fetch(format!("search base url is invalid: {error}")))?;

    // DuckDuckGo's HTML endpoint answers `POST` with a form-encoded `q` (the
    // request shape the specralabs DuckDuckGo client uses).
    let page = fetch_form_post(
        url.as_str(),
        query,
        &FetchOptions {
            timeout_seconds: SEARCH_TIMEOUT_SECONDS,
            user_agent: Some(USER_AGENT),
            headers: None,
            cookies: None,
            allowed_hosts,
            max_body_bytes: MAX_SEARCH_BYTES,
        },
    )
    .await
    .map_err(|error| SearchError::Fetch(error.to_string()))?;

    if page.status_code != 200 {
        return Err(SearchError::Upstream(format!(
            "the search engine answered HTTP {}",
            page.status_code
        )));
    }

    let results = parse_results(&page.html_content, limit);
    cache_put(cache_key, results.clone());
    Ok(SearchResponse {
        query: query.to_string(),
        engine: "duckduckgo".to_string(),
        results,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/search/ddg.html");

    #[test]
    fn parses_redirect_links_dedupes_and_honours_the_limit() {
        let results = parse_results(FIXTURE, 5);
        assert_eq!(results.len(), 2, "{results:?}");
        assert_eq!(results[0].url, "https://example.com/sourdough");
        assert_eq!(results[0].title, "Sourdough Bakery — Example");
        assert_eq!(results[0].snippet, "Fresh sourdough baked daily.");
        assert_eq!(results[1].url, "https://second.example/menu");
    }

    #[test]
    fn the_limit_caps_the_list() {
        assert_eq!(parse_results(FIXTURE, 1).len(), 1);
    }

    #[test]
    fn validate_bounds_the_query_and_limit() {
        assert_eq!(
            validate("  bread  ", None).unwrap(),
            ("bread".to_string(), 5)
        );
        assert!(validate("   ", None).is_err());
        assert!(validate(&"x".repeat(MAX_QUERY_CHARS + 1), None).is_err());
        assert!(validate("bread", Some(0)).is_err());
        assert!(validate("bread", Some(MAX_LIMIT + 1)).is_err());
        assert_eq!(validate("bread", Some(10)).unwrap().1, 10);
    }

    #[test]
    fn non_http_and_internal_links_are_skipped() {
        assert!(decode_href("javascript:alert(1)").is_none());
        assert!(decode_href("https://duckduckgo.com/y.js?u=1").is_none());
        assert_eq!(
            decode_href("//duckduckgo.com/l/?uddg=https%3A%2F%2Fexample.com%2Fa&amp;rut=x"),
            Some("https://example.com/a".to_string())
        );
        assert_eq!(
            decode_href("//duckduckgo.com/l/?u=https%3A%2F%2Fexample.com%2Fb"),
            Some("https://example.com/b".to_string())
        );
    }
}
