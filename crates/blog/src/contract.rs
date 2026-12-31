//! The contract check — field ranges, the pinned vocabulary, citations, furniture, the social
//! card, the slug and the word band, each a stable rule id.
//!
//! [`check_article`] is the pure engine; [`check_corpus`] runs it over many articles (the
//! migration report B09.7 names). Findings are **per rule**: a single violated rule yields one
//! finding whose message may list several offending values. The evidence mirrors the
//! `contract-evidence.json` the plan describes: the `content_ref`, the vocabulary digests, each
//! field's verdict, the furniture-absence verdict, the OG-card probe and the slug/i18n result.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use chrono::NaiveDate;
use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::finding::{Finding, Severity};
use crate::manifest::parse_manifest;
use crate::vocabulary::Vocabulary;

// #1718 (B06) — the single rule-id table.
//
// Every mechanical rule id both `check_article` (B09's grouped §11 contract) and
// `check_pinned` (B06's per-value, Python-parity engine) emit is defined exactly once, here.
// Neither engine re-declares an id as a string literal.
pub mod rules {
    /// `manifest.missing_block`
    pub const MANIFEST_MISSING_BLOCK: &str = "manifest.missing_block";
    /// `manifest.missing_key`
    pub const MANIFEST_MISSING_KEY: &str = "manifest.missing_key";
    /// `manifest.unknown_key`
    pub const MANIFEST_UNKNOWN_KEY: &str = "manifest.unknown_key";
    /// `slug.kebab`
    pub const SLUG_KEBAB: &str = "slug.kebab";
    /// `slug.words`
    pub const SLUG_WORDS: &str = "slug.words";
    /// `slug.i18n_collision`
    pub const SLUG_I18N_COLLISION: &str = "slug.i18n_collision";
    /// `title.range`
    pub const TITLE_RANGE: &str = "title.range";
    /// `title.colon_suffix`
    pub const TITLE_COLON_SUFFIX: &str = "title.colon_suffix";
    /// `desc.tag`
    pub const DESC_TAG: &str = "desc.tag";
    /// `desc.range`
    pub const DESC_RANGE: &str = "desc.range";
    /// `claim.empty`
    pub const CLAIM_EMPTY: &str = "claim.empty";
    /// `claim.length`
    pub const CLAIM_LENGTH: &str = "claim.length";
    /// `claim.sentences`
    pub const CLAIM_SENTENCES: &str = "claim.sentences";
    /// `claim.verbatim` — the claim does not appear verbatim in the hero lede's visible text.
    pub const CLAIM_VERBATIM: &str = "claim.verbatim";
    /// `claim.lede` — the body has no `<p class="lede…">` hero lede carrying the claim.
    pub const CLAIM_LEDE: &str = "claim.lede";
    /// `vocab.unknown_series`
    pub const VOCAB_UNKNOWN_SERIES: &str = "vocab.unknown_series";
    /// `audience.count`
    pub const AUDIENCE_COUNT: &str = "audience.count";
    /// `vocab.unknown_audience`
    pub const VOCAB_UNKNOWN_AUDIENCE: &str = "vocab.unknown_audience";
    /// `topics.count`
    pub const TOPICS_COUNT: &str = "topics.count";
    /// `vocab.unknown_topic`
    pub const VOCAB_UNKNOWN_TOPIC: &str = "vocab.unknown_topic";
    /// `vocab.unknown_evidence`
    pub const VOCAB_UNKNOWN_EVIDENCE: &str = "vocab.unknown_evidence";
    /// `vocab.unknown_role`
    pub const VOCAB_UNKNOWN_ROLE: &str = "vocab.unknown_role";
    /// `vocab.unknown_relevance`
    pub const VOCAB_UNKNOWN_RELEVANCE: &str = "vocab.unknown_relevance";
    /// `roles.too_many_primary`
    pub const ROLES_TOO_MANY_PRIMARY: &str = "roles.too_many_primary";
    /// `vocab.unknown_rq`
    pub const VOCAB_UNKNOWN_RQ: &str = "vocab.unknown_rq";
    /// `vocab.unknown_stance`
    pub const VOCAB_UNKNOWN_STANCE: &str = "vocab.unknown_stance";
    /// `sources.unknown`
    pub const SOURCES_UNKNOWN: &str = "sources.unknown";
    /// `sources.citation_outside_span`
    pub const SOURCES_CITATION_OUTSIDE_SPAN: &str = "sources.citation_outside_span";
    /// `sources.cited_not_declared`
    pub const SOURCES_CITED_NOT_DECLARED: &str = "sources.cited_not_declared";
    /// `sources.declared_not_cited`
    pub const SOURCES_DECLARED_NOT_CITED: &str = "sources.declared_not_cited";
    /// `sources.origins_empty`
    pub const SOURCES_ORIGINS_EMPTY: &str = "sources.origins_empty";
    /// `sources.external_uncited` — an external/classical assertion sentence carries no citation
    /// to a dossier source claim.
    pub const SOURCES_EXTERNAL_UNCITED: &str = "sources.external_uncited";
    /// `date.order`
    pub const DATE_ORDER: &str = "date.order";
    /// `date.format`
    pub const DATE_FORMAT: &str = "date.format";
    /// `research.path`
    pub const RESEARCH_PATH: &str = "research.path";
    /// `research.missing`
    pub const RESEARCH_MISSING: &str = "research.missing";
    /// `research.required`
    pub const RESEARCH_REQUIRED: &str = "research.required";
    /// `research.exempt` — `research-exempt:` on a slug outside the reviewed exemption list.
    pub const RESEARCH_EXEMPT: &str = "research.exempt";
    /// `research.dossier` — the dossier ledger/validation finding, or a dossier marked present
    /// whose bytes were not supplied (the ledger cannot be validated).
    pub const RESEARCH_DOSSIER: &str = "research.dossier";
    /// `research.artefacts` — §13 row 5: the article cites a PR/repo its dossier does not name.
    pub const RESEARCH_ARTEFACTS: &str = "research.artefacts";
    /// `research.rq_stance` — the manifest `rqs:` ids and the dossier `meta.rqs` ids differ.
    pub const RESEARCH_RQ_STANCE: &str = "research.rq_stance";
    /// `scripts.basename`
    pub const SCRIPTS_BASENAME: &str = "scripts.basename";
    /// `share.length`
    pub const SHARE_LENGTH: &str = "share.length";
    /// `share.hashtags`
    pub const SHARE_HASHTAGS: &str = "share.hashtags";
    /// `share.short`
    pub const SHARE_SHORT: &str = "share.short";
    /// `og.slug_mismatch`
    pub const OG_SLUG_MISMATCH: &str = "og.slug_mismatch";
    /// `og.missing`
    pub const OG_MISSING: &str = "og.missing";
    /// `beats.missing`
    pub const BEATS_MISSING: &str = "beats.missing";
    /// `beats.order`
    pub const BEATS_ORDER: &str = "beats.order";
    /// `section.repeated_id` — a `<section id=…>` id appears more than once in the body
    /// (homepage `repeated_section_ids`, `scripts/blog_check.py:198-201`).
    pub const SECTION_REPEATED_ID: &str = "section.repeated_id";
    /// `questions.missing`
    pub const QUESTIONS_MISSING: &str = "questions.missing";
    /// `questions.shape` — the closing questions block's `<dt>`/`<dd>` pairs, 3–5 count or
    /// ≤60-word answer cap (homepage `questions_problems`, `scripts/blog_check.py:240-257`).
    pub const QUESTIONS_SHAPE: &str = "questions.shape";
    /// `words.range`
    pub const WORDS_RANGE: &str = "words.range";
    /// `a11y.heading_label` — `<h2>` text that is a beat label and not a question (§8.1).
    pub const A11Y_HEADING_LABEL: &str = "a11y.heading_label";
    /// `fixture.in_published_dir` — a `fixture-*` slug is in the published `blog/` directory
    /// (homepage `scripts/blog_check.py:358-362`, an error).
    pub const FIXTURE_IN_PUBLISHED_DIR: &str = "fixture.in_published_dir";
    /// `share.self_reference` — B09 refinement of the homepage rule: `check_article` refuses a
    /// `share-text` that says "this article"; `blog.check` (the parity engine) does not, because
    /// homepage `scripts/blog_check.py:540-548` has no such rule (see B09 § Manifest rules).
    pub const SHARE_SELF_REFERENCE: &str = "share.self_reference";
}

/// One article to check: its slug, its bytes and, optionally, its committed OG card.
#[derive(Clone, Copy)]
pub struct ArticleInput<'a> {
    /// The slug the article is served at (`/blog/<slug>`); usually the file stem.
    pub slug: &'a str,
    /// The article source: the `<!--build ... -->` manifest plus the body.
    pub source: &'a str,
    /// The committed OG card's PNG bytes, when the article declares `og-slug`.
    pub og_card_png: Option<&'a [u8]>,
    /// The dossier the manifest's `research:` names, when its bytes are supplied (the ledger's
    /// canonical TOML). The ledger, artefact-coverage and rq-stance checks run only when the
    /// manifest names a valid `research:` path, `dossier_present` is `true`, and this is `Some`.
    /// When `dossier_present` is `false` the bytes are ignored (the homepage never runs the
    /// ledger for a missing dossier) and only `research.missing` is emitted; when
    /// `dossier_present` is `true` and this is `None`, `research.dossier` is emitted instead of
    /// silently skipping the ledger.
    pub dossier_toml: Option<&'a str>,
    /// Whether the dossier the manifest names exists on disk. See [`Self::dossier_toml`] for the
    /// closed three-way semantics: absent → `research.missing` and no ledger (even if bytes are
    /// supplied); present without bytes → `research.dossier`; present with bytes → the ledger.
    pub dossier_present: bool,
    /// The `docs/blog/sources.toml` registry, for the dossier ledger's source resolution. When
    /// `None`, the ledger falls back to the pinned vocabulary's source registry
    /// (`Vocabulary::sources` and its parsed `kind`/`form` metadata, `Vocabulary::sources_metadata`).
    pub sources_toml: Option<&'a str>,
}

