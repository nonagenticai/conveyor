//! R01 — `blog.render`: the pure core that turns authored prose into the article HTML the
//! nonagentic.ai site consumes.
//!
//! The renderer emits one fixed shape from code; it is not a template engine, and it does not
//! call `render_markdown`. It is pure: no I/O, no clock, no network, no unordered iteration, so
//! identical input produces identical bytes.
//!
//! Prose handling is deliberately narrow: strip internal `{{claim:<stable-id>}}` markers, escape
//! `&`, `<`, `>` first, split on blank lines into paragraphs, then substitute `{{cite:<text>}}`
//! markers in the escaped text with the known-safe `<span class="cite">(<text>)</span>`. Raw HTML
//! markup in prose (a standard HTML tag, comment or declaration) is refused before escaping,
//! while plain angle-bracket prose such as `presence:<tenant>` is escaped like any other text, so
//! the substitution is the only HTML the renderer ever injects from authored text.
//!
//! Figures are spliced by [`render_with_figures`]: a `{{figure:<id>}}` marker in a beat's prose is
//! replaced by that beat's committed `<figure>` element, whose `markup` is trusted and inserted
//! verbatim. [`render`] splices no figures and keeps the two-argument call sites working.
//!
//! Every malformed input is refused with a stable [`RenderError::code`] rather than degraded to
//! markdown-only output.

use std::collections::BTreeSet;
use std::fmt;

use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::contract::{sentence_count, valid_research_path};
use crate::model::MAX_QUOTE_WORDS;

/// The seven argument beats, in the only order the article shape allows.
pub const BEATS: [&str; 7] = [
    "claim",
    "classical",
    "transfer",
    "mechanism",
    "evidence",
    "frontier",
    "action",
];

/// The site's fixed `<h2>` for a beat id, phrased as the reader's question (BLOG-SPEC §8.1:
/// one idea per `<h2>`, phrased as the question the reader would ask). The template's beat labels
/// ("The claim", "The evidence") are scaffolding and `blog_check.py` rejects them as headings.
fn beat_heading(id: &str) -> &'static str {
    match id {
        "claim" => "What is the claim?",
        "classical" => "What does the classical account say?",
        "transfer" => "What transfers, and what does not?",
        "mechanism" => "What does conveyor actually do?",
        "evidence" => "What is the evidence?",
        "frontier" => "What is still unproven?",
        "action" => "What can you do next?",
        _ => "What is the argument?",
    }
}

/// The series label the eyebrow shows; the manifest carries the id.
fn series_label(id: &str) -> &'static str {
    match id {
        "origins" => "Origins",
        "development" => "Development",
        "progress" => "Progress",
        "lessons" => "Lessons",
        "research" => "Research",
        _ => "The blog",
    }
}

/// The audience label the eyebrow shows; the manifest's first audience is the primary.
fn audience_label(id: &str) -> &'static str {
    match id.split(',').next().unwrap_or("").trim() {
        "leader" => "leaders",
        "consultant" => "consultants",
        "technical" => "technical readers",
        _ => "readers",
    }
}

/// The title cap; mirrors `contract.rs`'s title range check (≤ 60 characters).
const TITLE_MAX_CHARS: usize = 60;

// The description bounds; mirrors `contract.rs`'s desc range check (110–160 characters).
const DESCRIPTION_MIN_CHARS: usize = 110;
const DESCRIPTION_MAX_CHARS: usize = 160;

/// The site pipeline's fixed manifest keys, with the canonical values every published article
/// carries. `render` emits them in the manifest block; a contract may override any of them.
pub const DEFAULT_ROBOTS: &str = r#"<meta name="robots" content="index,follow">"#;
/// Default `theme:`.
pub const DEFAULT_THEME: &str = "#1C1E19";
/// Default `fonts:`.
pub const DEFAULT_FONTS: &str = "default";
/// Default `stylesheets:`.
pub const DEFAULT_STYLESHEETS: &str = "/site.css,/editorial.css";
/// Default `nav:`.
pub const DEFAULT_NAV: &str = "blog";
/// Default `footer:`.
pub const DEFAULT_FOOTER: &str = "blog";
/// Default `brand-title:`.
pub const DEFAULT_BRAND_TITLE: &str = "nonagentic.ai";
/// Default `brand-sub:`.
pub const DEFAULT_BRAND_SUB: &str = "AI-native tools &amp; platforms";
/// Default `scripts:`.
pub const DEFAULT_SCRIPTS: &str = "blog-filter.js";
/// Default `mode:`.
pub const DEFAULT_MODE: &str = "standard";

fn default_robots() -> String {
    DEFAULT_ROBOTS.to_owned()
}
fn default_theme() -> String {
    DEFAULT_THEME.to_owned()
}
fn default_fonts() -> String {
    DEFAULT_FONTS.to_owned()
}
fn default_stylesheets() -> String {
    DEFAULT_STYLESHEETS.to_owned()
}
fn default_nav() -> String {
    DEFAULT_NAV.to_owned()
}
fn default_footer() -> String {
    DEFAULT_FOOTER.to_owned()
}
fn default_brand_title() -> String {
    DEFAULT_BRAND_TITLE.to_owned()
}
fn default_brand_sub() -> String {
    DEFAULT_BRAND_SUB.to_owned()
}
fn default_scripts() -> String {
    DEFAULT_SCRIPTS.to_owned()
}
fn default_mode() -> String {
    DEFAULT_MODE.to_owned()
}

