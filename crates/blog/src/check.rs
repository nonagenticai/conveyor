//! B06 (#1718) — `blog.check`: the workflow-facing deterministic checker (L0).
//!
//! The mechanical rules are **not** re-implemented here. They live once in
//! [`crate::contract::check_pinned`], the per-value, Python-parity engine `conveyor-blog` and
//! `blog.contract_check` share; this module is the B06 layer that keeps only the B06-specific rows
//! on top:
//!
//! * **row 3 L0** — the `transfer` section, when present, must not be empty (the L2 editor judges
//!   whether it names what does *not* transfer; L0 only guards presence and non-emptiness).
//! * **row 15** — the dossier ledger: when the manifest names its `research:` dossier and the
//!   caller supplies it, the B04 citation validator runs and its findings are surfaced. Row 15's
//!   citation coverage is B06's own: the HTML `<span class="cite">` spans are extracted here, and
//!   the dossier's source-claim ids are the set a citation must resolve to.
//! * **row 12 L0** — the first 40 visible words are extracted into [`CheckEvidence`] for the editor.
//!
//! It emits **no** tone or argument verdict (B06.5); tone and argument are the L2 editor's, never
//! this checker's. The richer §11 contract (`a11y`, furniture, OG dimensions) is B09's
//! `blog.contract_check`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::contract::{check_pinned, pairs, rules};
use crate::finding::{Finding, Severity};
use crate::manifest::parse_manifest;
use crate::model::{Dossier, Meta};
use crate::validate::{ArticleCitations, ValidateInput, validate};
use crate::vocabulary::Vocabulary;

/// The input the review gate hands `blog.check`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckInput {
    /// The article slug (`/blog/<slug>`); the file stem.
    pub slug: String,
    /// The article source: the `<!--build … -->` manifest plus the body.
    pub source: String,
    /// The OG cards present in `assets/og/`, as bare card ids (`blog-<slug>`, no `.png`).
    #[serde(default)]
    pub og_cards: Vec<String>,
    /// The dossier the manifest's `research:` names, when its bytes are supplied (the ledger's
    /// canonical TOML). The ledger (citation validation, §13 row 5 artefact coverage and
    /// rq-stance consistency) runs only when the manifest names a valid `research:` path,
    /// `dossier_present` is `true`, and this is `Some`. When `dossier_present` is `false` the
    /// bytes are ignored — homepage `scripts/blog_check.py:493-530` never runs the ledger for a
    /// missing dossier — and only `research.missing` is emitted. When `dossier_present` is `true`
    /// and this is `None`, the checker emits `research.dossier` (an error) instead of silently
    /// skipping the ledger.
    #[serde(default)]
    pub dossier_toml: Option<String>,
    /// Whether the dossier the manifest names exists on disk. See [`Self::dossier_toml`] for the
    /// closed three-way semantics: absent → `research.missing` and no ledger (even if bytes are
    /// supplied); present without bytes → `research.dossier`; present with bytes → the ledger.
    #[serde(default)]
    pub dossier_present: bool,
    /// The `docs/blog/sources.toml` registry, for the dossier ledger's source resolution. When
    /// `None`, the ledger falls back to the pinned vocabulary's source registry
    /// (`Vocabulary::sources`).
    #[serde(default)]
    pub sources_toml: Option<String>,
}

/// The machine facts a downstream L2 step (the editor) reads off the same run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CheckEvidence {
    /// The visible word count the word band is judged against.
    pub words: u64,
    /// The `<section id=…>` ids, in document order.
    pub sections: Vec<String>,
    /// The first 40 visible words (row 12's L0 extraction; the editor judges whether they answer
    /// the title).
    pub first_40_words: String,
    /// The seven beats present, in taxonomy order.
    pub beats_present: Vec<String>,
    /// The `claim:` field, verbatim.
    pub claim: String,
    /// True for a `generated:` build-time page (not checked as an article).
    pub generated: bool,
}