/// What was found at the declared `og-slug`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OgVerdict {
    /// The `og-slug` the manifest declared, if any.
    pub slug: Option<String>,
    /// Whether a card was supplied.
    pub present: bool,
    /// The card's IHDR width, when it parsed as a PNG.
    pub width: Option<u64>,
    /// The card's IHDR height, when it parsed as a PNG.
    pub height: Option<u64>,
}

/// The slug's legality and its i18n-collision result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SlugVerdict {
    /// The slug under check.
    pub value: String,
    /// How many `-`-separated words it has (the cap is 6).
    pub words: u64,
    /// Whether it is kebab-case.
    pub kebab: bool,
    /// Whether `<slug>.html` is an `I18N_PAGES` basename.
    pub i18n_collision: bool,
}

/// The machine evidence for one article (`contract-evidence.json`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ArticleEvidence {
    /// The canonical URL, `/blog/<slug>`.
    pub canonical_url: String,
    /// The visible word count the word band is judged against.
    pub words: u64,
    /// The `<section id=…>` ids, in document order.
    pub sections: Vec<String>,
    /// One verdict per manifest field: `ok` or `failed`.
    pub field_verdicts: BTreeMap<String, String>,
    /// True when the source authors no build-generated furniture.
    pub furniture_absent: bool,
    /// The OG-card probe.
    pub og: OgVerdict,
    /// The slug/i18n result.
    pub slug: SlugVerdict,
    /// True for a `generated:` build-time page (which is not checked as an article).
    pub generated_page: bool,
}

/// One article's findings plus its evidence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ArticleReport {
    /// The article slug.
    pub slug: String,
    /// The contract findings (empty when the article is clean).
    pub findings: Vec<Finding>,
    /// The machine evidence.
    pub evidence: ArticleEvidence,
}

/// A corpus run: the pinned context the findings were judged against, and per-article results.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CorpusReport {
    /// The homepage commit the vocabulary was read at.
    pub content_ref: String,
    /// The sha256 of each vocabulary file.
    pub digests: BTreeMap<String, String>,
    /// One report per input article, in input order.
    pub articles: Vec<ArticleReport>,
    /// The slugs that carry at least one finding (the B09.7 migration list).
    pub affected: Vec<String>,
}

