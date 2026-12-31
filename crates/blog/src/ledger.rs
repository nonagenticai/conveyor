//! Pure port of the homepage dossier ledger, `scripts/research.py:check_dossier`.
//!
//! Authority: homepage commit `22b1cc1a`, `scripts/research.py` blob
//! `7cad71f332ae85100bfdb38ec9dc4439ff719427` (`check_dossier` at :374, helpers :278-371). For a
//! dossier of valid TOML, every rule message this port emits matches the Python's `check_dossier`
//! for the same dossier and article within the capture-index boundary below. Malformed dossier
//! TOML is the one deliberate exception: this port
//! emits the Rust-local message `research: the dossier is not valid TOML` (mapped to
//! `research.dossier`), because Python's `tomllib` error text is not portable. The differential
//! oracle (`docs/blog/fixtures/differential/blog_check_article_oracle.py`) vendors the same rule
//! bodies; a disagreement on a fixture is a Rust defect.
//!
//! ## Rule-id mapping
//!
//! The B06 workflow branches on rule ids while the homepage ledger emits bare messages. The
//! categories map as:
//!
//! * a dossier source id absent from the registry → `sources.unknown`;
//! * a citation/declaration the dossier does not claim → `sources.cited_not_declared`
//!   (the article's `sources:` list without a dossier claim, and every citation-span coverage
//!   failure: unknown source, section/url/page/chapter not covered);
//! * every structural ledger rule (slug, claim text/locator/quote, secondary locator,
//!   paper corroboration, artefact fields, empty dossier) → `research.dossier`.
//!
//! The article's §13 row 5 artefact coverage and rq-stance rules are separate homepage helpers
//! (`check_artefacts_cover_body`, `rq_stance_mismatch`); their raw-dossier entry points live here
//! too so the ledger never has to parse the strict `Dossier` model.
//!
//! ## Boundary — capture index and capture files
//!
//! Homepage `check_dossier` also reads `docs/blog/research/<slug>/web/index.json` and then
//! resolves each row's `text_path`, stats the capture file and verifies its sha256. [`CheckInput`]
//! carries no filesystem handle, capture index or capture bytes, and `sources.toml` carries no
//! capture rows. This pure port therefore enforces the secondary claim's own rules — it requires
//! the claim's `url` and its locator (a `sections` heading, or pages plus a chapter) and checks
//! the same rules for primary paper claims — but it does **not** emit the homepage's capture-index
//! findings: no `url … has no capture in …/index.json` for a secondary claim, no artefact
//! `capture … has no capture in …/index.json`, and no capture-row file existence, size or
//! `text_sha256` finding. Whether those files exist is a fact of the homepage repository that no
//! input to this pure port carries, so reporting them missing would be a fabricated verdict.
//!
//! Consequence for the differential corpus: the oracle reads an empty fixture capture index and
//! *would* emit the `has no capture` message for a secondary claim carrying a `url` (or an
//! artefact carrying a `capture`). Differential fixtures therefore avoid secondary claims and
//! artefact capture urls; on every fixture in the corpus the two sides agree. The Rust corpus
//! tests (`checker_parity.rs`) cover secondary claims and the ledger rules directly.
//!
//! [`CheckInput`]: crate::check::CheckInput

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use regex::Regex;
use toml::Value;

use crate::contract::rules;
use crate::finding::{Finding, Severity};
use crate::vocabulary::SourceMetadata;

