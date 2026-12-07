//! B04 (#1716) — validate: the citation contract, ported from the pinned Python.
//!
//! The authority is `scripts/blog_check.py` and its ledger `scripts/research.py:check_dossier`
//! (homepage commit `e181075b3bc3`). Conveyor must not fork the checker: this module reproduces
//! the pinned rules exactly, and the differential test fails if a verdict diverges. The extra
//! rules the B04 plan adds (`artefact.kind`, ISO dates) are **warnings**, never errors, so they
//! cannot disagree with `blog_check.py` on the shared fixtures.
//!
//! Validation is pure and read-only: it takes a dossier and returns verdicts. It never writes
//! the ledger; the action that wraps it declares `effect = "read"`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use chrono::NaiveDate;
use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::model::{CLAIM_KINDS, Dossier, MAX_QUOTE_WORDS};

/// One validation issue: a stable code, the field, and the human detail.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DossierIssue {
    /// The stable code (`claim.chapters`, `artefact.date`, `citation.not_covered`, …).
    pub code: String,
    /// The field or row the issue concerns.
    pub field: String,
    /// The human detail.
    pub detail: String,
}

/// Citation coverage, the B04.4 report.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Coverage {
    /// Citation source ids that resolve to a covering claim.
    pub cited_then_claimed: Vec<String>,
    /// Declared source ids the article never cites.
    pub claimed_not_cited: Vec<String>,
    /// Citation source ids the dossier has no claim for.
    pub citation_not_in_claims: Vec<String>,
}

/// The validation verdict.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ValidationReport {
    /// `true` iff there are no errors.
    pub ok: bool,
    /// The errors; any one makes `ok` false.
    pub errors: Vec<DossierIssue>,
    /// Advice that does not change `ok` (the plan's extra rules, and a missing registry).
    pub warnings: Vec<DossierIssue>,
    /// Citation coverage (empty when no article was supplied).
    pub coverage: Coverage,
}

/// A citation the article makes: `(source, chapter, pages)`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Citation {
    /// The cited source id.
    pub source_id: String,
    /// The chapter token, when the citation names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
    /// The page or page-range text.
    pub pages: String,
}

/// The article half of the citation contract.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ArticleInput {
    /// Explicit citations (the plan's shape).
    #[serde(default)]
    pub citations: Vec<Citation>,
    /// The article's manifest `sources:` set.
    #[serde(default)]
    pub declared_sources: Vec<String>,
    /// The article source; when present its `<span class="cite">…</span>` spans are the
    /// citations, exactly as `blog_check.py` and the dossier ledger read them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// The set of source ids a dossier's `[[source]].id` must resolve against
/// (`docs/blog/sources.toml`: one top-level table per source).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourceRegistry {
    /// The registered ids.
    pub ids: BTreeSet<String>,
}

impl SourceRegistry {
    /// Build the registry from `sources.toml`; the top-level table keys are the ids, exactly as
    /// the pinned checker's `sid not in registry` test reads them.
    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        let table: BTreeMap<String, toml::Value> = toml::from_str(text)?;
        Ok(Self {
            ids: table.into_keys().collect(),
        })
    }

    /// Build the registry from an explicit id list.
    pub fn from_ids(ids: impl IntoIterator<Item = String>) -> Self {
        Self {
            ids: ids.into_iter().collect(),
        }
    }
}

/// The pinned page regex: prefer an explicit `pp.`/`p.` marker, else a bare number.
fn pages_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\bpp?\.?\s*(\d+)\s*(?:[\u{2013}\u{2014}\u{2212}-]\s*(\d+))?")
            .expect("the pinned PAGES_RE compiles")
    })
}

fn bare_pages_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(\d+)\s*(?:[\u{2013}\u{2014}\u{2212}-]\s*(\d+))?\b")
            .expect("the pinned BARE_PAGES_RE compiles")
    })
}

