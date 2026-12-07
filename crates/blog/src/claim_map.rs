//! B06 (#1718) — `blog.claim_map`: the row-5 join (article sentences ↔ dossier claims).
//!
//! Given an article body and its dossier, this splits the body into sentences, joins each
//! conveyor assertion to the dossier claim that supports it, and classifies the result:
//!
//! * [`ClaimState::Resolved`] — the sentence names a dossier **artefact** claim; the mapping
//!   carries that claim's stable id and its dated artefact (`ref` + `date`). A resolved sentence
//!   has a dated artefact, which is exactly row 5's requirement.
//! * [`ClaimState::Unresolved`] — no artefact supports the sentence. The mapping carries the
//!   **exact sentence** (the quoted span) and the ranked candidate rows, so a fresh
//!   `blog-fact-verifier` run can decide it.
//! * [`ClaimState::Failed`] — the only candidate is an **open question**: the article states as
//!   fact something the dossier has not settled. A failed assertion, never a pass.
//!
//! [`ClaimMapResult::slice_claim_ids`] is the join into B04's `blog.dossier_slice`: the claim ids
//! a verifier or fixer needs (the resolved claim plus every unresolved candidate). The caller
//! passes them to `blog.dossier_slice`, which returns the minimal evidence — never the whole
//! dossier.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::model::{
    Artefact, Dossier, artefact_claim_stable_id, normalize, parse_dossier, question_stable_id,
};

/// The largest candidate list one unresolved sentence carries to the verifier.
pub const MAX_CANDIDATES: usize = 3;
/// A normalized claim shorter than this is not used for a substring join (it would match noise).
pub const MIN_CLAIM_CHARS: usize = 12;

/// The state of one sentence against the dossier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClaimState {
    /// A dossier artefact claim supports the sentence.
    Resolved,
    /// No artefact supports the sentence; it goes to the verifier with its candidates.
    Unresolved,
    /// The only candidate is an open question: a failed assertion.
    Failed,
}

/// A dated artefact behind a resolved sentence (BLOG-SPEC §5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DatedArtefact {
    /// One of `repo_path | pull_request | migration | metric | deployment`, when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The reference: repo path@commit, PR, run id, or metric+date.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The observation date, ISO `YYYY-MM-DD`.
    pub date: String,
}

/// One candidate dossier row a verifier may consider for an unresolved sentence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Candidate {
    /// `artefact` or `open_question`.
    pub kind: String,
    /// The row's stable id (an artefact claim id, or an open-question id).
    pub id: String,
    /// The row's text.
    pub text: String,
    /// The artefact's date, when the candidate is an artefact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

/// One sentence and its join.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SentenceMapping {
    /// The exact sentence span the join was made over.
    pub text: String,
    /// The state.
    pub state: ClaimState,
    /// The resolved claim's stable id (only when [`ClaimState::Resolved`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_id: Option<String>,
    /// The dated artefact behind a resolved sentence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artefact: Option<DatedArtefact>,
    /// The candidate rows an unresolved (or failed) sentence carries to the verifier.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<Candidate>,
    /// Why the sentence is failed (`answered_from_open_question`), when it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The row-5 mapping over one article body and its dossier.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClaimMapResult {
    /// The article slug.
    pub slug: String,
    /// One mapping per body sentence, in document order.
    pub sentences: Vec<SentenceMapping>,
    /// The claim ids to pass to `blog.dossier_slice` for a verifier's minimal evidence. Only real
    /// claim ids (`c…`) enter here; an open-question id is never included (it is a `failed`
    /// verdict, not evidence).
    pub slice_claim_ids: Vec<String>,
}

/// The `blog.claim_map` input.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimMapInput {
    /// The article slug the findings name.
    pub slug: String,
    /// The article body (the `<!--build … -->` block may be present; it is stripped).
    pub body: String,
    /// The dossier TOML.
    pub dossier_toml: String,
}

/// The error a claim map returns when its dossier does not parse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClaimMapError {
    /// The parse detail.
    pub detail: String,
}

impl ClaimMapError {
    /// The stable code (`invalid_dossier`).
    pub fn code(&self) -> &'static str {
        "invalid_dossier"
    }
}

impl std::fmt::Display for ClaimMapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the dossier is not valid TOML: {}", self.detail)
    }
}

impl std::error::Error for ClaimMapError {}

/// Join the article body's sentences to the dossier's artefact claims.
pub fn claim_map(input: &ClaimMapInput) -> Result<ClaimMapResult, ClaimMapError> {
    let dossier = parse_dossier(&input.dossier_toml).map_err(|error| ClaimMapError {
        detail: error.to_string(),
    })?;
    Ok(claim_map_dossier(&input.slug, &input.body, &dossier))
}

