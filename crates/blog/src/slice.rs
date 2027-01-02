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
    let mut all: Vec<String> = dossier
        .claims()
        .filter_map(|(_, claim)| claim.stable_id.clone())
        .collect();
    all.extend(
        dossier
            .conveyor_claim
            .iter()
            .filter_map(|claim| claim.stable_id.clone()),
    );
    if let Some(unknown) = claim_ids.iter().find(|id| !all.contains(*id)) {
        return Err(SliceError::Unknown(unknown.clone()));
    }
    let unique: Vec<&String> = {
        let mut out: Vec<&String> = Vec::new();
        for id in claim_ids {
            if !out.contains(&id) {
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
                ..Default::default()
            }),
        }
    }

    let selected: Vec<String> = unique.into_iter().cloned().collect();
    let conveyor_claim = dossier
        .conveyor_claim
        .iter()
        .filter(|claim| {
            claim
                .stable_id
                .as_deref()
                .is_some_and(|id| selected.iter().any(|wanted| wanted == id))
        })
        .cloned()
        .collect();
    let mut out = Dossier {
        meta: dossier.meta.clone(),
        source,
        conveyor_claim,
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
    let mut ids: Vec<String> = dossier
        .claims()
        .filter_map(|(_, claim)| claim.stable_id.clone())
        .collect();
    ids.extend(
        dossier
            .conveyor_claim
            .iter()
            .filter_map(|claim| claim.stable_id.clone()),
    );
    ids
}

/// Whether a source claim is an external source claim rather than a conveyor repository-path
/// artefact claim.
///
/// A claim whose `sections` locator is a conveyor repository path (for example
/// `docs/design/GEMBA-WALK-PRESENCE.md §2 The stream`) or whose `url` is a repository document
/// reference is a conveyor artefact claim; every other source claim is an external source claim.
fn is_external_source_claim(claim: &SourceClaim) -> bool {
    !claim
        .sections
        .as_deref()
        .is_some_and(crate::is_repository_locator)
        && !claim
            .url
            .as_deref()
            .is_some_and(crate::is_repository_document_reference)
}

/// The minimal claim ids a beat's slice should carry when the outline omitted that beat.
///
/// The selection is deterministic and keeps a slice a strict subset of the dossier:
/// * `evidence` prefers the conveyor artefact claims (the `[[conveyor_claim]]` entries and every
///   claim an `[[artefact]]` references, including repository-path source claims);
/// * `action` and `classical` prefer the external source claims (the claims a citation can cite);
/// * every other beat prefers the dossier's claim ids in document order.
///
/// `used` lists the claim ids other beats already carry: unused preferred ids are chosen first,
/// then all preferred ids, then any unused dossier claim, then the dossier's first claim. When the
/// chosen set would cover the whole dossier (and the dossier has more than one claim) it is cut to
/// its first id so [`slice`] still receives a strict subset. An empty dossier yields an empty
/// selection.
pub fn derived_claim_ids(dossier: &Dossier, beat: &str, used: &[String]) -> Vec<String> {
    let all = claim_ids(dossier);
    if all.is_empty() {
        return Vec::new();
    }
    let mut artefact_ids: Vec<String> = dossier
        .conveyor_claim
        .iter()
        .filter_map(|claim| claim.stable_id.clone())
        .collect();
    for artefact in &dossier.artefact {
        if all.contains(&artefact.claim) && !artefact_ids.contains(&artefact.claim) {
            artefact_ids.push(artefact.claim.clone());
        }
    }
    for (_, claim) in dossier.claims() {
        if !is_external_source_claim(claim)
            && let Some(id) = claim.stable_id.as_deref()
            && all.iter().any(|candidate| candidate.as_str() == id)
            && !artefact_ids
                .iter()
                .any(|candidate| candidate.as_str() == id)
        {
            artefact_ids.push(id.to_owned());
        }
    }
    let external_ids: Vec<String> = dossier
        .claims()
        .filter(|(_, claim)| is_external_source_claim(claim))
        .filter_map(|(_, claim)| claim.stable_id.clone())
        .collect();
    let preferred: Vec<String> = match beat {
        "evidence" if !artefact_ids.is_empty() => artefact_ids,
        "action" | "classical" if !external_ids.is_empty() => external_ids,
        _ => all.clone(),
    };
    let unused_preferred: Vec<String> = preferred
        .iter()
        .filter(|id| !used.contains(*id))
        .cloned()
        .collect();
    let unused_all: Vec<String> = all
        .iter()
        .filter(|id| !used.contains(*id))
        .cloned()
        .collect();
    let selected = if !unused_preferred.is_empty() {
        unused_preferred
    } else if !preferred.is_empty() {
        preferred
    } else if !unused_all.is_empty() {
        unused_all
    } else {
        all.clone()
    };
    let mut unique: Vec<String> = Vec::new();
    for id in selected {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    let mut selected = unique;
    if selected.len() == all.len() && all.len() > 1 {
        selected.truncate(1);
    }
    selected
}

/// Add the claims a beat's own `{{claim:<stable-id>}}` markers name to a derived selection.
///
/// A fixer that receives a beat citing a claim must also receive that claim, or it cannot keep the
/// sentence faithful. Unknown marker ids are ignored. The result stays a strict subset of a
/// dossier with more than one claim: derived ids the beat does not name are dropped first, last
/// one first, and only then the last marker claims.
pub fn with_marker_claims(dossier: &Dossier, derived: &[String], beat_text: &str) -> Vec<String> {
    let all = claim_ids(dossier);
    let marked: Vec<&str> = crate::claim_map::claim_marker_ids(beat_text)
        .into_iter()
        .filter(|id| all.iter().any(|known| known == id))
        .collect();
    let mut selected: Vec<String> = Vec::new();
    for id in derived
        .iter()
        .map(String::as_str)
        .chain(marked.iter().copied())
    {
        if !selected.iter().any(|known| known == id) {
            selected.push(id.to_owned());
        }
    }
    let limit = all.len().saturating_sub(1).max(1);
    while selected.len() > limit {
        let dropped = selected
            .iter()
            .rposition(|id| !marked.contains(&id.as_str()))
            .unwrap_or(selected.len() - 1);
        selected.remove(dropped);
    }
    selected
}

/// A claim's stable id, when it has one.
pub fn id_of(claim: &SourceClaim) -> Option<&str> {
    claim.stable_id.as_deref()
}
