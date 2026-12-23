//! Merge: the union of evidence documents, deduped on content, with every claim assigned a
//! deterministic stable id.
//!
//! Two rules make the result trustworthy:
//!
//! - **The first occurrence wins.** Document order is the author's order, and a later document
//!   cannot silently rewrite a claim the earlier one already made.
//! - **A conflict is surfaced, never resolved.** When two rows share a key but carry different
//!   claim text, both values are listed in [`MergeOutput::conflicts`]; the dossier keeps the
//!   first, and the caller must decide. Nothing is dropped from the dossier without appearing
//!   there.

use std::collections::HashMap;

use crate::model::{Artefact, Dossier, Meta, OpenQuestion, Source};
use crate::normalize;

/// One disagreement between two documents. The claimant is named by its stable id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    /// The stable id of the claim the dossier kept.
    pub stable_id: String,
    /// The field that disagrees (`text`).
    pub field: String,
    /// The kept value, then the refused value. Never fewer than two.
    pub values: Vec<String>,
}

/// What the merge did, in counts a reader can check against their inputs.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct MergeStats {
    /// Sources in the merged dossier.
    pub sources: usize,
    /// Claims in the merged dossier.
    pub claims: usize,
    /// Artefacts in the merged dossier.
    pub artefacts: usize,
    /// Open questions in the merged dossier.
    pub open_questions: usize,
    /// Rows that were duplicates (or conflicts) and are not in the dossier.
    pub dropped: usize,
}

/// The merged dossier plus what was dropped and what disagrees.
#[derive(Debug, Clone)]
pub struct MergeOutput {
    /// The union, first occurrence wins.
    pub dossier: Dossier,
    /// Same key, different claim text.
    pub conflicts: Vec<Conflict>,
    /// Counts.
    pub stats: MergeStats,
}