/// Check one article against the pinned vocabulary.
pub fn check_article(article: ArticleInput<'_>, vocabulary: &Vocabulary) -> ArticleReport {
    let slug = article.slug;
    let mut collector = Collector::new(slug);
    let mut verdicts: BTreeMap<String, String> = BTreeMap::new();

    let Some(parsed) = parse_manifest(article.source) else {
        collector.push(
            rules::MANIFEST_MISSING_BLOCK,
            Severity::Error,
            "no <!--build ... --> manifest at the top of the file",
        );
        return ArticleReport {
            slug: slug.to_string(),
            findings: collector.into_findings(),
            evidence: default_evidence(slug, false),
        };
    };

    if parsed.fields.contains_key(crate::manifest::GENERATED_KEY) {
        return ArticleReport {
            slug: slug.to_string(),
            findings: Vec::new(),
            evidence: default_evidence(slug, true),
        };
    }

    if slug.starts_with("fixture-") {
        collector.push(
            rules::FIXTURE_IN_PUBLISHED_DIR,
            Severity::Error,
            format!(
                "{slug}.html is in blog/, the published directory — fixtures belong under \
                 docs/blog/fixtures/"
            ),
        );
        return ArticleReport {
            slug: slug.to_string(),
            findings: collector.into_findings(),
            evidence: default_evidence(slug, false),
        };
    }

    let body = parsed.body.as_str();
    let fields = &parsed.fields;
    let get = |key: &str| fields.get(key).map(String::as_str).unwrap_or("");
    let visible = visible_text(body);
    let words = visible.split_whitespace().count() as u64;

    // -- manifest key sets --------------------------------------------------
    {
        let known = crate::manifest::known_keys();
        let required = crate::manifest::required_keys();
        let present: BTreeSet<&str> = fields.keys().map(String::as_str).collect();
        let unknown: Vec<&str> = fields
            .keys()
            .filter(|key| !known.contains(key.as_str()))
            .map(String::as_str)
            .collect();
        let missing: Vec<&str> = required
            .iter()
            .copied()
            .filter(|key| !present.contains(*key))
            .collect();
        if !unknown.is_empty() {
            collector.push(
                rules::MANIFEST_UNKNOWN_KEY,
                Severity::Error,
                format!(
                    "manifest has keys the pipeline does not know: {}",
                    unknown.join(", ")
                ),
            );
        }
        if !missing.is_empty() {
            collector.push(
                rules::MANIFEST_MISSING_KEY,
                Severity::Error,
                format!("manifest is missing: {}", missing.join(", ")),
            );
        }
    }

    // -- slug ---------------------------------------------------------------
    let slug_words = slug.split('-').count() as u64;
    let kebab = is_kebab(slug);
    let i18n_collision = vocabulary.i18n_basenames.contains(&format!("{slug}.html"));
    if !kebab {
        collector.push(rules::SLUG_KEBAB, Severity::Error, "slug is not kebab-case");
    }
    if slug_words > 6 {
        collector.push(
            rules::SLUG_WORDS,
            Severity::Error,
            format!("slug is {slug_words} words; the cap is 6"),
        );
    }
    if i18n_collision {
        collector.push(
            rules::SLUG_I18N_COLLISION,
            Severity::Error,
            format!(
                "'{slug}.html' is in I18N_PAGES — an EN-only blog basename must not collide with it"
            ),
        );
    }
    verdicts.insert(
        "slug".to_string(),
        verdict(kebab && slug_words <= 6 && !i18n_collision),
    );

    // -- title --------------------------------------------------------------
    let title = get("title");
    let mut title_ok = true;
    if !(10..=60).contains(&char_len(title)) {
        collector.push(
            rules::TITLE_RANGE,
            Severity::Error,
            format!("title is {} chars; expected 10–60", char_len(title)),
        );
        title_ok = false;
    }
    if title.contains(": ") {
        collector.push(
            rules::TITLE_COLON_SUFFIX,
            Severity::Error,
            "title has a colon-suffix ('Name: explainer'); the title is a claim, not a label",
        );
        title_ok = false;
    }
    verdicts.insert("title".to_string(), verdict(title_ok));

    // -- desc ---------------------------------------------------------------
    let desc_tag = get("desc");
    let mut desc_ok = true;
    match desc_regex().captures(desc_tag) {
        Some(caps) => {
            let content = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            if !(110..=160).contains(&char_len(content)) {
                collector.push(
                    rules::DESC_RANGE,
                    Severity::Error,
                    format!(
                        "description is {} chars; expected 110–160",
                        char_len(content)
                    ),
                );
                desc_ok = false;
            }
        }
        None => {
            collector.push(
                rules::DESC_TAG,
                Severity::Error,
                "desc must be a full <meta name=\"description\" content=\"…\"> tag",
            );
            desc_ok = false;
        }
    }
    verdicts.insert("desc".to_string(), verdict(desc_ok));

    // -- claim --------------------------------------------------------------
    let claim = get("claim");
    let mut claim_ok = true;
    if claim.is_empty() {
        collector.push(rules::CLAIM_EMPTY, Severity::Error, "claim is empty");
        claim_ok = false;
    } else {
        if char_len(claim) > 200 {
            collector.push(
                rules::CLAIM_LENGTH,
                Severity::Error,
                format!("claim is {} chars; the cap is 200", char_len(claim)),
            );
            claim_ok = false;
        }
        if sentence_count(claim) != 1 {
            collector.push(
                rules::CLAIM_SENTENCES,
                Severity::Error,
                "claim must be exactly one sentence",
            );
            claim_ok = false;
        }
        if let Some((rule, message)) = claim_problem(claim, body) {
            collector.push(rule, Severity::Error, message);
            claim_ok = false;
        }
    }
    verdicts.insert("claim".to_string(), verdict(claim_ok));

    // -- series / audience / topics / evidence -----------------------------
    let series = get("series");
    let band = match vocabulary.taxonomy.series.get(series) {
        Some([lo, hi]) => (*lo, *hi),
        None => {
            collector.push(
                rules::VOCAB_UNKNOWN_SERIES,
                Severity::Error,
                format!("series '{series}' is not in taxonomy.json"),
            );
            (0, 1_000_000)
        }
    };
    verdicts.insert(
        "series".to_string(),
        verdict(vocabulary.taxonomy.series.contains_key(series)),
    );

    let audiences = csv(get("audience"));
    let mut audience_ok = (1..=2).contains(&audiences.len());
    if !audience_ok {
        collector.push(
            rules::AUDIENCE_COUNT,
            Severity::Error,
            format!("{} audiences; expected 1 or 2", audiences.len()),
        );
    }
    let unknown_audience: Vec<&String> = audiences
        .iter()
        .filter(|audience| !vocabulary.taxonomy.audience.contains(audience.as_str()))
        .collect();
    if !unknown_audience.is_empty() {
        collector.push(
            rules::VOCAB_UNKNOWN_AUDIENCE,
            Severity::Error,
            format!(
                "audience not in taxonomy.json: {}",
                join(unknown_audience.into_iter().map(String::as_str))
            ),
        );
        audience_ok = false;
    }
    verdicts.insert("audience".to_string(), verdict(audience_ok));

    let topics = csv(get("topics"));
    let mut topics_ok = (2..=5).contains(&topics.len());
    if !topics_ok {
        collector.push(
            rules::TOPICS_COUNT,
            Severity::Error,
            format!("{} topics; expected 2–5", topics.len()),
        );
    }
    let unknown_topics: Vec<&String> = topics
        .iter()
        .filter(|topic| !vocabulary.taxonomy.topics.contains(topic.as_str()))
        .collect();
    if !unknown_topics.is_empty() {
        collector.push(
            rules::VOCAB_UNKNOWN_TOPIC,
            Severity::Error,
            format!(
                "topic not in taxonomy.json: {}",
                join(unknown_topics.into_iter().map(String::as_str))
            ),
        );
        topics_ok = false;
    }
    verdicts.insert("topics".to_string(), verdict(topics_ok));

    let evidence = get("evidence");
    let evidence_ok = vocabulary.taxonomy.evidence.contains(evidence);
    if !evidence_ok {
        collector.push(
            rules::VOCAB_UNKNOWN_EVIDENCE,
            Severity::Error,
            format!("evidence '{evidence}' is not one of hypothesis | demonstrated | measured"),
        );
    }
    verdicts.insert("evidence".to_string(), verdict(evidence_ok));

    // -- roles --------------------------------------------------------------
    let role_pairs = pairs(get("roles"));
    let mut roles_ok = true;
    let mut primaries = 0u64;
    let mut unknown_roles: Vec<&str> = Vec::new();
    let mut bad_relevance: Vec<String> = Vec::new();
    for (id, relevance) in &role_pairs {
        if !vocabulary.roles.contains(id.as_str()) {
            unknown_roles.push(id.as_str());
            roles_ok = false;
        }
        if !vocabulary.taxonomy.relevance.contains(relevance.as_str()) {
            bad_relevance.push(format!("{id}:{relevance}"));
            roles_ok = false;
        }
        if relevance == "primary" {
            primaries += 1;
        }
    }
    if !unknown_roles.is_empty() {
        collector.push(
            rules::VOCAB_UNKNOWN_ROLE,
            Severity::Error,
            format!("role not in role-map.md: {}", unknown_roles.join(", ")),
        );
    }
    if !bad_relevance.is_empty() {
        collector.push(
            rules::VOCAB_UNKNOWN_RELEVANCE,
            Severity::Error,
            format!(
                "role relevance not in taxonomy.json: {}",
                bad_relevance.join(", ")
            ),
        );
    }
    if primaries > 3 {
        collector.push(
            rules::ROLES_TOO_MANY_PRIMARY,
            Severity::Error,
            format!(
                "{primaries} primary roles; the cap is 3 (a piece that helps everyone helps no one)"
            ),
        );
        roles_ok = false;
    }
    verdicts.insert("roles".to_string(), verdict(roles_ok));

    // -- research questions -------------------------------------------------
    let rq_pairs = pairs(get("rqs"));
    let mut rqs_ok = true;
    let mut unknown_rqs: Vec<&str> = Vec::new();
    let mut bad_stance: Vec<String> = Vec::new();
    for (id, stance) in &rq_pairs {
        if !vocabulary.rqs.contains_key(id.as_str()) {
            unknown_rqs.push(id.as_str());
            rqs_ok = false;
        }
        if !vocabulary.taxonomy.stance.contains(stance.as_str()) {
            bad_stance.push(format!("{id}:{stance}"));
            rqs_ok = false;
        }
    }
    if !unknown_rqs.is_empty() {
        collector.push(
            rules::VOCAB_UNKNOWN_RQ,
            Severity::Error,
            format!(
                "research question not in research-questions.md: {}",
                unknown_rqs.join(", ")
            ),
        );
    }
    if !bad_stance.is_empty() {
        collector.push(
            rules::VOCAB_UNKNOWN_STANCE,
            Severity::Error,
            format!("RQ stance not in taxonomy.json: {}", bad_stance.join(", ")),
        );
    }
    verdicts.insert("rqs".to_string(), verdict(rqs_ok));

    // -- sources: declared == cited ----------------------------------------
    let declared: BTreeSet<String> = csv(get("sources"))
        .into_iter()
        .filter(|source| source.as_str() != "none" && !source.is_empty())
        .collect();
    let mut sources_ok = true;
    let unknown_sources: Vec<&String> = declared
        .iter()
        .filter(|source| !vocabulary.sources.contains(source.as_str()))
        .collect();
    if !unknown_sources.is_empty() {
        collector.push(
            rules::SOURCES_UNKNOWN,
            Severity::Error,
            format!(
                "source not in sources.toml: {}",
                join(unknown_sources.into_iter().map(String::as_str))
            ),
        );
        sources_ok = false;
    }
    let cited = cited_sources(body, &vocabulary.sources);
    if let Some(loose) = loose_citation(body, &vocabulary.sources) {
        collector.push(
            rules::SOURCES_CITATION_OUTSIDE_SPAN,
            Severity::Error,
            format!("a citation for '{loose}' is not inside <span class=\"cite\">…</span>"),
        );
        sources_ok = false;
    }
    let unlisted: Vec<&String> = cited.difference(&declared).collect();
    let uncited: Vec<&String> = declared.difference(&cited).collect();
    if !unlisted.is_empty() || !uncited.is_empty() {
        let mut message = String::new();
        if !unlisted.is_empty() {
            message.push_str(&format!(
                "cites but does not list in sources: {}",
                join(unlisted.into_iter().map(String::as_str))
            ));
        }
        if !uncited.is_empty() {
            if !message.is_empty() {
                message.push_str("; ");
            }
            message.push_str(&format!(
                "lists in sources but never cites: {}",
                join(uncited.into_iter().map(String::as_str))
            ));
        }
        collector.push("sources.citation_parity", Severity::Error, message);
        sources_ok = false;
    }
    if series == "origins" && declared.is_empty() {
        collector.push(
            rules::SOURCES_ORIGINS_EMPTY,
            Severity::Error,
            "an origins article must cite at least one source",
        );
        sources_ok = false;
    }
    verdicts.insert("sources".to_string(), verdict(sources_ok));

    // -- dates --------------------------------------------------------------
    let published = parse_date(get("published"));
    let updated = parse_date(get("updated"));
    let mut dates_ok = true;
    match (published, updated) {
        (Some(published), Some(updated)) => {
            if updated < published {
                collector.push(
                    rules::DATE_ORDER,
                    Severity::Error,
                    "updated is earlier than published",
                );
                dates_ok = false;
            }
        }
        _ => {
            collector.push(
                rules::DATE_FORMAT,
                Severity::Error,
                "published/updated must be YYYY-MM-DD",
            );
            dates_ok = false;
        }
    }
    verdicts.insert("published/updated".to_string(), verdict(dates_ok));

    // -- research dossier: exemption / required / path / existence + the ledger --------
    // Every article names its dossier or carries the reviewed exemption; there is no date gate
    // (homepage `scripts/blog_check.py:493-530` at 22b1cc1a). With a valid `research:` path the
    // three-way semantics are closed and homepage-faithful: absent → `research.missing` alone
    // (the ledger never runs, even if bytes were supplied); present without bytes →
    // `research.dossier` (never a silent pass); present with bytes → the same ledger,
    // artefact-coverage and rq-stance checks as `blog.check` through one shared implementation.
    let research = get("research").trim();
    let exempt = get("research-exempt").trim();
    let mut research_ok = true;
    if !exempt.is_empty() && !crate::manifest::is_exempt_dossier(slug) {
        collector.push(
            rules::RESEARCH_EXEMPT,
            Severity::Error,
            format!(
                "research-exempt is not available for '{slug}' — the exemption list is a \
                 reviewed constant in scripts/blog_check.py, not a manifest field"
            ),
        );
        research_ok = false;
    }
    if research.is_empty() && exempt.is_empty() {
        collector.push(
            rules::RESEARCH_REQUIRED,
            Severity::Error,
            format!(
                "no research: dossier — every article names its evidence file \
                 (docs/blog/research/{slug}.toml; see scripts/research.py)"
            ),
        );
        research_ok = false;
    }
    let research_valid = !research.is_empty() && valid_research_path(research);
    if !research.is_empty() && !research_valid {
        collector.push(
            rules::RESEARCH_PATH,
            Severity::Error,
            format!(
                "research: '{research}' must be a relative path under docs/blog/research/*.toml"
            ),
        );
        research_ok = false;
    }
    if research_valid {
        if !article.dossier_present {
            collector.push(
                rules::RESEARCH_MISSING,
                Severity::Error,
                format!("research: '{research}' does not exist"),
            );
            research_ok = false;
        } else if let Some(dossier_toml) = article.dossier_toml {
            for finding in crate::check::dossier_ledger_findings(
                slug,
                article.source,
                research,
                dossier_toml,
                article.sources_toml,
                vocabulary,
            ) {
                if finding.level == Severity::Error {
                    research_ok = false;
                }
                collector.push_finding(finding);
            }
        } else {
            collector.push(
                rules::RESEARCH_DOSSIER,
                Severity::Error,
                format!(
                    "research: dossier '{research}' is marked present but its bytes were not \
                     supplied — cannot validate the ledger"
                ),
            );
            research_ok = false;
        }
    }
    verdicts.insert("research".to_string(), verdict(research_ok));

    // -- scripts ------------------------------------------------------------
    let mut scripts_ok = true;
    let bad_scripts: Vec<String> = csv(get("scripts"))
        .into_iter()
        .filter(|entry| !entry.ends_with(".js") || entry.contains('/'))
        .collect();
    if !bad_scripts.is_empty() {
        collector.push(
            rules::SCRIPTS_BASENAME,
            Severity::Error,
            format!(
                "scripts must be bare file names ending in .js: {}",
                bad_scripts.join(", ")
            ),
        );
        scripts_ok = false;
    }
    verdicts.insert("scripts".to_string(), verdict(scripts_ok));

    // -- sharing ------------------------------------------------------------
    let share = get("share-text");
    let mut share_ok = true;
    if char_len(share) > 200 {
        collector.push(
            rules::SHARE_LENGTH,
            Severity::Error,
            format!("share-text is {} chars; the cap is 200", char_len(share)),
        );
        share_ok = false;
    }
    if count_hashtags(share) > 2 {
        collector.push(
            rules::SHARE_HASHTAGS,
            Severity::Error,
            "share-text carries more than 2 hashtags",
        );
        share_ok = false;
    }
    if share.split_whitespace().count() < 8 {
        collector.push(
            rules::SHARE_SHORT,
            Severity::Warn,
            "share-text is very short — check it still says something on its own",
        );
    }
    if share.to_ascii_lowercase().contains("this article") {
        // B09 refinement, outside the homepage parity comparator: homepage
        // `scripts/blog_check.py:540-548` has no share-text self-reference rule. `blog.check`
        // (check_pinned) stays equal to the homepage and emits no such finding.
        collector.push(
            rules::SHARE_SELF_REFERENCE,
            Severity::Error,
            "share-text refers to 'this article'; a card must work with no context",
        );
        share_ok = false;
    }
    verdicts.insert("share-text".to_string(), verdict(share_ok));

    // -- the social card ----------------------------------------------------
    let declared_og = get("og-slug");
    let expected_og = format!("blog-{slug}");
    let mut og = OgVerdict {
        slug: (!declared_og.is_empty()).then(|| declared_og.to_string()),
        present: false,
        width: None,
        height: None,
    };
    let mut og_ok = true;
    if declared_og != expected_og {
        collector.push(
            rules::OG_SLUG_MISMATCH,
            Severity::Error,
            format!("og-slug is '{declared_og}'; it must be '{expected_og}'"),
        );
        og_ok = false;
    } else {
        match article.og_card_png {
            None => {
                collector.push(
                    rules::OG_MISSING,
                    Severity::Error,
                    format!("no card supplied for {declared_og}"),
                );
                og_ok = false;
            }
            Some(bytes) => match png_dimensions(bytes) {
                Some((width, height)) => {
                    og.present = true;
                    og.width = Some(width);
                    og.height = Some(height);
                    if (width, height) != (1200, 630) {
                        collector.push(
                            "og.dimensions",
                            Severity::Error,
                            format!("card is {width}x{height}; the contract is 1200x630"),
                        );
                        og_ok = false;
                    }
                }
                None => {
                    og.present = true;
                    collector.push(
                        "og.invalid",
                        Severity::Error,
                        "the card bytes are not a PNG with an IHDR header",
                    );
                    og_ok = false;
                }
            },
        }
    }
    verdicts.insert("og-slug".to_string(), verdict(og_ok));

    // -- the seven beats ----------------------------------------------------
    let ids = section_ids(body);
    let order = &vocabulary.taxonomy.beats;
    let present: Vec<String> = order
        .iter()
        .filter(|beat| ids.contains(beat))
        .cloned()
        .collect();
    let mut beats_ok = true;
    let repeated = repeated_section_ids(&ids);
    if !repeated.is_empty() {
        collector.push(
            rules::SECTION_REPEATED_ID,
            Severity::Error,
            format!(
                "section id(s) appear more than once: {}",
                repeated.join(", ")
            ),
        );
        beats_ok = false;
    }
    if present.as_slice() != order.as_slice() {
        let missing: Vec<&str> = order
            .iter()
            .filter(|beat| !ids.contains(beat))
            .map(String::as_str)
            .collect();
        collector.push(
            rules::BEATS_MISSING,
            Severity::Error,
            format!("missing argument beats: {}", missing.join(", ")),
        );
        beats_ok = false;
    } else {
        let positions: Vec<usize> = order
            .iter()
            .map(|beat| ids.iter().position(|id| id == beat).unwrap_or(usize::MAX))
            .collect();
        if positions.windows(2).any(|window| window[0] > window[1]) {
            collector.push(
                rules::BEATS_ORDER,
                Severity::Error,
                "the seven beats are out of order",
            );
            beats_ok = false;
        }
    }
    if !ids.iter().any(|id| id == "questions") {
        collector.push(
            rules::QUESTIONS_MISSING,
            Severity::Error,
            "no closing 'questions' section (the retrieval Q&A block)",
        );
        beats_ok = false;
    } else {
        let block = questions_section_regex()
            .find(body)
            .map(|matched| matched.as_str())
            .unwrap_or("");
        let problems = questions_problems(block);
        if !problems.is_empty() {
            beats_ok = false;
        }
        for problem in problems {
            collector.push(rules::QUESTIONS_SHAPE, Severity::Error, problem);
        }
    }
    verdicts.insert("beats".to_string(), verdict(beats_ok));

    // -- furniture is derived, never authored ------------------------------
    let authored = authored_furniture(body);
    let furniture_absent = authored.is_empty();
    if !furniture_absent {
        collector.push(
            "furniture.authored",
            Severity::Error,
            format!(
                "the source authors build-generated furniture: {}",
                authored.join(", ")
            ),
        );
    }
    verdicts.insert("furniture".to_string(), verdict(furniture_absent));

    // -- styling and accessibility (BLOG-SPEC §11) -------------------------
    // The article reuses the site's declared classes and shell, and carries no skipped heading
    // level, no unlabelled image, no captionless table or figure, and no declared text/background
    // pair below WCAG AA. (The site-wide text/background pair lives in `/site.css`, which the
    // article bundle does not carry; that pair is B07's `make verify` gate — see #1721.)
    let mut a11y_ok = true;
    let missing_classes = missing_article_classes(body, !declared.is_empty() || !cited.is_empty());
    if !missing_classes.is_empty() {
        collector.push(
            "a11y.classes",
            Severity::Error,
            format!(
                "required article classes/shell missing: {}",
                missing_classes.join(", ")
            ),
        );
        a11y_ok = false;
    }
    if let Some((from, to)) = skipped_heading(body) {
        collector.push(
            "a11y.heading_order",
            Severity::Error,
            format!("heading level skips from h{from} to h{to}"),
        );
        a11y_ok = false;
    }
    let heading_labels = heading_label_problems(body, &vocabulary.taxonomy.beat_labels);
    if !heading_labels.is_empty() {
        collector.push(
            rules::A11Y_HEADING_LABEL,
            Severity::Error,
            heading_labels.join("; "),
        );
        a11y_ok = false;
    }
    let unlabelled = images_without_alt(body);
    if unlabelled > 0 {
        collector.push(
            "a11y.img_alt",
            Severity::Error,
            format!("{unlabelled} image(s) have no alt text"),
        );
        a11y_ok = false;
    }
    if let Some(reason) = table_accessibility_gap(body) {
        collector.push("a11y.table_header", Severity::Error, reason);
        a11y_ok = false;
    }
    if let Some(reason) = figure_caption_gap(body) {
        collector.push("a11y.figure_caption", Severity::Error, reason);
        a11y_ok = false;
    }
    if let Some((foreground, background, ratio)) = low_contrast_pair(body) {
        collector.push(
            "a11y.contrast",
            Severity::Error,
            format!("declared text/background {foreground} on {background} is {ratio:.2}:1; WCAG AA needs 4.5:1"),
        );
        a11y_ok = false;
    }
    verdicts.insert("a11y".to_string(), verdict(a11y_ok));

    // -- length -------------------------------------------------------------
    let (lo, hi) = band;
    if !(lo..=hi).contains(&words) {
        collector.push(
            rules::WORDS_RANGE,
            Severity::Error,
            format!("{words} words; {series} expects {lo}–{hi}"),
        );
    }

    ArticleReport {
        slug: slug.to_string(),
        findings: collector.into_findings(),
        evidence: ArticleEvidence {
            canonical_url: format!("/blog/{slug}"),
            words,
            sections: ids,
            field_verdicts: verdicts,
            furniture_absent,
            og,
            slug: SlugVerdict {
                value: slug.to_string(),
                words: slug_words,
                kebab,
                i18n_collision,
            },
            generated_page: false,
        },
    }
}