/// The article contract: the manifest keys the renderer emits.
///
/// The twelve site keys (`robots` … `mode`, `title`, `desc`) and the blog keys are the complete
/// manifest the pinned `scripts/blog_check.py` (`crates/blog/src/manifest.rs`) requires: the
/// renderer emits every known key, so a rendered article never fails `manifest.missing_key` or
/// `manifest.unknown_key`. The site keys have deterministic defaults; the article-specific keys
/// come from `blog.contract_build` (or a caller).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RenderContract {
    /// `title:` — the article's display title (10–60 characters, no colon-suffix).
    pub title: String,
    /// `desc:` — the article's description (110–160 characters); emitted as the full
    /// `<meta name="description" content="…">` manifest value the checker requires.
    pub description: String,
    /// `claim:` — the one-sentence claim the lede repeats verbatim.
    pub claim: String,
    /// `series:` — the taxonomy series.
    pub series: String,
    /// `audience:` — the comma-separated audience list.
    pub audience: String,
    /// `roles:` — the `id:relevance` role pairs.
    pub roles: String,
    /// `topics:` — the comma-separated topic list.
    pub topics: String,
    /// `rqs:` — the `id:stance` research-question pairs.
    pub rqs: String,
    /// `evidence:` — the evidence kind.
    pub evidence: String,
    /// `sources:` — the comma-separated declared source ids.
    pub sources: String,
    /// `research:` — the dossier path, `research/<slug>.toml`.
    #[serde(default)]
    pub research: String,
    /// `published:` — `YYYY-MM-DD`.
    pub published: String,
    /// `updated:` — `YYYY-MM-DD`.
    pub updated: String,
    /// `og-slug:` — the social-card slug (`blog-<slug>`).
    pub og_slug: String,
    /// `share-text:` — the standalone share copy (≤ 200 chars, ≤ 2 hashtags, no "this article").
    pub share_text: String,
    /// `robots:` — the site key (default [`DEFAULT_ROBOTS`]).
    #[serde(default = "default_robots")]
    pub robots: String,
    /// `theme:` — the site key (default [`DEFAULT_THEME`]).
    #[serde(default = "default_theme")]
    pub theme: String,
    /// `fonts:` — the site key (default [`DEFAULT_FONTS`]).
    #[serde(default = "default_fonts")]
    pub fonts: String,
    /// `stylesheets:` — the site key (default [`DEFAULT_STYLESHEETS`]).
    #[serde(default = "default_stylesheets")]
    pub stylesheets: String,
    /// `nav:` — the site key (default [`DEFAULT_NAV`]).
    #[serde(default = "default_nav")]
    pub nav: String,
    /// `footer:` — the site key (default [`DEFAULT_FOOTER`]).
    #[serde(default = "default_footer")]
    pub footer: String,
    /// `brand-title:` — the site key (default [`DEFAULT_BRAND_TITLE`]).
    #[serde(default = "default_brand_title")]
    pub brand_title: String,
    /// `brand-sub:` — the site key (default [`DEFAULT_BRAND_SUB`]).
    #[serde(default = "default_brand_sub")]
    pub brand_sub: String,
    /// `scripts:` — the site key (default [`DEFAULT_SCRIPTS`]).
    #[serde(default = "default_scripts")]
    pub scripts: String,
    /// `mode:` — the site key (default [`DEFAULT_MODE`]).
    #[serde(default = "default_mode")]
    pub mode: String,
}

impl Default for RenderContract {
    fn default() -> Self {
        Self {
            title: String::new(),
            description: String::new(),
            claim: String::new(),
            series: String::new(),
            audience: String::new(),
            roles: String::new(),
            topics: String::new(),
            rqs: String::new(),
            evidence: String::new(),
            sources: String::new(),
            research: String::new(),
            published: String::new(),
            updated: String::new(),
            og_slug: String::new(),
            share_text: String::new(),
            robots: default_robots(),
            theme: default_theme(),
            fonts: default_fonts(),
            stylesheets: default_stylesheets(),
            nav: default_nav(),
            footer: default_footer(),
            brand_title: default_brand_title(),
            brand_sub: default_brand_sub(),
            scripts: default_scripts(),
            mode: default_mode(),
        }
    }
}

/// One argument beat: its fixed id and its authored prose. The `<h2>` is the site's fixed
/// reader-question heading for that beat, so the author cannot rename a section of the argument.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Beat {
    /// The beat id, one of [`BEATS`].
    pub id: String,
    /// The authored prose; blank lines separate paragraphs.
    pub prose: String,
}

/// One retrieval question and its answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    /// The question shown in the closing block.
    pub question: String,
    /// The answer paired with it.
    pub answer: String,
}

/// One committed figure the renderer splices into a beat.
///
/// The renderer is pure: `markup` is the committed render's HTML snippet, supplied by the caller,
/// so the renderer never reads the render file. `beat` is the beat the figure belongs to; the
/// figure's marker must sit in that beat. `alt` is escaped on insertion; `markup` is inserted
/// verbatim because it is a committed, reviewed render.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SplicedFigure {
    /// The stable id the prose refers to with `{{figure:<id>}}`.
    pub id: String,
    /// The beat id the figure is assigned to; the marker must sit in this beat.
    pub beat: String,
    /// The figure's alternative text, escaped when inserted.
    pub alt: String,
    /// The committed render's HTML snippet, inserted verbatim.
    pub markup: String,
}

/// The draft: the seven beats in order plus the question block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    /// Exactly the seven [`BEATS`], in order.
    pub beats: Vec<Beat>,
    /// Three to five question pairs.
    pub questions: Vec<Question>,
}

/// A refusal: a stable code and a human message. No HTML is returned alongside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderError {
    code: &'static str,
    message: String,
}

impl RenderError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The stable refusal code, e.g. `beats_missing`.
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// The human-readable explanation.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for RenderError {}

/// Render the contract and draft into the article HTML, or refuse with a stable code.
///
/// This entry point splices no figures; use [`render_with_figures`] to carry committed figures.
pub fn render(contract: &RenderContract, draft: &Draft) -> Result<String, RenderError> {
    render_with_figures(contract, draft, &[])
}