fn chapter_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(?:ch(?:apter)?\.?\s*)([\w.]+)").expect("the pinned CHAPTER_RE compiles")
    })
}

fn cite_span_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?s)<span class="cite">\((.*?)\)</span>"#)
            .expect("the pinned CITE_SPAN_RE compiles")
    })
}

/// `_pages`: the (min, max) page span of the text, or `None`.
pub fn page_span(text: &str) -> Option<(i64, i64)> {
    let captures = pages_re()
        .captures(text)
        .or_else(|| bare_pages_re().captures(text))?;
    let first = captures.get(1)?.as_str().parse::<i64>().ok()?;
    let last = captures
        .get(2)
        .and_then(|m| m.as_str().parse::<i64>().ok())
        .unwrap_or(first);
    Some((first.min(last), first.max(last)))
}

/// `_chapter`: the chapter token of the text, or `None`.
pub fn chapter_of(text: &str) -> Option<String> {
    let captures = chapter_re().captures(text)?;
    let value = captures.get(1)?.as_str().trim();
    Some(value.trim_end_matches(|c| c == ',' || c == ';').to_owned())
}

/// The article's citations, as the pinned checker reads them: only inside
/// `<span class="cite">(…)</span>`, source id before the first comma, chapter and pages in the
/// remainder.
pub fn extract_citations(article: &str) -> Vec<Citation> {
    let mut citations = Vec::new();
    for captures in cite_span_re().captures_iter(article) {
        let inner = &captures[1];
        let (source_id, rest) = match inner.split_once(',') {
            Some((source_id, rest)) => (source_id.trim().to_owned(), rest),
            None => (inner.trim().to_owned(), ""),
        };
        citations.push(Citation {
            source_id,
            chapter: chapter_of(rest),
            pages: rest.to_owned(),
        });
    }
    citations
}

/// The pinned `blog_check.py:291` citation regex: a citation names a **registered** source and
/// carries one of the `ch.|§|pt.|pp.` markers. `None` when the registry is empty (the pinned
/// checker then treats every citation as loose).
fn registered_cite_re(registry: &SourceRegistry) -> Option<Regex> {
    if registry.ids.is_empty() {
        return None;
    }
    let alternation: Vec<String> = registry.ids.iter().map(|id| regex::escape(id)).collect();
    Regex::new(&format!(
        r"\(({}),\s*(?:ch\.|§|pt\.|pp\.)",
        alternation.join("|")
    ))
    .ok()
}

/// The pinned `blog_check.py` citation set: source ids whose `<span class="cite">` inner text
/// matches `(registered-source, marker …)`. An unmarked or unregistered span is **not** a
/// citation — this is the rule the old `extract_citations`-only path got wrong.
pub fn pinned_citations(article: &str, registry: &SourceRegistry) -> BTreeSet<String> {
    let mut cited = BTreeSet::new();
    let Some(cite_re) = registered_cite_re(registry) else {
        return cited;
    };
    for captures in cite_span_re().captures_iter(article) {
        let wrapped = format!("({})", &captures[1]);
        if let Some(m) = cite_re.captures_at(&wrapped, 0) {
            let anchored = m.get(0).map_or(false, |whole| whole.start() == 0);
            if anchored {
                if let Some(id) = m.get(1) {
                    cited.insert(id.as_str().to_owned());
                }
            }
        }
    }
    cited
}

/// The pinned `blog_check.py:301` loose-citation error: a `(registered-source, marker …)`
/// citation found outside any `<span class="cite">`. Returns the source id.
pub fn loose_citation(article: &str, registry: &SourceRegistry) -> Option<String> {
    let cite_re = registered_cite_re(registry)?;
    let stripped = cite_span_re().replace_all(article, "");
    cite_re
        .captures(&stripped)
        .and_then(|m| m.get(1))
        .map(|id| id.as_str().to_owned())
}