/// The inputs the pure ledger needs for one article.
pub struct LedgerInput<'a> {
    /// The article slug (`/blog/<slug>`), rendered as `blog/<slug>.html` in article-path messages.
    pub slug: &'a str,
    /// The manifest's `research:` value (e.g. `research/x.toml`); messages show it under the
    /// production path `docs/blog/research/x.toml`.
    pub research_path: &'a str,
    /// The full article source text (manifest plus body) scanned for `<span class="cite">` spans.
    pub article_source: &'a str,
    /// The dossier TOML bytes.
    pub dossier_toml: &'a str,
    /// The article's manifest `sources:` ids, minus `none`/empty.
    pub declared_sources: &'a BTreeSet<String>,
    /// The explicit `sources.toml` text, when supplied.
    pub sources_toml: Option<&'a str>,
    /// The pinned vocabulary's source ids, the fallback registry when `sources_toml` is `None`.
    pub vocabulary_sources: &'a BTreeSet<String>,
    /// The pinned vocabulary's parsed `sources.toml` metadata (`kind`, `form` per source id),
    /// used with `vocabulary_sources` when `sources_toml` is `None`.
    pub vocabulary_metadata: &'a BTreeMap<String, SourceMetadata>,
}

/// The id of the nearest `<section ... id="...">` that encloses byte `offset` in the article
/// source, when the span sits inside a rendered article section.
fn section_at(source: &str, offset: usize) -> Option<String> {
    let prefix = source.get(..offset)?;
    let mut cursor = prefix.len();
    while let Some(pos) = prefix[..cursor].rfind("<section") {
        let after = &prefix[pos..];
        if let Some(end) = after.find('>') {
            let tag = &after[..end];
            if let Some(rest) = tag.split("id=\"").nth(1) {
                let id = rest.split('"').next().unwrap_or("").trim();
                if !id.is_empty() {
                    return Some(id.to_owned());
                }
            }
        }
        if pos == 0 {
            break;
        }
        cursor = pos;
    }
    None
}