/// Render the contract, draft and committed figures into the article HTML, or refuse with a
/// stable code.
///
/// A [`SplicedFigure`] is emitted in the beat its marker names, in marker order. Its `markup` is a
/// committed, reviewed render and is inserted verbatim; only its `alt` is escaped. The figure
/// element replaces its `{{figure:<id>}}` marker in the prose, so the marker never survives.
pub fn render_with_figures(
    contract: &RenderContract,
    draft: &Draft,
    figures: &[SplicedFigure],
) -> Result<String, RenderError> {
    validate_title(contract)?;
    validate_description(contract)?;
    validate_research(contract)?;
    validate_share(contract)?;
    validate_scripts(contract)?;
    validate_beats(draft)?;
    validate_prose(contract, draft)?;
    validate_claim(contract, draft)?;
    validate_questions(draft)?;
    validate_figures(draft, figures)?;

    let share_text = effective_share_text(contract, draft);
    let mut out = String::new();

    // -- the build manifest: the contract's keys in the manifest key order ---------------
    out.push_str("<!--build\n");
    for (key, value) in manifest_fields(contract, &share_text) {
        out.push_str(key);
        out.push_str(": ");
        out.push_str(&value);
        out.push('\n');
    }
    out.push_str("-->\n");

    // -- the shell and hero -------------------------------------------------------------
    out.push_str("<main id=\"main\">\n");
    out.push_str("  <div class=\"hero\">\n");
    out.push_str("    <div class=\"wrap hero-inner\">\n");
    out.push_str("      <span class=\"eyebrow\"><span class=\"dot\"></span>");
    out.push_str(&escape_html(&format!(
        "{} · for {}",
        series_label(&contract.series),
        audience_label(&contract.audience)
    )));
    out.push_str("</span>\n");
    out.push_str("      <h1>");
    out.push_str(&escape_html(&contract.title));
    out.push_str("</h1>\n");
    out.push_str("      <p class=\"lede measure\">");
    out.push_str(&render_prose(&contract.claim));
    out.push_str("</p>\n");
    out.push_str("    </div>\n");
    out.push_str("  </div>\n");

    // -- one block per beat, in the fixed order -----------------------------------------
    for beat in &draft.beats {
        out.push_str("  <section class=\"block\" id=\"");
        out.push_str(&beat.id);
        out.push_str("\">\n");
        out.push_str("    <div class=\"wrap\">\n");
        out.push_str("      <div class=\"measure\">\n");
        out.push_str("        <h2>");
        out.push_str(&escape_html(beat_heading(&beat.id)));
        out.push_str("</h2>\n");
        for paragraph in paragraphs(&beat.prose) {
            // Detect markers on the raw prose before escaping; the element is trusted markup and
            // is emitted outside the paragraph so the article keeps valid block structure.
            let ids = figure_marker_ids(&paragraph, &beat.id)?;
            let text = strip_figure_markers(&paragraph);
            if !text.trim().is_empty() {
                out.push_str("        <p>");
                out.push_str(&render_prose(&text));
                out.push_str("</p>\n");
            }
            for id in ids {
                if let Some(figure) = figures.iter().find(|figure| figure.id.as_str() == id) {
                    out.push_str("        ");
                    out.push_str(&figure_element(figure));
                    out.push('\n');
                }
            }
        }
        out.push_str("      </div>\n");
        out.push_str("    </div>\n");
        out.push_str("  </section>\n");
    }

    // -- the closing question block -----------------------------------------------------
    out.push_str("  <section class=\"block tight\" id=\"questions\">\n");
    out.push_str("    <div class=\"wrap\">\n");
    out.push_str("      <div class=\"measure\">\n");
    out.push_str("        <h2>What questions does this answer?</h2>\n");
    out.push_str("        <dl>\n");
    for question in &draft.questions {
        out.push_str("          <dt>");
        out.push_str(&render_prose(question.question.trim()));
        out.push_str("</dt>\n");
        out.push_str("          <dd>");
        out.push_str(&render_prose(question.answer.trim()));
        out.push_str("</dd>\n");
    }
    out.push_str("        </dl>\n");
    out.push_str("      </div>\n");
    out.push_str("    </div>\n");
    out.push_str("  </section>\n");
    out.push_str("</main>\n");

    Ok(out)
}

// ── validation ─────────────────────────────────────────────────────────────────────────

/// The title lower bound; mirrors the checker's `title.range` (10–60 characters).
const TITLE_MIN_CHARS: usize = 10;

fn validate_title(contract: &RenderContract) -> Result<(), RenderError> {
    let chars = contract.title.chars().count();
    if chars < TITLE_MIN_CHARS {
        return Err(RenderError::new(
            "title_too_short",
            format!("title is {chars} characters; the floor is {TITLE_MIN_CHARS}"),
        ));
    }
    if chars > TITLE_MAX_CHARS {
        return Err(RenderError::new(
            "title_too_long",
            format!("title is {chars} characters; the cap is {TITLE_MAX_CHARS}"),
        ));
    }
    // Mirrors the checker's `title.colon_suffix`: the title is a claim, not a "Name: explainer"
    // label.
    if contract.title.contains(": ") {
        return Err(RenderError::new(
            "title.colon_suffix",
            "title has a colon-suffix ('Name: explainer'); the title is a claim, not a label",
        ));
    }
    Ok(())
}

fn validate_description(contract: &RenderContract) -> Result<(), RenderError> {
    let chars = contract.description.chars().count();
    if !(DESCRIPTION_MIN_CHARS..=DESCRIPTION_MAX_CHARS).contains(&chars) {
        return Err(RenderError::new(
            "description_out_of_range",
            format!(
                "description is {chars} characters; expected \
                 {DESCRIPTION_MIN_CHARS}–{DESCRIPTION_MAX_CHARS}"
            ),
        ));
    }
    if contract.description.contains('"')
        || contract.description.contains('\n')
        || contract.description.contains('\r')
    {
        return Err(RenderError::new(
            "description_invalid",
            "description must be one line and carry no double quote — it is emitted inside a \
             <meta name=\"description\" content=\"…\"> manifest value",
        ));
    }
    Ok(())
}