/// Validate one dossier, optionally against a source registry and an article.
pub fn validate(
    dossier: &Dossier,
    registry: Option<&SourceRegistry>,
    article: Option<&ArticleInput>,
) -> ValidationReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let slug = dossier.meta.as_ref().map(|m| m.slug.as_str()).unwrap_or("");

    // -- header -------------------------------------------------------------
    if slug.is_empty() {
        errors.push(issue(
            "meta.slug",
            "meta.slug",
            "the dossier has no [meta].slug",
        ));
    }

    // -- sources and their claims ------------------------------------------
    // Every source creates a key, even with no claims, which is what the pinned
    // `setdefault(sid, []).extend(claims)` does.
    let mut claims_by_source: BTreeMap<String, Vec<&crate::model::SourceClaim>> = BTreeMap::new();
    let mut claim_count = 0usize;
    if registry.is_none() {
        warnings.push(issue(
            "source.registry_not_supplied",
            "sources_registry",
            "no sources.toml was supplied, so source ids were not resolved",
        ));
    }
    for (source_index, source) in dossier.source.iter().enumerate() {
        let field = format!("source[{source_index}]");
        if let Some(registry) = registry {
            if !registry.ids.contains(&source.id) {
                errors.push(issue(
                    "source.unregistered",
                    field.clone(),
                    format!("source '{}' is not in docs/blog/sources.toml", source.id),
                ));
            }
        }
        if source.claim.is_empty() {
            errors.push(issue(
                "source.no_claim",
                field.clone(),
                format!("source '{}' has no claim", source.id),
            ));
        }
        claims_by_source
            .entry(source.id.clone())
            .or_default()
            .extend(source.claim.iter());
        claim_count += source.claim.len();
    }

    // -- the dossier proves nothing ----------------------------------------
    if claim_count == 0 && dossier.artefact.is_empty() {
        errors.push(issue(
            "dossier.empty",
            "dossier",
            "the dossier has no source claim and no artefact — it proves nothing",
        ));
    }

    // -- claim rules --------------------------------------------------------
    for (source_index, source) in dossier.source.iter().enumerate() {
        for (claim_index, claim) in source.claim.iter().enumerate() {
            let field = format!("source[{source_index}].claim[{claim_index}]");
            // Python truthiness: only an empty string is "no text"; whitespace is truthy.
            if claim.text.is_empty() {
                errors.push(issue("claim.text", field.clone(), "the claim has no text"));
            }
            if page_span(&claim.pages).is_none() {
                errors.push(issue(
                    "claim.pages",
                    field.clone(),
                    "pages must be a page or range, e.g. 'pp. 31–33'",
                ));
            }
            if chapter_of(&claim.chapters).is_none() {
                errors.push(issue(
                    "claim.chapters",
                    field.clone(),
                    "chapters must name the chapter, e.g. 'ch. 4'",
                ));
            }
            if let Some(quote) = &claim.quote {
                let words = quote.split_whitespace().count();
                if words > MAX_QUOTE_WORDS {
                    errors.push(issue(
                        "claim.quote_words",
                        field.clone(),
                        format!("quote is {words} words; the cap is {MAX_QUOTE_WORDS}"),
                    ));
                }
                if claim.page.is_none() {
                    errors.push(issue(
                        "claim.quote_page",
                        field.clone(),
                        "a quote needs its own page",
                    ));
                }
            }
        }
    }

    // -- artefact rules -----------------------------------------------------
    for (index, artefact) in dossier.artefact.iter().enumerate() {
        let field = format!("artefact[{index}]");
        if artefact.claim.is_empty() {
            errors.push(issue(
                "artefact.claim",
                field.clone(),
                "the artefact has no claim",
            ));
        }
        if artefact.ref_.is_empty() {
            errors.push(issue(
                "artefact.ref",
                field.clone(),
                "the artefact has no ref (repo path@commit, PR, run id, or metric+date)",
            ));
        }
        if artefact.date.is_empty() {
            errors.push(issue(
                "artefact.date",
                field.clone(),
                "the artefact has no date",
            ));
        }
        // The plan's extra typing rules: advice only, so the verdict still agrees with the
        // pinned checker that does not enforce them.
        match artefact.kind.as_deref() {
            None => warnings.push(issue(
                "artefact.kind_missing",
                field.clone(),
                format!("the artefact names no kind; one of {CLAIM_KINDS:?} is expected"),
            )),
            Some(kind) if !CLAIM_KINDS.contains(&kind) => warnings.push(issue(
                "artefact.kind_unknown",
                field.clone(),
                format!("kind '{kind}' is not one of {CLAIM_KINDS:?}"),
            )),
            Some(_) => {}
        }
        if !artefact.date.trim().is_empty()
            && NaiveDate::parse_from_str(artefact.date.trim(), "%Y-%m-%d").is_err()
        {
            warnings.push(issue(
                "artefact.date_format",
                field.clone(),
                "the date is not ISO YYYY-MM-DD",
            ));
        }
    }

    // -- citation coverage --------------------------------------------------
    let mut coverage = Coverage::default();
    if let Some(article) = article {
        let citations = match &article.source {
            Some(source) => extract_citations(source),
            None => article.citations.clone(),
        };
        let declared: BTreeSet<String> = article
            .declared_sources
            .iter()
            .filter(|id| !id.is_empty() && id.as_str() != "none")
            .cloned()
            .collect();

        // -- blog_check.py source half (pinned) -------------------------------
        if let Some(registry) = registry {
            for source_id in &declared {
                if !registry.ids.contains(source_id) {
                    errors.push(issue(
                        "declared.unregistered",
                        format!("declared[{source_id}]"),
                        format!("source '{source_id}' is not in sources.toml"),
                    ));
                }
            }
        }
        // The pinned `cited` set: registered, marked spans only. An explicit-citation caller
        // has no article text, so its named ids are the citation set instead.
        let cited: BTreeSet<String> = match (&article.source, registry) {
            (Some(source), Some(registry)) => pinned_citations(source, registry),
            _ => citations
                .iter()
                .map(|citation| citation.source_id.clone())
                .collect(),
        };
        if let (Some(source), Some(registry)) = (&article.source, registry) {
            if let Some(loose) = loose_citation(source, registry) {
                errors.push(issue(
                    "citation.loose",
                    format!("citation[{loose}]"),
                    format!("a citation for '{loose}' is not inside <span class=\"cite\">…</span>"),
                ));
            }
        }

        // -- research.py:check_dossier coverage half --------------------------
        let mut cited_then_claimed: BTreeSet<String> = BTreeSet::new();
        let mut citation_not_in_claims: BTreeSet<String> = BTreeSet::new();
        for citation in &citations {
            let span = match page_span(&citation.pages) {
                Some(span) => span,
                None => {
                    errors.push(issue(
                        "citation.no_pages",
                        format!("citation[{}]", citation.source_id),
                        format!("citation for '{}' has no page range", citation.source_id),
                    ));
                    continue;
                }
            };
            let candidates = claims_by_source.get(&citation.source_id);
            if candidates.map_or(true, |candidates| candidates.is_empty()) {
                citation_not_in_claims.insert(citation.source_id.clone());
                errors.push(issue(
                    "citation.not_in_claims",
                    format!("citation[{}]", citation.source_id),
                    format!(
                        "the article cites '{}' but the dossier has no claim for it",
                        citation.source_id
                    ),
                ));
                continue;
            }
            let covered = candidates.expect("checked above").iter().any(|claim| {
                let have = page_span(&claim.pages);
                let chapter_matches = citation.chapter.as_ref().map_or(true, |chapter| {
                    Some(chapter) == chapter_of(&claim.chapters).as_ref()
                });
                have.map_or(false, |(low, high)| low <= span.0 && span.1 <= high) && chapter_matches
            });
            if covered {
                cited_then_claimed.insert(citation.source_id.clone());
            } else {
                errors.push(issue(
                    "citation.not_covered",
                    format!("citation[{}]", citation.source_id),
                    format!(
                        "citation for '{}' is not covered by a dossier claim",
                        citation.source_id
                    ),
                ));
            }
        }

        // Declared sources must be claimed (the dossier ledger's rule) ...
        let claimed_ids: BTreeSet<String> = claims_by_source.keys().cloned().collect();
        for source_id in declared.difference(&claimed_ids) {
            errors.push(issue(
                "declared.not_claimed",
                format!("declared[{source_id}]"),
                format!("the article lists '{source_id}' in sources: but the dossier has no claim for it"),
            ));
        }
        // ... and declared == cited (blog_check.py's rule).
        for source_id in cited.difference(&declared) {
            errors.push(issue(
                "cited.not_declared",
                format!("cited[{source_id}]"),
                format!("the article cites '{source_id}' but does not list it in sources:"),
            ));
        }
        for source_id in declared.difference(&cited) {
            errors.push(issue(
                "claimed_not_cited",
                format!("declared[{source_id}]"),
                format!(
                    "the article lists '{source_id}' in sources: but never cites it (a book list is not a citation)"
                ),
            ));
        }

        coverage.cited_then_claimed = cited_then_claimed.into_iter().collect();
        coverage.claimed_not_cited = declared.difference(&cited).cloned().collect();
        coverage.citation_not_in_claims = citation_not_in_claims.into_iter().collect();
    }

    ValidationReport {
        ok: errors.is_empty(),
        errors,
        warnings,
        coverage,
    }
}

