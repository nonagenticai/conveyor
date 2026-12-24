//! Validate: the rules the site's citation discipline already asserts (BLOG-SPEC §4/§5),
//! expressed once so conveyor and the site cannot disagree.
//!
//! The verdict never mutates: this module writes no row, no document and no ledger. Its output
//! is the set of violations, one per rule broken, each naming the path to fix.

use crate::model::{ARTEFACT_KINDS, Dossier, MAX_QUOTE_WORDS, has_chapter, has_pages, is_iso_date};
use crate::normalize;

/// What the article claims: the sources it cites and the sources its front matter declares.
#[derive(Debug, Clone, Default)]
pub struct ArticleCitations {
    /// Source ids the article body cites.
    pub citations: Vec<String>,
    /// Source ids the article's front matter declares.
    pub declared_sources: Vec<String>,
}

/// One violation. `code` is the machine's vocabulary; `path` is where to fix it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ValidationError {
    /// Stable rule id.
    pub code: String,
    /// The location inside the dossier (`source.<id>.claim[2]`, `artefact[0]`).
    pub path: String,
    /// What is wrong, in one sentence.
    pub message: String,
}

/// The declared/cited/claimed relation for an article.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Coverage {
    /// Citations that resolve to a claim in the dossier.
    pub cited_then_claimed: Vec<String>,
    /// Sources the dossier claims that the article never cites.
    pub claimed_not_cited: Vec<String>,
    /// Citations the dossier does not claim.
    pub citation_not_in_claims: Vec<String>,
    /// Declared sources the article never cites.
    pub declared_not_cited: Vec<String>,
}

/// The inputs to one validation.
pub struct ValidateInput<'a> {
    /// The dossier under test.
    pub dossier: &'a Dossier,
    /// The ids `sources.toml` declares, when the caller has them.
    pub sources_registry: Option<&'a [String]>,
    /// The article's citations, when coverage is being proved.
    pub article: Option<ArticleCitations>,
}

/// The verdict.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct ValidateOutput {
    /// True only when there are no errors.
    pub ok: bool,
    /// One entry per violation.
    pub errors: Vec<ValidationError>,
    /// Non-fatal observations.
    pub warnings: Vec<String>,
    /// The declared/cited/claimed relation.
    pub coverage: Coverage,
}

fn error(code: &str, path: String, message: String) -> ValidationError {
    ValidationError {
        code: code.to_owned(),
        path,
        message,
    }
}