/// `research:` must name the dossier path `research/<slug>.toml`; the checker requires it for
/// every article and refuses a path outside `research/*.toml`.
fn validate_research(contract: &RenderContract) -> Result<(), RenderError> {
    let research = contract.research.trim();
    if research.is_empty() {
        return Err(RenderError::new(
            "research_invalid",
            "research: names no dossier — every article names its dossier as research/<slug>.toml",
        ));
    }
    if !valid_research_path(research) {
        return Err(RenderError::new(
            "research_invalid",
            format!("research: '{research}' must be a relative path under research/*.toml"),
        ));
    }
    Ok(())
}

fn count_hashtags(text: &str) -> usize {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| Regex::new(r"#\w+").expect("hashtag regex"))
        .find_iter(text)
        .count()
}

/// `share-text:` must fit the checker's cap, hashtag bound and standalone rule.
fn validate_share(contract: &RenderContract) -> Result<(), RenderError> {
    let chars = contract.share_text.chars().count();
    if chars > 200 {
        return Err(RenderError::new(
            "share_text_too_long",
            format!("share-text is {chars} characters; the cap is 200"),
        ));
    }
    let hashtags = count_hashtags(&contract.share_text);
    if hashtags > 2 {
        return Err(RenderError::new(
            "share_text_hashtags",
            format!("share-text carries {hashtags} hashtags; the cap is 2"),
        ));
    }
    if contract
        .share_text
        .to_ascii_lowercase()
        .contains("this article")
    {
        return Err(RenderError::new(
            "share_text_self_reference",
            "share-text must stand alone and must not say 'this article'",
        ));
    }
    Ok(())
}

/// `scripts:` entries must be bare `.js` basenames (the checker's `scripts.basename`).
fn validate_scripts(contract: &RenderContract) -> Result<(), RenderError> {
    for entry in contract
        .scripts
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
    {
        if !entry.ends_with(".js") || entry.contains('/') {
            return Err(RenderError::new(
                "scripts_invalid",
                format!(
                    "scripts: '{entry}' must be a bare file name ending in .js (e.g. blog-filter.js)"
                ),
            ));
        }
    }
    Ok(())
}

fn validate_beats(draft: &Draft) -> Result<(), RenderError> {
    let ids: Vec<&str> = draft.beats.iter().map(|beat| beat.id.as_str()).collect();

    let missing: Vec<&str> = BEATS
        .iter()
        .copied()
        .filter(|id| !ids.contains(id))
        .collect();
    let unknown: Vec<&str> = ids
        .iter()
        .copied()
        .filter(|id| !BEATS.contains(id))
        .collect();
    let mut seen = BTreeSet::new();
    let duplicated = ids.iter().any(|id| !seen.insert(*id));

    if !missing.is_empty() || !unknown.is_empty() || duplicated {
        let mut message = String::from("the beat set is not the seven argument beats");
        if !missing.is_empty() {
            message.push_str(&format!("; missing: {}", missing.join(", ")));
        }
        if !unknown.is_empty() {
            message.push_str(&format!("; unknown: {}", unknown.join(", ")));
        }
        if duplicated {
            message.push_str("; a beat id is repeated");
        }
        return Err(RenderError::new("beats_missing", message));
    }

    if ids.as_slice() != BEATS.as_slice() {
        return Err(RenderError::new(
            "beats_out_of_order",
            format!("beats must appear in the fixed order: {}", BEATS.join(", ")),
        ));
    }
    Ok(())
}

fn validate_prose(contract: &RenderContract, draft: &Draft) -> Result<(), RenderError> {
    for beat in &draft.beats {
        if paragraphs(&beat.prose).is_empty() {
            return Err(RenderError::new(
                "empty_prose",
                format!("beat '{}' has no prose", beat.id),
            ));
        }
    }
    for question in &draft.questions {
        if paragraphs(&question.question).is_empty() {
            return Err(RenderError::new("empty_prose", "a question has no text"));
        }
        if paragraphs(&question.answer).is_empty() {
            return Err(RenderError::new("empty_prose", "an answer has no text"));
        }
    }

    let mut texts: Vec<(&str, &str)> = Vec::new();
    texts.push(("claim", contract.claim.as_str()));
    for beat in &draft.beats {
        texts.push((beat.id.as_str(), beat.prose.as_str()));
    }
    for question in &draft.questions {
        texts.push(("question", question.question.as_str()));
        texts.push(("answer", question.answer.as_str()));
    }

    for (label, text) in &texts {
        match scan_claim_markers(text) {
            Some(ClaimMarkerError::Unclosed(marker)) => {
                return Err(RenderError::new(
                    "claim_marker_unclosed",
                    format!("{label} carries an unclosed claim marker: {marker}"),
                ));
            }
            Some(ClaimMarkerError::Invalid(marker)) => {
                return Err(RenderError::new(
                    "claim_marker_invalid",
                    format!("{label} carries an invalid claim marker: {marker}"),
                ));
            }
            None => {}
        }
    }

    for (label, text) in &texts {
        if let Some(markup) = raw_html_markup(text) {
            return Err(RenderError::new(
                "raw_html_in_prose",
                format!(
                    "{label} prose carries raw HTML ({markup}); author plain prose and let the \
                     renderer escape it"
                ),
            ));
        }
    }

    for (label, text) in &texts {
        if let Some((quotation, words)) = overlong_quotation(text) {
            return Err(RenderError::new(
                "quotation_too_long",
                format!(
                    "{label} quotes {words} words; the cap is {MAX_QUOTE_WORDS}: \"{quotation}\""
                ),
            ));
        }
    }

    for (label, text) in &texts {
        if let Some(marker) = unclosed_citation(text) {
            return Err(RenderError::new(
                "citation_unclosed",
                format!("{label} carries an unclosed citation marker: {marker}"),
            ));
        }
    }

    let sources = source_set(contract);
    for (label, text) in &texts {
        for id in citation_ids(text) {
            if !sources.contains(id) {
                return Err(RenderError::new(
                    "citation_unregistered",
                    format!("{label} cites '{id}', which is not in the contract sources"),
                ));
            }
        }
    }

    Ok(())
}

