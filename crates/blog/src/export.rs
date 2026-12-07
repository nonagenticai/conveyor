//! B04 (#1716) — export: the TOML the site repository expects, and its round trip.
//!
//! Export takes the typed rows the ledger holds (source claims, artefacts, open questions and
//! the header) and renders the canonical TOML at `docs/blog/research/<slug>.toml`. The bytes are
//! the same canonical form [`crate::merge::merge`] produces, so `export(rows)` → `merge` yields
//! the same stable ids and the same `sha256`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::{
    Artefact, ClaimId, Dossier, Meta, OpenQuestion, Source, SourceClaim, canonical_toml, claim_ids,
    content_document_id, sha256_hex,
};

/// One source claim row, flattened with its source id (the ledger's `blog_claim` shape).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourceClaimRow {
    /// The cited source id.
    pub source_id: String,
    /// The paraphrased claim.
    #[serde(default)]
    pub text: String,
    /// The chapter(s), a string such as `"ch. 8"`.
    #[serde(default)]
    pub chapters: String,
    /// The page or page range, a string such as `"pp. 66–67"`.
    #[serde(default)]
    pub pages: String,
    /// The optional verbatim quote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// The quote's own page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

/// The typed rows one article's dossier exports.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExportRows {
    /// The dossier header.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    /// The source claims (one row per `[[source.claim]]`).
    #[serde(default)]
    pub source_claims: Vec<SourceClaimRow>,
    /// The artefacts for conveyor claims.
    #[serde(default)]
    pub artefacts: Vec<Artefact>,
    /// The open questions.
    #[serde(default)]
    pub open_questions: Vec<OpenQuestion>,
}

/// The exported TOML plus the ids merge will assign when it imports it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExportedDossier {
    /// The content-addressed id (B01 replaces it with the store id when it persists the bytes).
    pub document_id: Uuid,
    /// The canonical TOML's SHA-256.
    pub sha256: String,
    /// The canonical TOML.
    pub toml: String,
    /// Its length in bytes.
    pub bytes: usize,
    /// Every claim the imported dossier will carry, with its stable id.
    pub claims: Vec<ClaimId>,
}

/// Render the rows as the canonical dossier TOML.
pub fn export(rows: &ExportRows) -> ExportedDossier {
    // Group source claims by source id in first-seen order.
    let mut sources: Vec<Source> = Vec::new();
    for row in &rows.source_claims {
        let index = match sources.iter().position(|source| source.id == row.source_id) {
            Some(index) => index,
            None => {
                sources.push(Source {
                    id: row.source_id.clone(),
                    claim: Vec::new(),
                });
                sources.len() - 1
            }
        };
        sources[index].claim.push(row.claim());
    }

    let dossier = Dossier {
        meta: rows.meta.clone(),
        source: sources,
        artefact: rows.artefacts.clone(),
        open_question: rows.open_questions.clone(),
    };
    let toml = canonical_toml(&dossier);
    let sha256 = sha256_hex(toml.as_bytes());
    let claims = claim_ids(&dossier);
    ExportedDossier {
        document_id: content_document_id(&sha256),
        sha256,
        bytes: toml.len(),
        toml,
        claims,
    }
}

impl SourceClaimRow {
    fn claim(&self) -> SourceClaim {
        SourceClaim {
            text: self.text.clone(),
            chapters: self.chapters.clone(),
            pages: self.pages.clone(),
            quote: self.quote.clone(),
            page: self.page,
        }
    }
}
