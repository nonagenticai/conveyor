#![forbid(unsafe_code)]
//! The typed blog dossier (B04), the blog content contract (B09), and the review rung (B06).
//!
//! ## B04 — the typed dossier
//!
//! One canonical evidence model — `[meta]`, `[[source]]`/`[[source.claim]]`, `[[artefact]]`,
//! `[[open_question]]` — with four **pure** operations:
//!
//! - [`merge::merge`] dedupes evidence across documents, assigns deterministic stable ids, and
//!   surfaces a conflict rather than silently choosing between two claims on one key.
//! - [`validate::validate`] refuses an unresolvable citation, an unbounded quote, an undated
//!   artefact, and proves declared/cited coverage. It returns a verdict; it never mutates.
//! - [`slice::slice`] returns the minimal evidence a producing step needs, and refuses a slice
//!   that covers the whole dossier.
//! - [`export::export`] renders the TOML the site repository expects, round-tripping to the same
//!   stable ids and sha256.
//!
//! No I/O, no clock, no network, no randomness: the same input bytes always produce the same
//! output bytes. Wiring to documents and rows is the four `blog.dossier_*` builtin actions in
//! `crates/actions`.
//!
//! ## B09 — the blog content contract
//!
//! **One** manifest parser ([`manifest::parse_manifest`]), **one** pinned vocabulary
//! ([`vocabulary::load_vocabulary`]) and **one** contract check ([`contract::check_article`]).
//! The contract exists today only as Python in the homepage repo; this crate is the port target
//! and the drift's removal. The crate is pure: the vocabulary and the article bytes are inputs.
//!
//! ## B06 — the review rung
//!
//! The deterministic checker ([`check::check`]), the row-5 claim join ([`claim_map::claim_map`]),
//! the built-output rows ([`index_check::index_check`]) and the L2 verdict / fixer-scope /
//! bounded-recheck contract ([`review`]).

pub mod capture_status;
pub mod context;
pub mod contract;
pub mod evidence;
pub mod export;
pub mod figure;
pub mod finding;
pub mod ledger;
pub mod manifest;
pub mod merge;
pub mod model;
pub mod model_output;
pub mod slice;
pub mod validate;
pub mod vocabulary;

// B06 (#1718) — the review rung: the deterministic checker, the row-5 claim join, the built-output
// rows, and the L2 verdict / fixer-scope / bounded-recheck contract.
pub mod check;
pub mod claim_map;
pub mod index_check;
pub mod render;
pub mod review;
pub mod word_budget;

pub use capture_status::{
    CAPTURE_DATE_KEY, CAPTURE_STATUS_KEY, CaptureMetadata, annotate_note, apply_to_dossier,
    is_requirement_status, is_unbuilt_status, parse_capture_metadata,
};
pub use check::{CheckEvidence, CheckInput, CheckReport, check, dossier_ledger_path};
pub use claim_map::{
    Candidate, ClaimMapError, ClaimMapInput, ClaimMapResult, ClaimState, DatedArtefact,
    DossierProcessLeak, SentenceMapping, claim_map, claim_map_dossier,
    claim_map_dossier_with_sections, dossier_process_leak,
};
pub use index_check::{IndexArticle, IndexCheckInput, IndexCheckReport, index_check};
pub use ledger::{DossierSourceLocators, dossier_source_ids, dossier_source_locators};
pub use render::{Beat, Draft, Question, RenderContract, RenderError, render};
pub use review::{
    ArticleSections, Attempt, CertificationError, Decision, EditorFailure, EditorVerdict,
    FROZEN_CLAIM_BEAT, FixerError, FixerRequest, LoopError, MAX_ATTEMPTS, RecheckLoop, Row,
    Verdict, VerdictError, apply_fixer, beat_for_check_finding,
    beat_for_check_finding_with_sections, beat_for_check_rule, beat_for_text, beats_for_text,
    changed_beats, request_verdict, validate_verdict,
};

pub use word_budget::{WordBudget, rendered_word_count};

pub use contract::{
    ArticleEvidence, ArticleInput, ArticleReport, CorpusReport, OgVerdict, PinnedCheck,
    SlugVerdict, check_article, check_corpus, check_pinned, contrast_ratio, heading_label_problems,
    visible_word_count,
};
pub use finding::{Finding, Severity};
pub use manifest::{
    BLOG_KEYS, CONDITIONAL_KEYS, EXEMPT_DOSSIERS, ManifestParseReport, ParsedManifest, SITE_KEYS,
    is_exempt_dossier, manifest_parse, parse_manifest,
};
pub use vocabulary::{
    LoadError, SourceMetadata, Taxonomy, Vocabulary, VocabularyInput, load_vocabulary,
};

