#![forbid(unsafe_code)]
//! The typed blog dossier (B04).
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
//! output bytes, and that property is what the acceptance tests assert. Wiring to documents and
//! rows is the four `blog.dossier_*` builtin actions in `crates/actions`.

pub mod context;
pub mod export;
pub mod merge;
pub mod model;
pub mod slice;
pub mod validate;

pub use model::{
    ARTEFACT_KINDS, Artefact, Dossier, MAX_QUOTE_WORDS, Meta, OpenQuestion, Source, SourceClaim,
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