/// The pure ledger findings for one dossier/article pair, in homepage emission order.
pub fn check_dossier(input: &LedgerInput<'_>) -> Vec<Finding> {
    let root: Value = match toml::from_str(input.dossier_toml) {
        Ok(value) => value,
        Err(_) => {
            return vec![finding(
                input.slug,
                rules::RESEARCH_DOSSIER,
                "research: the dossier is not valid TOML".to_string(),
            )];
        }
    };
    let shown_path = format!("docs/blog/{}", input.research_path);
    let shown_article = format!("blog/{}.html", input.slug);
    let mut bad: Vec<(String, &'static str)> = Vec::new();

    let meta = root.get("meta").and_then(Value::as_table);
    let meta_slug = meta
        .and_then(|table| table.get("slug"))
        .filter(|value| py_truthy(value))
        .map(py_str)
        .unwrap_or_default()
        .trim()
        .to_string();
    if meta_slug.is_empty() {
        bad.push((
            format!("{shown_path}: [meta] has no slug"),
            rules::RESEARCH_DOSSIER,
        ));
    }
    let slug_display: &str = if meta_slug.is_empty() {
        "<slug>"
    } else {
        meta_slug.as_str()
    };
    let capture_dir = format!("docs/blog/research/{slug_display}/web");

    // Registry (`sources.toml` top-level tables, else the pinned vocabulary's ids + metadata).
    let registry = parse_registry(
        input.sources_toml,
        input.vocabulary_sources,
        input.vocabulary_metadata,
    );

    let mut claims_by_source: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut forms_by_source: BTreeMap<String, Option<Value>> = BTreeMap::new();
    let mut kinds_by_source: BTreeMap<String, (bool, bool)> = BTreeMap::new();

    let sources: Vec<Value> = root
        .get("source")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for source in &sources {
        let source_table = source.as_table();
        let sid = field_str(source_table, "id");
        if !registry.contains_key(&sid) {
            bad.push((
                format!("{shown_path}: source '{sid}' is not in docs/blog/sources.toml"),
                rules::SOURCES_UNKNOWN,
            ));
        }
        let entry = registry.get(&sid);
        let registry_kind = entry.and_then(|entry| entry.kind.as_ref());
        let registry_form = entry.and_then(|entry| entry.form.clone());
        if let Some(form) = &registry_form
            && !matches!(form, Value::String(text) if text == "paper" || text == "book")
        {
            bad.push((
                format!(
                    "{shown_path}: source '{sid}' has form {}; form must be paper or book",
                    py_repr(form)
                ),
                rules::RESEARCH_DOSSIER,
            ));
        }
        forms_by_source.insert(sid.clone(), registry_form.clone());
        let claims: Vec<Value> = source_table
            .and_then(|table| table.get("claim"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if claims.is_empty() {
            bad.push((
                format!("{shown_path}: source '{sid}' has no claim"),
                rules::RESEARCH_DOSSIER,
            ));
        }
        for (index, claim) in claims.iter().enumerate() {
            let claim_table = claim.as_table();
            let where_ = format!("{shown_path}: {sid} claim {}", index + 1);
            if !claim_table
                .and_then(|table| table.get("text"))
                .is_some_and(py_truthy)
            {
                bad.push((format!("{where_}: no text"), rules::RESEARCH_DOSSIER));
            }
            let claim_kind = claim_table.and_then(|table| table.get("kind"));
            let effective_secondary = if claim_kind.is_some_and(py_truthy) {
                claim_kind.map(py_str).as_deref() == Some("secondary")
            } else {
                registry_kind.map(py_str).as_deref() == Some("secondary")
            };
            let sections_raw = field_str(claim_table, "sections");
            let sections = normalise_section(&sections_raw);
            let pages_raw = field_str(claim_table, "pages");
            let has_pages = pages_of(&pages_raw).is_some();
            if effective_secondary {
                let url = field_str(claim_table, "url").trim().to_string();
                if url.is_empty() {
                    bad.push((
                        format!(
                            "{where_}: a secondary claim needs the captured url — run \
                             `python3 scripts/research.py web <url> --slug {slug_display}` \
                             and record `url = \"<url>\"`"
                        ),
                        rules::RESEARCH_DOSSIER,
                    ));
                }
                let chapters_raw = field_str(claim_table, "chapters");
                if sections.is_empty() && !(has_pages && chapter_of(&chapters_raw).is_some()) {
                    bad.push((
                        format!(
                            "{where_}: a secondary claim needs a locator the capture supports — a \
                             `sections` heading, or the capture's chapter and page range \
                             (see {capture_dir}/)"
                        ),
                        rules::RESEARCH_DOSSIER,
                    ));
                }
                // The capture index is not an input this pure port has: whether the capture
                // exists under docs/blog/research/<slug>/web/ is a homepage-repository fact.
                // Emitting `url ... has no capture` would fabricate a verdict, so the capture
                // index/file/sha256 rules are the documented boundary (module doc) while the
                // claim's `url` and locator rules above stay enforced.
            } else {
                if !has_pages {
                    bad.push((
                        format!("{where_}: pages must be a page or range, e.g. 'pp. 31–33'"),
                        rules::RESEARCH_DOSSIER,
                    ));
                }
                if !matches!(registry_form.as_ref(), Some(Value::String(form)) if form == "paper")
                    && chapter_of(&field_str(claim_table, "chapters")).is_none()
                {
                    bad.push((
                        format!("{where_}: chapters must name the chapter, e.g. 'ch. 4'"),
                        rules::RESEARCH_DOSSIER,
                    ));
                }
            }
            let quote_value = claim_table.and_then(|table| table.get("quote"));
            if let Some(quote) = quote_value.filter(|value| py_truthy(value)) {
                let quote = py_str(quote);
                let words = quote.split_whitespace().count();
                if words > MAX_QUOTE_WORDS {
                    bad.push((
                        format!("{where_}: quote is {words} words; the cap is {MAX_QUOTE_WORDS}"),
                        rules::RESEARCH_DOSSIER,
                    ));
                }
                let has_page_key = claim_table.is_some_and(|table| table.contains_key("page"));
                if sections.is_empty() && !has_page_key {
                    bad.push((
                        format!("{where_}: a quote needs its own page (or a section locator)"),
                        rules::RESEARCH_DOSSIER,
                    ));
                }
            }
        }
        claims_by_source
            .entry(sid.clone())
            .or_default()
            .extend(claims.iter().cloned());
        let kinds = kinds_by_source.entry(sid.clone()).or_insert((false, false));
        for claim in &claims {
            let claim_table = claim.as_table();
            let claim_kind = claim_table.and_then(|table| table.get("kind"));
            let secondary = if claim_kind.is_some_and(py_truthy) {
                claim_kind.map(py_str).as_deref() == Some("secondary")
            } else {
                registry_kind.map(py_str).as_deref() == Some("secondary")
            };
            if secondary {
                kinds.1 = true;
            } else {
                kinds.0 = true;
            }
        }
    }

    // Paper corroboration: a `form = "paper"` source read only as primary needs a captured
    // secondary corroboration in the same dossier.
    for (sid, (has_primary, has_secondary)) in &kinds_by_source {
        let is_paper = forms_by_source
            .get(sid)
            .is_some_and(|form| matches!(form, Some(Value::String(text)) if text == "paper"));
        if !is_paper {
            continue;
        }
        if *has_primary && !*has_secondary {
            bad.push((
                format!(
                    "{shown_path}: source '{sid}' is a directly-read paper (form = \"paper\"); it \
                     also needs a captured review/summary as a secondary corroboration (its url \
                     plus a § heading, or its own pages) — capture it with \
                     `python3 scripts/research.py web <url> --slug {slug_display}`"
                ),
                rules::RESEARCH_DOSSIER,
            ));
        }
    }

    let artefacts: Vec<Value> = root
        .get("artefact")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (index, artefact) in artefacts.iter().enumerate() {
        let artefact_table = artefact.as_table();
        let where_ = format!("{shown_path}: artefact {}", index + 1);
        if !artefact_table
            .and_then(|table| table.get("claim"))
            .is_some_and(py_truthy)
        {
            bad.push((format!("{where_}: no claim"), rules::RESEARCH_DOSSIER));
        }
        if !artefact_table
            .and_then(|table| table.get("ref"))
            .is_some_and(py_truthy)
        {
            bad.push((
                format!("{where_}: no ref (repo path@commit, PR, run id, or metric+date)"),
                rules::RESEARCH_DOSSIER,
            ));
        }
        if !artefact_table
            .and_then(|table| table.get("date"))
            .is_some_and(py_truthy)
        {
            bad.push((format!("{where_}: no date"), rules::RESEARCH_DOSSIER));
        }
        // An artefact's `capture` url is verified against the capture index and its file/size/
        // sha256 in the homepage checker; this pure port has no capture index or filesystem, so
        // it emits no capture finding (module doc boundary).
    }

    let has_claims = claims_by_source.values().any(|claims| !claims.is_empty());
    if !has_claims && artefacts.is_empty() {
        bad.push((
            format!(
                "{shown_path}: the dossier has no source claim and no artefact — it proves nothing"
            ),
            rules::RESEARCH_DOSSIER,
        ));
    }
    for sid in input.declared_sources {
        if !claims_by_source.contains_key(sid) {
            bad.push((
                format!(
                    "{shown_path}: the article lists '{sid}' in sources: but the dossier has no \
                     claim for it"
                ),
                rules::SOURCES_CITED_NOT_DECLARED,
            ));
        }
    }

    // The article's `<span class="cite">(…)</span>` spans over the FULL source text.
    for captures in cite_span_regex().captures_iter(input.article_source) {
        let inner = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let (sid, rest) = match inner.split_once(',') {
            Some((sid, rest)) => (sid.trim().to_string(), rest),
            None => (inner.trim().to_string(), ""),
        };
        let candidates: &[Value] = claims_by_source.get(&sid).map(Vec::as_slice).unwrap_or(&[]);
        if candidates.is_empty() {
            bad.push((
                format!("{shown_article}: cites '{sid}' but the dossier has no claim for it"),
                rules::SOURCES_CITED_NOT_DECLARED,
            ));
            continue;
        }
        let section = if rest.contains('§') {
            section_of(rest)
        } else {
            None
        };
        if let Some(section) = section {
            let ok = candidates.iter().any(|claim| {
                let claim_sections = normalise_section(&field_str(claim.as_table(), "sections"));
                !claim_sections.is_empty()
                    && claim_sections.contains(&section)
                    && !crate::is_repository_locator(&claim_sections)
            });
            if !ok {
                bad.push((
                    format!(
                        "{shown_article}: citation ({inner}) is not covered by a dossier section \
                         for '{sid}'"
                    ),
                    rules::SOURCES_CITED_NOT_DECLARED,
                ));
            }
            continue;
        }
        if let Some(url) = url_of(rest) {
            let ok = candidates.iter().any(|claim| {
                let claim_url = field_str(claim.as_table(), "url");
                // A captured repository-document URL is an artefact path, not a published
                // secondary source locator: the same rule that refuses a repository-path
                // section applies to a GitHub blob/raw/tree/edit or raw-host capture URL.
                same_url(&url, &claim_url) && !crate::is_repository_document_reference(&claim_url)
            });
            if !ok {
                let located = captures
                    .get(0)
                    .map(|m| m.start())
                    .and_then(|offset| section_at(input.article_source, offset))
                    .map(|section| format!(" (section '{section}')"))
                    .unwrap_or_default();
                bad.push((
                    format!(
                        "{shown_article}: citation ({inner}) names a url no dossier claim for \
                         '{sid}' records{located}"
                    ),
                    rules::SOURCES_CITED_NOT_DECLARED,
                ));
            }
            continue;
        }
        let Some(span) = pages_of(rest) else {
            bad.push((
                format!("{shown_article}: citation ({inner}) has no page range or section"),
                rules::SOURCES_CITED_NOT_DECLARED,
            ));
            continue;
        };
        let chapter = chapter_of(rest);
        let mut ok = false;
        for claim in candidates {
            let claim_table = claim.as_table();
            let have = pages_of(&field_str(claim_table, "pages"));
            if let Some(have) = have
                && have.0 <= span.0
                && span.1 <= have.1
                && (chapter.is_none() || chapter == chapter_of(&field_str(claim_table, "chapters")))
            {
                ok = true;
                break;
            }
        }
        if !ok {
            bad.push((
                format!(
                    "{shown_article}: citation ({inner}) is not covered by a dossier claim for \
                     '{sid}'"
                ),
                rules::SOURCES_CITED_NOT_DECLARED,
            ));
        }
    }

    bad.into_iter()
        .map(|(message, rule)| finding(input.slug, rule, message))
        .collect()
}

/// Homepage `check_artefacts_cover_body`, over a raw parsed dossier (`toml::Value`).
pub(crate) fn artefact_cover_problems(dossier: &Value, text: &str) -> Vec<String> {
    let refs = dossier
        .get("artefact")
        .and_then(Value::as_array)
        .map(|artefacts| {
            artefacts
                .iter()
                .map(|artefact| artefact.get("ref").map(py_str).unwrap_or_default())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    crate::check::artefact_problems_for_refs(&refs, text)
}

/// Homepage `rq_stance_mismatch`, over a raw parsed dossier (`meta.rqs`).
pub(crate) fn rq_stance_mismatch_value(manifest_rqs: &str, dossier: &Value) -> Option<String> {
    let meta = dossier.get("meta").and_then(Value::as_table);
    let mut want: Vec<String> = meta
        .and_then(|table| table.get("rqs"))
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .map(|entry| py_str(entry).split(':').next().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    want.sort();
    let mut have: Vec<String> = crate::contract::pairs(manifest_rqs)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    have.sort();
    if have != want {
        Some(format!(
            "rqs: {} but the dossier records {}",
            crate::check::python_str_list(&have),
            crate::check::python_str_list(&want)
        ))
    } else {
        None
    }
}

/// Split a research-reference locator into its chapter and page-span spellings when both are
/// present (e.g. `"ch. 3, pp. 41–50"` -> `("ch. 3", "pp. 41–50")`). The merged dossier records
/// them as the claim's `chapters`/`pages` fields alongside the full `sections` locator; the claim
/// remains the secondary source kind the reference declares, never relabelled primary.
///
/// A URL locator is an external citation locator, never a chapter/page spelling: URL spans are
/// ignored so a hostname/path (`web.archive.org`, `/search/`) can never be mistaken for a
/// chapter, and a Wayback archive URL yields `(None, None)`.
pub fn split_locator(locator: &str) -> (Option<String>, Option<String>) {
    let searchable = url_regex().replace_all(locator, " ").into_owned();
    let chapter = chapter_regex().find(&searchable).map(|matched| {
        matched
            .as_str()
            .trim()
            .trim_end_matches([',', ';'])
            .to_string()
    });
    let pages = pages_regex()
        .find(&searchable)
        .map(|matched| matched.as_str().trim().to_string());
    (chapter, pages)
}

/// The citation locators recorded for one dossier source, split into what the ledger accepts as
/// an external citation locator and what is only a repository-artefact locator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DossierSourceLocators {
    /// The source id the locators belong to.
    pub source_id: String,
    /// Repository-document paths or URLs (`docs/design/…md §1 Presence`, GitHub blob URLs). They
    /// are artefact references, never external source section/URL citations.
    pub repository_paths: Vec<String>,
    /// Captured external section headings (`§2 The stream`, `Visual Management definition`).
    pub external_sections: Vec<String>,
    /// Captured external URLs recorded on a claim's `url` field (never a repository-document URL).
    pub external_urls: Vec<String>,
}

/// Every source id declared in a dossier TOML, in document order.
pub fn dossier_source_ids(dossier_toml: &str) -> Vec<String> {
    let Ok(root) = toml::from_str::<Value>(dossier_toml) else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    for source in root
        .get("source")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let id = field_str(source.as_table(), "id").trim().to_string();
        if !id.is_empty() && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// The locator classes recorded for one dossier source, or `None` when the source is absent.
///
/// The classification mirrors [`check_dossier`]: a `sections` value naming a repository document
/// is an artefact locator and can never back an external `§` citation; a claim `url` naming a
/// repository document cannot back an external URL citation; only captured external section
/// headings and capture URLs are suggested to the fixer/editor.
pub fn dossier_source_locators(
    dossier_toml: &str,
    source_id: &str,
) -> Option<DossierSourceLocators> {
    let root: Value = toml::from_str(dossier_toml).ok()?;
    let sources = root.get("source").and_then(Value::as_array)?;
    let source = sources
        .iter()
        .find(|source| field_str(source.as_table(), "id").trim() == source_id.trim())?;
    let mut locators = DossierSourceLocators {
        source_id: source_id.trim().to_string(),
        ..Default::default()
    };
    let push_unique = |values: &mut Vec<String>, value: String| {
        if !value.is_empty() && !values.contains(&value) {
            values.push(value);
        }
    };
    for claim in source
        .as_table()
        .and_then(|table| table.get("claim"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let sections = field_str(claim.as_table(), "sections").trim().to_string();
        let url = field_str(claim.as_table(), "url").trim().to_string();
        if !sections.is_empty() {
            if crate::is_repository_document_reference(&sections) {
                push_unique(&mut locators.repository_paths, sections);
            } else if sections.to_ascii_lowercase().starts_with("http://")
                || sections.to_ascii_lowercase().starts_with("https://")
            {
                push_unique(&mut locators.external_urls, sections);
            } else {
                push_unique(&mut locators.external_sections, sections);
            }
        }
        if !url.is_empty() {
            if crate::is_repository_document_reference(&url) {
                push_unique(&mut locators.repository_paths, url);
            } else {
                push_unique(&mut locators.external_urls, url);
            }
        }
    }
    Some(locators)
}

/// The homepage's `MAX_QUOTE_WORDS`.
pub const MAX_QUOTE_WORDS: usize = 15;

/// The homepage's `CITE_SPAN_RE`: `<span class="cite">(…)</span>` (DOTALL, non-greedy).
pub fn cite_span_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?s)<span class="cite">\((.*?)\)</span>"#).expect("CITE_SPAN_RE compiles")
    })
}

#[derive(Default)]
struct RegistryEntry {
    kind: Option<Value>,
    form: Option<Value>,
}

fn parse_registry(
    sources_toml: Option<&str>,
    vocabulary_sources: &BTreeSet<String>,
    vocabulary_metadata: &BTreeMap<String, SourceMetadata>,
) -> BTreeMap<String, RegistryEntry> {
    match sources_toml {
        // An explicitly supplied `sources.toml` is the authority (the differential fixtures
        // supply theirs); the vocabulary metadata is only the fallback.
        Some(text) => match toml::from_str::<Value>(text) {
            Ok(Value::Table(table)) => table
                .into_iter()
                .map(|(id, value)| {
                    let entry = value.as_table();
                    (
                        id,
                        RegistryEntry {
                            kind: entry.and_then(|entry| entry.get("kind")).cloned(),
                            form: entry.and_then(|entry| entry.get("form")).cloned(),
                        },
                    )
                })
                .collect(),
            _ => BTreeMap::new(),
        },
        // The live `blog.check` path supplies no `sources.toml`; the pinned vocabulary parsed
        // the same file at `content_ref` and retains each source's `kind` and `form`.
        None => vocabulary_sources
            .iter()
            .map(|id| {
                let metadata = vocabulary_metadata.get(id);
                (
                    id.clone(),
                    RegistryEntry {
                        kind: metadata
                            .and_then(|metadata| metadata.kind.as_ref())
                            .and_then(json_to_toml),
                        form: metadata
                            .and_then(|metadata| metadata.form.as_ref())
                            .and_then(json_to_toml),
                    },
                )
            })
            .collect(),
    }
}

/// Convert a vocabulary metadata value back to the TOML value the explicit `sources.toml`
/// parser holds, so the fallback registry and the explicit registry emit identical findings.
fn json_to_toml(value: &serde_json::Value) -> Option<Value> {
    match value {
        serde_json::Value::Null => None,
        serde_json::Value::Bool(flag) => Some(Value::Boolean(*flag)),
        serde_json::Value::Number(number) => number
            .as_i64()
            .map(Value::Integer)
            .or_else(|| number.as_f64().map(Value::Float)),
        serde_json::Value::String(text) => Some(Value::String(text.clone())),
        serde_json::Value::Array(items) => Some(Value::Array(
            items.iter().filter_map(json_to_toml).collect(),
        )),
        serde_json::Value::Object(map) => Some(Value::Table(
            map.iter()
                .filter_map(|(key, value)| json_to_toml(value).map(|value| (key.clone(), value)))
                .collect(),
        )),
    }
}

fn finding(slug: &str, rule: &str, message: String) -> Finding {
    Finding {
        rule: rule.to_string(),
        level: Severity::Error,
        slug: slug.to_string(),
        message,
    }
}

fn field_str(table: Option<&toml::map::Map<String, Value>>, key: &str) -> String {
    table
        .and_then(|table| table.get(key))
        .map(py_str)
        .unwrap_or_default()
}

/// Python truthiness for a TOML value (`bool(v)`).
fn py_truthy(value: &Value) -> bool {
    match value {
        Value::String(text) => !text.is_empty(),
        Value::Integer(number) => *number != 0,
        Value::Float(number) => *number != 0.0,
        Value::Boolean(flag) => *flag,
        Value::Array(items) => !items.is_empty(),
        Value::Table(table) => !table.is_empty(),
        Value::Datetime(_) => true,
    }
}

/// Python `str(value)` for the scalar shapes the ledger encounters.
fn py_str(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Integer(number) => number.to_string(),
        Value::Float(number) => format!("{number}"),
        Value::Boolean(flag) => {
            if *flag {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        Value::Datetime(datetime) => datetime.to_string(),
        other => other.to_string(),
    }
}

/// Python `repr(value)` for the values interpolated with `!r`.
fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => py_repr_str(text),
        other => py_str(other),
    }
}

/// Python `repr(str)` for the ledger's `{form!r}` message.
fn py_repr_str(text: &str) -> String {
    let has_single = text.contains('\'');
    let has_double = text.contains('"');
    let quote = if has_single && !has_double { '"' } else { '\'' };
    let mut out = String::with_capacity(text.len() + 2);
    out.push(quote);
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn pages_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\bpp?\.?\s*(\d+)\s*(?:[–—−-]\s*(\d+))?").expect("PAGES_RE compiles")
    })
}

