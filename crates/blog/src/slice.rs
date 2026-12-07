//! Slice: the minimal evidence a producing step receives — never the whole dossier.
//!
//! The load-bearing rule is the refusal: a request whose `claim_ids` cover every claim returns
//! [`SliceError::CoversWholeDossier`]. A step that wants everything must say which evidence it
//! needs, so the context a writer sees is auditable against the claims the dossier carries.

use crate::merge::{artefacts_for, questions};
use crate::model::{Dossier, Source, SourceClaim};

/// Why a slice was refused.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SliceError {
    /// The selection equals every claim in the dossier. Slice the evidence, not the wrapper.
    #[error(
        "slice_covers_whole_dossier: the requested claim ids are every claim in the dossier; \
         select the claims this step needs"
    )]
    CoversWholeDossier,
    /// A requested card does not exist.
    #[error("slice_unknown_claim: the dossier carries no claim with stable id {0:?}")]
    Unknown(String),
}

/// The slice: a dossier-shaped document holding only the selected evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliceOutput {
    /// The minimal dossier.
    pub dossier: Dossier,
    /// The stable ids it carries, in the requested order.
    pub claim_ids: Vec<String>,
}

/// Select `claim_ids` from a merged dossier.
///
/// `beat = "frontier"` carries the dossier's open questions — the step that writes the frontier
/// section is the one step that needs them.
pub fn slice(
    dossier: &Dossier,
    claim_ids: &[String],
    beat: Option<&str>,
) -> Result<SliceOutput, SliceError> {
    let all: Vec<String> = dossier
        .claims()
        .filter_map(|(_, claim)| claim.stable_id.clone())
        .collect();
    if let Some(unknown) = claim_ids
        .iter()
        .find(|id| !all.iter().any(|known| known == *id))
    {
        return Err(SliceError::Unknown(unknown.clone()));
    }
    let unique: Vec<&String> = {
        let mut out: Vec<&String> = Vec::new();
        for id in claim_ids {
            if !out.iter().any(|seen| *seen == id) {
                out.push(id);
            }
        }
        out
    };
    if unique.len() == all.len() && !all.is_empty() {
        return Err(SliceError::CoversWholeDossier);
    }

    let mut source: Vec<Source> = Vec::new();
    for (source_id, claim) in dossier.claims() {
        let Some(stable_id) = claim.stable_id.as_deref() else {
            continue;
        };
        if !unique.iter().any(|id| id.as_str() == stable_id) {
            continue;
        }
        match source.iter_mut().find(|entry| entry.id == source_id) {
            Some(entry) => entry.claim.push(claim.clone()),
            None => source.push(Source {
                id: source_id.to_owned(),
                claim: vec![claim.clone()],
            }),
        }
    }

    let selected: Vec<String> = unique.into_iter().cloned().collect();
    let mut out = Dossier {
        meta: dossier.meta.clone(),
        source,
        artefact: artefacts_for(dossier, &selected),
        open_question: Vec::new(),
    };
    if beat == Some("frontier") {
        out.open_question = questions(dossier);
    }

    Ok(SliceOutput {
        dossier: out,
        claim_ids: selected,
    })
}

/// Every stable id in the dossier, in document order.
pub fn claim_ids(dossier: &Dossier) -> Vec<String> {
    dossier
        .claims()
        .filter_map(|(_, claim)| claim.stable_id.clone())
        .collect()
}

/// A claim's stable id, when it has one.
pub fn id_of(claim: &SourceClaim) -> Option<&str> {
    claim.stable_id.as_deref()
}
