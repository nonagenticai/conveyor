//! The manifest parser — the *only* implementation of the loose `key: value` contract.
//!
//! It reproduces `scripts/blog_check.py:parse_manifest` (homepage commit `e181075b3bc3`)
//! byte-for-behaviour:
//!
//! * the block is matched with `(?s)\A<!--build\n(.*?)\n-->\n`, anchored at byte 0, non-greedy,
//!   and the trailing newline after `-->` is **required**;
//! * each line of the block is split on the **first** `:` and both halves are trimmed; blank
//!   lines are skipped; a line with no `:` is a key with an empty value;
//! * the body is everything after the block's final `\n`;
//! * no block at all is `None`, and the caller treats the whole text as the body.
//!
//! [`manifest_parse`] layers the manifest *key sets* on top (unknown and missing keys are
//! findings, not a silent pass). Those sets are the checker's `SITE_KEYS` / `BLOG_KEYS` /
//! `REQUIRED` / `KNOWN`; `research` and `research-exempt` are conditional and `generated` marks
//! a build-time page. The key sets mirror `scripts/blog_check.py:44-64` at homepage commit
//! `22b1cc1a` (blob `fe454bde268f557f30c2a918c873a3d0e10fe294`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::finding::{Finding, Severity};

/// Keys the site pipeline reads. Anything outside `SITE_KEYS ∪ BLOG_KEYS` is an error.
pub const SITE_KEYS: [&str; 12] = [
    "title",
    "desc",
    "robots",
    "theme",
    "fonts",
    "stylesheets",
    "nav",
    "footer",
    "brand-title",
    "brand-sub",
    "scripts",
    "mode",
];

/// The blog-specific keys. `research` and `research-exempt` are legal but conditional (see
/// [`CONDITIONAL_KEYS`]).
pub const BLOG_KEYS: [&str; 14] = [
    "claim",
    "series",
    "audience",
    "roles",
    "topics",
    "rqs",
    "evidence",
    "sources",
    "published",
    "updated",
    "og-slug",
    "share-text",
    "research",
    "research-exempt",
];

/// A build-time generated page carries this key and no blog fields; it is not an article.
pub const GENERATED_KEY: &str = "generated";

/// Known keys that are not unconditionally required by the key-set check: every article must
/// carry `research:` unless the slug is in the reviewed [`EXEMPT_DOSSIERS`] constant and carries
/// `research-exempt:` (enforced by the checker as `research.required` and `research.exempt`,
/// never by the manifest key-set finding). The homepage accepts both keys on an exempt slug.
pub const CONDITIONAL_KEYS: [&str; 2] = ["research", "research-exempt"];

/// The reviewed dossier-exemption list, mirrored verbatim from the homepage authority
/// `scripts/blog_check.py:60` at homepage commit `22b1cc1a` (blob
/// `fe454bde268f557f30c2a918c873a3d0e10fe294`). An exemption is this reviewed constant, not a
/// manifest field an author can create for themselves.
pub const EXEMPT_DOSSIERS: [&str; 1] = ["conveyor-as-a-game-of-life"];

/// Whether `slug` is in the reviewed dossier-exemption list.
pub fn is_exempt_dossier(slug: &str) -> bool {
    EXEMPT_DOSSIERS.contains(&slug)
}

/// The parser's view of an article: every field verbatim and the body after the block.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ParsedManifest {
    /// The `key: value` map, last value winning on a duplicate key (as Python's `dict`).
    pub fields: BTreeMap<String, String>,
    /// Everything after the manifest block's closing `-->\n`.
    pub body: String,
}

/// The parser plus the manifest key-set findings, as the `blog.manifest_parse` builtin returns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ManifestParseReport {
    /// The article slug the caller supplied.
    pub slug: String,
    /// True when the manifest carries `generated:` — a build-time page, not an article.
    pub generated_page: bool,
    /// The parsed `key: value` map.
    pub fields: BTreeMap<String, String>,
    /// The body after the manifest block.
    pub body: String,
    /// `manifest.unknown_key` / `manifest.missing_key` / `manifest.missing_block`.
    pub findings: Vec<Finding>,
}

fn manifest_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // `\A` anchors at byte 0; `(?s)` makes `.` match newlines; the trailing `\n` is required.
    RE.get_or_init(|| Regex::new(r"(?s)\A<!--build\n(.*?)\n-->\n").expect("manifest regex"))
}

/// Every key the pipeline knows: `SITE_KEYS ∪ BLOG_KEYS`.
pub fn known_keys() -> BTreeSet<&'static str> {
    SITE_KEYS
        .iter()
        .copied()
        .chain(BLOG_KEYS.iter().copied())
        .collect()
}