fn validate_claim(contract: &RenderContract, draft: &Draft) -> Result<(), RenderError> {
    let Some(beat) = draft.beats.iter().find(|beat| beat.id == "claim") else {
        return Err(RenderError::new(
            "claim_absent_from_lede",
            "there is no claim beat to carry the lede",
        ));
    };
    if contract.claim.trim().is_empty() || !beat.prose.contains(contract.claim.as_str()) {
        return Err(RenderError::new(
            "claim_absent_from_lede",
            "the contract claim does not appear verbatim in the claim beat's prose",
        ));
    }
    let chars = contract.claim.chars().count();
    if chars > 200 {
        return Err(RenderError::new(
            "claim_too_long",
            format!("claim is {chars} characters; the cap is 200"),
        ));
    }
    if sentence_count(&contract.claim) != 1 {
        return Err(RenderError::new(
            "claim_sentences",
            "claim must be exactly one sentence",
        ));
    }
    Ok(())
}

fn validate_questions(draft: &Draft) -> Result<(), RenderError> {
    let count = draft.questions.len();
    if !(3..=5).contains(&count) {
        return Err(RenderError::new(
            "questions_out_of_range",
            format!("{count} question pairs; expected 3 to 5"),
        ));
    }
    Ok(())
}

/// Refuse the figure splice unless every marker names a supplied figure, sits in that figure's
/// assigned beat, and closes; and every supplied figure is referenced by a marker.
fn validate_figures(draft: &Draft, figures: &[SplicedFigure]) -> Result<(), RenderError> {
    let mut referenced: Vec<&str> = Vec::new();
    for beat in &draft.beats {
        for id in figure_marker_ids(&beat.prose, &beat.id)? {
            let Some(figure) = figures.iter().find(|figure| figure.id.as_str() == id) else {
                return Err(RenderError::new(
                    "figure_unknown",
                    format!(
                        "beat '{}' refers to figure '{id}', which is not supplied",
                        beat.id
                    ),
                ));
            };
            if figure.beat != beat.id {
                return Err(RenderError::new(
                    "figure_unassigned",
                    format!(
                        "figure '{id}' is assigned to beat '{}' but its marker sits in beat '{}'",
                        figure.beat, beat.id
                    ),
                ));
            }
            referenced.push(id);
        }
    }
    for figure in figures {
        if !referenced.contains(&figure.id.as_str()) {
            return Err(RenderError::new(
                "figure_unreferenced",
                format!(
                    "figure '{}' is supplied but no marker refers to it",
                    figure.id
                ),
            ));
        }
    }
    Ok(())
}

// ── rendering ─────────────────────────────────────────────────────────────────────────

/// The complete manifest the pinned checker requires, in a deterministic key order: every blog
/// key, `desc` as the full `<meta name="description" content="…">` tag, `research` naming the
/// dossier, and all ten remaining site keys (see `crates/blog/src/manifest.rs`).
fn manifest_fields(contract: &RenderContract, share_text: &str) -> Vec<(&'static str, String)> {
    let desc = format!(
        r#"<meta name="description" content="{}">"#,
        contract.description
    );
    vec![
        ("title", contract.title.clone()),
        ("desc", desc),
        ("claim", contract.claim.clone()),
        ("series", contract.series.clone()),
        ("audience", contract.audience.clone()),
        ("roles", contract.roles.clone()),
        ("topics", contract.topics.clone()),
        ("rqs", contract.rqs.clone()),
        ("evidence", contract.evidence.clone()),
        ("sources", contract.sources.clone()),
        ("research", contract.research.trim().to_owned()),
        ("published", contract.published.clone()),
        ("updated", contract.updated.clone()),
        ("og-slug", contract.og_slug.clone()),
        ("share-text", share_text.to_owned()),
        ("robots", contract.robots.clone()),
        ("theme", contract.theme.clone()),
        ("fonts", contract.fonts.clone()),
        ("stylesheets", contract.stylesheets.clone()),
        ("nav", contract.nav.clone()),
        ("footer", contract.footer.clone()),
        ("brand-title", contract.brand_title.clone()),
        ("brand-sub", contract.brand_sub.clone()),
        ("scripts", contract.scripts.clone()),
        ("mode", contract.mode.clone()),
    ]
}

/// Strip internal claim markers, escape, then substitute citation markers — in that order, so a
/// marker is never escaped and the injected span is never escaped again.
fn render_prose(text: &str) -> String {
    substitute_cites(&escape_html(&strip_claim_markers(text)))
}

/// The standard HTML element names, including the legacy presentational elements and the
/// HTML-embedded `svg`/`math` roots. A tag naming one of these elements is raw HTML markup;
/// angle-bracket prose naming anything else (`presence:<tenant>`, `x < 60`, `<https://…>`) is
/// plain text the renderer escapes.
const HTML_TAG_NAMES: &[&str] = &[
    "a",
    "abbr",
    "acronym",
    "address",
    "applet",
    "area",
    "article",
    "aside",
    "audio",
    "b",
    "base",
    "basefont",
    "bdi",
    "bdo",
    "bgsound",
    "big",
    "blink",
    "blockquote",
    "body",
    "br",
    "button",
    "canvas",
    "caption",
    "center",
    "cite",
    "code",
    "col",
    "colgroup",
    "data",
    "datalist",
    "dd",
    "del",
    "details",
    "dfn",
    "dialog",
    "dir",
    "div",
    "dl",
    "dt",
    "em",
    "embed",
    "fieldset",
    "figcaption",
    "figure",
    "font",
    "footer",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hgroup",
    "hr",
    "html",
    "i",
    "iframe",
    "img",
    "input",
    "ins",
    "isindex",
    "kbd",
    "keygen",
    "label",
    "legend",
    "li",
    "link",
    "listing",
    "main",
    "map",
    "mark",
    "marquee",
    "math",
    "menu",
    "menuitem",
    "meta",
    "meter",
    "nav",
    "nobr",
    "noembed",
    "noframes",
    "noscript",
    "object",
    "ol",
    "optgroup",
    "option",
    "output",
    "p",
    "param",
    "picture",
    "plaintext",
    "pre",
    "progress",
    "q",
    "rb",
    "rp",
    "rt",
    "rtc",
    "ruby",
    "s",
    "samp",
    "script",
    "search",
    "section",
    "select",
    "slot",
    "small",
    "source",
    "spacer",
    "span",
    "strike",
    "strong",
    "style",
    "sub",
    "summary",
    "sup",
    "svg",
    "table",
    "tbody",
    "td",
    "template",
    "textarea",
    "tfoot",
    "th",
    "thead",
    "time",
    "title",
    "tr",
    "track",
    "tt",
    "u",
    "ul",
    "var",
    "video",
    "wbr",
    "xmp",
];