fn bare_pages_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(\d+)\s*(?:[–—−-]\s*(\d+))?\b").expect("BARE_PAGES_RE compiles")
    })
}

fn chapter_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // The marker must be standalone at a word boundary (`ch.`, `ch`, `chapter`, `chapters`):
        // the old unanchored pattern matched the `ch` inside `web.archive.org` as `chive.org`.
        Regex::new(r"(?i)\b(?:chapters?|ch)\b\.?\s*(\w[\w.]*)").expect("CHAPTER_RE compiles")
    })
}

fn research_section_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)§\s*(.+)$").expect("RESEARCH_SECTION_RE compiles"))
}

fn url_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"https?://\S+").expect("URL_RE compiles"))
}

fn trailing_punctuation_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[.;:]+$").expect("section punctuation regex compiles"))
}

fn whitespace_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s+").expect("whitespace regex compiles"))
}

fn url_trailing_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[/.,;:]+$").expect("url punctuation regex compiles"))
}

/// `_normalise_section`: case, quotes and terminal punctuation dropped, whitespace collapsed.
pub(crate) fn normalise_section(text: &str) -> String {
    let trimmed = text.trim();
    let stripped =
        trimmed.trim_matches(|ch| matches!(ch, '`' | '"' | '\'' | '“' | '”' | '‘' | '’' | ' '));
    let lowered = stripped.to_lowercase();
    let no_trailing = trailing_punctuation_regex().replace(&lowered, "");
    whitespace_regex()
        .replace_all(&no_trailing, " ")
        .into_owned()
}