/// Every key the pipeline requires: `SITE_KEYS ∪ (BLOG_KEYS − CONDITIONAL_KEYS)`.
pub fn required_keys() -> BTreeSet<&'static str> {
    SITE_KEYS
        .iter()
        .copied()
        .chain(
            BLOG_KEYS
                .iter()
                .copied()
                .filter(|key| !CONDITIONAL_KEYS.contains(key)),
        )
        .collect()
}

/// Parse the manifest, matching `scripts/blog_check.py:parse_manifest` exactly.
///
/// Returns `None` when the file does not begin with a `<!--build\n…\n-->\n` block.
pub fn parse_manifest(text: &str) -> Option<ParsedManifest> {
    let caps = manifest_regex().captures(text)?;
    let whole = caps.get(0)?;
    let block = caps.get(1).map(|m| m.as_str()).unwrap_or("");
    let mut fields = BTreeMap::new();
    for line in block.split('\n') {
        if line.trim().is_empty() {
            continue;
        }
        let (key, val) = match line.split_once(':') {
            Some((key, val)) => (key, val),
            None => (line, ""),
        };
        fields.insert(key.trim().to_string(), val.trim().to_string());
    }
    Some(ParsedManifest {
        fields,
        body: text[whole.end()..].to_string(),
    })
}

/// Parse and apply the manifest key-set rules, yielding the `blog.manifest_parse` document.
pub fn manifest_parse(slug: &str, text: &str) -> ManifestParseReport {
    let Some(parsed) = parse_manifest(text) else {
        return ManifestParseReport {
            slug: slug.to_string(),
            generated_page: false,
            fields: BTreeMap::new(),
            body: text.to_string(),
            findings: vec![Finding {
                rule: "manifest.missing_block".to_string(),
                level: Severity::Error,
                slug: slug.to_string(),
                message: "no <!--build ... --> manifest at the top of the file".to_string(),
            }],
        };
    };

    if parsed.fields.contains_key(GENERATED_KEY) {
        return ManifestParseReport {
            slug: slug.to_string(),
            generated_page: true,
            fields: parsed.fields,
            body: parsed.body,
            findings: Vec::new(),
        };
    }

    let known = known_keys();
    let required = required_keys();
    let present: BTreeSet<&str> = parsed.fields.keys().map(String::as_str).collect();

    let unknown: Vec<String> = parsed
        .fields
        .keys()
        .filter(|key| !known.contains(key.as_str()))
        .cloned()
        .collect();
    let missing: Vec<String> = required
        .iter()
        .copied()
        .filter(|key| !present.contains(*key))
        .map(str::to_string)
        .collect();

    let mut findings = Vec::new();
    if !unknown.is_empty() {
        findings.push(Finding {
            rule: "manifest.unknown_key".to_string(),
            level: Severity::Error,
            slug: slug.to_string(),
            message: format!(
                "manifest has keys the pipeline does not know: {}",
                unknown.join(", ")
            ),
        });
    }
    if !missing.is_empty() {
        findings.push(Finding {
            rule: "manifest.missing_key".to_string(),
            level: Severity::Error,
            slug: slug.to_string(),
            message: format!("manifest is missing: {}", missing.join(", ")),
        });
    }

    ManifestParseReport {
        slug: slug.to_string(),
        generated_page: false,
        fields: parsed.fields,
        body: parsed.body,
        findings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_parses_every_field_and_leaves_the_body() {
        let text =
            "<!--build\ntitle: Hello\ndesc: World: with a colon\n\nbare\n-->\n<main>x</main>\n";
        let parsed = parse_manifest(text).expect("a manifest");
        assert_eq!(parsed.fields["title"], "Hello");
        assert_eq!(parsed.fields["desc"], "World: with a colon");
        assert_eq!(parsed.fields["bare"], "");
        assert_eq!(parsed.body, "<main>x</main>\n");
    }

    #[test]
    fn no_block_is_none() {
        assert!(parse_manifest("<main>x</main>\n").is_none());
        // The trailing newline after `-->` is required.
        assert!(parse_manifest("<!--build\ntitle: x\n-->").is_none());
    }

    #[test]
    fn unknown_and_missing_keys_are_findings() {
        let text = "<!--build\ntitle: x\ntitel: y\n-->\n<body/>\n";
        let report = manifest_parse("x", text);
        let rules: Vec<&str> = report.findings.iter().map(|f| f.rule.as_str()).collect();
        assert!(rules.contains(&"manifest.unknown_key"));
        assert!(rules.contains(&"manifest.missing_key"));
    }
}
