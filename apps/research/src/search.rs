//! `POST /api/search` — a non-contract extension: one query against a web-search
//! provider, parsed into titled http(s) results.
//!
//! This is deliberately NOT part of the captured webscraper contract (`ROUTES`
//! and `openapi()` stay exactly the six captured operations). It is the estate's
//! reusable "search the web" primitive for callers that already reach this
//! service: query in, bounded result list out, nothing else.
//!
//! The fetch goes through the same SSRF-guarded `fetch::fetch_page` as a
//! scrape, so the configured endpoints obey the same address rules and body cap.
//! The primary provider is Seznam's HTML endpoint (a GET with `q=` and
//! `lang=en`) and the fallback is Mwmbl's JSON search API (a GET with `s=`);
//! a failed primary is retried once on the fallback, and every provider failing
//! is an honest `502`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::fetch::{FetchOptions, fetch_page};

/// The Seznam HTML endpoint used as the primary provider. A query is appended
/// as form-encoded `q=<query>&lang=en` and fetched with GET.
pub const DEFAULT_SEARCH_BASE_URL: &str = "https://search.seznam.cz/";
/// The Mwmbl JSON API used as the fallback provider (`s=<query>`).
pub const DEFAULT_SEARCH_FALLBACK_URL: &str = "https://mwmbl.org/api/v1/search/";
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
// Both providers serve their result list to a desktop browser UA; a bare bot UA
// can get an empty or challenge page.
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
    Seznam,
    Mwmbl,
}