fn issue(code: &str, field: impl Into<String>, detail: impl Into<String>) -> DossierIssue {
    DossierIssue {
        code: code.to_owned(),
        field: field.into(),
        detail: detail.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_span_prefers_the_marker_and_orders_the_range() {
        assert_eq!(page_span("pp. 66–67"), Some((66, 67)));
        assert_eq!(page_span("p. 66"), Some((66, 66)));
        assert_eq!(page_span("ch. 8, pp. 73–75"), Some((73, 75)));
        assert_eq!(page_span("see 31-33"), Some((31, 33)));
        assert_eq!(page_span("no numbers"), None);
    }

    #[test]
    fn chapter_of_reads_the_first_token() {
        assert_eq!(chapter_of("ch. 8").as_deref(), Some("8"));
        assert_eq!(chapter_of("ch. 12,").as_deref(), Some("12"));
        assert_eq!(chapter_of("chapter 4").as_deref(), Some("4"));
        assert_eq!(chapter_of("pp. 1–2"), None);
    }

    #[test]
    fn a_loose_citation_is_reported_not_skipped() {
        // The pinned blog_check.py rule: a proper citation outside a span is an error, not a
        // silently skipped string. (The old extractor-only path skipped it — the B04.7 defect.)
        let registry = SourceRegistry::from_ids(["goldratt-goal".to_owned()]);
        let article = r#"<p>A (<span class="cite">(goldratt-goal, ch. 8, pp. 66–67)</span>)
        and a loose (goldratt-goal, ch. 8, pp. 66–67) one.</p>"#;
        assert_eq!(
            loose_citation(article, &registry).as_deref(),
            Some("goldratt-goal"),
            "a citation outside <span> is the loose-citation error, not skipped"
        );
        assert!(pinned_citations(article, &registry).contains("goldratt-goal"));

        // `p.` is a valid dossier page but not a blog_check citation marker (ch.|§|pt.|pp.).
        let unmarked = r#"<span class="cite">(goldratt-goal, p. 66)</span>"#;
        assert!(
            pinned_citations(unmarked, &registry).is_empty(),
            "an unmarked span is not a citation"
        );
    }
}
