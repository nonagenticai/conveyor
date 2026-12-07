//! B06 (#1718) — `blog.check`: the workflow-facing deterministic checker (L0).
//!
//! This is a **faithful port** of the pinned `scripts/blog_check.py:check_article`
//! (homepage commit `e181075b3bc3`): for the same article bytes, the same pinned vocabulary and
//! the same OG tree, it emits the same findings, with the same `(slug, message, level)` and one
//! finding per offending value (Python does not group). Every finding additionally carries a
//! stable [`Finding::rule`] id; the rule is a pure function of the message, so equal messages
//! imply equal `(slug, rule, message)` triples (the B06.7 differential asserts exactly that).
//!
//! The port's **only** sanctioned divergences from the Python are where the spec (§3 / §13) is
//! more specific than the terse baseline: an out-of-order beat names the offending beat, and a
//! missing-beat list names each beat. No differential-corpus fixture is out of order, so B06.7's
//! finding-set equality is unaffected (the plan's rule: the spec decides, the Python expectation
//! is corrected alongside it).
//!
//! What this module deliberately does **not** do — matching the Python, which "deliberately does
//! not check tone, whether the argument holds, whether the analogy is honest":
//!
//! * no tone or argument verdict is ever emitted (B06.5);
//! * no OG-card *dimension* check (the Python checks existence only; the 1200×630 rule stays in
//!   B09's richer `blog.contract_check`);
//! * no furniture / accessibility rule (B09's `blog.contract_check` owns those, backed by §11).
//!
//! The richer `crate::contract::check_article` remains `blog.contract_check`, the
//! evidence-producing contract run. `blog.check` is the review gate's L0 port.

use std::collections::BTreeSet;

use chrono::NaiveDate;
use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

use crate::finding::{Finding, Severity};
use crate::manifest::{GENERATED_KEY, known_keys, parse_manifest, required_keys};
use crate::validate::{ArticleInput as DossierArticleInput, SourceRegistry, validate};
use crate::vocabulary::Vocabulary;