/// One article's `blog.check` result.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CheckReport {
    /// The article slug.
    pub slug: String,
    /// `true` iff no `Error` finding was emitted.
    pub ok: bool,
    /// The findings, in the pinned checker's emission order followed by the B06 rows.
    pub findings: Vec<Finding>,
    /// The machine facts.
    pub evidence: CheckEvidence,
}

impl CheckReport {
    /// The rule ids, in emission order (a convenience for tests and the workflow condition).
    pub fn rules(&self) -> Vec<&str> {
        self.findings
            .iter()
            .map(|finding| finding.rule.as_str())
            .collect()
    }
}

/// Run the deterministic checker over one article.
pub fn check(input: &CheckInput, vocabulary: &Vocabulary) -> CheckReport {
    let og_cards: BTreeSet<String> = input.og_cards.iter().cloned().collect();
    let pinned = check_pinned(
        &input.slug,
        &input.source,
        &og_cards,
        input.dossier_present,
        vocabulary,
    );

    let mut findings = pinned.findings.clone();

    // B06 row 3 L0: a present-but-empty transfer section.
    if let Some(text) = transfer_section_text(&pinned.body)
        && text.trim().is_empty()
    {
        findings.push(Finding {
            rule: "transfer.empty".to_string(),
            level: Severity::Error,
            slug: input.slug.clone(),
            message: "the transfer section is present but empty — §13 row 3 needs it to say what does not transfer"
                .to_string(),
        });
    }

    // B06 row 15: the dossier ledger (B04's citation validator), under the closed three-way
    // semantics homepage `scripts/blog_check.py:493-530` establishes:
    //   * manifest names a valid `research:` path and `dossier_present == false` → `research.missing`
    //     alone (already emitted by `check_pinned`); the ledger never runs, even if bytes were
    //     supplied;
    //   * valid path, `dossier_present == true`, `dossier_toml == None` → `research.dossier` error:
    //     a present dossier whose bytes were not supplied cannot be validated silently;
    //   * valid path, `dossier_present == true`, bytes `Some` → run the ledger.
    // An invalid or absent `research:` path never reaches the ledger, and neither does an article
    // the homepage checker returns early for (a generated page or a `fixture-` slug in `blog/`),
    // even if the caller supplied dossier bytes.
    let early_return = pinned.generated || input.slug.starts_with("fixture-");
    if !early_return
        && let Some(research) = manifest_research_path(&input.source)
        && input.dossier_present
    {
        match input.dossier_toml.as_deref() {
            Some(toml) => push_dossier_ledger(
                &mut findings,
                &input.slug,
                &input.source,
                toml,
                input.sources_toml.as_deref(),
                &pinned.body,
                vocabulary,
            ),
            None => findings.push(Finding {
                rule: rules::RESEARCH_DOSSIER.to_string(),
                level: Severity::Error,
                slug: input.slug.clone(),
                message: format!(
                    "research: dossier '{research}' is marked present but its bytes were not \
                     supplied — cannot validate the ledger"
                ),
            }),
        }
    }

    let ok = !findings
        .iter()
        .any(|finding| finding.level == Severity::Error);
    CheckReport {
        slug: input.slug.clone(),
        ok,
        findings,
        evidence: CheckEvidence {
            words: pinned.words,
            sections: pinned.sections,
            first_40_words: pinned.first_40_words,
            beats_present: pinned.beats_present,
            claim: pinned.claim,
            generated: pinned.generated,
        },
    }
}