/// Validate a dossier, optionally against the source registry and an article's citations.
pub fn validate(input: &ValidateInput<'_>) -> ValidateOutput {
    let dossier = input.dossier;
    let mut errors: Vec<ValidationError> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    // 1. Every source resolves in the registry, when the caller supplied one.
    if let Some(registry) = input.sources_registry {
        for source in &dossier.source {
            if !registry.iter().any(|known| known == &source.id) {
                errors.push(error(
                    "source_unresolved",
                    format!("source.{}", source.id),
                    format!(
                        "source {:?} does not resolve in sources.toml; add it or cite an \
                         existing id",
                        source.id
                    ),
                ));
            }
        }
    }

    // 2. Every claim names its text, its locator (chapter + pages, or a section for a secondary
    //    source) and a bounded, paged quote — the same contract `scripts/research.py` enforces.
    for source in &dossier.source {
        if source.claim.is_empty() {
            errors.push(error(
                "source_no_claim",
                format!("source.{}", source.id),
                format!("source {:?} carries no claim", source.id),
            ));
        }
        for (index, claim) in source.claim.iter().enumerate() {
            let at = format!("source.{}.claim[{index}]", source.id);
            if claim.text.trim().is_empty() {
                errors.push(error(
                    "claim_text_missing",
                    at.clone(),
                    "every source claim states its claim text".to_owned(),
                ));
            }
            let secondary = claim.kind.as_deref() == Some("secondary");
            let pages = claim.pages.as_deref().is_some_and(has_pages);
            let chapter = has_chapter(&claim.chapters);
            let sections = claim
                .sections
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty());
            if secondary {
                // Homepage `check_dossier` requires a secondary claim to carry the captured url
                // before it checks the locator; the url is what pins the claim to a capture.
                let url = claim.url.as_deref().unwrap_or("").trim();
                if url.is_empty() {
                    let slug = dossier.meta.slug.trim();
                    let slug_display = if slug.is_empty() { "<slug>" } else { slug };
                    errors.push(error(
                        "claim_url_missing",
                        at.clone(),
                        format!(
                            "a secondary claim needs the captured url — run `python3 \
                             scripts/research.py web <url> --slug {slug_display}` and record \
                             `url = \"<url>\"`"
                        ),
                    ));
                }
                if !sections && !(pages && chapter) {
                    errors.push(error(
                        "claim_locator_missing",
                        at.clone(),
                        "a secondary claim names its section, or a chapter and page range"
                            .to_owned(),
                    ));
                }
            } else {
                if !pages {
                    errors.push(error(
                        "claim_pages_missing",
                        at.clone(),
                        "every source claim names its cited page span (e.g. 'pp. 66–67')"
                            .to_owned(),
                    ));
                }
                if !chapter {
                    errors.push(error(
                        "claim_chapters_missing",
                        at.clone(),
                        "every source claim names the chapter it draws on (e.g. 'ch. 8')"
                            .to_owned(),
                    ));
                }
            }
            if claim.quote.is_some() && claim.quote_words() > MAX_QUOTE_WORDS {
                errors.push(error(
                    "quote_too_long",
                    at.clone(),
                    format!(
                        "a quote is at most {MAX_QUOTE_WORDS} consecutive words; this one has {}",
                        claim.quote_words()
                    ),
                ));
            }
            if claim.quote.is_some() && !sections && claim.page.is_none() {
                errors.push(error(
                    "quote_page_missing",
                    at.clone(),
                    "a quote names the page it appears on".to_owned(),
                ));
            }
            if claim.stable_id.is_none() {
                warnings.push(format!("{at}: no stable id; run blog.dossier_merge"));
            }
        }
    }
    for (index, claim) in dossier.conveyor_claim.iter().enumerate() {
        let at = format!("conveyor_claim[{index}]");
        if claim.text.trim().is_empty() {
            errors.push(error(
                "claim_text_missing",
                at.clone(),
                "every conveyor claim states its claim text".to_owned(),
            ));
        }
        if claim.stable_id.is_none() {
            warnings.push(format!("{at}: no stable id; run blog.dossier_merge"));
        }
    }
    if dossier.claims().count() == 0
        && dossier.conveyor_claim.is_empty()
        && dossier.artefact.is_empty()
    {
        errors.push(error(
            "dossier_empty",
            "dossier".to_owned(),
            "the dossier has no source claim and no artefact — it proves nothing".to_owned(),
        ));
    }

    // 3. Every artefact resolves to a claim, names a known kind, a ref and a dated observation.
    let mut claim_ids: Vec<&str> = dossier
        .claims()
        .filter_map(|(_, claim)| claim.stable_id.as_deref())
        .collect();
    claim_ids.extend(
        dossier
            .conveyor_claim
            .iter()
            .filter_map(|claim| claim.stable_id.as_deref()),
    );
    let mut claim_texts: Vec<String> = dossier
        .claims()
        .map(|(_, claim)| normalize(&claim.text))
        .collect();
    claim_texts.extend(
        dossier
            .conveyor_claim
            .iter()
            .map(|claim| normalize(&claim.text)),
    );
    for (index, artefact) in dossier.artefact.iter().enumerate() {
        let at = format!("artefact[{index}]");
        let resolved = claim_ids.iter().any(|id| *id == artefact.claim)
            || claim_texts
                .iter()
                .any(|text| *text == normalize(&artefact.claim));
        // The live corpus predates `kind`: there an artefact's `claim` is its own conveyor
        // statement, not a reference into `[[source.claim]]` (`scripts/research.py` does not
        // resolve it either). The rule applies to the typed shape, where `kind` is present.
        if artefact.kind.is_some() && !resolved {
            errors.push(error(
                "artefact_claim_unresolved",
                at.clone(),
                format!(
                    "artefact[{index}] (kind {:?}, ref {:?}, date {:?}) claim {:?} matches no claim in the dossier; it must carry a claim text in [[source.claim]] or [[conveyor_claim]] or its stable id",
                    artefact.kind.as_deref().unwrap_or(""),
                    artefact.reference,
                    artefact.date,
                    artefact.claim
                ),
            ));
        }
        if let Some(kind) = artefact.kind.as_deref()
            && !ARTEFACT_KINDS.contains(&kind)
        {
            errors.push(error(
                "artefact_kind_unknown",
                at.clone(),
                format!(
                    "artefact kind {:?} is not one of {}",
                    kind,
                    ARTEFACT_KINDS.join(", ")
                ),
            ));
        }
        if artefact.reference.trim().is_empty() {
            errors.push(error(
                "artefact_ref_missing",
                at.clone(),
                "an artefact names the ref it points at".to_owned(),
            ));
        }
        if !is_iso_date(&artefact.date) {
            errors.push(error(
                "artefact_date_invalid",
                at.clone(),
                format!(
                    "artefact date {:?} is not an ISO date (YYYY-MM-DD); a claim about an \
                     artefact is dated",
                    artefact.date
                ),
            ));
        }
    }

    // 4. Citation coverage, when the article's citations are supplied.
    let mut coverage = Coverage::default();
    if let Some(article) = &input.article {
        let claimed: Vec<String> = dossier.source.iter().map(|s| s.id.clone()).collect();
        for citation in &article.citations {
            if claimed.iter().any(|id| id == citation) {
                coverage.cited_then_claimed.push(citation.clone());
            } else {
                coverage.citation_not_in_claims.push(citation.clone());
                errors.push(error(
                    "citation_not_in_claims",
                    "article.citations".to_owned(),
                    format!("the article cites {citation:?}, which the dossier does not claim"),
                ));
            }
        }
        for id in &claimed {
            if !article.citations.iter().any(|citation| citation == id) {
                coverage.claimed_not_cited.push(id.clone());
            }
        }
        for declared in &article.declared_sources {
            if !article
                .citations
                .iter()
                .any(|citation| citation == declared)
            {
                coverage.declared_not_cited.push(declared.clone());
                errors.push(error(
                    "declared_not_cited",
                    "article.declared_sources".to_owned(),
                    format!("the article declares {declared:?} but never cites it"),
                ));
            }
        }
    }

    ValidateOutput {
        ok: errors.is_empty(),
        errors,
        warnings,
        coverage,
    }
}
