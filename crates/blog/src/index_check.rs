//! B06 (#1718) — `blog.index_check`: the built-output rows (10, 11, 13, 14, 16).
//!
//! The `dist/` tree, the sitemap, the feed and the tracked assets are build outputs, not authored
//! prose. This module reads their **presence and content** deterministically; it generates
//! nothing (that is B07) and only reports what is missing from the committed tree.
//!
//! | §13 row | Rule id | What fails it |
//! |---|---|---|
//! | 10 | `index.dist_missing` | no `dist/` files at all |
//! | 10 | `index.dist_article_missing` | an article's built page is not in `dist/` |
//! | 11 | `index.og_asset_missing` | an article's OG card is not a tracked asset |
//! | 13 | `index.sitemap_missing` | no sitemap |
//! | 13 | `index.sitemap_page_missing` | an article's URL is not in the sitemap |
//! | 14 | `index.page_cap` | the article count exceeds the 1000-page cap |
//! | 16 | `index.feed_missing` | no feed |
//! | 16 | `index.feed_entry_missing` | an article's canonical URL is not in the feed |

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::finding::{Finding, Severity};

/// The default page cap (BLOG-SPEC §13 row 14).
pub const PAGE_CAP: u32 = 1000;

/// One article the index must carry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IndexArticle {
    /// The article slug.
    pub slug: String,
    /// The canonical URL (`/blog/<slug>`).
    pub canonical_url: String,
}

/// The `blog.index_check` input: the committed tree's facts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IndexCheckInput {
    /// The articles the build should have produced.
    pub articles: Vec<IndexArticle>,
    /// The relative paths present under `dist/` (e.g. `blog/foo.html`, `sitemap.xml`).
    #[serde(default)]
    pub dist_files: Vec<String>,
    /// The contents of the committed sitemap, when present.
    #[serde(default)]
    pub sitemap: Option<String>,
    /// The contents of the committed feed, when present.
    #[serde(default)]
    pub feed: Option<String>,
    /// The tracked asset paths (e.g. `assets/og/blog-foo.png`).
    #[serde(default)]
    pub tracked_assets: Vec<String>,
    /// The page cap (defaults to [`PAGE_CAP`]).
    #[serde(default)]
    pub page_cap: Option<u32>,
}

/// The index-check result.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IndexCheckReport {
    /// `true` iff no `Error` finding was emitted.
    pub ok: bool,
    /// The findings, in rule order.
    pub findings: Vec<Finding>,
}

impl IndexCheckReport {
    /// The rule ids, in emission order.
    pub fn rules(&self) -> Vec<&str> {
        self.findings
            .iter()
            .map(|finding| finding.rule.as_str())
            .collect()
    }
}

/// Check the committed `dist/` tree, sitemap, feed and tracked assets.
pub fn index_check(input: &IndexCheckInput) -> IndexCheckReport {
    let mut findings = Vec::new();
    let slug = "dist";

    // Row 10 — dist/ committed, and each article built into it.
    if input.dist_files.is_empty() {
        push(
            &mut findings,
            slug,
            "index.dist_missing",
            "dist/ is empty or not committed — `make verify` has not produced the site",
        );
    } else {
        for article in &input.articles {
            let page = format!("blog/{}.html", article.slug);
            if !input.dist_files.iter().any(|path| path == &page) {
                push(
                    &mut findings,
                    slug,
                    "index.dist_article_missing",
                    format!("dist/{page} is not committed for '{}'", article.slug),
                );
            }
        }
    }

    // Row 11 — the OG card is a tracked asset.
    for article in &input.articles {
        let asset = format!("assets/og/blog-{}.png", article.slug);
        if !input.tracked_assets.iter().any(|path| path == &asset) {
            push(
                &mut findings,
                slug,
                "index.og_asset_missing",
                format!("{asset} is not a tracked asset for '{}'", article.slug),
            );
        }
    }

    // Row 13 — every page appears in the sitemap.
    match &input.sitemap {
        None => push(
            &mut findings,
            slug,
            "index.sitemap_missing",
            "dist/sitemap.xml is not committed",
        ),
        Some(sitemap) => {
            for article in &input.articles {
                if !sitemap.contains(&article.canonical_url) {
                    push(
                        &mut findings,
                        slug,
                        "index.sitemap_page_missing",
                        format!("'{}' is not in dist/sitemap.xml", article.canonical_url),
                    );
                }
            }
        }
    }

    // Row 14 — the article count stays below the page cap.
    let cap = input.page_cap.unwrap_or(PAGE_CAP);
    let count = input.articles.len() as u32;
    if count > cap {
        push(
            &mut findings,
            slug,
            "index.page_cap",
            format!("{count} articles; the page cap is {cap}"),
        );
    }

    // Row 16 — the article appears in the feed with its canonical URL.
    match &input.feed {
        None => push(
            &mut findings,
            slug,
            "index.feed_missing",
            "dist/blog/feed.xml is not committed",
        ),
        Some(feed) => {
            for article in &input.articles {
                if !feed.contains(&article.canonical_url) {
                    push(
                        &mut findings,
                        slug,
                        "index.feed_entry_missing",
                        format!("'{}' is not in dist/blog/feed.xml", article.canonical_url),
                    );
                }
            }
        }
    }

    let ok = !findings.iter().any(|f| f.level == Severity::Error);
    IndexCheckReport { ok, findings }
}