/// `_section`: the normalised `§` section locator, when the text carries one.
fn section_of(text: &str) -> Option<String> {
    research_section_regex()
        .captures(text)
        .and_then(|captures| captures.get(1))
        .map(|matched| normalise_section(matched.as_str()))
}

/// `_pages`: the first page or page range, preferring an explicit `p.`/`pp.` marker.
fn pages_of(text: &str) -> Option<(u64, u64)> {
    let captures = pages_regex()
        .captures(text)
        .or_else(|| bare_pages_regex().captures(text))?;
    let first: u64 = captures.get(1)?.as_str().parse().ok()?;
    let last: u64 = captures
        .get(2)
        .and_then(|matched| matched.as_str().parse().ok())
        .unwrap_or(first);
    Some((first.min(last), first.max(last)))
}

/// `_chapter`: the chapter token, trailing `,;` dropped. URL spans are ignored so a hostname or
/// path cannot yield a bogus chapter token.
fn chapter_of(text: &str) -> Option<String> {
    let searchable = url_regex().replace_all(text, " ").into_owned();
    chapter_regex()
        .captures(&searchable)
        .and_then(|captures| captures.get(1))
        .map(|matched| {
            matched
                .as_str()
                .trim()
                .trim_end_matches([',', ';'])
                .to_string()
        })
}

/// `_url`: the first URL locator in the text.
fn url_of(text: &str) -> Option<String> {
    url_regex()
        .find(text)
        .map(|matched| matched.as_str().to_string())
}

/// `_same_url`: equal ignoring trailing slash or trailing `.,;:`.
fn same_url(left: &str, right: &str) -> bool {
    fn normalise(url: &str) -> String {
        url_trailing_regex().replace(url.trim(), "").into_owned()
    }
    let left = normalise(left);
    !left.is_empty() && left == normalise(right)
}
