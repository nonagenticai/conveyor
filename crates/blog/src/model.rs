//! The dossier shape — the TOML the site repository already reads at `docs/blog/research/<slug>.toml`.
//!
//! `deny_unknown_fields` everywhere: a typo'd key is a parse error, never silently dropped
//! evidence. The stable id is assigned by [`crate::merge`] and is a function of the claim's
//! content, never of its position.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{BlogError, normalize, sha256_hex};

/// The longest quote a claim may carry, in consecutive words (§5).
pub const MAX_QUOTE_WORDS: usize = 15;

/// The five artefact kinds a claim may cite (§5).
pub const ARTEFACT_KINDS: [&str; 5] = [
    "repo_path",
    "pull_request",
    "migration",
    "metric",
    "deployment",
];

/// One dossier document.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Dossier {
    /// The article this evidence serves.
    pub meta: Meta,
    /// One entry per source. Merged dossiers carry the union.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source: Vec<Source>,
    /// Conveyor claims attributed to the repository artefact (source-less evidence).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conveyor_claim: Vec<ConveyorClaim>,
    /// Claims about conveyor itself, each resolved to a claim in `source` or `conveyor_claim`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artefact: Vec<Artefact>,
    /// What the dossier cannot yet answer. A frontier step receives these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open_question: Vec<OpenQuestion>,
}

impl Dossier {
    /// Parse a dossier document.
    pub fn parse_toml(text: &str) -> Result<Self, BlogError> {
        Ok(toml::from_str(text)?)
    }

    /// Render this dossier as TOML (the canonical form is [`crate::export`]'s).
    pub fn to_toml(&self) -> Result<String, BlogError> {
        Ok(toml::to_string(self)?)
    }

    /// Every claim, with its source id, in document order.
    pub fn claims(&self) -> impl Iterator<Item = (&str, &SourceClaim)> {
        self.source.iter().flat_map(|source| {
            source
                .claim
                .iter()
                .map(move |claim| (source.id.as_str(), claim))
        })
    }

    /// The canonical bytes of this dossier — what its sha256 is taken over.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, BlogError> {
        Ok(self.to_toml()?.into_bytes())
    }

    /// The sha256 of the canonical bytes.
    pub fn sha256(&self) -> Result<String, BlogError> {
        Ok(sha256_hex(&self.canonical_bytes()?))
    }
}

/// The article's identity and its research questions.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Meta {
    /// The article slug; unique per site.
    pub slug: String,
    /// The working title.
    pub title: String,
    /// The series this article belongs to (§2), when one is fixed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    /// `RQ-n:stance` entries (§6).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rqs: Vec<String>,
}

/// One source and its claims.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The source id; it must resolve in `sources.toml`.
    pub id: String,
    /// The source kind (`primary`/`secondary`, or the `research.*` kind it was built from).
    ///
    /// R03 (#1941): this is the minimal source-level discriminator §4 needs — a book is a
    /// secondary source, so a `kind = "secondary"` source is a captured secondary. Defaulted so
    /// the live corpus, which carries no source kind, parses unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The captured page, when the source was built from a `research.*` capture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The captured evidence document, when the source was built from one (stored as a string so
    /// the pure model keeps no `uuid` dependency).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// The claims drawn from this source.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claim: Vec<SourceClaim>,
}

/// One claim about conveyor itself, attributed to its repository artefact rather than an
/// external subscription source. Its stable id is assigned by merge like a source claim's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConveyorClaim {
    /// The claim text.
    pub text: String,
    /// Assigned by merge; never hand-edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stable_id: Option<String>,
}

impl ConveyorClaim {
    /// The deterministic content id: `c` + the first 12 hex of sha256 over the slug and normalized
    /// text. A conveyor claim has no external source identity, so the text is its identity.
    pub fn content_id(&self, slug: &str) -> String {
        let material = format!("{}\u{1f}conveyor\u{1f}{}", slug, normalize(&self.text));
        let hex = sha256_hex(material.as_bytes());
        format!("c{}", &hex[..12])
    }
}

/// One claim about one source.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceClaim {
    /// The claim, in the author's words.
    pub text: String,
    /// The chapters the claim draws on — required for every source claim.
    ///
    /// The live corpus (`docs/blog/research/*.toml`) spells this as one string (`ch. 8`); the
    /// model keeps that spelling so export round-trips byte-for-byte with the site.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub chapters: String,
    /// The cited page span (`pp. 128–131`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<String>,
    /// `primary` or `secondary`; overrides the source registry's kind (§5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// A section locator for a secondary source (a captured blog, review or talk).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sections: Option<String>,
    /// The captured source page this claim rests on; homepage `check_dossier` requires it for a
    /// secondary claim. Defaulted and omitted when absent so the existing corpus parses and
    /// exports unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// A bounded quotation (≤ [`MAX_QUOTE_WORDS`] words).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// The page the quotation appears on — required when `quote` is present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    /// Assigned by merge; never hand-edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stable_id: Option<String>,
}

