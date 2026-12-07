//! B04 (#1716) — slice: the minimal evidence a producing step receives.
//!
//! A slice is always a document over the named claims; it is never the whole dossier. The slice
//! carries the selected claims, the artefacts that resolve to them, and — only for the
//! `frontier` beat — the open questions. Its content-addressed id and `sha256` differ from the
//! dossier's by construction, because selecting a strict subset changes the bytes.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::{
    Artefact, ClaimId, Dossier, OpenQuestion, Source, canonical_toml, claim_ids,
    content_document_id, dossier_slug, normalize, sha256_hex,
};

/// The `beat = "frontier"` selector; only that beat receives the open questions.
pub const FRONTIER_BEAT: &str = "frontier";

/// Why a slice was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SliceError {
    /// No claim ids were named; a slice is over claims.
    NoClaimIds,
    /// The named claims are every claim in the dossier — that is the dossier, not a slice.
    CoversWholeDossier,
    /// One named claim id is not in the dossier.
    UnknownClaimId(String),
    /// The dossier text is not valid TOML.
    InvalidDossier(String),
}

impl std::fmt::Display for SliceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoClaimIds => write!(f, "slice requires at least one claim id"),
            Self::CoversWholeDossier => {
                write!(
                    f,
                    "slice_covers_whole_dossier: the named claims are the whole dossier"
                )
            }
            Self::UnknownClaimId(id) => write!(f, "unknown claim id '{id}'"),
            Self::InvalidDossier(detail) => write!(f, "the dossier is not valid TOML: {detail}"),
        }
    }
}

impl std::error::Error for SliceError {}

/// The slice document plus the ids it carries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Slice {
    /// The content-addressed id (B01 replaces it with the store id when it persists the bytes).
    pub document_id: Uuid,
    /// The slice TOML's SHA-256; different from the dossier's.
    pub sha256: String,
    /// The slice TOML.
    pub toml: String,
    /// Its length in bytes.
    pub bytes: usize,
    /// The selected claim ids, in dossier order.
    pub claim_ids: Vec<String>,
    /// The selected claims with their stable ids.
    pub claims: Vec<ClaimId>,
    /// The artefacts that resolve to a selected claim.
    pub artefacts: Vec<Artefact>,
    /// The open questions (only for the `frontier` beat).
    pub open_questions: Vec<OpenQuestion>,
}

/// Return the minimal evidence for `claim_ids`, refusing a request that names the whole dossier.
pub fn slice(
    dossier: &Dossier,
    claim_ids_requested: &[String],
    beat: Option<&str>,
) -> Result<Slice, SliceError> {
    if claim_ids_requested.is_empty() {
        return Err(SliceError::NoClaimIds);
    }
    let slug = dossier_slug(dossier);
    let all = claim_ids(dossier);
    let all_ids: Vec<&str> = all.iter().map(|c| c.stable_id.as_str()).collect();

    for requested in claim_ids_requested {
        if !all_ids.contains(&requested.as_str()) {
            return Err(SliceError::UnknownClaimId(requested.clone()));
        }
    }

    let mut selected_ids: Vec<String> = Vec::new();
    for requested in claim_ids_requested {
        if !selected_ids.contains(requested) {
            selected_ids.push(requested.clone());
        }
    }
    if selected_ids.len() == all.len()
        && selected_ids.iter().all(|id| all_ids.contains(&id.as_str()))
    {
        return Err(SliceError::CoversWholeDossier);
    }

    let selected: Vec<ClaimId> = all
        .iter()
        .filter(|claim| selected_ids.contains(&claim.stable_id))
        .cloned()
        .collect();

    // Source claims: keep only the selected ones, grouped as the dossier grouped them.
    let mut sliced = Dossier {
        meta: dossier.meta.clone(),
        source: Vec::new(),
        artefact: Vec::new(),
        open_question: Vec::new(),
    };
    for source in &dossier.source {
        let kept: Vec<_> = source
            .claim
            .iter()
            .filter(|claim| {
                let id = crate::model::source_claim_stable_id(slug, &source.id, claim);
                selected_ids.contains(&id)
            })
            .cloned()
            .collect();
        if !kept.is_empty() {
            sliced.source.push(Source {
                id: source.id.clone(),
                claim: kept,
            });
        }
    }

    // Artefacts resolve to a selected claim by its text (pilot) or its stable id (corpus mode).
    for artefact in &dossier.artefact {
        let claim_id = crate::model::artefact_claim_stable_id(slug, &artefact.claim);
        let by_id = selected.iter().any(|claim| claim.stable_id == claim_id);
        let by_text = selected
            .iter()
            .any(|claim| normalize(&claim.text) == normalize(&artefact.claim));
        if by_id || by_text {
            sliced.artefact.push(artefact.clone());
        }
    }

    if beat == Some(FRONTIER_BEAT) {
        sliced.open_question = dossier.open_question.clone();
    }

    let toml = canonical_toml(&sliced);
    let sha256 = sha256_hex(toml.as_bytes());
    Ok(Slice {
        document_id: content_document_id(&sha256),
        sha256,
        bytes: toml.len(),
        claim_ids: selected
            .iter()
            .map(|claim| claim.stable_id.clone())
            .collect(),
        claims: selected,
        artefacts: sliced.artefact.clone(),
        open_questions: sliced.open_question.clone(),
        toml,
    })
}

/// Slice a dossier parsed from TOML.
pub fn slice_toml(
    toml: &str,
    claim_ids: &[String],
    beat: Option<&str>,
) -> Result<Slice, SliceError> {
    let dossier = crate::model::parse_dossier(toml)
        .map_err(|error| SliceError::InvalidDossier(error.to_string()))?;
    slice(&dossier, claim_ids, beat)
}