/// Run the contract check over a corpus; `affected` names every slug with a finding.
pub fn check_corpus(articles: &[ArticleInput<'_>], vocabulary: &Vocabulary) -> CorpusReport {
    let reports: Vec<ArticleReport> = articles
        .iter()
        .map(|article| check_article(*article, vocabulary))
        .collect();
    let affected = reports
        .iter()
        .filter(|report| !report.findings.is_empty())
        .map(|report| report.slug.clone())
        .collect();
    CorpusReport {
        content_ref: vocabulary.content_ref.clone(),
        digests: vocabulary.digests.clone(),
        articles: reports,
        affected,
    }
}

// ── collector ───────────────────────────────────────────────────────────────────────────

/// One finding per rule: a second violation of the same rule extends the first finding's
/// message rather than adding a duplicate row.
struct Collector<'a> {
    slug: &'a str,
    findings: Vec<Finding>,
    index: BTreeMap<String, usize>,
}

impl<'a> Collector<'a> {
    fn new(slug: &'a str) -> Self {
        Self {
            slug,
            findings: Vec::new(),
            index: BTreeMap::new(),
        }
    }

    fn push(&mut self, rule: &str, level: Severity, message: impl Into<String>) {
        let message = message.into();
        if let Some(&position) = self.index.get(rule) {
            let finding = &mut self.findings[position];
            finding.message.push_str("; ");
            finding.message.push_str(&message);
        } else {
            self.index.insert(rule.to_string(), self.findings.len());
            self.findings.push(Finding {
                rule: rule.to_string(),
                level,
                slug: self.slug.to_string(),
                message,
            });
        }
    }