fn push(findings: &mut Vec<Finding>, slug: &str, rule: &str, message: impl Into<String>) {
    findings.push(Finding {
        rule: rule.to_string(),
        level: Severity::Error,
        slug: slug.to_string(),
        message: message.into(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn article(slug: &str) -> IndexArticle {
        IndexArticle {
            slug: slug.to_string(),
            canonical_url: format!("/blog/{slug}"),
        }
    }

    fn complete() -> IndexCheckInput {
        IndexCheckInput {
            articles: vec![article("alpha")],
            dist_files: vec!["blog/alpha.html".to_string(), "sitemap.xml".to_string()],
            sitemap: Some("<loc>/blog/alpha</loc>".to_string()),
            feed: Some("<link>/blog/alpha</link>".to_string()),
            tracked_assets: vec!["assets/og/blog-alpha.png".to_string()],
            page_cap: None,
        }
    }

    #[test]
    fn a_complete_tree_is_green() {
        let report = index_check(&complete());
        assert!(report.ok, "{:?}", report.findings);
        assert!(report.findings.is_empty());
    }

    #[test]
    fn rows_10_11_13_14_16_each_fail() {
        // Row 10: the article's page is not in dist/.
        let mut input = complete();
        input.dist_files.clear();
        let report = index_check(&input);
        assert!(report.rules().contains(&"index.dist_missing"));

        input.dist_files = vec!["sitemap.xml".to_string()];
        let report = index_check(&input);
        assert!(report.rules().contains(&"index.dist_article_missing"));

        // Row 11: the OG card is not a tracked asset.
        let mut input = complete();
        input.tracked_assets.clear();
        assert!(
            index_check(&input)
                .rules()
                .contains(&"index.og_asset_missing")
        );

        // Row 13: the article's URL is not in the sitemap.
        let mut input = complete();
        input.sitemap = Some("<loc>/blog/other</loc>".to_string());
        assert!(
            index_check(&input)
                .rules()
                .contains(&"index.sitemap_page_missing")
        );

        // Row 14: the article count is over the cap.
        let mut input = complete();
        input.page_cap = Some(0);
        assert!(index_check(&input).rules().contains(&"index.page_cap"));

        // Row 16: the article's canonical URL is not in the feed.
        let mut input = complete();
        input.feed = Some("<link>/blog/other</link>".to_string());
        assert!(report_has(&input, "index.feed_entry_missing"));

        // Missing sitemap / feed themselves.
        let mut input = complete();
        input.sitemap = None;
        assert!(report_has(&input, "index.sitemap_missing"));
        let mut input = complete();
        input.feed = None;
        assert!(report_has(&input, "index.feed_missing"));
    }

    fn report_has(input: &IndexCheckInput, rule: &str) -> bool {
        index_check(input).rules().contains(&rule)
    }
}