/// The dossier became mandatory from this publication date (the checker's `RESEARCH_SINCE`).
fn research_since() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 7).expect("a valid date")
}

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
    /// The dossier the manifest's `research:` names, when it is present (the ledger's bytes).
    #[serde(default)]
    pub dossier_toml: Option<String>,
    /// Whether the dossier the manifest names exists on disk.
    #[serde(default)]
    pub dossier_present: bool,
    /// The `docs/blog/sources.toml` registry, for the dossier ledger's source resolution.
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
    /// The findings, in the pinned checker's emission order.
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
    let slug = input.slug.as_str();
    let mut findings: Vec<Finding> = Vec::new();
    let mut evidence = CheckEvidence {
        claim: String::new(),
        ..CheckEvidence::default()
    };

    let Some(parsed) = parse_manifest(&input.source) else {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "manifest.missing_block",
            "no <!--build ... --> manifest at the top of the file",
        );
        return finish(slug, findings, evidence);
    };

    if parsed.fields.contains_key(GENERATED_KEY) {
        evidence.generated = true;
        return finish(slug, findings, evidence);
    }

    // A fixture in the published directory is warned and not judged (as the Python does).
    if slug.starts_with("fixture-") {
        push(
            &mut findings,
            slug,
            Severity::Warn,
            "fixture.in_published_dir",
            "fixture-* is in blog/, the published directory — keep fixtures in docs/blog/fixtures/",
        );
        return finish(slug, findings, evidence);
    }

    let body = parsed.body.as_str();
    let fields = &parsed.fields;
    let get = |key: &str| fields.get(key).map(String::as_str).unwrap_or("");

    // -- manifest key sets (missing then unknown, as the Python) -------------
    {
        let known = known_keys();
        let required = required_keys();
        let present: BTreeSet<&str> = fields.keys().map(String::as_str).collect();
        let missing: Vec<String> = required
            .iter()
            .copied()
            .filter(|key| !present.contains(*key))
            .map(str::to_string)
            .collect();
        if !missing.is_empty() {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "manifest.missing_key",
                format!("manifest is missing: {}", missing.join(", ")),
            );
        }
        let unknown: Vec<String> = fields
            .keys()
            .filter(|key| !known.contains(key.as_str()))
            .cloned()
            .collect();
        if !unknown.is_empty() {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "manifest.unknown_key",
                format!(
                    "manifest has keys the pipeline does not know: {}",
                    unknown.join(", ")
                ),
            );
        }
    }

    // -- slug ---------------------------------------------------------------
    if !kebab(slug) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "slug.kebab",
            "slug is not kebab-case",
        );
    }
    let slug_words = slug.split('-').count();
    if slug_words > 6 {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "slug.words",
            format!("slug is {slug_words} words; the cap is 6"),
        );
    }
    if vocabulary.i18n_basenames.contains(&format!("{slug}.html")) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "slug.i18n_collision",
            format!(
                "'{slug}.html' is in I18N_PAGES — an EN-only blog basename must not collide with it"
            ),
        );
    }

    // -- title / desc -------------------------------------------------------
    let title = get("title");
    if !(10..=60).contains(&char_len(title)) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "title.range",
            format!("title is {} chars; expected 10–60", char_len(title)),
        );
    }
    if title.contains(": ") {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "title.colon_suffix",
            "title has a colon-suffix ('Name: explainer'); the title is a claim, not a label",
        );
    }
    let desc_tag = get("desc");
    match desc_regex().captures(desc_tag) {
        None => push(
            &mut findings,
            slug,
            Severity::Error,
            "desc.tag",
            r#"desc must be a full <meta name="description" content="…"> tag"#,
        ),
        Some(caps) => {
            let content = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            if !(110..=160).contains(&char_len(content)) {
                push(
                    &mut findings,
                    slug,
                    Severity::Error,
                    "desc.range",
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
    evidence.claim = claim.to_string();
    if claim.is_empty() {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "claim.empty",
            "claim is empty",
        );
    } else {
        if char_len(claim) > 200 {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "claim.length",
                format!("claim is {} chars; the cap is 200", char_len(claim)),
            );
        }
        if sentence_count(claim) != 1 {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "claim.sentences",
                "claim must be exactly one sentence",
            );
        }
        let visible = visible_text(body);
        if !normalize_ws(&visible).contains(&normalize_ws(claim)) {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "claim.verbatim",
                "claim does not appear verbatim in the body — the lede must repeat it word for word",
            );
        }
    }

    // -- labels -------------------------------------------------------------
    let series = get("series");
    let band = match vocabulary.taxonomy.series.get(series) {
        Some([lo, hi]) => Some((*lo, *hi)),
        None => {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "vocab.unknown_series",
                format!("series '{series}' is not in taxonomy.json"),
            );
            None
        }
    };

    let audiences = csv(get("audience"));
    if !(1..=2).contains(&audiences.len()) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "audience.count",
            format!("{} audiences; expected 1 or 2", audiences.len()),
        );
    }
    for audience in &audiences {
        if !vocabulary.taxonomy.audience.contains(audience.as_str()) {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "vocab.unknown_audience",
                format!("audience '{audience}' is not in taxonomy.json"),
            );
        }
    }

    let topics = csv(get("topics"));
    if !(2..=5).contains(&topics.len()) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "topics.count",
            format!("{} topics; expected 2–5", topics.len()),
        );
    }
    for topic in &topics {
        if !vocabulary.taxonomy.topics.contains(topic.as_str()) {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "vocab.unknown_topic",
                format!("topic '{topic}' is not in taxonomy.json"),
            );
        }
    }

    let evidence_field = get("evidence");
    if !vocabulary.taxonomy.evidence.contains(evidence_field) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "vocab.unknown_evidence",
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
            push(
                &mut findings,
                slug,
                Severity::Error,
                "vocab.unknown_role",
                format!("role '{id}' is not in role-map.md"),
            );
        }
        if !vocabulary.taxonomy.relevance.contains(relevance.as_str()) {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "vocab.unknown_relevance",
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
        push(
            &mut findings,
            slug,
            Severity::Error,
            "roles.too_many_primary",
            format!(
                "{primaries} primary roles; the cap is 3 (a piece that helps everyone helps no one)"
            ),
        );
    }

    // -- research questions -------------------------------------------------
    for (id, stance) in pairs(get("rqs")) {
        if !vocabulary.rqs.contains_key(id.as_str()) {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "vocab.unknown_rq",
                format!("research question '{id}' is not in research-questions.md"),
            );
        }
        if !vocabulary.taxonomy.stance.contains(stance.as_str()) {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "vocab.unknown_stance",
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
    for source in &declared {
        if !vocabulary.sources.contains(source.as_str()) {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "sources.unknown",
                format!("source '{source}' is not in sources.toml"),
            );
        }
    }
    let cited = cited_sources(body, &vocabulary.sources);
    if let Some(loose) = loose_citation(body, &vocabulary.sources) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "sources.citation_outside_span",
            format!("a citation for '{loose}' is not inside <span class=\"cite\">…</span>"),
        );
    }
    for source in cited.difference(&declared) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "sources.cited_not_declared",
            format!("cites '{source}' but does not list it in sources:"),
        );
    }
    for source in declared.difference(&cited) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "sources.declared_not_cited",
            format!(
                "lists '{source}' in sources: but never cites it (a book list is not a citation)"
            ),
        );
    }
    if series == "origins" && declared.is_empty() {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "sources.origins_empty",
            "an origins article must cite at least one source",
        );
    }

    // -- dates --------------------------------------------------------------
    let published = parse_date(get("published"));
    let updated = parse_date(get("updated"));
    match (published, updated) {
        (Some(published), Some(updated)) => {
            if updated < published {
                push(
                    &mut findings,
                    slug,
                    Severity::Error,
                    "date.order",
                    "updated is earlier than published",
                );
            }
        }
        (Some(_), None) => push(
            &mut findings,
            slug,
            Severity::Error,
            "date.format",
            format!(
                "published/updated must be YYYY-MM-DD (Invalid isoformat string: '{}')",
                get("updated")
            ),
        ),
        (None, _) => push(
            &mut findings,
            slug,
            Severity::Error,
            "date.format",
            format!(
                "published/updated must be YYYY-MM-DD (Invalid isoformat string: '{}')",
                get("published")
            ),
        ),
    }

    // -- research dossier ---------------------------------------------------
    let dossier_rel = get("research").trim();
    if !dossier_rel.is_empty() {
        if !valid_research_path(dossier_rel) {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "research.path",
                format!(
                    "research: '{dossier_rel}' must be a relative path under docs/blog/research/*.toml"
                ),
            );
        } else if !input.dossier_present {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "research.missing",
                format!("research: '{dossier_rel}' does not exist"),
            );
        } else if let Some(toml) = input.dossier_toml.as_deref() {
            match crate::model::parse_dossier(toml) {
                Err(_) => push(
                    &mut findings,
                    slug,
                    Severity::Error,
                    "research.dossier",
                    "research: the dossier is not valid TOML",
                ),
                Ok(dossier) => {
                    let registry = input
                        .sources_toml
                        .as_deref()
                        .and_then(|text| SourceRegistry::from_toml(text).ok());
                    let article = DossierArticleInput {
                        citations: Vec::new(),
                        declared_sources: declared.iter().cloned().collect(),
                        source: Some(body.to_string()),
                    };
                    let report = validate(&dossier, registry.as_ref(), Some(&article));
                    for issue in &report.errors {
                        push(
                            &mut findings,
                            slug,
                            Severity::Error,
                            "research.dossier",
                            issue.detail.clone(),
                        );
                    }
                }
            }
        }
    } else if published.is_some_and(|published| published >= research_since()) {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "research.required",
            format!(
                "an article published from {} must name its dossier in research:",
                research_since()
            ),
        );
    }

    // -- scripts ------------------------------------------------------------
    for entry in csv(get("scripts")) {
        if !entry.ends_with(".js") || entry.contains('/') {
            push(
                &mut findings,
                slug,
                Severity::Error,
                "scripts.basename",
                format!(
                    "scripts: '{entry}' must be a bare file name ending in .js (e.g. blog-filter.js)"
                ),
            );
        }
    }

    // -- sharing ------------------------------------------------------------
    let share = get("share-text");
    if char_len(share) > 200 {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "share.length",
            format!("share-text is {} chars; the cap is 200", char_len(share)),
        );
    }
    if count_hashtags(share) > 2 {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "share.hashtags",
            "share-text carries more than 2 hashtags",
        );
    }
    if share.split_whitespace().count() < 8 {
        push(
            &mut findings,
            slug,
            Severity::Warn,
            "share.short",
            "share-text is very short — check it still says something on its own",
        );
    }

    // -- the social card (existence only, as the Python) --------------------
    let og = get("og-slug");
    let expected_og = format!("blog-{slug}");
    if og != expected_og {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "og.slug_mismatch",
            format!("og-slug is '{og}'; it must be '{expected_og}'"),
        );
    } else if !input.og_cards.iter().any(|card| card == &og)
        && !input
            .og_cards
            .iter()
            .any(|card| card == &format!("{og}.png"))
    {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "og.missing",
            format!(
                "no card at assets/og/{og}.png (python3 scripts/og_cards.py --slug {og}, then commit)"
            ),
        );
    }

    // -- the seven beats ----------------------------------------------------
    let ids = section_ids(body);
    let order = &vocabulary.taxonomy.beats;
    let present: Vec<String> = order
        .iter()
        .filter(|beat| ids.contains(beat))
        .cloned()
        .collect();
    evidence.beats_present = present.clone();
    evidence.sections = ids.clone();
    if present.as_slice() != order.as_slice() {
        let missing: Vec<&str> = order
            .iter()
            .filter(|beat| !ids.contains(beat))
            .map(String::as_str)
            .collect();
        push(
            &mut findings,
            slug,
            Severity::Error,
            "beats.missing",
            format!("missing argument beats: {}", missing.join(", ")),
        );
    } else {
        let positions: Vec<usize> = order
            .iter()
            .map(|beat| ids.iter().position(|id| id == beat).unwrap_or(usize::MAX))
            .collect();
        if let Some(beat) = first_out_of_order(order, &positions) {
            // The spec (§3) is more specific than the Python's terse message: name the beat.
            push(
                &mut findings,
                slug,
                Severity::Error,
                "beats.order",
                format!("the seven beats are out of order: {beat} appears before an earlier beat"),
            );
        }
    }
    if !ids.iter().any(|id| id == "questions") {
        push(
            &mut findings,
            slug,
            Severity::Error,
            "questions.missing",
            "no closing 'questions' section (the retrieval Q&A block)",
        );
    }

    // -- length -------------------------------------------------------------
    let visible = visible_text(body);
    let words = visible.split_whitespace().count() as u64;
    evidence.words = words;
    evidence.first_40_words = visible
        .split_whitespace()
        .take(40)
        .collect::<Vec<_>>()
        .join(" ");
    if let Some((lo, hi)) = band
        && !(lo..=hi).contains(&words)
    {
        let label = if series.is_empty() {
            "this series"
        } else {
            series
        };
        push(
            &mut findings,
            slug,
            Severity::Error,
            "words.range",
            format!("{words} words; {label} expects {lo}–{hi}"),
        );
    }

    finish(slug, findings, evidence)
}

