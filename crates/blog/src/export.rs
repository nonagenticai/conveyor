//! Export: typed rows -> the exact TOML the site repository reads.
//!
//! Canonical means deterministic: field order is the model's declaration order, line endings are
//! LF, the document ends with a newline, and nothing iterates a hash map. Exporting the same rows
//! twice produces the same bytes, and re-importing those bytes through [`crate::merge`] yields the
//! same stable ids and sha256 — the round trip the acceptance test asserts.

use crate::model::{Artefact, Dossier, Meta, OpenQuestion, Source, SourceClaim};

/// One claim row, with the source it belongs to.
#[derive(Debug, Clone)]
pub struct ExportClaim {
    /// The source id the claim belongs to (it must exist in `sources.toml`).
    pub source_id: String,
    /// The claim.
    pub claim: SourceClaim,
}

/// The rows a caller exports for one article.
#[derive(Debug, Clone, Default)]
pub struct ExportRows {
    /// The article's identity.
    pub meta: Meta,
    /// Claim rows, in the order they should render.
    pub claims: Vec<ExportClaim>,
    /// Artefact rows.
    pub artefacts: Vec<Artefact>,
    /// Open questions.
    pub open_questions: Vec<OpenQuestion>,
}

/// Render the rows as canonical dossier TOML.
pub fn export(rows: &ExportRows) -> Result<String, crate::BlogError> {
    let mut source: Vec<Source> = Vec::new();
    for row in &rows.claims {
        match source.iter_mut().find(|entry| entry.id == row.source_id) {
            Some(entry) => entry.claim.push(row.claim.clone()),
            None => source.push(Source {
                id: row.source_id.clone(),
                claim: vec![row.claim.clone()],
                ..Default::default()
            }),
        }
    }
    let dossier = Dossier {
        meta: rows.meta.clone(),
        source,
        conveyor_claim: Vec::new(),
        artefact: rows.artefacts.clone(),
        open_question: rows.open_questions.clone(),
    };
    dossier.to_toml()
}

/// The sha256 of an exported document, over its exact bytes.
pub fn export_sha256(toml: &str) -> String {
    crate::sha256_hex(toml.as_bytes())
}