/// The HTML boolean attributes (a bare attribute name with no `=value`). A start tag whose
/// attribute list is only `name=value` pairs and these boolean names is genuine markup; prose
/// such as `a <b and c> d` has words that are not HTML attributes and stays plain text.
const HTML_BOOLEAN_ATTRIBUTES: &[&str] = &[
    "allowfullscreen",
    "async",
    "autofocus",
    "autoplay",
    "checked",
    "controls",
    "default",
    "defer",
    "disabled",
    "download",
    "formnovalidate",
    "hidden",
    "inert",
    "ismap",
    "itemscope",
    "loop",
    "multiple",
    "muted",
    "nomodule",
    "novalidate",
    "open",
    "playsinline",
    "popover",
    "readonly",
    "required",
    "reversed",
    "selected",
    "shadowrootclonable",
    "shadowrootdelegatesfocus",
    "shadowrootserializable",
];

/// The first raw HTML markup in `text`, if any: a start or end tag naming a standard HTML element,
/// an HTML comment, or a `<!…>` declaration such as `<!DOCTYPE html>`. A start tag is only markup
/// when it closes with `>` and its attributes are `name=value` pairs or HTML boolean attributes,
/// so a spaced comparison like `a <b and c> d` is plain prose.
fn raw_html_markup(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'<' {
            index += 1;
            continue;
        }
        let start = index;
        let mut cursor = index + 1;
        if cursor < bytes.len() && bytes[cursor] == b'!' {
            let after = &text[cursor + 1..];
            if after.starts_with("--")
                || after.starts_with('[')
                || after
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic())
            {
                let end = text[cursor..]
                    .find('>')
                    .map(|offset| cursor + offset + 1)
                    .unwrap_or(cursor + 1);
                return Some(&text[start..end]);
            }
            index += 1;
            continue;
        }
        let closing = cursor < bytes.len() && bytes[cursor] == b'/';
        if closing {
            cursor += 1;
        }
        let name_start = cursor;
        while cursor < bytes.len() && bytes[cursor].is_ascii_alphanumeric() {
            cursor += 1;
        }
        if cursor == name_start || !bytes[name_start].is_ascii_alphabetic() {
            index += 1;
            continue;
        }
        let name = &text[name_start..cursor];
        if !HTML_TAG_NAMES
            .iter()
            .any(|tag| tag.eq_ignore_ascii_case(name))
        {
            index += 1;
            continue;
        }
        if closing {
            let mut end = cursor;
            while end < bytes.len() && bytes[end].is_ascii_whitespace() {
                end += 1;
            }
            if end < bytes.len() && bytes[end] == b'>' {
                return Some(&text[start..=end]);
            }
            index += 1;
            continue;
        }
        let tag_end = loop {
            while cursor < bytes.len()
                && (bytes[cursor].is_ascii_whitespace() || bytes[cursor] == b'/')
            {
                cursor += 1;
            }
            if cursor < bytes.len() && bytes[cursor] == b'>' {
                break Some(cursor);
            }
            if cursor >= bytes.len() || !bytes[cursor].is_ascii_alphabetic() {
                break None;
            }
            let attr_start = cursor;
            while cursor < bytes.len()
                && (bytes[cursor].is_ascii_alphanumeric()
                    || matches!(bytes[cursor], b'_' | b':' | b'.' | b'-'))
            {
                cursor += 1;
            }
            let attr_name = &text[attr_start..cursor];
            let mut after_name = cursor;
            while after_name < bytes.len() && bytes[after_name].is_ascii_whitespace() {
                after_name += 1;
            }
            if after_name < bytes.len() && bytes[after_name] == b'=' {
                cursor = after_name + 1;
                while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                if cursor >= bytes.len() || bytes[cursor] == b'>' {
                    break None;
                }
                if matches!(bytes[cursor], b'"' | b'\'') {
                    let quote = bytes[cursor];
                    cursor += 1;
                    let mut closed = false;
                    while cursor < bytes.len() {
                        if bytes[cursor] == quote {
                            cursor += 1;
                            closed = true;
                            break;
                        }
                        cursor += 1;
                    }
                    if !closed {
                        break None;
                    }
                } else {
                    while cursor < bytes.len()
                        && !bytes[cursor].is_ascii_whitespace()
                        && bytes[cursor] != b'>'
                    {
                        cursor += 1;
                    }
                }
            } else if HTML_BOOLEAN_ATTRIBUTES
                .iter()
                .any(|attr| attr.eq_ignore_ascii_case(attr_name))
            {
                // Keep `cursor` at the end of the name so the loop consumes the following
                // whitespace or `>`; `after_name` only tested for a `=value`.
            } else {
                break None;
            }
            if cursor < bytes.len()
                && !bytes[cursor].is_ascii_whitespace()
                && !matches!(bytes[cursor], b'/' | b'>')
            {
                break None;
            }
        };
        if let Some(end) = tag_end {
            return Some(&text[start..=end]);
        }
        index += 1;
    }
    None
}

/// Escape the three characters that can open markup. Quotes are left alone; the renderer never
/// emits authored quotes as attributes.
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(character),
        }
    }
    out
}