    /// Push a shared finding under the same one-rule convention, skipping an exact duplicate.
    /// A shared dossier finding whose message is already present (for example the loose-citation
    /// row that `check_article` emits against the vocabulary) is not repeated.
    fn push_finding(&mut self, finding: Finding) {
        let Finding {
            rule,
            level,
            message,
            ..
        } = finding;
        if let Some(&position) = self.index.get(&rule) {
            let existing = &mut self.findings[position];
            if existing.message.as_str() == message.as_str()
                || existing
                    .message
                    .split("; ")
                    .any(|part| part == message.as_str())
            {
                return;
            }
            existing.message.push_str("; ");
            existing.message.push_str(&message);
        } else {
            self.index.insert(rule.clone(), self.findings.len());
            self.findings.push(Finding {
                rule,
                level,
                slug: self.slug.to_string(),
                message,
            });
        }
    }

    fn into_findings(self) -> Vec<Finding> {
        self.findings
    }
}

// ── helpers ────────────────────────────────────────────────────────────────────────────

fn verdict(ok: bool) -> String {
    if ok {
        "ok".to_string()
    } else {
        "failed".to_string()
    }
}

fn default_evidence(slug: &str, generated_page: bool) -> ArticleEvidence {
    ArticleEvidence {
        canonical_url: format!("/blog/{slug}"),
        words: 0,
        sections: Vec::new(),
        field_verdicts: BTreeMap::new(),
        furniture_absent: true,
        og: OgVerdict {
            slug: None,
            present: false,
            width: None,
            height: None,
        },
        slug: SlugVerdict {
            value: slug.to_string(),
            words: slug.split('-').count() as u64,
            kebab: is_kebab(slug),
            i18n_collision: false,
        },
        generated_page,
    }
}

fn join<'a>(values: impl Iterator<Item = &'a str>) -> String {
    values.collect::<Vec<_>>().join(", ")
}

fn char_len(value: &str) -> u64 {
    value.chars().count() as u64
}

fn csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

pub(crate) fn pairs(value: &str) -> Vec<(String, String)> {
    csv(value)
        .into_iter()
        .map(|item| match item.split_once(':') {
            Some((key, value)) => (key.trim().to_string(), value.trim().to_string()),
            None => (item.trim().to_string(), String::new()),
        })
        .collect()
}

/// The homepage checker's `_flat`: whitespace-normalised text with no space before punctuation.
fn flat_text(text: &str) -> String {
    let collapsed = ws_regex().replace_all(text, " ");
    let tightened = space_before_punctuation_regex().replace_all(collapsed.as_ref(), "$1");
    tightened.trim().to_string()
}

/// The homepage checker's `claim_problem`: the claim must appear verbatim (after `_flat`) in the
/// hero lede `<p class="lede…">`, not merely somewhere in the body.
///
/// Returns the rule id and the homepage's exact message when the claim fails, or `None` when the
/// lede repeats it.
fn claim_problem(claim: &str, body: &str) -> Option<(&'static str, String)> {
    let Some(caps) = lede_regex().captures(body) else {
        return Some((
            rules::CLAIM_LEDE,
            "no hero lede (<p class=\"lede\">) — the claim must open the article".to_string(),
        ));
    };
    let lede = caps.get(1).map(|m| m.as_str()).unwrap_or("");
    if !flat_text(&visible_text(lede)).contains(&flat_text(claim)) {
        return Some((
            rules::CLAIM_VERBATIM,
            "claim does not appear verbatim in the lede — it must repeat it word for word"
                .to_string(),
        ));
    }
    None
}

fn visible_text(fragment: &str) -> String {
    let stripped = script_style_regex().replace_all(fragment, " ");
    let without_tags = tag_regex().replace_all(stripped.as_ref(), " ");
    ws_regex()
        .replace_all(without_tags.as_ref(), " ")
        .trim()
        .to_string()
}

/// The visible word count of an article fragment — the same normalisation the checker judges
/// `words.range` against.
pub fn visible_word_count(fragment: &str) -> u64 {
    visible_text(fragment).split_whitespace().count() as u64
}

/// The homepage checker's `heading_label_problems` (§8.1): a heading phrased as the beat label is
/// scaffolding, not the reader's question.
///
/// Only the seven fixed labels are machine-detectable ("The claim", "The evidence"); whether a
/// chosen question is a good one stays review-only (§13 row 12). A heading that ends in `?` is
/// always accepted — "What is still unproven?" is label text but it is also a question, and the
/// checker can see the shape, not the quality.
pub fn heading_label_problems(body: &str, labels: &BTreeMap<String, String>) -> Vec<String> {
    fn normalise(text: &str) -> String {
        heading_punctuation_regex()
            .replace_all(text, " ")
            .trim()
            .to_lowercase()
    }

    let label_set: BTreeSet<String> = labels.values().map(|label| normalise(label)).collect();
    let mut problems = Vec::new();
    for caps in h2_regex().captures_iter(body) {
        let raw = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let shown = visible_text(raw);
        if shown.trim_end().ends_with('?') {
            continue;
        }
        if label_set.contains(&normalise(&shown)) {
            problems.push(format!(
                "<h2> '{shown}' is the beat label, not the question a reader would ask — §8.1 \
                 requires the heading phrased as the question"
            ));
        }
    }
    problems
}

/// The pinned checker's sentence count: `[.!?]` followed by whitespace or end of text.
pub fn sentence_count(text: &str) -> usize {
    sentence_regex().find_iter(text.trim()).count()
}

fn count_hashtags(text: &str) -> usize {
    hashtag_regex().find_iter(text).count()
}

fn is_kebab(slug: &str) -> bool {
    kebab_regex().is_match(slug)
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()
}

/// The checker's `research:` path rule: a relative path under `research/`, ending `.toml`, with
/// no parent-directory traversal.
pub fn valid_research_path(value: &str) -> bool {
    if value.starts_with('/') {
        return false;
    }
    let path = std::path::Path::new(value);
    if path
        .components()
        .any(|component| component == std::path::Component::ParentDir)
    {
        return false;
    }
    if path.extension().and_then(|extension| extension.to_str()) != Some("toml") {
        return false;
    }
    matches!(
        path.components().next(),
        Some(std::path::Component::Normal(first)) if first == "research"
    )
}

/// The PNG IHDR width and height (big-endian), or `None` when the bytes are not a PNG.
fn png_dimensions(bytes: &[u8]) -> Option<(u64, u64)> {
    if bytes.len() < 24 {
        return None;
    }
    if &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    if &bytes[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((u64::from(width), u64::from(height)))
}

fn section_ids(body: &str) -> Vec<String> {
    section_regex()
        .captures_iter(body)
        .filter_map(|caps| caps.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

/// The homepage checker's `repeated_section_ids`: section ids occurring more than once, sorted
/// and deduplicated.
fn repeated_section_ids(ids: &[String]) -> Vec<String> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for id in ids {
        *counts.entry(id.as_str()).or_default() += 1;
    }
    counts
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(id, _)| id.to_string())
        .collect()
}

/// The homepage checker's `questions_problems`: 3–5 `<dt>`/`<dd>` pairs, paired one-to-one,
/// each answer ≤60 visible words. Messages are the homepage's exact strings and order:
/// unpaired, count, then each long answer (1-based).
fn questions_problems(section: &str) -> Vec<String> {
    let asks = dt_regex().captures_iter(section).count();
    let answers: Vec<&str> = dd_regex()
        .captures_iter(section)
        .map(|caps| caps.get(1).map(|m| m.as_str()).unwrap_or(""))
        .collect();
    let mut out = Vec::new();
    if asks != answers.len() {
        out.push(format!(
            "the questions block has {asks} <dt> and {} <dd>; every question needs one answer",
            answers.len()
        ));
    }
    let n = answers.len();
    if !(3..=5).contains(&n) {
        out.push(format!(
            "the questions block has {n} pairs; §8 requires 3–5"
        ));
    }
    for (index, answer) in answers.iter().enumerate() {
        let words = visible_text(answer).split_whitespace().count();
        if words > 60 {
            out.push(format!(
                "questions answer {} is {words} words; the cap is 60",
                index + 1
            ));
        }
    }
    out
}

/// The citations that appear inside `<span class="cite">…</span>`, as source ids.
fn cited_sources(body: &str, sources: &BTreeSet<String>) -> BTreeSet<String> {
    let mut cited = BTreeSet::new();
    if sources.is_empty() {
        return cited;
    }
    let cite = cite_regex(sources);
    let span = span_regex();
    for caps in span.captures_iter(body) {
        let inner = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let wrapped = format!("({inner})");
        if let Some(found) = cite.captures(&wrapped) {
            let anchored = found.get(0).is_some_and(|m| m.start() == 0);
            if anchored && let Some(id) = found.get(1) {
                cited.insert(id.as_str().to_string());
            }
        }
    }
    cited
}

/// A citation of a known source that is *not* inside a `<span class="cite">`.
fn loose_citation(body: &str, sources: &BTreeSet<String>) -> Option<String> {
    if sources.is_empty() {
        return None;
    }
    let stripped = span_regex().replace_all(body, "");
    cite_regex(sources)
        .captures(&stripped)
        .and_then(|caps| caps.get(1).map(|m| m.as_str().to_string()))
}

fn authored_furniture(body: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    if json_ld_regex().is_match(body) {
        found.push("a JSON-LD node");
    }
    if byline_regex().is_match(body) {
        found.push("a byline");
    }
    if related_regex().is_match(body) {
        found.push("a related block");
    }
    if body.to_ascii_lowercase().contains("feed.xml") {
        found.push("feed markup");
    }
    found
}

/// The homepage checker's `citation_re`: a citation names a registered source and a locator a
/// reader can resolve — `ch./§/pt./p./pp.` followed by a number or roman numeral, a `§` named
/// section heading, or a captured-page URL. A bare marker prefix (`ch. `, `§ .`) is not a
/// locator.
pub(crate) fn cite_regex(sources: &BTreeSet<String>) -> Regex {
    let alternatives: Vec<String> = sources.iter().map(|id| regex::escape(id)).collect();
    let pattern = format!(
        r"\(({}),\s*(?:ch\.\s*[0-9IVXLC]+|§\s*[0-9IVXLC][0-9IVXLC.]*|pt\.\s*[0-9IVXLC]+|p{{1,2}}\.\s*\d+|§\s*[^\W\d_][^)]{{2,}}|https?://[^\s)]+)",
        alternatives.join("|")
    );
    Regex::new(&pattern).expect("cite regex")
}

// ── §11 styling and accessibility ────────────────────────────────────────────────────────

/// Every class token declared in a `class="…"` attribute anywhere in the body.
fn class_names(body: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for caps in class_attr_regex().captures_iter(body) {
        if let Some(value) = caps.get(1) {
            for token in value.as_str().split_whitespace() {
                names.insert(token.to_string());
            }
        }
    }
    names
}

fn has_class(body: &str, class: &str) -> bool {
    class_names(body).contains(class)
}

/// The shell and classes the article must reuse; a per-article layout is not allowed.
fn missing_article_classes(body: &str, cites: bool) -> Vec<&'static str> {
    let names = class_names(body);
    let mut missing = Vec::new();
    if !main_shell_regex().is_match(body) {
        missing.push("main#main");
    }
    for class in ["hero", "wrap", "hero-inner", "measure", "lede"] {
        if !names.contains(class) {
            missing.push(class);
        }
    }
    if cites && !names.contains("cite") {
        missing.push("cite");
    }
    missing
}

