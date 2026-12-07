//! B04 (#1716) — merge: dedupe, assign stable ids, surface conflicts, never choose silently.
//!
//! Merge is pure and order-deterministic. The first occurrence in document order wins; a
//! second row with the same dedupe key but a different `text` (or, for an artefact, `date`)
//! becomes a [`Conflict`], never a silent pick. Re-running on the same inputs is byte-identical
//! and yields the same `sha256`, because the output is the canonical TOML of an insertion-ordered
//! model and every id is a content hash.

use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::{
    Artefact, ClaimId, Dossier, Meta, OpenQuestion, Source, SourceClaim, canonical_toml, claim_ids,
    content_document_id, dedupe_key, dossier_slug, normalize, sha256_hex,
};

/// One surfaced conflict: the same key, two different values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Conflict {
    /// The kept claim's stable id (the dedupe key's identity).
    pub stable_id: String,
    /// The field that differs (`text`, `date`, `note`, or a `meta` field).
    pub field: String,
    /// The kept value and the dropped value, in that order.
    pub values: Vec<String>,
}

/// Merge counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MergeStats {
    /// Distinct sources with at least one claim.
    pub sources: usize,
    /// Kept source claims.
    pub claims: usize,
    /// Kept artefacts.
    pub artefacts: usize,
    /// Kept open questions.
    pub open_questions: usize,
    /// Rows dropped as duplicates (conflicting or identical).
    pub dropped: usize,
}

/// The merged dossier document plus its verdicts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MergedDossier {
    /// The content-addressed id (B01 replaces it with the store id when it persists the bytes).
    pub document_id: Uuid,
    /// The canonical TOML's SHA-256.
    pub sha256: String,
    /// The canonical TOML.
    pub toml: String,
    /// Its length in bytes.
    pub bytes: usize,
    /// Every surfaced conflict.
    pub conflicts: Vec<Conflict>,
    /// Merge counts.
    pub stats: MergeStats,
    /// Every kept claim with its stable id.
    pub claims: Vec<ClaimId>,
}

/// Merge evidence documents into one dossier.
pub fn merge(documents: &[Dossier]) -> MergedDossier {
    let slug = documents
        .iter()
        .map(dossier_slug)
        .find(|slug| !slug.is_empty())
        .unwrap_or("")
        .to_owned();

    let mut merged = Dossier::default();
    let mut conflicts = Vec::new();
    let mut dropped = 0usize;

    // Header: the first non-absent header wins; a later differing header is a conflict.
    for document in documents {
        if let Some(meta) = &document.meta {
            if merged.meta.is_none() {
                merged.meta = Some(meta.clone());
            } else if let Some(current) = &mut merged.meta {
                conflict_meta(&mut conflicts, current, meta);
            }
        }
    }

    // Source claims, keyed by (source_id, chapters, pages, quote). The lookup map is keyed by
    // the dedupe key and holds the kept claim's position and id; the map is never iterated, so
    // the output stays insertion-ordered.
    let mut claim_keys: HashMap<String, (usize, usize, String)> = HashMap::new();
    for document in documents {
        for source in &document.source {
            let source_index = match merged.source.iter().position(|s| s.id == source.id) {
                Some(index) => index,
                None => {
                    merged.source.push(Source {
                        id: source.id.clone(),
                        claim: Vec::new(),
                    });
                    merged.source.len() - 1
                }
            };
            for claim in &source.claim {
                let key = dedupe_key(
                    &source.id,
                    &claim.chapters,
                    &claim.pages,
                    claim.quote.as_deref(),
                );
                if let Some((kept_source, kept_claim, stable_id)) =
                    claim_keys
                        .get(&key)
                        .map(|(source_index, claim_index, stable_id)| {
                            (*source_index, *claim_index, stable_id.clone())
                        })
                {
                    let kept = &merged.source[kept_source].claim[kept_claim];
                    if kept.text != claim.text {
                        conflicts.push(Conflict {
                            stable_id,
                            field: "text".to_owned(),
                            values: vec![kept.text.clone(), claim.text.clone()],
                        });
                    }
                    dropped += 1;
                } else {
                    let stable_id = crate::model::source_claim_stable_id(&slug, &source.id, claim);
                    let claim_index = merged.source[source_index].claim.len();
                    merged.source[source_index].claim.push(claim.clone());
                    claim_keys.insert(key, (source_index, claim_index, stable_id));
                }
            }
        }
    }

    // Artefacts, keyed by (claim identity, kind, ref); differing date/note is a conflict.
    let mut artefact_keys: HashMap<String, usize> = HashMap::new();
    for document in documents {
        for artefact in &document.artefact {
            let claim_id = crate::model::artefact_claim_stable_id(&slug, &artefact.claim);
            let key = format!(
                "{claim_id}\u{1f}{}\u{1f}{}",
                artefact.kind.as_deref().unwrap_or(""),
                normalize(&artefact.ref_),
            );
            if let Some(index) = artefact_keys.get(&key).copied() {
                let kept = &merged.artefact[index];
                if kept.date != artefact.date {
                    conflicts.push(Conflict {
                        stable_id: claim_id,
                        field: "date".to_owned(),
                        values: vec![kept.date.clone(), artefact.date.clone()],
                    });
                } else if kept.note != artefact.note {
                    conflicts.push(Conflict {
                        stable_id: claim_id,
                        field: "note".to_owned(),
                        values: vec![
                            kept.note.clone().unwrap_or_default(),
                            artefact.note.clone().unwrap_or_default(),
                        ],
                    });
                }
                dropped += 1;
            } else {
                let index = merged.artefact.len();
                merged.artefact.push(artefact.clone());
                artefact_keys.insert(key, index);
            }
        }
    }

    // Open questions, keyed by normalized text.
    let mut question_keys: Vec<String> = Vec::new();
    for document in documents {
        for question in &document.open_question {
            let key = normalize(&question.text);
            if question_keys.contains(&key) {
                dropped += 1;
            } else {
                question_keys.push(key);
                merged.open_question.push(question.clone());
            }
        }
    }

    let toml = canonical_toml(&merged);
    let sha256 = sha256_hex(toml.as_bytes());
    let stats = MergeStats {
        sources: merged.source.iter().filter(|s| !s.claim.is_empty()).count(),
        claims: merged.source.iter().map(|s| s.claim.len()).sum(),
        artefacts: merged.artefact.len(),
        open_questions: merged.open_question.len(),
        dropped,
    };
    let claims = claim_ids(&merged);

    MergedDossier {
        document_id: content_document_id(&sha256),
        sha256,
        bytes: toml.len(),
        toml,
        conflicts,
        stats,
        claims,
    }
}