/// Merge evidence documents in order.
pub fn merge(documents: &[Dossier]) -> MergeOutput {
    let meta: Meta = documents
        .first()
        .map(|dossier| dossier.meta.clone())
        .unwrap_or_default();
    let slug = meta.slug.clone();

    let mut dossier = Dossier {
        meta,
        source: Vec::new(),
        conveyor_claim: Vec::new(),
        artefact: Vec::new(),
        open_question: Vec::new(),
    };
    let mut conflicts: Vec<Conflict> = Vec::new();
    let mut stats = MergeStats::default();
    let mut source_index: HashMap<String, usize> = HashMap::new();
    let mut seen: HashMap<String, String> = HashMap::new(); // dedupe key -> stable id
    let mut kept_text: HashMap<String, String> = HashMap::new(); // stable id -> text

    for document in documents {
        for source in &document.source {
            let at = *source_index.entry(source.id.clone()).or_insert_with(|| {
                // The first occurrence of a source fixes its capture and kind as well as its id;
                // a later document cannot silently rewrite the evidence the earlier one recorded.
                dossier.source.push(Source {
                    id: source.id.clone(),
                    kind: source.kind.clone(),
                    url: source.url.clone(),
                    document_id: source.document_id.clone(),
                    claim: Vec::new(),
                });
                dossier.source.len() - 1
            });
            for claim in &source.claim {
                let key = claim.dedupe_key(&source.id);
                match seen.get(&key) {
                    Some(existing_id) => {
                        let existing_text = kept_text.get(existing_id).cloned().unwrap_or_default();
                        stats.dropped += 1;
                        if normalize(&existing_text) != normalize(&claim.text) {
                            if let Some(conflict) = conflicts
                                .iter_mut()
                                .find(|conflict| &conflict.stable_id == existing_id)
                            {
                                if !conflict.values.iter().any(|v| v == &claim.text) {
                                    conflict.values.push(claim.text.clone());
                                }
                            } else {
                                conflicts.push(Conflict {
                                    stable_id: existing_id.clone(),
                                    field: "text".to_owned(),
                                    values: vec![existing_text, claim.text.clone()],
                                });
                            }
                        }
                    }
                    None => {
                        let stable_id = claim.content_id(&slug, &source.id);
                        let mut kept = claim.clone();
                        kept.stable_id = Some(stable_id.clone());
                        seen.insert(key, stable_id.clone());
                        kept_text.insert(stable_id, kept.text.clone());
                        dossier.source[at].claim.push(kept);
                        stats.claims += 1;
                    }
                }
            }
        }
    }

    // Conveyor claims (source-less repository-document claims) merge the same way as source
    // claims: deduped on normalized text and assigned a deterministic stable id.
    for document in documents {
        for claim in &document.conveyor_claim {
            let key = format!("conveyor\u{1f}{}", normalize(&claim.text));
            match seen.get(&key) {
                Some(existing_id) => {
                    let existing_text = kept_text.get(existing_id).cloned().unwrap_or_default();
                    stats.dropped += 1;
                    if normalize(&existing_text) != normalize(&claim.text) {
                        if let Some(conflict) = conflicts
                            .iter_mut()
                            .find(|conflict| &conflict.stable_id == existing_id)
                        {
                            if !conflict.values.iter().any(|v| v == &claim.text) {
                                conflict.values.push(claim.text.clone());
                            }
                        } else {
                            conflicts.push(Conflict {
                                stable_id: existing_id.clone(),
                                field: "text".to_owned(),
                                values: vec![existing_text, claim.text.clone()],
                            });
                        }
                    }
                }
                None => {
                    let stable_id = claim.content_id(&slug);
                    let mut kept = claim.clone();
                    kept.stable_id = Some(stable_id.clone());
                    seen.insert(key, stable_id.clone());
                    kept_text.insert(stable_id, kept.text.clone());
                    dossier.conveyor_claim.push(kept);
                    stats.claims += 1;
                }
            }
        }
    }

    // Artefacts dedupe on (resolved claim, kind, ref). A pilot artefact names its claim by text;
    // corpus mode names the stable id. Both resolve to the same key when the claim exists.
    let mut artefact_keys: Vec<String> = Vec::new();
    for document in documents {
        for artefact in &document.artefact {
            let resolved = resolve_claim(&dossier, &artefact.claim);
            let key = format!(
                "{}\u{1f}{}\u{1f}{}",
                resolved,
                artefact.kind.as_deref().unwrap_or(""),
                artefact.reference
            );
            if artefact_keys.iter().any(|existing| existing == &key) {
                stats.dropped += 1;
                continue;
            }
            artefact_keys.push(key);
            let mut kept = artefact.clone();
            kept.claim = resolved;
            dossier.artefact.push(kept);
            stats.artefacts += 1;
        }
    }

    let mut question_keys: Vec<String> = Vec::new();
    for document in documents {
        for question in &document.open_question {
            let key = normalize(&question.text);
            if question_keys.iter().any(|existing| existing == &key) {
                stats.dropped += 1;
                continue;
            }
            question_keys.push(key);
            dossier.open_question.push(question.clone());
            stats.open_questions += 1;
        }
    }

    stats.sources = dossier.source.len();
    MergeOutput {
        dossier,
        conflicts,
        stats,
    }
}

/// Resolve a claim reference (stable id or claim text) to the stable id the dossier carries.
/// An unresolved reference is returned unchanged so validation can name it.
fn resolve_claim(dossier: &Dossier, reference: &str) -> String {
    let wanted = normalize(reference);
    for (_, claim) in dossier.claims() {
        if let Some(id) = claim.stable_id.as_deref()
            && (id == reference || normalize(&claim.text) == wanted)
        {
            return id.to_owned();
        }
    }
    for claim in &dossier.conveyor_claim {
        if let Some(id) = claim.stable_id.as_deref()
            && (id == reference || normalize(&claim.text) == wanted)
        {
            return id.to_owned();
        }
    }
    reference.to_owned()
}

/// The artefact a slice carries: everything whose claim resolves to a kept id.
pub(crate) fn artefacts_for(dossier: &Dossier, ids: &[String]) -> Vec<Artefact> {
    dossier
        .artefact
        .iter()
        .filter(|artefact| ids.iter().any(|id| id == &artefact.claim))
        .cloned()
        .collect()
}

/// Open questions as clones (the slice/frontier path).
pub(crate) fn questions(dossier: &Dossier) -> Vec<OpenQuestion> {
    dossier.open_question.clone()
}