/// The first heading-level jump that skips a level (e.g. h1 straight to h3).
fn skipped_heading(body: &str) -> Option<(u32, u32)> {
    let levels: Vec<u32> = heading_regex()
        .captures_iter(body)
        .filter_map(|caps| caps.get(1).and_then(|m| m.as_str().parse().ok()))
        .collect();
    let mut previous: Option<u32> = None;
    for level in levels {
        if let Some(prior) = previous
            && level > prior + 1
        {
            return Some((prior, level));
        }
        previous = Some(level);
    }
    None
}

fn images_without_alt(body: &str) -> usize {
    img_tag_regex()
        .find_iter(body)
        .filter(|image| !img_alt_regex().is_match(image.as_str()))
        .count()
}

fn table_accessibility_gap(body: &str) -> Option<String> {
    if !has_class(body, "kn-table") {
        return None;
    }
    if !caption_regex().is_match(body) {
        return Some("a .kn-table has no <caption>".to_string());
    }
    if body.to_ascii_lowercase().contains("<th") && !th_scope_regex().is_match(body) {
        return Some("a .kn-table header cell lacks th scope".to_string());
    }
    None
}

fn figure_caption_gap(body: &str) -> Option<String> {
    if has_class(body, "fig") && !figcaption_regex().is_match(body) {
        return Some("a .fig figure has no <figcaption>".to_string());
    }
    None
}

/// A declared inline text/background pair below WCAG AA. Only pairs the article bundle itself
/// declares are computable here; the site-wide pair lives in `/site.css` (B07's gate).
fn low_contrast_pair(body: &str) -> Option<(String, String, f64)> {
    let color = Regex::new(r"(?i)(?:^|;)\s*color\s*:\s*(#[0-9a-fA-F]{3,6})").ok()?;
    let background =
        Regex::new(r"(?i)(?:^|;)\s*background(?:-color)?\s*:\s*(#[0-9a-fA-F]{3,6})").ok()?;
    for caps in style_attr_regex().captures_iter(body) {
        let declarations = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let (foreground, backdrop) = match (
            color.captures(declarations),
            background.captures(declarations),
        ) {
            (Some(foreground), Some(backdrop)) => (foreground, backdrop),
            _ => continue,
        };
        let foreground = foreground.get(1)?.as_str().to_string();
        let backdrop = backdrop.get(1)?.as_str().to_string();
        if let Some(ratio) = contrast_ratio(&foreground, &backdrop)
            && ratio < 4.5
        {
            return Some((foreground, backdrop, ratio));
        }
    }
    None
}

/// The WCAG 2.x contrast ratio between two `#rgb`/`#rrggbb` colours, or `None` if either is not
/// a hex colour. AA for normal text is at least 4.5:1.
pub fn contrast_ratio(foreground: &str, background: &str) -> Option<f64> {
    let foreground = relative_luminance(foreground)?;
    let background = relative_luminance(background)?;
    let (high, low) = if foreground > background {
        (foreground, background)
    } else {
        (background, foreground)
    };
    Some((high + 0.05) / (low + 0.05))
}

fn relative_luminance(hex: &str) -> Option<f64> {
    let (red, green, blue) = hex_rgb(hex)?;
    Some(0.2126 * channel(red) + 0.7152 * channel(green) + 0.0722 * channel(blue))
}

fn hex_rgb(hex: &str) -> Option<(f64, f64, f64)> {
    let digits = hex.strip_prefix('#')?;
    let expanded = match digits.len() {
        3 => digits
            .chars()
            .flat_map(|character| std::iter::repeat_n(character, 2))
            .collect::<String>(),
        6 => digits.to_string(),
        _ => return None,
    };
    let red = u8::from_str_radix(&expanded[0..2], 16).ok()? as f64 / 255.0;
    let green = u8::from_str_radix(&expanded[2..4], 16).ok()? as f64 / 255.0;
    let blue = u8::from_str_radix(&expanded[4..6], 16).ok()? as f64 / 255.0;
    Some((red, green, blue))
}

fn channel(linear: f64) -> f64 {
    if linear <= 0.03928 {
        linear / 12.92
    } else {
        ((linear + 0.055) / 1.055).powf(2.4)
    }
}

macro_rules! regex {
    ($fn_name:ident, $pattern:literal, $label:literal) => {
        fn $fn_name() -> &'static Regex {
            static RE: OnceLock<Regex> = OnceLock::new();
            RE.get_or_init(|| Regex::new($pattern).expect($label))
        }
    };
}

regex!(
    desc_regex,
    r#"name="description"\s+content="([^"]*)""#,
    "desc regex"
);
regex!(
    script_style_regex,
    r"(?s)<script\b.*?</script>|<style\b.*?</style>",
    "script/style regex"
);
regex!(tag_regex, r"<[^>]+>", "tag regex");
regex!(ws_regex, r"\s+", "whitespace regex");
regex!(
    space_before_punctuation_regex,
    r" ([.,;:!?])",
    "space-before-punctuation regex"
);
regex!(
    lede_regex,
    r#"(?s)<p class="lede[^"]*"[^>]*>(.*?)</p>"#,
    "lede regex"
);
regex!(sentence_regex, r"[.!?](?:\s|$)", "sentence regex");
regex!(hashtag_regex, r"#\w+", "hashtag regex");
regex!(kebab_regex, r"^[a-z0-9]+(?:-[a-z0-9]+)*$", "kebab regex");
regex!(
    section_regex,
    r#"<section[^>]*\bid="([a-z0-9-]+)""#,
    "section regex"
);
regex!(
    questions_section_regex,
    r#"(?s)<section\b[^>]*\bid="questions"[^>]*>.*?</section>"#,
    "questions section regex"
);
regex!(dt_regex, r"(?s)<dt\b[^>]*>(.*?)</dt>", "dt regex");
regex!(dd_regex, r"(?s)<dd\b[^>]*>(.*?)</dd>", "dd regex");
regex!(
    span_regex,
    r#"(?s)<span class="cite">\((.*?)\)</span>"#,
    "cite span regex"
);
regex!(
    json_ld_regex,
    r#"(?i)<script[^>]*type\s*=\s*"application/ld\+json""#,
    "json-ld regex"
);
regex!(
    byline_regex,
    r#"(?i)class\s*=\s*"[^"]*\bbyline\b[^"]*""#,
    "byline regex"
);
regex!(
    related_regex,
    r#"(?i)(class\s*=\s*"[^"]*\brelated\b[^"]*"|id\s*=\s*"related")"#,
    "related regex"
);
regex!(
    class_attr_regex,
    r#"class\s*=\s*"([^"]*)""#,
    "class attribute regex"
);
regex!(
    main_shell_regex,
    r#"<main[^>]*\bid="main""#,
    "main shell regex"
);
regex!(heading_regex, r"<h([1-6])\b", "heading regex");
regex!(h2_regex, r"(?s)<h2\b[^>]*>(.*?)</h2>", "h2 regex");
regex!(
    heading_punctuation_regex,
    r"[\s.?!]+",
    "heading punctuation regex"
);
regex!(img_tag_regex, r"<img\b[^>]*>", "img tag regex");
regex!(img_alt_regex, r#"\balt\s*="#, "img alt regex");
regex!(caption_regex, r"(?i)<caption\b", "caption regex");
regex!(
    th_scope_regex,
    r#"(?i)<th\b[^>]*\bscope\s*="#,
    "th scope regex"
);
regex!(figcaption_regex, r"(?i)<figcaption\b", "figcaption regex");
regex!(
    style_attr_regex,
    r#"style\s*=\s*"([^"]*)""#,
    "style attribute regex"
);

// ── B06 (#1718): the pinned-parity checker, shared by `blog.check` ──────────────────────────
//
// B09's `check_article` above is the richer contract run (`blog.contract_check`): it groups by
// rule, adds the §11 accessibility and furniture rules, and produces the `contract-evidence.json`
// document. B06's `blog.check` must instead be *behaviourally equal* to the pinned
// `scripts/blog_check.py:check_article` (B06.7), which emits one finding per offending value with
// the Python's exact messages. That behavioural subset lives here — one implementation of every
// mechanical rule id — so `crates/blog/src/check.rs` is a thin B06 layer that adds only the
// B06-specific rows on top (the dossier ledger, the transfer-non-empty L0 row, the first-40-words
// extraction). This is the "extend the contract API where per-value parity needs it" the plan asks
// for: the grouped `check_article` is unchanged, and `check_pinned` shares its helpers.

/// The mechanical result `blog.check` consumes from [`check_pinned`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PinnedCheck {
    /// The per-value findings, in the pinned checker's emission order.
    pub findings: Vec<Finding>,
    /// The visible word count.
    pub words: u64,
    /// The `<section id=…>` ids, in document order.
    pub sections: Vec<String>,
    /// The seven beats present, in taxonomy order.
    pub beats_present: Vec<String>,
    /// The first 40 visible words (row 12's L0 extraction).
    pub first_40_words: String,
    /// The `claim:` field, verbatim.
    pub claim: String,
    /// The body after the manifest (for the B06-specific rows).
    pub body: String,
    /// The declared `sources:` set (for the dossier ledger).
    pub declared_sources: Vec<String>,
    /// True for a `generated:` build-time page (not checked as an article).
    pub generated: bool,
}

