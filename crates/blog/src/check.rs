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
//!   caller supplies it, the pure port of homepage `scripts/research.py:check_dossier`
//!   ([`crate::ledger`]) runs and its findings are surfaced, together with §13 row 5 artefact
//!   coverage and rq-stance parity.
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
    /// (`Vocabulary::sources` and its parsed `kind`/`form` metadata, `Vocabulary::sources_metadata`).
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

    // B06 row 15: the dossier ledger (the pure homepage `check_dossier` port in
    // [`crate::ledger`]), under the closed three-way semantics homepage
    // `scripts/blog_check.py:493-530` establishes:
    //   * manifest names a valid `research:` path and `dossier_present == false` → `research.missing`
    //     alone (already emitted by `check_pinned`); the ledger never runs, even if bytes were
    //     supplied;
    //   * valid path, `dossier_present == true`, `dossier_toml == None` → `research.dossier` error:
    //     a present dossier whose bytes were not supplied cannot be validated silently;
    //   * valid path, `dossier_present == true`, bytes `Some` → run the ledger.
    // An invalid or absent `research:` path never reaches the ledger, and neither does an article
    // the homepage checker returns early for (a generated page or a `fixture-` slug in `blog/`),
    // even if the caller supplied dossier bytes. [`dossier_ledger_path`] is that one gate, shared
    // with the live actions so they canonicalise only the bytes the pure checker will consult.
    if let Some(research) = dossier_ledger_path(&input.slug, &input.source, input.dossier_present) {
        match input.dossier_toml.as_deref() {
            Some(toml) => {
                push_dossier_ledger(
                    &mut findings,
                    &input.slug,
                    &input.source,
                    &research,
                    toml,
                    input.sources_toml.as_deref(),
                    vocabulary,
                );
                push_external_citation_findings(
                    &mut findings,
                    &input.slug,
                    &input.source,
                    toml,
                    &pinned.claim,
                );
            }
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

/// The article's manifest `research:` path when the pure checker will actually read
/// `dossier_toml`: the article is not an early return (a `generated:` build-time page or a
/// `fixture-` slug in `blog/`), the manifest names a valid `research:` path, and
/// `dossier_present` is true. Returns `None` otherwise — in those branches the pure checker
/// ignores any supplied dossier bytes (it emits `research.required` / `research.path` /
/// `research.missing`, or returns early), so a live action must pass them through untouched
/// instead of canonicalising them through the merged evidence rows.
pub fn dossier_ledger_path(slug: &str, source: &str, dossier_present: bool) -> Option<String> {
    if !dossier_present || slug.starts_with("fixture-") {
        return None;
    }
    let parsed = parse_manifest(source)?;
    if parsed.fields.contains_key(crate::manifest::GENERATED_KEY) {
        return None;
    }
    parsed.fields.get("research").and_then(|value| {
        let value = value.trim();
        (!value.is_empty() && crate::contract::valid_research_path(value))
            .then(|| value.to_string())
    })
}

/// Run the homepage dossier ledger over the named dossier and surface its findings.
#[allow(clippy::too_many_arguments)]
fn push_dossier_ledger(
    findings: &mut Vec<Finding>,
    slug: &str,
    source: &str,
    research_path: &str,
    dossier_toml: &str,
    sources_toml: Option<&str>,
    vocabulary: &Vocabulary,
) {
    for finding in dossier_ledger_findings(
        slug,
        source,
        research_path,
        dossier_toml,
        sources_toml,
        vocabulary,
    ) {
        if !findings
            .iter()
            .any(|existing| existing.rule == finding.rule && existing.message == finding.message)
        {
            findings.push(finding);
        }
    }
}

/// The findings the homepage dossier ledger (`scripts/research.py:check_dossier`), §13 row 5
/// artefact coverage and rq-stance consistency emit for an article with a named, present dossier.
///
/// This is the ONE implementation shared by `blog.check` ([`check`]) and `blog.contract_check`
/// ([`crate::contract::check_article`]): the ledger port ([`crate::ledger`]) and its messages are
/// not forked between them. The dossier is parsed as raw TOML (not the strict [`Dossier`] model)
/// because the homepage ledger accepts fields the typed model does not carry (`claim.url`,
/// `artefact.capture`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn dossier_ledger_findings(
    slug: &str,
    source: &str,
    research_path: &str,
    dossier_toml: &str,
    sources_toml: Option<&str>,
    vocabulary: &Vocabulary,
) -> Vec<Finding> {
    let value: toml::Value = match toml::from_str(dossier_toml) {
        Ok(value) => value,
        Err(_) => {
            return vec![Finding {
                rule: rules::RESEARCH_DOSSIER.to_string(),
                level: Severity::Error,
                slug: slug.to_string(),
                message: "research: the dossier is not valid TOML".to_string(),
            }];
        }
    };
    let parsed = parse_manifest(source);
    let declared: BTreeSet<String> = parsed
        .as_ref()
        .and_then(|parsed| parsed.fields.get("sources"))
        .map(String::as_str)
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|sid| !sid.is_empty() && *sid != "none")
        .map(str::to_string)
        .collect();
    let manifest_rqs = parsed
        .as_ref()
        .and_then(|parsed| parsed.fields.get("rqs"))
        .cloned()
        .unwrap_or_default();

    let mut findings = crate::ledger::check_dossier(&crate::ledger::LedgerInput {
        slug,
        research_path,
        article_source: source,
        dossier_toml,
        declared_sources: &declared,
        sources_toml,
        vocabulary_sources: &vocabulary.sources,
        vocabulary_metadata: &vocabulary.sources_metadata,
    });
    // §13 row 5: the article's typed PR/issue references and nonagenticai repo links must be
    // named by an `[[artefact]]` ref in its dossier.
    for problem in crate::ledger::artefact_cover_problems(&value, source) {
        findings.push(Finding {
            rule: rules::RESEARCH_ARTEFACTS.to_string(),
            level: Severity::Error,
            slug: slug.to_string(),
            message: problem,
        });
    }
    // The manifest's `rqs:` ids and the dossier's `meta.rqs` ids must be the same set.
    if let Some(mismatch) = crate::ledger::rq_stance_mismatch_value(&manifest_rqs, &value) {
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
    artefact_problems_for_refs(&refs, text)
}

/// The homepage `check_artefacts_cover_body` body against an already-joined artefact ref string.
pub(crate) fn artefact_problems_for_refs(refs: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let body = entity_regex().replace_all(text, "");
    for number in pr_ref_regex()
        .captures_iter(&body)
        .filter_map(|caps| caps.get(1).map(|matched| matched.as_str().to_string()))
        .collect::<BTreeSet<_>>()
    {
        if !refs_cover_number(refs, &number) {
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
pub(crate) fn python_str_list(values: &[String]) -> String {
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

/// Emit `sources.external_uncited` for an external/classical assertion sentence in the rendered
/// article that carries no citation span to a dossier source claim. The classical account is the
/// primary target; other beat sections are checked when their sentence carries an external cue
/// or shares distinctive vocabulary with the dossier's external source claims.
fn push_external_citation_findings(
    findings: &mut Vec<Finding>,
    slug: &str,
    article_source: &str,
    dossier_toml: &str,
    manifest_claim: &str,
) {
    let Ok(dossier) = crate::model::Dossier::parse_toml(dossier_toml) else {
        return;
    };
    let external_claims = crate::claim_map::external_source_claims(&dossier);
    let external_vocab = crate::claim_map::external_vocabulary(&dossier, &external_claims);
    let claim_norm = crate::normalize(manifest_claim);
    for captures in section_regex().captures_iter(article_source) {
        let id = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        if id.is_empty() || matches!(id, "claim" | "questions" | "hero") {
            continue;
        }
        let inner = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        let paragraphs: Vec<&str> = if paragraph_regex().is_match(inner) {
            paragraph_regex()
                .captures_iter(inner)
                .filter_map(|caps| caps.get(1).map(|m| m.as_str()))
                .collect()
        } else {
            vec![inner]
        };
        let mut sentences: Vec<(String, String)> = Vec::new();
        for paragraph in paragraphs {
            let marked = cite_span_regex()
                .replace_all(paragraph, |caps: &regex::Captures<'_>| {
                    let text = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                    let sid = text.split(',').next().unwrap_or("").trim();
                    format!("{{{{cite:{sid}, span}}}}")
                })
                .to_string();
            let text = tag_regex()
                .replace_all(&marked, " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            for sentence in crate::claim_map::split_sentences(&text) {
                let visible = crate::claim_map::strip_markers(&sentence);
                sentences.push((sentence, visible));
            }
        }
        // A classical section that carries any external cue/source vocabulary is an external
        // account as a whole: every non-question, non-design/analysis assertion sentence needs
        // its own citation, not just the opening sentence. A section with no external signal (for
        // example a synthetic contract fixture) is judged sentence by sentence.
        let classical_external = id == "classical"
            && sentences.iter().any(|(_, visible)| {
                !visible.trim_end().ends_with('?')
                    && crate::claim_map::requires_citation(visible, None, &external_vocab)
            });
        let beat = if id == "classical" && classical_external {
            Some("classical")
        } else {
            None
        };
        for (sentence, visible) in sentences {
            if !crate::claim_map::citation_source_ids(&sentence).is_empty() {
                continue;
            }
            let norm = crate::normalize(&visible);
            if !claim_norm.is_empty()
                && claim_norm.chars().count() >= 20
                && norm.contains(&claim_norm)
            {
                continue;
            }
            let requires = crate::claim_map::requires_citation(&visible, beat, &external_vocab);
            if !requires {
                continue;
            }
            findings.push(Finding {
                rule: rules::SOURCES_EXTERNAL_UNCITED.to_string(),
                level: Severity::Error,
                slug: slug.to_string(),
                message: format!(
                    "blog/{slug}.html: section '{id}' makes an external assertion without a \
                     citation to a dossier source claim: {}",
                    visible.trim()
                ),
            });
        }
    }
}
fn section_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?s)<section[^>]*\bid="([^"]+)"[^>]*>(.*?)</section>"#)
            .expect("section regex")
    })
}

fn paragraph_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<p[^>]*>(.*?)</p>").expect("paragraph regex"))
}

fn cite_span_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?s)<span\s+class="cite">\(([^)]*)\)</span>"#).expect("cite span regex")
    })
}