impl ProviderKind {
    fn engine_name(self) -> &'static str {
        match self {
            Self::Seznam => "seznam",
            Self::Mwmbl => "mwmbl",
        }
    }

    fn parse(self, body: &str, limit: usize) -> Result<Vec<SearchResult>, String> {
        match self {
            Self::Seznam => Ok(parse_seznam_results(body, limit)),
            Self::Mwmbl => parse_mwmbl_results(body, limit),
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

/// Parse Seznam's HTML result list into deduplicated http(s) results.
///
/// Each organic result carries an `a[data-e-a="heading"]` title link inside a
/// result card; the card also holds a `div.e69e8d` snippet. Anything that does
/// not resolve to an external http(s) URL is skipped.
pub fn parse_seznam_results(html: &str, limit: usize) -> Vec<SearchResult> {
    let document = Html::parse_document(html);
    let heading_selector = Selector::parse("a[data-e-a=\"heading\"]").expect("static selector");
    let snippet_selector = Selector::parse("div.e69e8d").expect("static selector");

    let mut results: Vec<SearchResult> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for anchor in document.select(&heading_selector) {
        if results.len() >= limit {
            break;
        }
        let title = collapse(&anchor.text().collect::<Vec<_>>().join(" "));
        if title.is_empty() {
            continue;
        }
        let Some(href) = anchor.value().attr("href") else {
            continue;
        };
        let Some(url) = decode_seznam_href(href) else {
            continue;
        };
        if !seen.insert(url.clone()) {
            continue;
        }
        let card = anchor
            .parent()
            .and_then(ElementRef::wrap)
            .and_then(|heading| heading.parent())
            .and_then(ElementRef::wrap);
        let snippet = card
            .and_then(|card| card.select(&snippet_selector).next())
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

#[derive(Debug, Deserialize)]
struct MwmblText {
    #[serde(default)]
    value: String,
}

#[derive(Debug, Deserialize)]
struct MwmblItem {
    #[serde(default)]
    url: String,
    #[serde(default)]
    title: Vec<MwmblText>,
    #[serde(default)]
    extract: Vec<MwmblText>,
}

/// Parse Mwmbl's JSON result array into deduplicated http(s) results.
///
/// Each item carries `url`, a `title` array of `{value}` fragments and an
/// `extract` snippet array in the same shape. Malformed JSON is a provider
/// error so the chain can fall back instead of returning an empty success.
pub fn parse_mwmbl_results(body: &str, limit: usize) -> Result<Vec<SearchResult>, String> {
    let items: Vec<MwmblItem> =
        serde_json::from_str(body).map_err(|error| format!("invalid JSON: {error}"))?;

    let mut results: Vec<SearchResult> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for item in items {
        if results.len() >= limit {
            break;
        }
        let title = collapse(&join_mwmbl_text(&item.title));
        if title.is_empty() {
            continue;
        }
        let Some(url) = decode_mwmbl_href(&item.url) else {
            continue;
        };
        if !seen.insert(url.clone()) {
            continue;
        }
        let snippet = collapse(&join_mwmbl_text(&item.extract));
        results.push(SearchResult {
            title: truncate(&title, MAX_TITLE_CHARS),
            url,
            snippet: truncate(&snippet, MAX_SNIPPET_CHARS),
        });
    }

    Ok(results)
}

fn join_mwmbl_text(parts: &[MwmblText]) -> String {
    let mut out = String::new();
    for part in parts {
        out.push_str(&part.value);
    }
    out
}

/// Resolve a Seznam result href to an absolute external http(s) URL. Returns
/// `None` for anything else, including Seznam-internal links.
fn decode_seznam_href(href: &str) -> Option<String> {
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
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    parsed.host_str()?;
    if is_seznam(&parsed) {
        return None;
    }
    Some(parsed.to_string())
}

/// Resolve an Mwmbl result URL to an absolute external http(s) URL. Returns
/// `None` for anything else, including Mwmbl-internal links.
fn decode_mwmbl_href(href: &str) -> Option<String> {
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
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    parsed.host_str()?;
    if is_mwmbl(&parsed) {
        return None;
    }
    Some(parsed.to_string())
}

fn is_seznam(url: &Url) -> bool {
    url.host_str()
        .map(|host| {
            let host = host.to_ascii_lowercase();
            host == "seznam.cz" || host.ends_with(".seznam.cz")
        })
        .unwrap_or(false)
}

fn is_mwmbl(url: &Url) -> bool {
    url.host_str()
        .map(|host| {
            let host = host.to_ascii_lowercase();
            host == "mwmbl.org" || host.ends_with(".mwmbl.org")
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
    if url.to_ascii_lowercase().contains("mwmbl") {
        ProviderKind::Mwmbl
    } else {
        ProviderKind::Seznam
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

fn build_query_url(kind: ProviderKind, base_url: &str, query: &str) -> Result<Url, String> {
    let mut url = Url::parse(base_url).map_err(|error| {
        format!(
            "{}: search base url is invalid: {error}",
            kind.engine_name()
        )
    })?;
    match kind {
        ProviderKind::Seznam => {
            url.query_pairs_mut()
                .append_pair("q", query)
                .append_pair("lang", "en");
        }
        ProviderKind::Mwmbl => {
            url.query_pairs_mut().append_pair("s", query);
        }
    }
    Ok(url)
}

fn search_headers() -> BTreeMap<String, String> {
    let mut headers = BTreeMap::new();
    headers.insert(
        "accept".to_string(),
        "text/html,application/xhtml+xml,application/xml;q=0.9,application/json;q=0.8,*/*;q=0.7"
            .to_string(),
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
    let url = build_query_url(kind, base_url, query)?;
    let page = fetch_page(
        url.as_str(),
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
    let results = kind
        .parse(&page.html_content, limit)
        .map_err(|error| format!("{}: {error}", kind.engine_name()))?;
    if results.is_empty() && looks_like_challenge(&page.html_content) {
        return Err(format!("{}: returned a challenge page", kind.engine_name()));
    }
    Ok(results)
}

/// One query against the primary provider, falling back once to the secondary
/// provider when the primary fails or refuses. The Seznam primary receives a
/// GET with `q=<query>&lang=en`; the Mwmbl fallback receives a GET with
/// `s=<query>`. Successful answers are cached for five minutes per (query,
/// limit), including the engine that answered.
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

    const SEZNAM_FIXTURE: &str = include_str!("../tests/fixtures/search/seznam.html");
    const MWMBL_FIXTURE: &str = include_str!("../tests/fixtures/search/mwmbl.json");

    #[test]
    fn parses_seznam_cards_dedupes_and_honours_the_limit() {
        let results = parse_seznam_results(SEZNAM_FIXTURE, 5);
        assert_eq!(results.len(), 2, "{results:?}");
        assert_eq!(results[0].url, "https://example.com/sourdough");
        assert_eq!(results[0].title, "Sourdough Bakery — Example");
        assert_eq!(results[0].snippet, "Fresh sourdough baked daily.");
        assert_eq!(results[1].url, "https://second.example/menu");
        assert_eq!(results[1].title, "Second Bakery Menu");
        assert_eq!(results[1].snippet, "Rye loaves and pastries.");
        assert_eq!(parse_seznam_results(SEZNAM_FIXTURE, 1).len(), 1);
    }

    #[test]
    fn parses_mwmbl_json_dedupes_and_honours_the_limit() {
        let results = parse_mwmbl_results(MWMBL_FIXTURE, 5).expect("valid JSON");
        assert_eq!(results.len(), 2, "{results:?}");
        assert_eq!(results[0].url, "https://example.com/sourdough");
        assert_eq!(results[0].title, "Sourdough Bakery — Example");
        assert_eq!(results[0].snippet, "Fresh sourdough baked daily.");
        assert_eq!(results[1].url, "https://second.example/menu");
        assert_eq!(results[1].title, "Second Bakery Menu");
        assert_eq!(results[1].snippet, "Rye loaves and pastries.");
        assert_eq!(
            parse_mwmbl_results(MWMBL_FIXTURE, 1)
                .expect("valid JSON")
                .len(),
            1
        );
        assert!(parse_mwmbl_results("not json", 5).is_err());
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
        assert!(decode_seznam_href("javascript:alert(1)").is_none());
        assert!(decode_seznam_href("https://www.seznam.cz/").is_none());
        assert!(decode_seznam_href("https://search.seznam.cz/?q=x").is_none());
        assert_eq!(
            decode_seznam_href("https://example.com/a"),
            Some("https://example.com/a".to_string())
        );
        assert_eq!(
            decode_seznam_href("//example.com/b"),
            Some("https://example.com/b".to_string())
        );

        assert!(decode_mwmbl_href("javascript:alert(1)").is_none());
        assert!(decode_mwmbl_href("https://mwmbl.org/about").is_none());
        assert_eq!(
            decode_mwmbl_href("https://example.com/sourdough"),
            Some("https://example.com/sourdough".to_string())
        );
    }

    #[test]
    fn query_urls_carry_the_expected_parameters() {
        let seznam = build_query_url(
            ProviderKind::Seznam,
            DEFAULT_SEARCH_BASE_URL,
            "history of bread",
        )
        .expect("url");
        let pairs: HashMap<_, _> = seznam.query_pairs().into_owned().collect();
        assert_eq!(pairs.get("q").map(String::as_str), Some("history of bread"));
        assert_eq!(pairs.get("lang").map(String::as_str), Some("en"));

        let mwmbl = build_query_url(
            ProviderKind::Mwmbl,
            DEFAULT_SEARCH_FALLBACK_URL,
            "history of bread",
        )
        .expect("url");
        let pairs: HashMap<_, _> = mwmbl.query_pairs().into_owned().collect();
        assert_eq!(pairs.get("s").map(String::as_str), Some("history of bread"));
    }

    #[test]
    fn provider_kinds_and_challenge_pages_are_classified() {
        assert_eq!(provider_kind(DEFAULT_SEARCH_BASE_URL), ProviderKind::Seznam);
        assert_eq!(
            provider_kind(DEFAULT_SEARCH_FALLBACK_URL),
            ProviderKind::Mwmbl
        );
        assert!(looks_like_challenge(
            "<html><title>Making sure you're not a bot!</title></html>"
        ));
        assert!(!looks_like_challenge(SEZNAM_FIXTURE));
    }
}
