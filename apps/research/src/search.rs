//! `POST /api/search` — a non-contract extension: one query against a web-search
//! HTML endpoint, parsed into titled http(s) results.
//!
//! This is deliberately NOT part of the captured webscraper contract (`ROUTES`
//! and `openapi()` stay exactly the six captured operations). It is the estate's
//! reusable "search the web" primitive for callers that already reach this
//! service: query in, bounded result list out, nothing else.
//!
//! The fetch goes through the same SSRF-guarded `fetch::fetch_form_post` as a
//! scrape, so the configured endpoints obey the same address rules and body cap.
//! The primary provider is Bing's HTML endpoint (a form POST with `q=`) and the
//! fallback is DuckDuckGo's HTML endpoint; a failed primary is retried once on
//! the fallback, and every provider failing is an honest `502`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use base64::Engine as _;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::fetch::{FetchOptions, fetch_form_post};

/// The Bing HTML endpoint used as the primary provider. A form-encoded `q` is
/// posted to it by [`search_web`].
pub const DEFAULT_SEARCH_BASE_URL: &str = "https://www.bing.com/search";
/// The DuckDuckGo HTML endpoint used as the fallback provider.
pub const DEFAULT_SEARCH_FALLBACK_URL: &str = "https://html.duckduckgo.com/html/";
/// Longest accepted query, in characters.
pub const MAX_QUERY_CHARS: usize = 200;
/// Results returned when the caller does not name a limit.
pub const DEFAULT_LIMIT: usize = 5;
/// Hard ceiling on results per request.
pub const MAX_LIMIT: usize = 10;

/// Total wall-clock budget for the provider chain, in seconds.
const SEARCH_TIMEOUT_SECONDS: f64 = 10.0;
const MAX_SEARCH_BYTES: usize = 1_000_000;
const CACHE_TTL: Duration = Duration::from_secs(300);
const MAX_CACHE_ENTRIES: usize = 100;
const MAX_TITLE_CHARS: usize = 200;
const MAX_SNIPPET_CHARS: usize = 300;
// Both endpoints serve their HTML result list to a desktop browser UA; a bare
// bot UA can get an empty or challenge page.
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
    /// The upstream engines failed or answered with non-200 statuses.
    Upstream(String),
    /// The fetch itself failed before an engine answered.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProviderKind {
    Bing,
    DuckDuckGo,
}

impl ProviderKind {
    fn engine_name(self) -> &'static str {
        match self {
            Self::Bing => "bing",
            Self::DuckDuckGo => "duckduckgo",
        }
    }

    fn parse(self, html: &str, limit: usize) -> Vec<SearchResult> {
        match self {
            Self::Bing => parse_bing_results(html, limit),
            Self::DuckDuckGo => parse_results(html, limit),
        }
    }
}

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

/// Parse Bing's HTML result list into deduplicated http(s) results.
///
/// Each `li.b_algo` block carries a `h2 a` title link (or `a.tilk` as a
/// fallback) and a `.b_caption` snippet. Result hrefs may be Bing
/// `bing.com/ck/a?...&u=a1<base64url>` redirectors; the target URL is decoded
/// and anything that does not resolve to an http(s) URL is skipped.
pub fn parse_bing_results(html: &str, limit: usize) -> Vec<SearchResult> {
    let document = Html::parse_document(html);
    let block_selector = Selector::parse("li.b_algo").expect("static selector");
    let title_selector = Selector::parse("h2 a").expect("static selector");
    let site_selector = Selector::parse("a.tilk").expect("static selector");
    let snippet_paragraph_selector = Selector::parse(".b_caption p").expect("static selector");
    let snippet_block_selector = Selector::parse(".b_caption").expect("static selector");

    let mut results: Vec<SearchResult> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for block in document.select(&block_selector) {
        if results.len() >= limit {
            break;
        }
        let Some(anchor) = block
            .select(&title_selector)
            .next()
            .or_else(|| block.select(&site_selector).next())
        else {
            continue;
        };
        let title = collapse(&anchor.text().collect::<Vec<_>>().join(" "));
        if title.is_empty() {
            continue;
        }
        let Some(href) = anchor.value().attr("href") else {
            continue;
        };
        let Some(url) = decode_bing_href(href) else {
            continue;
        };
        if !seen.insert(url.clone()) {
            continue;
        }
        let snippet = block
            .select(&snippet_paragraph_selector)
            .next()
            .or_else(|| block.select(&snippet_block_selector).next())
            .map(|element| collapse(&element.text().collect::<Vec<_>>().join(" ")))
            .unwrap_or_default();
        results.push(SearchResult {
            title: truncate(&title, MAX_TITLE_CHARS),
            url,
            snippet: truncate(&snippet, MAX_SNIPPET_CHARS),
        });
    }

    results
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

/// Resolve a Bing result href to an absolute http(s) URL, unwrapping
/// `bing.com/ck/a?...&u=a1<base64url>` redirectors. Returns `None` for
/// anything else, including Bing-internal links.
fn decode_bing_href(href: &str) -> Option<String> {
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
    let target = if is_bing(&parsed) && parsed.path().starts_with("/ck/") {
        let encoded = parsed
            .query_pairs()
            .find(|(name, _)| name == "u")
            .map(|(_, value)| value.into_owned())?;
        decode_bing_redirect(&encoded)?
    } else {
        absolute
    };
    let target_url = Url::parse(&target).ok()?;
    if !matches!(target_url.scheme(), "http" | "https") {
        return None;
    }
    target_url.host_str()?;
    if is_bing(&target_url) {
        return None;
    }
    Some(target_url.to_string())
}

/// Decode Bing's `u=a1<base64url>` redirect payload. The `a1` prefix is
/// Bing's marker; accept an unprefixed payload too so a variant still decodes.
fn decode_bing_redirect(value: &str) -> Option<String> {
    let encoded = value.strip_prefix("a1").unwrap_or(value);
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(encoded)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(encoded))
        .ok()?;
    String::from_utf8(bytes).ok()
}