pub use model::{
    ARTEFACT_KINDS, Artefact, ConveyorClaim, Dossier, MAX_QUOTE_WORDS, Meta, OpenQuestion, Source,
    SourceClaim,
};

use sha2::{Digest, Sha256};

/// The typed refusals of the model. Each one names what the caller must fix.
#[derive(Debug, thiserror::Error)]
pub enum BlogError {
    /// The document is not a dossier this model can read.
    #[error("the dossier is not valid TOML: {0}")]
    Parse(#[from] toml::de::Error),
    /// The dossier cannot be rendered.
    #[error("the dossier cannot be rendered: {0}")]
    Render(#[from] toml::ser::Error),
}

/// The file extensions a conveyor repository path locator may carry.
const REPO_LOCATOR_EXTENSIONS: [&str; 25] = [
    "md", "markdown", "rs", "toml", "yaml", "yml", "json", "ts", "tsx", "js", "jsx", "py", "sql",
    "sh", "html", "htm", "css", "bpmn", "mmd", "csv", "txt", "png", "svg", "lock", "pdf",
];

/// Whether `url` is a captured repository-document URL (GitHub blob/raw/tree/edit or a raw host).
///
/// A repository file is a conveyor artefact path, never a captured published secondary source
/// (SOURCE-MAP: "a conveyor code path is not a source"). A source capture whose URL is a
/// repository document is refused by the research/merge/publish gates.
pub fn is_repository_document_url(url: &str) -> bool {
    let lowered = url.trim().to_ascii_lowercase();
    let without_suffix = lowered.split(['?', '#']).next().unwrap_or(&lowered);
    let Some(rest) = without_suffix
        .strip_prefix("https://")
        .or_else(|| without_suffix.strip_prefix("http://"))
    else {
        return false;
    };
    let segments: Vec<&str> = rest.split('/').filter(|part| !part.is_empty()).collect();
    if matches!(
        segments.first(),
        Some(&"raw.githubusercontent.com") | Some(&"raw.github.com")
    ) {
        return segments.len() >= 5;
    }
    segments.first() == Some(&"github.com")
        && segments
            .get(3)
            .is_some_and(|part| matches!(*part, "blob" | "raw" | "tree" | "edit"))
        && segments.len() >= 5
}

/// Whether `value` is a repository-document reference in any of its forms: a GitHub blob/raw/tree/
/// edit URL, a raw host URL, or a repository path locator (`docs/...md §heading`). One predicate
/// for the research, merge, ledger and publish gates.
pub fn is_repository_document_reference(value: &str) -> bool {
    is_repository_document_url(value) || is_repository_locator(value)
}

/// Whether `text` names a conveyor repository path (for example
/// `docs/design/GEMBA-WALK-PRESENCE.md §1 Presence`) rather than a section heading or URL of a
/// captured external source. A repository path is an artefact locator, not a citation section.
pub fn is_repository_locator(text: &str) -> bool {
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|character: char| {
            matches!(
                character,
                '`' | '"' | '\'' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';' | '.'
            )
        });
        if token.is_empty() {
            continue;
        }
        let lower = token.to_ascii_lowercase();
        if is_repository_document_url(token)
            || (lower.contains("github.com/")
                && is_repository_document_url(&format!("https://{lower}")))
        {
            return true;
        }
        if lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("www.")
            || lower.starts_with("doi:")
            || lower.starts_with("10.")
        {
            continue;
        }
        let path = token
            .split(['#', ':'])
            .next()
            .unwrap_or(token)
            .trim_end_matches('.');
        let Some((stem, extension)) = path.rsplit_once('.') else {
            continue;
        };
        let extension = extension.to_ascii_lowercase();
        if !stem.is_empty() && REPO_LOCATOR_EXTENSIONS.contains(&extension.as_str()) {
            return true;
        }
    }
    false
}

/// The sha256 of `bytes`, lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Case-fold and collapse runs of whitespace, so two quotes that differ only in spacing or case
/// are one key. The identity of a claim is its content, not its formatting.
pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for ch in text.trim().chars() {
        if ch.is_whitespace() {
            if !out.is_empty() {
                space = true;
            }
            continue;
        }
        if space {
            out.push(' ');
            space = false;
        }
        out.extend(ch.to_lowercase());
    }
    out
}