/// Replace every `{{cite:<text>}}` marker in already-escaped text with a cite span. The marker
/// does not survive; the span's text is the escaped marker body, once.
fn substitute_cites(escaped: &str) -> String {
    const OPEN: &str = "{{cite:";

    let mut out = String::with_capacity(escaped.len());
    let mut rest = escaped;
    while let Some(start) = rest.find(OPEN) {
        out.push_str(&rest[..start]);
        let after = &rest[start + OPEN.len()..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let inner = after[..end].trim();
        out.push_str("<span class=\"cite\">(");
        out.push_str(inner);
        out.push_str(")</span>");
        let after_marker = &after[end + 2..];
        let without_spaces = after_marker.trim_start_matches([' ', '\t']);
        rest = if matches!(
            without_spaces.chars().next(),
            Some(',' | '.' | ';' | ':' | '!' | '?' | ')' | ']' | '}')
        ) {
            without_spaces
        } else {
            after_marker
        };
    }
    out.push_str(rest);
    out
}

/// Split prose into paragraphs on blank lines. A run of non-blank lines is one paragraph; the
/// paragraph's internal newlines are preserved for the HTML to collapse.
fn paragraphs(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                out.push(current.join("\n").trim().to_string());
                current.clear();
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        out.push(current.join("\n").trim().to_string());
    }
    out
}

/// The opening delimiter of a figure marker.
const FIGURE_OPEN: &str = "{{figure:";

/// The ids of every closed `{{figure:<id>}}` marker in `text`, in author order. An opening
/// delimiter with no closing `}}` is refused as `figure_marker_survives`.
fn figure_marker_ids<'a>(text: &'a str, label: &str) -> Result<Vec<&'a str>, RenderError> {
    let mut ids = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(FIGURE_OPEN) {
        let after = &rest[start + FIGURE_OPEN.len()..];
        let Some(end) = after.find("}}") else {
            return Err(RenderError::new(
                "figure_marker_survives",
                format!(
                    "{label} carries an unclosed figure marker: {}",
                    &rest[start..]
                ),
            ));
        };
        ids.push(after[..end].trim());
        rest = &after[end + 2..];
    }
    Ok(ids)
}

/// Remove every `{{cite:...}}` marker from raw prose, keeping the surrounding text intact.
fn strip_cite_markers(text: &str) -> String {
    const OPEN: &str = "{{cite:";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        out.push_str(&rest[..start]);
        let after = &rest[start + OPEN.len()..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let mut remaining = &after[end + 2..];
        rejoin_around_removed_marker(&mut out, &mut remaining);
        rest = remaining;
    }
    out.push_str(rest);
    out
}

/// Split authored prose into whitespace-normalized sentences on the same punctuation boundary the
/// checker's sentence count uses (`[.!?]` followed by whitespace or end of text).
fn article_sentences(draft: &Draft) -> Vec<String> {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let splitter =
        RE.get_or_init(|| Regex::new(r"[.!?](?:\s|$)").expect("sentence boundary regex"));
    let mut sentences = Vec::new();
    for beat in &draft.beats {
        for paragraph in paragraphs(&beat.prose) {
            let cleaned =
                strip_cite_markers(&strip_claim_markers(&strip_figure_markers(&paragraph)));
            let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
            let mut start = 0usize;
            for boundary in splitter.find_iter(&collapsed) {
                let end = boundary.start() + 1;
                let sentence = collapsed[start..end].trim();
                if !sentence.is_empty() {
                    sentences.push(sentence.to_owned());
                }
                start = boundary.end();
            }
            let tail = collapsed[start..].trim();
            if !tail.is_empty() {
                sentences.push(tail.to_owned());
            }
        }
    }
    sentences
}

/// Separate a share-text value into its sentence body and trailing hashtag tokens.
fn split_share_hashtags(text: &str) -> (String, Vec<&str>) {
    let mut words = Vec::new();
    let mut hashtags = Vec::new();
    for word in text.split_whitespace() {
        let is_hashtag = word.len() > 1
            && word.starts_with('#')
            && word[1..]
                .chars()
                .all(|ch| ch.is_alphanumeric() || ch == '_');
        if is_hashtag {
            hashtags.push(word);
        } else {
            words.push(word);
        }
    }
    (words.join(" "), hashtags)
}

/// BLOG-SPEC §10 / row 36: `share-text` carries a sentence from the article rather than a
/// paraphrase. A generated share text that already matches a sentence is kept; otherwise the
/// contract's one-sentence claim (repeated verbatim in the lede by `validate_claim`) is used,
/// keeping up to two hashtags from the generated value when the 200-character cap allows.
fn effective_share_text(contract: &RenderContract, draft: &Draft) -> String {
    let original = contract.share_text.trim();
    let sentences = article_sentences(draft);
    let (body, hashtags) = split_share_hashtags(original);
    if !body.is_empty() && sentences.iter().any(|sentence| sentence == &body) {
        return original.to_owned();
    }
    let claim = contract
        .claim
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut share = if claim.is_empty() || claim.chars().count() > 200 {
        sentences
            .iter()
            .find(|sentence| {
                sentence.chars().count() <= 200
                    && !sentence.to_ascii_lowercase().contains("this article")
            })
            .cloned()
            .unwrap_or_else(|| original.to_owned())
    } else {
        claim
    };
    for tag in hashtags {
        let candidate = format!("{share} {tag}");
        if candidate.chars().count() <= 200 {
            share = candidate;
        }
    }
    share
}

/// Remove every `{{figure:<id>}}` marker from raw prose. The figure element is emitted separately,
/// so the marker never reaches the escaped paragraph.
fn strip_figure_markers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(FIGURE_OPEN) {
        out.push_str(&rest[..start]);
        let after = &rest[start + FIGURE_OPEN.len()..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let mut remaining = &after[end + 2..];
        rejoin_around_removed_marker(&mut out, &mut remaining);
        rest = remaining;
    }
    out.push_str(rest);
    out
}