/// Run the pinned-parity mechanical checker over one article.
///
/// Behaviourally equal to `scripts/blog_check.py:check_article` on the same bytes and vocabulary,
/// with one sanctioned spec refinement: an out-of-order beat names the offending beat (no
/// differential-corpus fixture is out of order).
pub fn check_pinned(
    slug: &str,
    source: &str,
    og_cards: &BTreeSet<String>,
    dossier_present: bool,
    vocabulary: &Vocabulary,
) -> PinnedCheck {
    let mut findings: Vec<Finding> = Vec::new();
    let mut out = PinnedCheck {
        findings: Vec::new(),
        words: 0,
        sections: Vec::new(),
        beats_present: Vec::new(),
        first_40_words: String::new(),
        claim: String::new(),
        body: String::new(),
        declared_sources: Vec::new(),
        generated: false,
    };
    let bad = |findings: &mut Vec<Finding>, rule: &str, message: String| {
        findings.push(Finding {
            rule: rule.to_string(),
            level: Severity::Error,
            slug: slug.to_string(),
            message,
        });
    };
    let warn = |findings: &mut Vec<Finding>, rule: &str, message: String| {
        findings.push(Finding {
            rule: rule.to_string(),
            level: Severity::Warn,
            slug: slug.to_string(),
            message,
        });
    };

    let Some(parsed) = parse_manifest(source) else {
        bad(
            &mut findings,
            rules::MANIFEST_MISSING_BLOCK,
            "no <!--build ... --> manifest at the top of the file".to_string(),
        );
        out.findings = findings;
        return out;
    };
    if parsed.fields.contains_key(crate::manifest::GENERATED_KEY) {
        out.generated = true;
        out.findings = findings;
        return out;
    }
    if slug.starts_with("fixture-") {
        bad(
            &mut findings,
            rules::FIXTURE_IN_PUBLISHED_DIR,
            format!(
                "{slug}.html is in blog/, the published directory — fixtures belong under \
                 docs/blog/fixtures/"
            ),
        );
        out.findings = findings;
        return out;
    }

    let body = parsed.body.as_str();
    out.body = parsed.body.clone();
    let fields = &parsed.fields;
    let get = |key: &str| fields.get(key).map(String::as_str).unwrap_or("");

    // -- manifest key sets (missing then unknown) ---------------------------
    {
        let known = crate::manifest::known_keys();
        let required = crate::manifest::required_keys();
        let present: BTreeSet<&str> = fields.keys().map(String::as_str).collect();
        let missing: Vec<String> = required
            .iter()
            .copied()
            .filter(|key| !present.contains(*key))
            .map(str::to_string)
            .collect();
        if !missing.is_empty() {
            bad(
                &mut findings,
                rules::MANIFEST_MISSING_KEY,
                format!("manifest is missing: {}", missing.join(", ")),
            );
        }
        let unknown: Vec<String> = fields
            .keys()
            .filter(|key| !known.contains(key.as_str()))
            .cloned()
            .collect();
        if !unknown.is_empty() {
            bad(
                &mut findings,
                rules::MANIFEST_UNKNOWN_KEY,
                format!(
                    "manifest has keys the pipeline does not know: {}",
                    unknown.join(", ")
                ),
            );
        }
    }

    // -- slug ---------------------------------------------------------------
    if !is_kebab(slug) {
        bad(
            &mut findings,
            rules::SLUG_KEBAB,
            "slug is not kebab-case".to_string(),
        );
    }
    let slug_words = slug.split('-').count();
    if slug_words > 6 {
        bad(
            &mut findings,
            rules::SLUG_WORDS,
            format!("slug is {slug_words} words; the cap is 6"),
        );
    }
    if vocabulary.i18n_basenames.contains(&format!("{slug}.html")) {
        bad(
            &mut findings,
            rules::SLUG_I18N_COLLISION,
            format!(
                "'{slug}.html' is in I18N_PAGES — an EN-only blog basename must not collide with it"
            ),
        );
    }

    // -- title / desc -------------------------------------------------------
    let title = get("title");
    if !(10..=60).contains(&char_len(title)) {
        bad(
            &mut findings,
            rules::TITLE_RANGE,
            format!("title is {} chars; expected 10–60", char_len(title)),
        );
    }
    if title.contains(": ") {
        bad(
            &mut findings,
            rules::TITLE_COLON_SUFFIX,
            "title has a colon-suffix ('Name: explainer'); the title is a claim, not a label"
                .to_string(),
        );
    }
    let desc_tag = get("desc");
    match desc_regex().captures(desc_tag) {
        None => bad(
            &mut findings,
            rules::DESC_TAG,
            r#"desc must be a full <meta name="description" content="…"> tag"#.to_string(),
        ),
        Some(caps) => {
            let content = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            if !(110..=160).contains(&char_len(content)) {
                bad(
                    &mut findings,
                    rules::DESC_RANGE,
                    format!(
                        "description is {} chars; expected 110–160",
                        char_len(content)
                    ),
                );
            }
        }
    }

    // -- claim --------------------------------------------------------------
    let claim = get("claim");
    out.claim = claim.to_string();
    if claim.is_empty() {
        bad(
            &mut findings,
            rules::CLAIM_EMPTY,
            "claim is empty".to_string(),
        );
    } else {
        if char_len(claim) > 200 {
            bad(
                &mut findings,
                rules::CLAIM_LENGTH,
                format!("claim is {} chars; the cap is 200", char_len(claim)),
            );
        }
        if sentence_count(claim) != 1 {
            bad(
                &mut findings,
                rules::CLAIM_SENTENCES,
                "claim must be exactly one sentence".to_string(),
            );
        }
        if let Some((rule, message)) = claim_problem(claim, body) {
            bad(&mut findings, rule, message);
        }
    }

    // -- labels -------------------------------------------------------------
    let series = get("series");
    let band = match vocabulary.taxonomy.series.get(series) {
        Some([lo, hi]) => Some((*lo, *hi)),
        None => {
            bad(
                &mut findings,
                rules::VOCAB_UNKNOWN_SERIES,
                format!("series '{series}' is not in taxonomy.json"),
            );
            None
        }
    };

    let audiences = csv(get("audience"));
    if !(1..=2).contains(&audiences.len()) {
        bad(
            &mut findings,
            rules::AUDIENCE_COUNT,
            format!("{} audiences; expected 1 or 2", audiences.len()),
        );
    }
    for audience in &audiences {
        if !vocabulary.taxonomy.audience.contains(audience.as_str()) {
            bad(
                &mut findings,
                rules::VOCAB_UNKNOWN_AUDIENCE,
                format!("audience '{audience}' is not in taxonomy.json"),
            );
        }
    }

    let topics = csv(get("topics"));
    if !(2..=5).contains(&topics.len()) {
        bad(
            &mut findings,
            rules::TOPICS_COUNT,
            format!("{} topics; expected 2–5", topics.len()),
        );
    }
    for topic in &topics {
        if !vocabulary.taxonomy.topics.contains(topic.as_str()) {
            bad(
                &mut findings,
                rules::VOCAB_UNKNOWN_TOPIC,
                format!("topic '{topic}' is not in taxonomy.json"),
            );
        }
    }

    let evidence_field = get("evidence");
    if !vocabulary.taxonomy.evidence.contains(evidence_field) {
        bad(
            &mut findings,
            rules::VOCAB_UNKNOWN_EVIDENCE,
            format!(
                "evidence '{evidence_field}' is not one of {}",
                py_list(&vocabulary.taxonomy.evidence)
            ),
        );
    }

    // -- roles --------------------------------------------------------------
    let mut primaries = 0usize;
    for (id, relevance) in pairs(get("roles")) {
        if !vocabulary.roles.contains(id.as_str()) {
            bad(
                &mut findings,
                rules::VOCAB_UNKNOWN_ROLE,
                format!("role '{id}' is not in role-map.md"),
            );
        }
        if !vocabulary.taxonomy.relevance.contains(relevance.as_str()) {
            bad(
                &mut findings,
                rules::VOCAB_UNKNOWN_RELEVANCE,
                format!(
                    "role '{id}' has relevance '{relevance}', not one of {}",
                    py_list(&vocabulary.taxonomy.relevance)
                ),
            );
        }
        if relevance == "primary" {
            primaries += 1;
        }
    }
    if primaries > 3 {
        bad(
            &mut findings,
            rules::ROLES_TOO_MANY_PRIMARY,
            format!(
                "{primaries} primary roles; the cap is 3 (a piece that helps everyone helps no one)"
            ),
        );
    }

    // -- research questions -------------------------------------------------
    for (id, stance) in pairs(get("rqs")) {
        if !vocabulary.rqs.contains_key(id.as_str()) {
            bad(
                &mut findings,
                rules::VOCAB_UNKNOWN_RQ,
                format!("research question '{id}' is not in research-questions.md"),
            );
        }
        if !vocabulary.taxonomy.stance.contains(stance.as_str()) {
            bad(
                &mut findings,
                rules::VOCAB_UNKNOWN_STANCE,
                format!(
                    "{id} has stance '{stance}', not one of {}",
                    py_list(&vocabulary.taxonomy.stance)
                ),
            );
        }
    }

    // -- sources: declared == cited ----------------------------------------
    let declared: BTreeSet<String> = csv(get("sources"))
        .into_iter()
        .filter(|source| source.as_str() != "none" && !source.is_empty())
        .collect();
    out.declared_sources = declared.iter().cloned().collect();
    for source in &declared {
        if !vocabulary.sources.contains(source.as_str()) {
            bad(
                &mut findings,
                rules::SOURCES_UNKNOWN,
                format!("source '{source}' is not in sources.toml"),
            );
        }
    }
    let cited = cited_sources(body, &vocabulary.sources);
    if let Some(loose) = loose_citation(body, &vocabulary.sources) {
        bad(
            &mut findings,
            rules::SOURCES_CITATION_OUTSIDE_SPAN,
            format!("a citation for '{loose}' is not inside <span class=\"cite\">…</span>"),
        );
    }
    for source in cited.difference(&declared) {
        bad(
            &mut findings,
            rules::SOURCES_CITED_NOT_DECLARED,
            format!("cites '{source}' but does not list it in sources:"),
        );
    }
    for source in declared.difference(&cited) {
        bad(
            &mut findings,
            rules::SOURCES_DECLARED_NOT_CITED,
            format!(
                "lists '{source}' in sources: but never cites it (a book list is not a citation)"
            ),
        );
    }
    if series == "origins" && declared.is_empty() {
        bad(
            &mut findings,
            rules::SOURCES_ORIGINS_EMPTY,
            "an origins article must cite at least one source".to_string(),
        );
    }

    // -- dates --------------------------------------------------------------
    let published = parse_date(get("published"));
    let updated = parse_date(get("updated"));
    match (published, updated) {
        (Some(published), Some(updated)) => {
            if updated < published {
                bad(
                    &mut findings,
                    rules::DATE_ORDER,
                    "updated is earlier than published".to_string(),
                );
            }
        }
        (Some(_), None) => bad(
            &mut findings,
            rules::DATE_FORMAT,
            format!(
                "published/updated must be YYYY-MM-DD (Invalid isoformat string: '{}')",
                get("updated")
            ),
        ),
        (None, _) => bad(
            &mut findings,
            rules::DATE_FORMAT,
            format!(
                "published/updated must be YYYY-MM-DD (Invalid isoformat string: '{}')",
                get("published")
            ),
        ),
    }

    // -- research dossier: exemption / required / path / existence (ledger is B06's) --
    let dossier_rel = get("research").trim();
    let exempt = get("research-exempt").trim();
    if !exempt.is_empty() && !crate::manifest::is_exempt_dossier(slug) {
        bad(
            &mut findings,
            rules::RESEARCH_EXEMPT,
            format!(
                "research-exempt is not available for '{slug}' — the exemption list is a \
                 reviewed constant in scripts/blog_check.py, not a manifest field"
            ),
        );
    }
    if dossier_rel.is_empty() && exempt.is_empty() {
        bad(
            &mut findings,
            rules::RESEARCH_REQUIRED,
            format!(
                "no research: dossier — every article names its evidence file \
                 (docs/blog/research/{slug}.toml; see scripts/research.py)"
            ),
        );
    }
    if !dossier_rel.is_empty() {
        if !valid_research_path(dossier_rel) {
            bad(
                &mut findings,
                rules::RESEARCH_PATH,
                format!(
                    "research: '{dossier_rel}' must be a relative path under docs/blog/research/*.toml"
                ),
            );
        } else if !dossier_present {
            bad(
                &mut findings,
                rules::RESEARCH_MISSING,
                format!("research: '{dossier_rel}' does not exist"),
            );
        }
    }

    // -- scripts ------------------------------------------------------------
    for entry in csv(get("scripts")) {
        if !entry.ends_with(".js") || entry.contains('/') {
            bad(
                &mut findings,
                rules::SCRIPTS_BASENAME,
                format!(
                    "scripts: '{entry}' must be a bare file name ending in .js (e.g. blog-filter.js)"
                ),
            );
        }
    }

    // -- sharing ------------------------------------------------------------
    let share = get("share-text");
    if char_len(share) > 200 {
        bad(
            &mut findings,
            rules::SHARE_LENGTH,
            format!("share-text is {} chars; the cap is 200", char_len(share)),
        );
    }
    if count_hashtags(share) > 2 {
        bad(
            &mut findings,
            rules::SHARE_HASHTAGS,
            "share-text carries more than 2 hashtags".to_string(),
        );
    }
    if share.split_whitespace().count() < 8 {
        warn(
            &mut findings,
            rules::SHARE_SHORT,
            "share-text is very short — check it still says something on its own".to_string(),
        );
    }

    // -- the social card (existence only, as the Python) --------------------
    let og = get("og-slug");
    let expected_og = format!("blog-{slug}");
    if og != expected_og {
        bad(
            &mut findings,
            rules::OG_SLUG_MISMATCH,
            format!("og-slug is '{og}'; it must be '{expected_og}'"),
        );
    } else if !og_cards.iter().any(|card| card == og)
        && !og_cards.iter().any(|card| card == &format!("{og}.png"))
    {
        bad(
            &mut findings,
            rules::OG_MISSING,
            format!(
                "no card at assets/og/{og}.png (python3 scripts/og_cards.py --slug {og}, then commit)"
            ),
        );
    }

    // -- the seven beats ----------------------------------------------------
    let ids = section_ids(body);
    let repeated = repeated_section_ids(&ids);
    if !repeated.is_empty() {
        bad(
            &mut findings,
            rules::SECTION_REPEATED_ID,
            format!(
                "section id(s) appear more than once: {}",
                repeated.join(", ")
            ),
        );
    }
    let order = &vocabulary.taxonomy.beats;
    let present: Vec<String> = order
        .iter()
        .filter(|beat| ids.contains(beat))
        .cloned()
        .collect();
    out.sections = ids.clone();
    out.beats_present = present.clone();
    if present.as_slice() != order.as_slice() {
        let missing: Vec<&str> = order
            .iter()
            .filter(|beat| !ids.contains(beat))
            .map(String::as_str)
            .collect();
        bad(
            &mut findings,
            rules::BEATS_MISSING,
            format!("missing argument beats: {}", missing.join(", ")),
        );
    } else {
        let positions: Vec<usize> = order
            .iter()
            .map(|beat| ids.iter().position(|id| id == beat).unwrap_or(usize::MAX))
            .collect();
        if let Some(beat) = first_out_of_order(order, &positions) {
            bad(
                &mut findings,
                rules::BEATS_ORDER,
                format!("the seven beats are out of order: {beat} appears before an earlier beat"),
            );
        }
    }
    if !ids.iter().any(|id| id == "questions") {
        bad(
            &mut findings,
            rules::QUESTIONS_MISSING,
            "no closing 'questions' section (the retrieval Q&A block)".to_string(),
        );
    } else {
        let block = questions_section_regex()
            .find(body)
            .map(|matched| matched.as_str())
            .unwrap_or("");
        for problem in questions_problems(block) {
            bad(&mut findings, rules::QUESTIONS_SHAPE, problem);
        }
    }

    // -- headings are questions (§8.1) --------------------------------------
    for problem in heading_label_problems(body, &vocabulary.taxonomy.beat_labels) {
        bad(&mut findings, rules::A11Y_HEADING_LABEL, problem);
    }

    // -- length -------------------------------------------------------------
    let visible = visible_text(body);
    out.words = visible.split_whitespace().count() as u64;
    out.first_40_words = visible
        .split_whitespace()
        .take(40)
        .collect::<Vec<_>>()
        .join(" ");
    if let Some((lo, hi)) = band
        && !(lo..=hi).contains(&out.words)
    {
        let label = if series.is_empty() {
            "this series"
        } else {
            series
        };
        bad(
            &mut findings,
            rules::WORDS_RANGE,
            format!("{} words; {label} expects {lo}–{hi}", out.words),
        );
    }

    out.findings = findings;
    out
}

/// Python's `sorted(list)` repr: `['a', 'b', 'c']`.
fn py_list(values: &BTreeSet<String>) -> String {
    let inner = values
        .iter()
        .map(|value| format!("'{value}'"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{inner}]")
}

/// The first beat that appears after a beat it should precede, if any.
fn first_out_of_order(order: &[String], positions: &[usize]) -> Option<String> {
    for (beats, pairs) in order.windows(2).zip(positions.windows(2)) {
        if pairs[0] > pairs[1] {
            return Some(beats[1].clone());
        }
    }
    None
}
