//! Evidence-level derivation and capture grounding for the dossier.
//!
//! The manifest's `evidence:` level and the brief's RQ stances are only honest when they match
//! what the dossier actually contains. Design records and short external definitions are not
//! observations: they justify `hypothesis` only, never `demonstrated` or `measured`, and a
//! design-only article cannot support or refute a research question. These rules are pure and
//! deterministic so `blog.beat_slices` and `blog.contract_build` can enforce them before review.

use crate::capture_status::CaptureMetadata;
use crate::model::{Artefact, Dossier};

/// The ordered evidence levels: hypothesis < demonstrated < measured.
pub fn evidence_rank(level: &str) -> u8 {
    match level.trim().to_ascii_lowercase().as_str() {
        "hypothesis" => 0,
        "demonstrated" => 1,
        "measured" => 2,
        _ => 0,
    }
}

fn artefact_is_unbuilt(artefact: &Artefact) -> bool {
    let note = artefact.note.as_deref().unwrap_or("");
    on_or_empty(note).status_is_unbuilt()
}

fn on_or_empty(note: &str) -> CaptureMetadata {
    CaptureMetadata::from_note(note)
}

/// Whether an artefact is a dated observation rather than design material.
///
/// A `metric` artefact is a quantification; `deployment`, `pull_request` and `migration`
/// artefacts record something that happened. A `repo_path` artefact is a document (usually a
/// design record), not an observation; a short external capture is not an artefact either. An
/// artefact whose note records an unbuilt/design status is design material whatever its kind.
fn observational_kind(artefact: &Artefact) -> Option<u8> {
    if artefact_is_unbuilt(artefact) || artefact.date.trim().is_empty() {
        return None;
    }
    match artefact.kind.as_deref()?.trim() {
        "metric" => Some(2),
        "deployment" | "pull_request" | "migration" => Some(1),
        _ => None,
    }
}

/// The highest evidence level the dossier's dated artefact metadata justifies.
///
/// * `measured` requires a dated, non-unbuilt `metric` artefact.
/// * `demonstrated` requires a dated, non-unbuilt observation artefact (`metric`, `deployment`,
///   `pull_request`, `migration`).
/// * design records (`capture_status=design`/unbuilt), repository-path documents and short
///   external captures justify `hypothesis` only.
pub fn max_evidence_level(dossier: &Dossier) -> &'static str {
    let mut best = 0u8;
    for artefact in &dossier.artefact {
        if let Some(rank) = observational_kind(artefact) {
            best = best.max(rank);
        }
    }
    match best {
        2 => "measured",
        1 => "demonstrated",
        _ => "hypothesis",
    }
}

/// Cap a manifest evidence level at what the dossier justifies.
pub fn effective_evidence_level(manifest_level: &str, dossier: &Dossier) -> String {
    let derived = max_evidence_level(dossier);
    if evidence_rank(manifest_level) > evidence_rank(derived) {
        derived.to_owned()
    } else {
        manifest_level.trim().to_ascii_lowercase()
    }
}

/// Downgrade an RQ stance that cannot coexist with the effective evidence level.
///
/// Existing review rule: `hypothesis` coexists with neither `supports` nor `refutes`. With
/// design-only evidence the article supplies context, not support or refutation.
pub fn coherent_stance(stance: &str, effective_evidence: &str) -> String {
    let stance = stance.trim().to_ascii_lowercase();
    if evidence_rank(effective_evidence) == 0 && matches!(stance.as_str(), "supports" | "refutes") {
        "context".to_owned()
    } else {
        stance
    }
}

/// The effective RQ entries a dossier should declare for the evidence it itself justifies.
///
/// Each `RQ-n:stance` entry is normalized with [`coherent_stance`] against [`max_evidence_level`],
/// so a design-only dossier records `context` instead of the brief's `supports`/`refutes`. Entries
/// without a `:stance` pair are preserved (trimmed), and an empty list stays empty.
pub fn coherent_dossier_rqs(dossier: &Dossier) -> Vec<String> {
    let effective = max_evidence_level(dossier);
    dossier
        .meta
        .rqs
        .iter()
        .map(|entry| entry.trim())
        .filter(|entry| !entry.is_empty())
        .map(|entry| match entry.split_once(':') {
            Some((id, stance)) => {
                let id = id.trim();
                let stance = coherent_stance(stance, effective);
                if id.is_empty() {
                    entry.to_owned()
                } else {
                    format!("{id}:{stance}")
                }
            }
            None => entry.to_owned(),
        })
        .collect()
}

/// Rewrite a dossier's `[meta].rqs` to the coherent stances its evidence justifies.
///
/// Called by `blog.dossier_merge` after capture metadata is attached and before the merged
/// document is written, so the merged dossier the review certifies and publish ships agrees with
/// `blog.contract_build`'s effective RQ stances without a second document rewrite.
pub fn normalize_dossier_rqs(dossier: &mut Dossier) {
    dossier.meta.rqs = coherent_dossier_rqs(dossier);
}

/// Whether an external source claim asserts conveyor implementation detail its capture does not
/// contain.
///
/// The live B-023 defect attributed "the conveyor implements this through computed queues" to a
/// 44-word lean.org definition. A claim that names conveyor asserts conveyor behaviour; when the
/// captured body never mentions conveyor, the claim exceeds the capture and belongs to the
/// repository design record instead.
pub fn claim_exceeds_capture(claim: &str, capture_body: &str) -> bool {
    let claim_lower = claim.to_ascii_lowercase();
    let body_lower = capture_body.to_ascii_lowercase();
    let mentions_conveyor = claim_lower
        .split(|ch: char| !ch.is_alphanumeric() && ch != '\'')
        .any(|word| word == "conveyor" || word == "conveyor's");
    mentions_conveyor && !body_lower.contains("conveyor")
}
