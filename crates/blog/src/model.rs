//! B04 (#1716) — the typed dossier and its deterministic identity.
//!
//! The dossier is the article's evidence ledger. Its on-disk interchange is the TOML the site
//! repository expects at `docs/blog/research/<slug>.toml`; its in-memory form here is the same
//! shape, typed. The shape is **verified against the live corpora** (homepage commit
//! `e181075b3bc3`, `docs/blog/research/*.toml`):
//!
//! * `chapters` and `pages` are **strings**, not lists. The pinned Python validator
//!   (`scripts/research.py:_chapter`/`_pages`) passes each to `re.search`; a list would raise
//!   `TypeError`. The plan's illustrative `chapters = ["ch. 12", …]` is therefore not the live
//!   format — resolving open question 1 in favour of the pinned checker.
//! * `page` (singular, an integer) is the quote's own page and is required when a `quote` is
//!   present.
//! * `[[artefact]].claim` carries the conveyor claim's **text** in the pilot; [`merge`] assigns
//!   its stable id. In corpus mode it carries the assigned `stable_id` (open question 5).
//!
//! The crate is pure: no clock, no filesystem, no environment. Identity is content-addressed,
//! so the same bytes always yield the same `sha256` and the same [`content_document_id`].

use std::fmt::Write as _;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// A quote may not exceed this many consecutive words (BLOG-SPEC §4).
pub const MAX_QUOTE_WORDS: usize = 15;

/// The five artefact kinds of BLOG-SPEC §5.
pub const CLAIM_KINDS: [&str; 5] = [
    "repo_path",
    "pull_request",
    "migration",
    "metric",
    "deployment",
];

/// The dossier header.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Meta {
    /// The dossier slug (`docs/blog/research/<slug>.toml`). Required by the validator.
    #[serde(default)]
    pub slug: String,
    /// The working title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The article series (`origins`, `development`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    /// The research questions in `RQ-n:stance` form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rqs: Vec<String>,
}

/// One cited source and its claims.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Source {
    /// The source id; must resolve in `docs/blog/sources.toml`.
    #[serde(default)]
    pub id: String,
    /// The claims drawn from this source. Required by the validator.
    #[serde(default)]
    pub claim: Vec<SourceClaim>,
}

/// One claim drawn from a cited source.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourceClaim {
    /// The paraphrased claim. Required by the validator.
    #[serde(default)]
    pub text: String,
    /// The chapter(s), a string such as `"ch. 8"` (`_chapter` reads the first token).
    #[serde(default)]
    pub chapters: String,
    /// The page or page range, a string such as `"pp. 66–67"` (`_pages` reads the span).
    #[serde(default)]
    pub pages: String,
    /// An optional verbatim quote, at most [`MAX_QUOTE_WORDS`] words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// The quote's own page; required when `quote` is present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

/// One dated artefact supporting a conveyor claim.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Artefact {
    /// The conveyor claim text (pilot) or the assigned `stable_id` (corpus mode).
    #[serde(default)]
    pub claim: String,
    /// One of [`CLAIM_KINDS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The reference: repo path@commit, PR, run id, or metric+date.
    #[serde(default, rename = "ref")]
    pub ref_: String,
    /// The observation date, ISO `YYYY-MM-DD`.
    #[serde(default)]
    pub date: String,
    /// An optional note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One open question the dossier records.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OpenQuestion {
    /// The question text.
    #[serde(default)]
    pub text: String,
}

/// The typed dossier: the interchange record and the merged model are one shape.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Dossier {
    /// The header. Absent only in a partial evidence document that merge must combine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    /// Cited sources.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source: Vec<Source>,
    /// Dated artefacts for conveyor claims.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artefact: Vec<Artefact>,
    /// Open questions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open_question: Vec<OpenQuestion>,
}

/// One claim's stable identity, as merge and export see it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClaimId {
    /// `c` + 12 lowercase hex of the content digest.
    pub stable_id: String,
    /// The cited source id; `None` for a conveyor claim (an artefact's claim).
    pub source_id: Option<String>,
    /// The claim text as it appears in the dossier.
    pub text: String,
}

/// The dossier slug, or the empty string when no header is present.
pub fn dossier_slug(dossier: &Dossier) -> &str {
    dossier
        .meta
        .as_ref()
        .map(|meta| meta.slug.as_str())
        .unwrap_or("")
}

/// Collapse whitespace runs to one space and case-fold. Shared by the dedupe key and the
/// stable id, so "two  spaces" and "Two Spaces" are the same claim.
pub fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Lower-case hex SHA-256 of arbitrary bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// A content-addressed document id: UUIDv5 over the content's SHA-256.
///
/// The pilot is documents-only, so the pure engine names the document it produced. B01 replaces
/// this with the store-assigned id when it persists the bytes; until then the id is stable for
/// the same content and different for different content — which is exactly what the slice
/// contract asserts.
pub fn content_document_id(sha256: &str) -> Uuid {
    Uuid::new_v5(&Uuid::NAMESPACE_OID, sha256.as_bytes())
}