/// Resolve a DuckDuckGo result href to an absolute http(s) URL, unwrapping
/// DuckDuckGo's `/l/?uddg=` redirector. Returns `None` for anything else.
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

fn is_bing(url: &Url) -> bool {
    url.host_str()
        .map(|host| {
            let host = host.to_ascii_lowercase();
            host == "bing.com" || host.ends_with(".bing.com")
        })
        .unwrap_or(false)
}

/// True when a 200 response is clearly a bot challenge rather than a result
/// list, so it can fall back instead of being returned as an empty success.
fn looks_like_challenge(html: &str) -> bool {
    let lowered = html.to_ascii_lowercase();
    for marker in [
        "making sure you're not a bot",
        "verify you are human",
        "unusual traffic",
        "anomaly-modal",
        "captcha-delivery",
        "challenge-form",
        "are you a robot",
    ] {
        if lowered.contains(marker) {
            return true;
        }
    }
    false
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

fn provider_kind(url: &str) -> ProviderKind {
    if url.to_ascii_lowercase().contains("duckduckgo") {
        ProviderKind::DuckDuckGo
    } else {
        ProviderKind::Bing
    }
}

fn providers(base_url: &str, fallback_url: &str) -> Vec<(ProviderKind, String)> {
    let mut out: Vec<(ProviderKind, String)> = Vec::new();
    for candidate in [base_url, fallback_url] {
        let trimmed = candidate.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value = trimmed.to_string();
        if out
            .iter()
            .any(|(_, existing)| existing.as_str() == value.as_str())
        {
            continue;
        }
        out.push((provider_kind(&value), value));
    }
    out
}

fn search_headers() -> BTreeMap<String, String> {
    let mut headers = BTreeMap::new();
    headers.insert(
        "accept".to_string(),
        "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8".to_string(),
    );
    headers.insert("accept-language".to_string(), "en-US,en;q=0.9".to_string());
    headers
}

type SearchCache = HashMap<String, (Instant, String, Vec<SearchResult>)>;

fn cache() -> &'static Mutex<SearchCache> {
    static CACHE: OnceLock<Mutex<SearchCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cache_get(key: &str) -> Option<(String, Vec<SearchResult>)> {
    let guard = cache().lock().ok()?;
    let (at, engine, results) = guard.get(key)?;
    if at.elapsed() < CACHE_TTL {
        Some((engine.clone(), results.clone()))
    } else {
        None
    }
}

fn cache_put(key: String, engine: String, results: Vec<SearchResult>) {
    let Ok(mut guard) = cache().lock() else {
        return;
    };
    guard.retain(|_, (at, _, _)| at.elapsed() < CACHE_TTL);
    if guard.len() >= MAX_CACHE_ENTRIES
        && let Some(oldest) = guard
            .iter()
            .min_by_key(|(_, (at, _, _))| *at)
            .map(|(key, _)| key.clone())
    {
        guard.remove(&oldest);
    }
    guard.insert(key, (Instant::now(), engine, results));
}

async fn query_provider(
    kind: ProviderKind,
    base_url: &str,
    query: &str,
    limit: usize,
    timeout_seconds: f64,
    headers: &BTreeMap<String, String>,
    allowed_hosts: &[String],
) -> Result<Vec<SearchResult>, String> {
    let url = Url::parse(base_url).map_err(|error| {
        format!(
            "{}: search base url is invalid: {error}",
            kind.engine_name()
        )
    })?;
    let page = fetch_form_post(
        url.as_str(),
        query,
        &FetchOptions {
            timeout_seconds,
            user_agent: Some(USER_AGENT),
            headers: Some(headers),
            cookies: None,
            allowed_hosts,
            max_body_bytes: MAX_SEARCH_BYTES,
        },
    )
    .await
    .map_err(|error| format!("{}: {error}", kind.engine_name()))?;
    if page.status_code != 200 {
        return Err(format!(
            "{}: the search engine answered HTTP {}",
            kind.engine_name(),
            page.status_code
        ));
    }
    let results = kind.parse(&page.html_content, limit);
    if results.is_empty() && looks_like_challenge(&page.html_content) {
        return Err(format!("{}: returned a challenge page", kind.engine_name()));
    }
    Ok(results)
}

/// One query against the primary provider, falling back once to the secondary
/// provider when the primary fails or refuses. Both providers receive a
/// form-encoded `POST` with `q=<query>`. Successful answers are cached for five
/// minutes per (query, limit), including the engine that answered.
pub async fn search_web(
    query: &str,
    limit: usize,
    base_url: &str,
    fallback_url: &str,
    allowed_hosts: &[String],
) -> Result<SearchResponse, SearchError> {
    let cache_key = format!("{}|{}", query.to_ascii_lowercase(), limit);
    if let Some((engine, results)) = cache_get(&cache_key) {
        return Ok(SearchResponse {
            query: query.to_string(),
            engine,
            results,
        });
    }

    let chain = providers(base_url, fallback_url);
    if chain.is_empty() {
        return Err(SearchError::Fetch(
            "no search provider is configured".to_string(),
        ));
    }
    let per_provider_timeout = (SEARCH_TIMEOUT_SECONDS / chain.len() as f64).max(1.0);
    let headers = search_headers();
    let mut errors: Vec<String> = Vec::new();
    for (kind, url) in &chain {
        match query_provider(
            *kind,
            url,
            query,
            limit,
            per_provider_timeout,
            &headers,
            allowed_hosts,
        )
        .await
        {
            Ok(results) => {
                let engine = kind.engine_name().to_string();
                cache_put(cache_key, engine.clone(), results.clone());
                return Ok(SearchResponse {
                    query: query.to_string(),
                    engine,
                    results,
                });
            }
            Err(error) => errors.push(error),
        }
    }
    Err(SearchError::Upstream(format!(
        "all search providers failed: {}",
        errors.join("; ")
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/search/ddg.html");
    const BING_FIXTURE: &str = include_str!("../tests/fixtures/search/bing.html");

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
        assert_eq!(parse_bing_results(BING_FIXTURE, 1).len(), 1);
    }

    #[test]
    fn bing_parses_redirect_and_direct_links_and_skips_unsafe_ones() {
        let results = parse_bing_results(BING_FIXTURE, 5);
        assert_eq!(results.len(), 2, "{results:?}");
        assert_eq!(results[0].url, "https://example.com/sourdough");
        assert_eq!(results[0].title, "Sourdough Bakery — Example");
        assert_eq!(results[0].snippet, "Fresh sourdough baked daily.");
        assert_eq!(results[1].url, "https://second.example/menu");
        assert_eq!(results[1].title, "Second Bakery Menu");
        assert_eq!(results[1].snippet, "Rye loaves and pastries.");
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

        assert!(decode_bing_href("javascript:alert(1)").is_none());
        assert!(decode_bing_href("https://www.bing.com/ck/a?p=missing").is_none());
        assert!(
            decode_bing_href(
                "https://www.bing.com/ck/a?u=a1aHR0cHM6Ly93d3cuYmluZy5jb20vY2svYT94PTE"
            )
            .is_none()
        );
        assert_eq!(
            decode_bing_href(
                "https://www.bing.com/ck/a?!&&u=a1aHR0cHM6Ly9leGFtcGxlLmNvbS9zb3VyZG91Z2g&ntb=1"
            ),
            Some("https://example.com/sourdough".to_string())
        );
    }

    #[test]
    fn provider_kinds_and_challenge_pages_are_classified() {
        assert_eq!(provider_kind(DEFAULT_SEARCH_BASE_URL), ProviderKind::Bing);
        assert_eq!(
            provider_kind(DEFAULT_SEARCH_FALLBACK_URL),
            ProviderKind::DuckDuckGo
        );
        assert!(looks_like_challenge(
            "<html><title>Making sure you're not a bot!</title></html>"
        ));
        assert!(!looks_like_challenge(BING_FIXTURE));
    }
}