/// The pure join over an already-parsed dossier.
pub fn claim_map_dossier(slug: &str, body: &str, dossier: &Dossier) -> ClaimMapResult {
    let artefacts = artefact_rows(slug, dossier);
    let questions = question_rows(slug, dossier);

    let mut sentences = Vec::new();
    let mut slice_ids: BTreeSet<String> = BTreeSet::new();
    for sentence in split_sentences(body) {
        let norm = normalize(&sentence);
        if norm.is_empty() {
            continue;
        }
        // 1. A dossier artefact claim supports the sentence.
        if let Some(artefact) = artefacts
            .iter()
            .find(|row| claim_supports(&norm, &row.claim_norm))
        {
            slice_ids.insert(artefact.id.clone());
            sentences.push(SentenceMapping {
                text: sentence,
                state: ClaimState::Resolved,
                claim_id: Some(artefact.id.clone()),
                artefact: Some(DatedArtefact {
                    kind: artefact.artefact.kind.clone(),
                    reference: artefact.artefact.ref_.clone(),
                    date: artefact.artefact.date.clone(),
                }),
                candidates: Vec::new(),
                reason: None,
            });
            continue;
        }
        // 2. The sentence is answered only by an open question — a failed assertion. An open
        // question is not evidence, so its `q…` id never enters `slice_claim_ids`: the slice is a
        // slice of the dossier's *claims* (`c…`), and an open question stays a `failed` verdict.
        if let Some(question) = questions
            .iter()
            .find(|row| claim_supports(&norm, &row.text_norm))
        {
            sentences.push(SentenceMapping {
                text: sentence,
                state: ClaimState::Failed,
                claim_id: None,
                artefact: None,
                candidates: vec![Candidate {
                    kind: "open_question".to_string(),
                    id: question.id.clone(),
                    text: question.text.clone(),
                    date: None,
                }],
                reason: Some("answered_from_open_question".to_string()),
            });
            continue;
        }
        // 3. No artefact supports it: rank the candidates and escalate.
        let candidates = rank_candidates(&norm, &artefacts);
        for candidate in &candidates {
            slice_ids.insert(candidate.id.clone());
        }
        sentences.push(SentenceMapping {
            text: sentence,
            state: ClaimState::Unresolved,
            claim_id: None,
            artefact: None,
            candidates,
            reason: None,
        });
    }

    ClaimMapResult {
        slug: slug.to_string(),
        sentences,
        slice_claim_ids: slice_ids.into_iter().collect(),
    }
}

struct ArtefactRow<'a> {
    id: String,
    claim_norm: String,
    artefact: &'a Artefact,
}

struct QuestionRow {
    id: String,
    text: String,
    text_norm: String,
}

fn artefact_rows<'a>(slug: &str, dossier: &'a Dossier) -> Vec<ArtefactRow<'a>> {
    dossier
        .artefact
        .iter()
        .map(|artefact| ArtefactRow {
            id: artefact_claim_stable_id(slug, &artefact.claim),
            claim_norm: normalize(&artefact.claim),
            artefact,
        })
        .collect()
}

fn question_rows(slug: &str, dossier: &Dossier) -> Vec<QuestionRow> {
    dossier
        .open_question
        .iter()
        .map(|question| QuestionRow {
            id: question_stable_id(slug, &question.text),
            text: question.text.clone(),
            text_norm: normalize(&question.text),
        })
        .collect()
}

/// A claim supports a sentence when the sentence carries it: equal, or the sentence contains a
/// sufficiently long claim. A short claim is never used for a substring join.
fn claim_supports(sentence_norm: &str, claim_norm: &str) -> bool {
    if claim_norm.chars().count() < MIN_CLAIM_CHARS {
        return false;
    }
    sentence_norm == claim_norm || sentence_norm.contains(claim_norm)
}

/// The unresolved sentence's candidates, best token overlap first, ties broken by id.
fn rank_candidates(sentence_norm: &str, artefacts: &[ArtefactRow<'_>]) -> Vec<Candidate> {
    let sentence_tokens = tokens(sentence_norm);
    let mut scored: Vec<(f64, &ArtefactRow<'_>)> = artefacts
        .iter()
        .map(|row| (jaccard(&sentence_tokens, &tokens(&row.claim_norm)), row))
        .collect();
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.id.cmp(&b.1.id))
    });
    scored
        .into_iter()
        .take(MAX_CANDIDATES)
        .map(|(_, row)| Candidate {
            kind: "artefact".to_string(),
            id: row.id.clone(),
            text: row.artefact.claim.clone(),
            date: Some(row.artefact.date.clone()),
        })
        .collect()
}

/// Split visible body text into sentences on `.`/`!`/`?` boundaries.
fn split_sentences(body: &str) -> Vec<String> {
    let visible = visible_text(body);
    let mut sentences = Vec::new();
    let mut current = String::new();
    for character in visible.chars() {
        current.push(character);
        if matches!(character, '.' | '!' | '?') {
            let trimmed = current.trim();
            if !trimmed.is_empty() {
                sentences.push(trimmed.to_string());
            }
            current.clear();
        }
    }
    let tail = current.trim();
    if !tail.is_empty() {
        sentences.push(tail.to_string());
    }
    sentences
}

fn visible_text(fragment: &str) -> String {
    use std::sync::OnceLock;
    static SCRIPT: OnceLock<regex::Regex> = OnceLock::new();
    static TAG: OnceLock<regex::Regex> = OnceLock::new();
    static WS: OnceLock<regex::Regex> = OnceLock::new();
    let script = SCRIPT.get_or_init(|| {
        regex::Regex::new(r"(?s)<script\b.*?</script>|<style\b.*?</style>")
            .expect("script/style regex")
    });
    let tag = TAG.get_or_init(|| regex::Regex::new(r"<[^>]+>").expect("tag regex"));
    let ws = WS.get_or_init(|| regex::Regex::new(r"\s+").expect("whitespace regex"));
    let stripped = script.replace_all(fragment, " ");
    let without_tags = tag.replace_all(stripped.as_ref(), " ");
    ws.replace_all(without_tags.as_ref(), " ")
        .trim()
        .to_string()
}

fn tokens(normalized: &str) -> BTreeSet<String> {
    normalized
        .split_whitespace()
        .map(|token| {
            token
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_string()
        })
        .filter(|token| !token.is_empty())
        .collect()
}

fn jaccard(left: &BTreeSet<String>, right: &BTreeSet<String>) -> f64 {
    if left.is_empty() && right.is_empty() {
        return 0.0;
    }
    let intersection = left.intersection(right).count() as f64;
    let union = left.union(right).count() as f64;
    if union == 0.0 {
        0.0
    } else {
        intersection / union
    }
}
