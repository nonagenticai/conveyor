//! Sitemap expansion and the crawl scope guard.
//!
//! The library never fetches: this module only reads the sitemap XML the caller captured and
//! answers which of its `<loc>` entries lie inside the crawl's allowed host set. Host parsing and
//! the allow-list check are pure functions so the caller can run them before every fetch.

use std::collections::BTreeSet;

/// The lowercase host of an `http(s)` URL, or `None` for anything else.
///
/// A URL that is not an absolute `http`/`https` URL has no host to authorise and is never
/// fetchable through a crawl.
pub fn host_of(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return None;
    }
    parsed
        .host_str()
        .map(str::to_ascii_lowercase)
        .filter(|host| !host.is_empty())
}

/// The exact set of hosts a crawl may fetch from.
///
/// The set is built from the target URL, the sitemap URL and each named competitor URL — nothing
/// else. Every URL is checked against this set before it is fetched.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AllowedHosts {
    hosts: BTreeSet<String>,
}

impl AllowedHosts {
    pub fn new<I, S>(hosts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Self {
            hosts: hosts
                .into_iter()
                .map(|host| host.as_ref().trim().to_ascii_lowercase())
                .filter(|host| !host.is_empty())
                .collect(),
        }
    }

    /// Add the host of `url` when it is an `http(s)` URL, returning that host.
    pub fn insert_url(&mut self, url: &str) -> Option<String> {
        let host = host_of(url)?;
        self.hosts.insert(host.clone());
        Some(host)
    }

    /// Whether `url` is an `http(s)` URL whose host is in this set.
    pub fn allows(&self, url: &str) -> bool {
        host_of(url).is_some_and(|host| self.hosts.contains(&host))
    }

    pub fn contains_host(&self, host: &str) -> bool {
        self.hosts.contains(&host.trim().to_ascii_lowercase())
    }

    pub fn is_empty(&self) -> bool {
        self.hosts.is_empty()
    }
}

/// Every `<loc>` entry in a sitemap XML document, in document order, deduplicated.
///
/// The parse is deliberately forgiving: a malformed tag is skipped rather than refusing the
/// whole sitemap, and the common XML entities a URL carries are decoded.
pub fn locs(xml: &str) -> Vec<String> {
    let lower = xml.to_ascii_lowercase();
    let mut out: Vec<String> = Vec::new();
    let mut cursor = 0usize;
    while let Some(relative_start) = lower[cursor..].find("<loc>") {
        let start = cursor + relative_start + "<loc>".len();
        let Some(relative_end) = lower[start..].find("</loc>") else {
            break;
        };
        let end = start + relative_end;
        let value = unescape_xml(xml[start..end].trim());
        if !value.is_empty() && !out.contains(&value) {
            out.push(value);
        }
        cursor = end + "</loc>".len();
    }
    out
}

/// The sitemap's `<loc>` entries that lie inside `allowed` — the only pages a crawl may fetch.
pub fn sitemap_pages(xml: &str, allowed: &AllowedHosts) -> Vec<String> {
    locs(xml)
        .into_iter()
        .filter(|url| allowed.allows(url))
        .collect()
}

/// Decode the XML entities a sitemap URL may carry.
pub fn unescape_xml(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locs_reads_every_entry_in_order_and_decodes_entities() {
        let xml = r#"<?xml version="1.0"?>
            <urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
              <url><loc>https://example.test/one?a=1&amp;b=2</loc></url>
              <url><loc> https://example.test/two </loc></url>
              <url><loc>https://example.test/one?a=1&amp;b=2</loc></url>
            </urlset>"#;
        assert_eq!(
            locs(xml),
            vec![
                "https://example.test/one?a=1&b=2".to_owned(),
                "https://example.test/two".to_owned(),
            ]
        );
    }

    #[test]
    fn a_sitemap_listing_a_foreign_host_is_filtered_out() {
        let xml = "<urlset>\
            <url><loc>https://example.test/a</loc></url>\
            <url><loc>https://outside.test/b</loc></url>\
            <url><loc>https://sitemap.example.test/c</loc></url>\
            </urlset>";
        let mut allowed = AllowedHosts::default();
        assert_eq!(
            allowed.insert_url("https://example.test/"),
            Some("example.test".to_owned())
        );
        let _ = allowed.insert_url("https://sitemap.example.test/sitemap.xml");
        assert_eq!(
            sitemap_pages(xml, &allowed),
            vec![
                "https://example.test/a".to_owned(),
                "https://sitemap.example.test/c".to_owned(),
            ]
        );
    }

    #[test]
    fn non_http_urls_have_no_host_and_are_never_allowed() {
        assert_eq!(host_of("javascript:alert(1)"), None);
        assert_eq!(host_of("file:///etc/passwd"), None);
        assert_eq!(
            host_of("https://Example.TEST:8443/x"),
            Some("example.test".to_owned())
        );
        let allowed = AllowedHosts::new(["example.test"]);
        assert!(allowed.allows("https://example.test/x"));
        assert!(!allowed.allows("https://outside.test/x"));
        assert!(!allowed.allows("ftp://example.test/x"));
    }

    #[test]
    fn a_sitemap_without_closing_tags_yields_nothing() {
        assert!(locs("<urlset><url><loc>https://example.test/").is_empty());
        assert!(locs("not xml").is_empty());
    }
}