/// The visible text of the `transfer` section, or `None` when there is no such section.
fn transfer_section_text(body: &str) -> Option<String> {
    let caps = transfer_regex().captures(body)?;
    let inner = caps.get(1).map(|m| m.as_str()).unwrap_or("");
    Some(
        tag_regex()
            .replace_all(inner, " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// The article's manifest `research:` path when it is non-empty and valid.
fn manifest_research_path(source: &str) -> Option<String> {
    parse_manifest(source).and_then(|parsed| {
        parsed.fields.get("research").and_then(|value| {
            let value = value.trim();
            (!value.is_empty() && crate::contract::valid_research_path(value))
                .then(|| value.to_string())
        })
    })
}

/// Run the B04 citation validator over the named dossier and surface its errors as findings.
#[allow(clippy::too_many_arguments)]
fn push_dossier_ledger(
    findings: &mut Vec<Finding>,
    slug: &str,
    source: &str,
    dossier_toml: &str,
    sources_toml: Option<&str>,
    body: &str,
    vocabulary: &Vocabulary,
) {
    for finding in
        dossier_ledger_findings(slug, source, body, dossier_toml, sources_toml, vocabulary)
    {
        if !findings
            .iter()
            .any(|existing| existing.rule == finding.rule && existing.message == finding.message)
        {
            findings.push(finding);
        }
    }
}

/// The findings the B04 citation validator, §13 row 5 artefact coverage and rq-stance consistency
/// emit for an article with a named, present dossier.
///
/// This is the ONE implementation shared by `blog.check` ([`check`]) and `blog.contract_check`
/// ([`crate::contract::check_article`]): the regexes and messages are not forked between them.
///
/// The dossier's structural rules come from [`crate::validate`] (B04 owns them). Row 15's
/// citation coverage is computed here, from the dossier's source ids and the article's
/// `<span class="cite">…</span>` spans: a citation the dossier does not claim is
/// `sources.cited_not_declared`; a source the dossier claims but the article never cites is
/// `sources.declared_not_cited`.
pub(crate) fn dossier_ledger_findings(
    slug: &str,
    source: &str,
    body: &str,
    dossier_toml: &str,
    sources_toml: Option<&str>,
    vocabulary: &Vocabulary,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let dossier = match Dossier::parse_toml(dossier_toml) {
        Ok(dossier) => dossier,
        Err(_) => {
            findings.push(Finding {
                rule: rules::RESEARCH_DOSSIER.to_string(),
                level: Severity::Error,
                slug: slug.to_string(),
                message: "research: the dossier is not valid TOML".to_string(),
            });
            return findings;
        }
    };

    // The source registry: the explicit `sources.toml` when supplied (the differential corpus
    // and tests resolve it from the fixture home), else the pinned vocabulary's source ids —
    // the same registry homepage `sources.toml` carries at the content pin.
    let registry = match sources_toml {
        Some(text) => SourceRegistry::from_toml(text).ok(),
        None => Some(SourceRegistry::from_ids(vocabulary.sources.iter().cloned())),
    };
    let registry_ids: Option<Vec<String>> = registry
        .as_ref()
        .map(|registry| registry.ids.iter().cloned().collect());

    // Row 15's citation set is B06's contract: the pinned `<span class="cite">(source, marker …)`
    // citations when a registry is supplied, else every citation span the article carries.
    let cited: Vec<String> = match &registry {
        Some(registry) if !registry.ids.is_empty() => {
            pinned_citations(body, registry).into_iter().collect()
        }
        _ => extract_citations(body)
            .into_iter()
            .map(|citation| citation.source_id)
            .collect(),
    };
    let article = ArticleCitations {
        citations: cited,
        // The manifest's declared-vs-cited parity is already `check_pinned`'s row 4; row 15 is
        // the dossier's claimed-vs-cited relation.
        declared_sources: Vec::new(),
    };
    let report = validate(&ValidateInput {
        dossier: &dossier,
        sources_registry: registry_ids.as_deref(),
        article: Some(article),
    });
    for issue in &report.errors {
        findings.push(Finding {
            rule: dossier_rule(&issue.code).to_string(),
            level: Severity::Error,
            slug: slug.to_string(),
            message: issue.message.clone(),
        });
    }
    // `validate` fills `claimed_not_cited` in coverage but emits no error for it (it is a
    // coverage observation, not a structural violation). Row 15 treats it as a failure.
    for id in &report.coverage.claimed_not_cited {
        findings.push(Finding {
            rule: rules::SOURCES_DECLARED_NOT_CITED.to_string(),
            level: Severity::Error,
            slug: slug.to_string(),
            message: format!("the dossier claims '{id}' but the article never cites it"),
        });
    }
    // The pinned loose-citation rule, when a registry lets us evaluate it. `check_pinned` emits
    // the same finding against the site vocabulary; do not duplicate it.
    if let Some(registry) = &registry
        && let Some(loose) = loose_citation(body, registry)
    {
        let message =
            format!("a citation for '{loose}' is not inside <span class=\"cite\">…</span>");
        if !findings.iter().any(|finding| {
            finding.rule == rules::SOURCES_CITATION_OUTSIDE_SPAN && finding.message == message
        }) {
            findings.push(Finding {
                rule: rules::SOURCES_CITATION_OUTSIDE_SPAN.to_string(),
                level: Severity::Error,
                slug: slug.to_string(),
                message,
            });
        }
    }
    // §13 row 5: the article's typed PR/issue references and nonagenticai repo links must be
    // named by an `[[artefact]]` ref in its dossier.
    for problem in check_artefacts_cover_body(&dossier, source) {
        findings.push(Finding {
            rule: rules::RESEARCH_ARTEFACTS.to_string(),
            level: Severity::Error,
            slug: slug.to_string(),
            message: problem,
        });
    }
    // The manifest's `rqs:` ids and the dossier's `meta.rqs` ids must be the same set.
    let parsed = parse_manifest(source);
    let manifest_rqs = parsed
        .as_ref()
        .and_then(|parsed| parsed.fields.get("rqs"))
        .map(String::as_str)
        .unwrap_or("");
    if let Some(mismatch) = rq_stance_mismatch(manifest_rqs, &dossier.meta) {
        findings.push(Finding {
            rule: rules::RESEARCH_RQ_STANCE.to_string(),
            level: Severity::Error,
            slug: slug.to_string(),
            message: mismatch,
        });
    }
    findings
}

/// The homepage checker's `check_artefacts_cover_body` (§13 row 5): every typed PR/issue
/// reference (`PR #215`, `pull request #215`, `issue #900`, `repo#938`) and every
/// `github.com/nonagenticai/<repo>` link in the article text must be named by a dossier
/// `[[artefact]]` ref. Numeric HTML entities (`&#8212;`) are dropped before scanning.
///
/// Mirrors `scripts/blog_check.py:100-128` at homepage commit `22b1cc1a` (blob
/// `fe454bde268f557f30c2a918c873a3d0e10fe294`).
pub fn check_artefacts_cover_body(dossier: &Dossier, text: &str) -> Vec<String> {
    let refs = dossier
        .artefact
        .iter()
        .map(|artefact| artefact.reference.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let mut problems = Vec::new();
    let body = entity_regex().replace_all(text, "");
    for number in pr_ref_regex()
        .captures_iter(&body)
        .filter_map(|caps| caps.get(1).map(|matched| matched.as_str().to_string()))
        .collect::<BTreeSet<_>>()
    {
        if !refs_cover_number(&refs, &number) {
            problems.push(format!(
                "cites PR #{number} but no dossier artefact names it (§13 row 5)"
            ));
        }
    }
    for repo in gh_repo_regex()
        .captures_iter(&body)
        .filter_map(|caps| caps.get(1).map(|matched| matched.as_str().to_string()))
        .collect::<BTreeSet<_>>()
    {
        if !refs.contains(&repo) {
            problems.push(format!(
                "links github.com/nonagenticai/{repo}, which no dossier artefact names \
                 (§13 row 5)"
            ));
        }
    }
    problems
}

/// `#<number>` in `refs`, not followed by a digit (`#19` is not covered by `#194`).
fn refs_cover_number(refs: &str, number: &str) -> bool {
    let needle = format!("#{number}");
    let mut start = 0;
    while let Some(offset) = refs[start..].find(&needle) {
        let after = start + offset + needle.len();
        let next_is_digit = refs[after..]
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_digit());
        if !next_is_digit {
            return true;
        }
        start = after;
    }
    false
}

/// The homepage checker's `rq_stance_mismatch` (`scripts/blog_check.py:85-97`): the manifest
/// `rqs:` ids and the dossier `meta.rqs` ids must be the same list, sorted.
pub fn rq_stance_mismatch(manifest_rqs: &str, meta: &Meta) -> Option<String> {
    let mut have: Vec<String> = pairs(manifest_rqs).into_iter().map(|(id, _)| id).collect();
    have.sort();
    let mut want: Vec<String> = meta
        .rqs
        .iter()
        .map(|entry| entry.split(':').next().unwrap_or("").to_string())
        .collect();
    want.sort();
    if have != want {
        Some(format!(
            "rqs: {} but the dossier records {}",
            python_str_list(&have),
            python_str_list(&want)
        ))
    } else {
        None
    }
}

/// Python's `repr` of a list of strings: `['a', 'b']`.
fn python_str_list(values: &[String]) -> String {
    let inner = values
        .iter()
        .map(|value| format!("'{value}'"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{inner}]")
}

fn entity_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"&#\d+;").expect("numeric HTML entity regex"))
}

fn pr_ref_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(?:\b(?:PR|pull request|issue)\s*|\b[a-z][a-z0-9_-]*[a-z0-9])#(\d{2,4})\b")
            .expect("the homepage PR_REF_RE compiles")
    })
}