/// The stable id of a claim: `c` + 12 hex of SHA-256 over
/// `(dossier_slug, source_id, chapters, pages, normalized quote/text)` (B04 plan § Target design).
pub fn claim_stable_id(
    slug: &str,
    source_id: Option<&str>,
    chapters: &str,
    pages: &str,
    quote_or_text: &str,
) -> String {
    stable_id('c', slug, source_id, chapters, pages, quote_or_text)
}

/// The stable id of an open question: `q` + 12 hex over `(slug, normalized text)`.
pub fn question_stable_id(slug: &str, text: &str) -> String {
    stable_id('q', slug, None, "", "", text)
}

fn stable_id(
    prefix: char,
    slug: &str,
    source_id: Option<&str>,
    chapters: &str,
    pages: &str,
    quote_or_text: &str,
) -> String {
    let chapters = normalize(chapters);
    let pages = normalize(pages);
    let text = normalize(quote_or_text);
    let mut hasher = Sha256::new();
    // Length-prefix every field so `("ab","c")` cannot collide with `("a","bc")`.
    for field in [
        slug,
        source_id.unwrap_or(""),
        chapters.as_str(),
        pages.as_str(),
        text.as_str(),
    ] {
        hasher.update((field.len() as u64).to_le_bytes());
        hasher.update(field.as_bytes());
    }
    let hex = sha256_hex(hasher.finalize().as_slice());
    format!("{prefix}{}", &hex[..12])
}

/// The stable id of a source claim. The id includes **both** the quote (when present) and the
/// claim text: a paraphrase edit is a new id (B04 open question 3), even though the dedupe key
/// is only the quote, so two readings of one passage surface as a conflict rather than silently
/// replacing each other.
pub fn source_claim_stable_id(slug: &str, source_id: &str, claim: &SourceClaim) -> String {
    let quote = claim.quote.as_deref().unwrap_or("");
    let discriminator = format!("{quote}\u{1f}{}", claim.text);
    claim_stable_id(
        slug,
        Some(source_id),
        &claim.chapters,
        &claim.pages,
        &discriminator,
    )
}

/// The stable id of a conveyor claim named by an artefact.
pub fn artefact_claim_stable_id(slug: &str, claim_text: &str) -> String {
    claim_stable_id(slug, None, "", "", claim_text)
}

/// Every claim in the dossier with its stable id: source claims in dossier order, then the
/// distinct conveyor claims introduced by artefacts.
///
/// An artefact whose claim text (or stable id) already names a source claim is that claim's
/// evidence, not a new claim; only an artefact naming no existing claim introduces a conveyor
/// claim of its own.
pub fn claim_ids(dossier: &Dossier) -> Vec<ClaimId> {
    let slug = dossier_slug(dossier);
    let mut claims = Vec::new();
    let mut source_texts: Vec<String> = Vec::new();
    let mut source_ids: Vec<String> = Vec::new();
    for source in &dossier.source {
        for claim in &source.claim {
            let stable_id = source_claim_stable_id(slug, &source.id, claim);
            source_texts.push(normalize(&claim.text));
            source_ids.push(stable_id.clone());
            claims.push(ClaimId {
                stable_id,
                source_id: Some(source.id.clone()),
                text: claim.text.clone(),
            });
        }
    }
    let mut seen: Vec<String> = Vec::new();
    for artefact in &dossier.artefact {
        let stable_id = artefact_claim_stable_id(slug, &artefact.claim);
        if source_ids.contains(&stable_id)
            || source_texts.contains(&normalize(&artefact.claim))
            || seen.contains(&stable_id)
        {
            continue;
        }
        seen.push(stable_id.clone());
        claims.push(ClaimId {
            stable_id,
            source_id: None,
            text: artefact.claim.clone(),
        });
    }
    claims
}

/// The canonical TOML for a dossier: field order is the wire order, LF line endings, one
/// trailing newline. Merge and export both use this, which is what makes the round trip
/// byte-identical.
pub fn canonical_toml(dossier: &Dossier) -> String {
    let mut text = toml::to_string(dossier).expect("a dossier serialises to TOML");
    while text.ends_with("\n\n") {
        text.pop();
    }
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// Parse the dossier interchange TOML.
pub fn parse_dossier(text: &str) -> Result<Dossier, toml::de::Error> {
    toml::from_str(text)
}

/// The TOML-visible spelling of a claim's key, for a conflict entry: the stable id computed
/// over the dedupe key rather than any one row's text.
pub(crate) fn dedupe_key(
    source_id: &str,
    chapters: &str,
    pages: &str,
    quote: Option<&str>,
) -> String {
    format!(
        "{}\u{1f}{}\u{1f}{}\u{1f}{}",
        normalize(source_id),
        normalize(chapters),
        normalize(pages),
        normalize(quote.unwrap_or("")),
    )
}