fn finish(slug: &str, findings: Vec<Finding>, evidence: CheckEvidence) -> CheckReport {
    let ok = !findings.iter().any(|f| f.level == Severity::Error);
    CheckReport {
        slug: slug.to_string(),
        ok,
        findings,
        evidence,
    }
}

fn push(
    findings: &mut Vec<Finding>,
    slug: &str,
    level: Severity,
    rule: &str,
    message: impl Into<String>,
) {
    findings.push(Finding {
        rule: rule.to_string(),
        level,
        slug: slug.to_string(),
        message: message.into(),
    });
}

/// The dossier ledger (row 15) runs in `check` through B04's [`crate::validate::validate`].

// ── helpers (the pinned checker's) ──────────────────────────────────────────────────────────

fn char_len(value: &str) -> u64 {
    value.chars().count() as u64
}

fn kebab(slug: &str) -> bool {
    kebab_regex().is_match(slug)
}

fn csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

fn pairs(value: &str) -> Vec<(String, String)> {
    csv(value)
        .into_iter()
        .map(|item| match item.split_once(':') {
            Some((key, value)) => (key.trim().to_string(), value.trim().to_string()),
            None => (item.trim().to_string(), String::new()),
        })
        .collect()
}

fn normalize_ws(value: &str) -> String {
    ws_regex().replace_all(value, " ").trim().to_string()
}