fn gh_repo_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"github\.com/nonagenticai/([A-Za-z0-9_.-]+)").expect("the homepage GH_REPO_RE")
    })
}

/// Map a [`crate::validate`] error code onto the B06 rule id the workflow branches on.
fn dossier_rule(code: &str) -> &'static str {
    match code {
        "source_unresolved" => rules::SOURCES_UNKNOWN,
        "citation_not_in_claims" => rules::SOURCES_CITED_NOT_DECLARED,
        "declared_not_cited" => rules::SOURCES_DECLARED_NOT_CITED,
        _ => rules::RESEARCH_DOSSIER,
    }
}

// ── the article's HTML citations (B06's contract, not B04's) ────────────────────────────────

/// A citation the article makes: `(source, chapter, pages)`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Citation {
    /// The cited source id.
    pub source_id: String,
    /// The chapter token, when the citation names one.
    pub chapter: Option<String>,
    /// The page or page-range text.
    pub pages: String,
}

/// The set of source ids a dossier's `[[source]].id` must resolve against
/// (`docs/blog/sources.toml`: one top-level table per source).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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

/// `_chapter`: the chapter token of the text, or `None`.
fn chapter_of(text: &str) -> Option<String> {
    let captures = chapter_re().captures(text)?;
    let value = captures.get(1)?.as_str().trim();
    Some(value.trim_end_matches([',', ';']).to_owned())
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

/// The pinned `blog_check.py:citation_re` citation regex: a citation names a **registered**
/// source and carries a resolvable locator (the same pattern the contract engine uses, so the
/// cited/loose rules agree with `check_pinned`). `None` when the registry is empty (the pinned
/// checker then treats every citation as loose).
fn registered_cite_re(registry: &SourceRegistry) -> Option<Regex> {
    if registry.ids.is_empty() {
        return None;
    }
    Some(crate::contract::cite_regex(&registry.ids))
}

/// The pinned `blog_check.py` citation set: source ids whose `<span class="cite">` inner text
/// matches `(registered-source, marker …)`. An unmarked or unregistered span is **not** a
/// citation.
pub fn pinned_citations(article: &str, registry: &SourceRegistry) -> BTreeSet<String> {
    let mut cited = BTreeSet::new();
    let Some(cite_re) = registered_cite_re(registry) else {
        return cited;
    };
    for captures in cite_span_re().captures_iter(article) {
        let wrapped = format!("({})", &captures[1]);
        if let Some(m) = cite_re.captures_at(&wrapped, 0) {
            let anchored = m.get(0).is_some_and(|whole| whole.start() == 0);
            if anchored && let Some(id) = m.get(1) {
                cited.insert(id.as_str().to_owned());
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

fn transfer_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?s)<section[^>]*\bid="transfer"[^>]*>(.*?)</section>"#)
            .expect("transfer section regex")
    })
}

fn tag_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<[^>]+>").expect("tag regex"))
}