/// Drop horizontal whitespace at the end of `out`.
fn trim_trailing_horizontal(out: &mut String) {
    while out.ends_with(' ') || out.ends_with('\t') {
        out.pop();
    }
}

/// Rejoin prose around a marker that has been stripped, so removing the marker never leaves a
/// stray space before punctuation (`projection ,`) or a doubled space (`presence  and`).
///
/// Only the boundary the marker occupied is touched: no other whitespace in the prose changes,
/// and a newline is never inserted or removed. `rest` is the text after the marker; the helper
/// consumes the horizontal whitespace it absorbs.
fn rejoin_around_removed_marker(out: &mut String, rest: &mut &str) {
    let after_spaces = rest.trim_start_matches([' ', '\t']);
    let had_left_space = out.ends_with(' ') || out.ends_with('\t');
    let had_right_space = after_spaces.len() != rest.len();
    let next = after_spaces.chars().next();
    let before_punctuation = matches!(
        next,
        Some(',' | '.' | ';' | ':' | '!' | '?' | ')' | ']' | '}')
    );
    if before_punctuation {
        trim_trailing_horizontal(out);
        *rest = after_spaces;
        return;
    }
    if had_left_space || had_right_space {
        trim_trailing_horizontal(out);
        *rest = after_spaces;
        if let Some(next) = next
            && next != '\n'
            && !out.is_empty()
            && !out.ends_with('\n')
            && !out.ends_with(['(', '['])
        {
            out.push(' ');
        }
    }
}

/// The exact `<figure>` element for a spliced figure. `markup` is a committed, reviewed render and
/// is inserted verbatim; the alt text is escaped. The kind label is the constant "Figure" because
/// the splice needs no kind — the typed plan owns it.
fn figure_element(figure: &SplicedFigure) -> String {
    let mut out = String::new();
    out.push_str("<figure class=\"figure\" id=\"");
    out.push_str(&figure.id);
    out.push_str("\"><figcaption><span class=\"figure-kind\">Figure</span> ");
    out.push_str("<span class=\"figure-alt\">");
    out.push_str(&escape_html(&figure.alt));
    out.push_str("</span></figcaption>");
    out.push_str(&figure.markup);
    out.push_str("</figure>");
    out
}

// ── prose inspection helpers ─────────────────────────────────────────────────────────

/// The first quoted segment longer than [`MAX_QUOTE_WORDS`], with its word count.
fn overlong_quotation(text: &str) -> Option<(&str, usize)> {
    for chunk in text.split('"').skip(1).step_by(2) {
        let words = chunk.split_whitespace().count();
        if words > MAX_QUOTE_WORDS {
            return Some((chunk, words));
        }
    }
    None
}

/// The declared source ids, parsed the way the contract parses `sources:` (comma-separated,
/// with `none` meaning none).
fn source_set(contract: &RenderContract) -> BTreeSet<&str> {
    contract
        .sources
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty() && *id != "none")
        .collect()
}

/// The author's unclosed `{{cite:` marker, if the text carries one.
fn unclosed_citation(text: &str) -> Option<&str> {
    const OPEN: &str = "{{cite:";

    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        match after.find("}}") {
            Some(end) => rest = &after[end + 2..],
            None => return Some(&rest[start..]),
        }
    }
    None
}

/// The source id of every `{{cite:<id>, …}}` marker in `text`, in order.
fn citation_ids(text: &str) -> Vec<&str> {
    const OPEN: &str = "{{cite:";

    let mut ids = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let Some(end) = after.find("}}") else {
            break;
        };
        let id = after[..end].split(',').next().unwrap_or("").trim();
        ids.push(id);
        rest = &after[end + 2..];
    }
    ids
}

/// A malformed internal `{{claim:<stable-id>}}` marker.
enum ClaimMarkerError<'a> {
    /// The marker has no closing `}}` before the next `{{` or end of text.
    Unclosed(&'a str),
    /// The marker body is empty or not a stable id.
    Invalid(&'a str),
}

/// Whether a claim marker body is a stable claim id (letters, digits, `_`, `-`, `.`, `:`).
fn claim_marker_id_valid(id: &str) -> bool {
    !id.is_empty()
        && id.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.' | ':')
        })
}

/// Scan every `{{claim:` marker, refusing an unclosed marker before another `{{` or an invalid
/// body instead of letting it swallow a following citation/figure marker.
fn scan_claim_markers(text: &str) -> Option<ClaimMarkerError<'_>> {
    const OPEN: &str = "{{claim:";

    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let close = after.find("}}");
        let nested = after.find("{{");
        let closed_before_nested = match (close, nested) {
            (Some(_), None) => true,
            (Some(end), Some(open)) => end < open,
            _ => false,
        };
        match close {
            Some(end) if closed_before_nested => {
                let id = after[..end].trim();
                if !claim_marker_id_valid(id) {
                    return Some(ClaimMarkerError::Invalid(
                        &rest[start..start + OPEN.len() + end + 2],
                    ));
                }
                rest = &after[end + 2..];
            }
            _ => return Some(ClaimMarkerError::Unclosed(&rest[start..])),
        }
    }
    None
}

/// Remove every closed `{{claim:<stable-id>}}` internal marker from raw prose. Claim markers are
/// authoring metadata read by `blog.claim_map`; they never render into the published article.
fn strip_claim_markers(text: &str) -> String {
    const OPEN: &str = "{{claim:";

    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        out.push_str(&rest[..start]);
        let after = &rest[start + OPEN.len()..];
        let close = after.find("}}");
        let nested = after.find("{{");
        let closed_before_nested = match (close, nested) {
            (Some(_), None) => true,
            (Some(end), Some(open)) => end < open,
            _ => false,
        };
        match close {
            Some(end) if closed_before_nested => {
                let mut remaining = &after[end + 2..];
                rejoin_around_removed_marker(&mut out, &mut remaining);
                rest = remaining;
            }
            _ => {
                out.push_str(&rest[start..]);
                return out;
            }
        }
    }
    out.push_str(rest);
    out
}