impl SourceClaim {
    /// The dedupe key: the source, the chapters, the page span and the quote (or, when there is
    /// no quote, the claim text), plus its `sections` and `url` when present. Two rows with the
    /// same key are the same evidence.
    pub fn dedupe_key(&self, source_id: &str) -> String {
        let quote = self.quote.as_deref().unwrap_or(self.text.as_str());
        let mut key = format!(
            "{}\u{1f}{}\u{1f}{}\u{1f}{}",
            source_id,
            normalize(&self.chapters),
            normalize(self.pages.as_deref().unwrap_or("")),
            normalize(quote)
        );
        append_identity_field(&mut key, "sections", self.sections.as_deref());
        append_identity_field(&mut key, "url", self.url.as_deref());
        key
    }

    /// The deterministic content id: `c` + the first 12 hex of sha256 over
    /// `(slug, source_id, chapters, pages, normalized quote/text)` and, when present, the
    /// trimmed `sections` and `url`. Absent fields append nothing, so a legacy claim without
    /// either keeps its exact content-addressed id.
    pub fn content_id(&self, slug: &str, source_id: &str) -> String {
        let quote = self.quote.as_deref().unwrap_or(self.text.as_str());
        let mut material = format!(
            "{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}",
            slug,
            source_id,
            self.chapters,
            self.pages.as_deref().unwrap_or(""),
            normalize(quote)
        );
        append_identity_field(&mut material, "sections", self.sections.as_deref());
        append_identity_field(&mut material, "url", self.url.as_deref());
        let hex = sha256_hex(material.as_bytes());
        format!("c{}", &hex[..12])
    }

    /// The words in the quote, split on whitespace.
    pub fn quote_words(&self) -> usize {
        self.quote
            .as_deref()
            .map(|quote| quote.split_whitespace().count())
            .unwrap_or(0)
    }
}

/// Append a labelled identity component for an optional claim field when it is present and
/// non-blank. Nothing is appended for an absent field, preserving legacy claim keys and ids.
fn append_identity_field(target: &mut String, label: &str, value: Option<&str>) {
    if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
        target.push('\u{1f}');
        target.push_str(label);
        target.push('=');
        target.push_str(value);
    }
}

/// One claim about conveyor itself, resolved to the `source` claim that carries it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Artefact {
    /// The claim text (pilot) or the assigned stable id (corpus mode). Defaulted so a missing
    /// one is a named validation error, exactly as `scripts/research.py` names it, rather than
    /// a parse failure that hides the other violations.
    #[serde(default)]
    pub claim: String,
    /// One of [`ARTEFACT_KINDS`], when the author names it. The live corpus predates the field;
    /// it is validated when present and never invented by export.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The repo path, PR, migration, metric or deployment this claim points at.
    #[serde(default, rename = "ref")]
    pub reference: String,
    /// The observation date, ISO `YYYY-MM-DD`. Defaulted for the same reason as `claim`: an
    /// undated artefact is a refusal the validator names, not an unparseable document.
    #[serde(default)]
    pub date: String,
    /// Free text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A question the dossier cannot yet answer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpenQuestion {
    /// The question.
    pub text: String,
}

/// True when `text` names a page or a page range — the site's `PAGES_RE`/`BARE_PAGES_RE` rule:
/// a digit run (optionally two joined by a dash), with or without a `p.`/`pp.` prefix.
pub fn has_pages(text: &str) -> bool {
    text.chars().any(|ch| ch.is_ascii_digit())
}

/// True when `text` names a chapter — the site's `CHAPTER_RE` rule: a standalone
/// `ch`/`chapter`/`chapters` marker at a word boundary, an optional dot, whitespace, then a
/// chapter token (`ch. 8`, `Chapter 12`, `CH 4`). A `ch` substring inside a hostname or path
/// (`web.archive.org`) is not a chapter locator.
pub fn has_chapter(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut at = 0;
    while let Some(found) = lower[at..].find("ch") {
        let start = at + found;
        at = start + 2;
        if start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
            continue;
        }
        let mut end = start + 2;
        if bytes[end..].starts_with(b"apter") {
            end += 5;
            if bytes.get(end) == Some(&b's') {
                end += 1;
            }
        }
        if bytes
            .get(end)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            continue;
        }
        if bytes.get(end) == Some(&b'.') {
            end += 1;
        }
        while bytes.get(end).is_some_and(|b| b.is_ascii_whitespace()) {
            end += 1;
        }
        if bytes
            .get(end)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            return true;
        }
    }
    false
}

/// True when `date` is a valid ISO `YYYY-MM-DD` calendar date.
pub fn is_iso_date(date: &str) -> bool {
    let bytes = date.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        date[0..4].parse::<i32>(),
        date[5..7].parse::<u32>(),
        date[8..10].parse::<u32>(),
    ) else {
        return false;
    };
    if !(1..=12).contains(&month) {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}