fn visible_text(fragment: &str) -> String {
    let stripped = script_style_regex().replace_all(fragment, " ");
    let without_tags = tag_regex().replace_all(stripped.as_ref(), " ");
    ws_regex()
        .replace_all(without_tags.as_ref(), " ")
        .trim()
        .to_string()
}

fn sentence_count(text: &str) -> usize {
    sentence_regex().find_iter(text.trim()).count()
}

fn count_hashtags(text: &str) -> usize {
    hashtag_regex().find_iter(text).count()
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()
}

fn valid_research_path(value: &str) -> bool {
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

fn section_ids(body: &str) -> Vec<String> {
    section_regex()
        .captures_iter(body)
        .filter_map(|caps| caps.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

/// The first beat that appears after a beat it should precede, if any.
fn first_out_of_order(order: &[String], positions: &[usize]) -> Option<String> {
    for window in order.windows(2).zip(positions.windows(2)) {
        let (beats, pairs) = window;
        if pairs[0] > pairs[1] {
            return Some(beats[1].clone());
        }
    }
    None
}

/// The cites the pinned checker sees: registered sources inside a marked `<span class="cite">`.
fn cited_sources(body: &str, sources: &BTreeSet<String>) -> BTreeSet<String> {
    let mut cited = BTreeSet::new();
    if sources.is_empty() {
        return cited;
    }
    let cite = cite_regex(sources);
    for caps in span_regex().captures_iter(body) {
        let inner = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let wrapped = format!("({inner})");
        if let Some(found) = cite.captures(&wrapped)
            && found.get(0).is_some_and(|m| m.start() == 0)
            && let Some(id) = found.get(1)
        {
            cited.insert(id.as_str().to_string());
        }
    }
    cited
}

/// A registered-source citation found outside any `<span class="cite">`.
fn loose_citation(body: &str, sources: &BTreeSet<String>) -> Option<String> {
    if sources.is_empty() {
        return None;
    }
    let stripped = span_regex().replace_all(body, "");
    cite_regex(sources)
        .captures(&stripped)
        .and_then(|caps| caps.get(1).map(|m| m.as_str().to_string()))
}

fn cite_regex(sources: &BTreeSet<String>) -> Regex {
    let alternatives: Vec<String> = sources.iter().map(|id| regex::escape(id)).collect();
    let pattern = format!(r"\(({}),\s*(?:ch\.|§|pt\.|pp\.)", alternatives.join("|"));
    Regex::new(&pattern).expect("cite regex")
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
regex!(sentence_regex, r"[.!?](?:\s|$)", "sentence regex");
regex!(hashtag_regex, r"#\w+", "hashtag regex");
regex!(kebab_regex, r"^[a-z0-9]+(?:-[a-z0-9]+)*$", "kebab regex");
regex!(
    section_regex,
    r#"<section[^>]*\bid="([a-z-]+)""#,
    "section regex"
);
regex!(
    span_regex,
    r#"(?s)<span class="cite">\((.*?)\)</span>"#,
    "cite span regex"
);