fn conflict_meta(conflicts: &mut Vec<Conflict>, kept: &Meta, other: &Meta) {
    if kept.slug != other.slug {
        conflicts.push(Conflict {
            stable_id: "meta".to_owned(),
            field: "slug".to_owned(),
            values: vec![kept.slug.clone(), other.slug.clone()],
        });
    }
    if kept.title != other.title {
        conflicts.push(Conflict {
            stable_id: "meta".to_owned(),
            field: "title".to_owned(),
            values: vec![
                kept.title.clone().unwrap_or_default(),
                other.title.clone().unwrap_or_default(),
            ],
        });
    }
    if kept.series != other.series {
        conflicts.push(Conflict {
            stable_id: "meta".to_owned(),
            field: "series".to_owned(),
            values: vec![
                kept.series.clone().unwrap_or_default(),
                other.series.clone().unwrap_or_default(),
            ],
        });
    }
    if kept.rqs != other.rqs {
        conflicts.push(Conflict {
            stable_id: "meta".to_owned(),
            field: "rqs".to_owned(),
            values: vec![kept.rqs.join(","), other.rqs.join(",")],
        });
    }
}

/// Merge one or more evidence documents from TOML.
pub fn merge_toml(documents: &[&str]) -> Result<MergedDossier, toml::de::Error> {
    let parsed: Result<Vec<Dossier>, toml::de::Error> = documents
        .iter()
        .map(|text| crate::model::parse_dossier(text))
        .collect();
    Ok(merge(&parsed?))
}

/// Merge a single in-memory dossier.
pub fn merge_one(dossier: &Dossier) -> MergedDossier {
    merge(std::slice::from_ref(dossier))
}

/// A conveyor claim's stable id, exposed for the rows layer.
pub fn artefact_claim_id(slug: &str, artefact: &Artefact) -> String {
    crate::model::artefact_claim_stable_id(slug, &artefact.claim)
}

/// An open question's stable id, exposed for the rows layer.
pub fn open_question_id(slug: &str, question: &OpenQuestion) -> String {
    crate::model::question_stable_id(slug, &question.text)
}

/// A source claim's stable id, exposed for the rows layer.
pub fn source_claim_id(slug: &str, source_id: &str, claim: &SourceClaim) -> String {
    crate::model::source_claim_stable_id(slug, source_id, claim)
}
