//! B06 (#1718) — `blog.claim_map`: the row-5 join (article sentences ↔ dossier claims).
//!
//! Given an article body and its dossier, this splits the body into sentences, joins each
//! conveyor assertion to the dossier claim that supports it, and classifies the result:
//!
//! * [`ClaimState::Resolved`] — the sentence carries a valid `{{claim:<stable-id>}}` marker for a
//!   dossier claim with an artefact, or names a dossier **artefact** claim, which resolves to the
//!   source claim it supports; the mapping carries that claim's content id and its dated artefact
//!   (`ref` + `date`). A resolved sentence has a dated artefact, which is exactly row 5's
//!   requirement. The marker is stripped before sentence normalization and never survives into
//!   rendered HTML (`blog.render`).
//! * [`ClaimState::Unresolved`] — no artefact supports the sentence. The mapping carries the
//!   **exact sentence** (the quoted span) and the ranked candidate rows, so a fresh
//!   `blog-fact-verifier` run can decide it.
//! * [`ClaimState::Failed`] — the only candidate is an **open question**: the article states as
//!   fact something the dossier has not settled. A failed assertion, never a pass.
//!
//! Identity is B04's: a source claim's id is its [`SourceClaim::content_id`]
//! (`c` + 12 hex over `slug␟source␟chapters␟pages␟quote-or-text`); an artefact resolves to the
//! source claim it names; an open question carries **no** id.
//!
//! [`ClaimMapResult::slice_claim_ids`] is the join into B04's `blog.dossier_slice`: the claim ids
//! a verifier or fixer needs (the resolved claim plus every unresolved candidate). The caller
//! passes them to `blog.dossier_slice`, which returns the minimal evidence — never the whole
//! dossier.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::capture_status::CaptureMetadata;
use crate::model::{Artefact, Dossier, SourceClaim};
use crate::normalize;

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
    /// The row's stable id: the source-claim id an artefact resolves to. `None` for an open
    /// question, which carries no id (it is not evidence).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The row's text.
    pub text: String,
    /// The artefact's date, when the candidate is an artefact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The artefact's note, which may carry `capture_status` and `capture_date`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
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
    /// claim ids (`c…`) enter here; an open question has no id, so a `failed` verdict never
    /// contributes one.
    pub slice_claim_ids: Vec<String>,
    /// The resolved sentences that reproduce a design/requirement dossier claim word for word under
    /// an explicit design attribution and that claim's own marker, one per line, or `none`.
    ///
    /// This is prompt text for the editor: the join has already proved these sentences faithful,
    /// so `status_fidelity` must not reject the dossier's own wording. It never changes a verdict.
    #[serde(default)]
    pub verbatim_claims: String,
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
    /// The authored article sections, when the caller has them (the review workflow does), so
    /// the deterministic citation check can require every external/classical assertion sentence
    /// to carry a citation marker naming a dossier source claim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sections: Option<crate::review::ArticleSections>,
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
    let dossier = Dossier::parse_toml(&input.dossier_toml).map_err(|error| ClaimMapError {
        detail: error.to_string(),
    })?;
    Ok(claim_map_dossier_with_sections(
        &input.slug,
        &input.body,
        &dossier,
        input.sections.as_ref(),
    ))
}

/// The pure join over an already-parsed dossier.
pub fn claim_map_dossier(slug: &str, body: &str, dossier: &Dossier) -> ClaimMapResult {
    claim_map_dossier_with_sections(slug, body, dossier, None)
}

/// The pure join over an already-parsed dossier, with optional beat sections for citation
/// coverage.
pub fn claim_map_dossier_with_sections(
    slug: &str,
    body: &str,
    dossier: &Dossier,
    sections: Option<&crate::review::ArticleSections>,
) -> ClaimMapResult {
    let artefacts = artefact_rows(dossier);
    let questions = question_rows(dossier);
    let external_claims = external_source_claims(dossier);
    let external_vocab = external_vocabulary(dossier, &external_claims);
    let mut artefact_by_claim: BTreeMap<&str, usize> = BTreeMap::new();
    for (index, row) in artefacts.iter().enumerate() {
        artefact_by_claim.entry(row.id.as_str()).or_insert(index);
    }

    let items = sentence_items(body, sections);
    let mut sentences = Vec::new();
    let mut slice_ids: BTreeSet<String> = BTreeSet::new();
    let mut verbatim: Vec<String> = Vec::new();
    for (sentence, beat) in items {
        let markers = claim_marker_ids(&sentence);
        let visible = strip_markers(&sentence);
        let norm = normalize(&visible);
        if norm.is_empty() {
            continue;
        }
        // 0. Process commentary (truncation, internal spec identifiers, tooling/process narration)
        // is never publishable prose: BLOG-SPEC §3 says the reader never sees our process. A
        // sentence carrying it fails deterministically before any artefact join, so the review
        // convergence routes the containing beat to the bounded fixer.
        if let Some(leak) = process_leak_reason(&visible) {
            sentences.push(SentenceMapping {
                text: sentence,
                state: ClaimState::Failed,
                claim_id: None,
                artefact: None,
                candidates: Vec::new(),
                reason: Some(format!("process_leak: {leak}")),
            });
            continue;
        }
        // 0b. Citation markers are checked for coverage below: a marker naming a source with no
        // dossier source claim (or a dangling capture) does not cover an external assertion, but
        // an internal claim-marker or artefact-joined sentence keeps its existing resolution.
        let cited_sources = citation_source_ids(&sentence);
        let missing_citation = cited_sources
            .iter()
            .find(|sid| !external_claims.contains_key(*sid));
        let cited = cited_sources
            .iter()
            .any(|sid| external_claims.contains_key(sid));
        // 1. A valid {{claim:<stable-id>}} marker naming a dossier artefact claim resolves the
        // sentence deterministically. A marker that names no claim, or a claim without a dated
        // artefact, does not resolve: it falls through to the claim-text/open-question joins.
        if let Some(artefact) = markers
            .iter()
            .filter_map(|id| artefact_by_claim.get(id).map(|index| &artefacts[*index]))
            .next()
        {
            let mapped = artefact_mapping(&sentence, &visible, artefact);
            if mapped.state == ClaimState::Resolved {
                slice_ids.insert(artefact.id.clone());
                if markers.iter().all(|id| *id == artefact.id)
                    && reproduces_attributed_claim(&visible, artefact)
                    && !verbatim.contains(&sentence)
                {
                    verbatim.push(sentence.clone());
                }
            }
            sentences.push(mapped);
            continue;
        }
        // 2. A dossier artefact claim supports the sentence by its claim text.
        if let Some(artefact) = artefacts
            .iter()
            .find(|row| claim_supports(&norm, &row.claim_norm))
        {
            let mapped = artefact_mapping(&sentence, &visible, artefact);
            if mapped.state == ClaimState::Resolved {
                slice_ids.insert(artefact.id.clone());
            }
            sentences.push(mapped);
            continue;
        }
        // 3. The sentence is answered only by an open question — a failed assertion. An open
        // question is not evidence and carries no id, so it never enters `slice_claim_ids`: the
        // slice is a slice of the dossier's *claims* (`c…`), and an open question stays a
        // `failed` verdict.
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
                    id: None,
                    text: question.text.clone(),
                    date: None,
                    note: None,
                }],
                reason: Some("answered_from_open_question".to_string()),
            });
            continue;
        }
        // 3b. Citation coverage: every external/classical assertion sentence outside the claim
        // beat and outside design-attributed conveyor claims must carry a citation marker naming
        // a dossier source claim. The classical beat requires coverage sentence by sentence; in
        // other beats a sentence with an external cue or shared external-source vocabulary needs
        // a citation.
        if markers.is_empty()
            && !cited
            && requires_citation(&visible, beat.as_deref(), &external_vocab)
        {
            let reason = match missing_citation {
                Some(missing) => format!(
                    "uncited_external: citation names source '{missing}', which has no dossier source claim"
                ),
                None => "uncited_external: external/classical assertion has no citation marker naming a dossier source claim".to_string(),
            };
            sentences.push(SentenceMapping {
                text: sentence,
                state: ClaimState::Failed,
                claim_id: None,
                artefact: None,
                candidates: Vec::new(),
                reason: Some(reason),
            });
            continue;
        }
        // 4. No artefact supports it: rank the candidates and escalate.
        let candidates = rank_candidates(&norm, &artefacts);
        if let Some(reason) = candidate_guard(&visible, &norm, &artefacts) {
            sentences.push(SentenceMapping {
                text: sentence,
                state: ClaimState::Failed,
                claim_id: None,
                artefact: None,
                candidates,
                reason: Some(reason),
            });
            continue;
        }
        for candidate in &candidates {
            if let Some(id) = &candidate.id {
                slice_ids.insert(id.clone());
            }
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
        verbatim_claims: if verbatim.is_empty() {
            "none".to_owned()
        } else {
            verbatim.join("\n")
        },
    }
}

/// Split the article into (sentence, beat) items. When the caller supplies the authored
/// sections, each beat is split separately so its id travels with every sentence; otherwise the
/// body is split with no beat context.
fn sentence_items(
    body: &str,
    sections: Option<&crate::review::ArticleSections>,
) -> Vec<(String, Option<String>)> {
    if let Some(sections) = sections {
        let mut items = Vec::new();
        for beat in &sections.order {
            let Some(text) = sections.beats.get(beat) else {
                continue;
            };
            for sentence in split_sentences(text) {
                items.push((sentence, Some(beat.clone())));
            }
        }
        if !items.is_empty() {
            return items;
        }
    }
    split_sentences(body)
        .into_iter()
        .map(|sentence| (sentence, None))
        .collect()
}

/// Source ids named by `{{cite:<id>, <locator>}}` markers or rendered
/// `<span class="cite">(<id>, <locator>)</span>` spans in a sentence.
pub fn citation_source_ids(text: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{cite:") {
        let after = &rest[start + "{{cite:".len()..];
        match closed_marker_end(after) {
            Some(end) => {
                let body = &after[..end];
                if let Some(sid) = body.split(',').next().map(str::trim)
                    && !sid.is_empty()
                {
                    ids.push(sid.to_owned());
                }
                rest = &after[end + 2..];
            }
            None => match after.find("{{") {
                Some(next) => rest = &after[next..],
                None => break,
            },
        }
    }
    use std::sync::OnceLock;
    static SPAN: OnceLock<regex::Regex> = OnceLock::new();
    let span = SPAN.get_or_init(|| {
        regex::Regex::new(r#"(?s)<span\s+class="cite">\(([^)]*)\)</span>"#)
            .expect("citation span regex")
    });
    for caps in span.captures_iter(text) {
        let inner = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        if let Some(sid) = inner.split(',').next().map(str::trim)
            && !sid.is_empty()
        {
            ids.push(sid.to_owned());
        }
    }
    ids
}

/// External source claims in a dossier: for each source id, the non-repository claim texts.
pub(crate) fn external_source_claims(dossier: &Dossier) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for source in &dossier.source {
        let mut claims = Vec::new();
        for claim in &source.claim {
            if claim.text.trim().is_empty() {
                continue;
            }
            let sections = claim.sections.as_deref().unwrap_or("");
            let url = claim.url.as_deref().or(source.url.as_deref()).unwrap_or("");
            if crate::is_repository_locator(sections)
                || crate::is_repository_document_reference(url)
            {
                continue;
            }
            claims.push(claim.text.clone());
        }
        if !claims.is_empty() {
            map.insert(source.id.clone(), claims);
        }
    }
    map
}

/// Distinctive external vocabulary from the dossier's source claims, ids and capture URLs.
pub(crate) fn external_vocabulary(
    dossier: &Dossier,
    external_claims: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    let mut push = |text: &str| {
        for term in crate::evidence::distinctive_terms(text) {
            if term.chars().count() >= 4
                && !is_generic_vocabulary_term(&term)
                && !terms.contains(&term)
            {
                terms.push(term);
            }
        }
    };
    for (sid, claims) in external_claims {
        push(sid);
        for claim in claims {
            push(claim);
        }
        if let Some(source) = dossier.source.iter().find(|source| &source.id == sid)
            && let Some(url) = source.url.as_deref()
        {
            for segment in url.split(|ch: char| !ch.is_alphanumeric()) {
                if segment.chars().count() >= 4 {
                    push(segment);
                }
            }
        }
    }
    terms
}

/// Generic words that appear in many source claims and must not by themselves mark an arbitrary
/// article sentence as an external assertion.
fn is_generic_vocabulary_term(term: &str) -> bool {
    matches!(
        term,
        "work"
            | "works"
            | "worked"
            | "working"
            | "line"
            | "lines"
            | "board"
            | "boards"
            | "status"
            | "state"
            | "states"
            | "system"
            | "systems"
            | "data"
            | "time"
            | "times"
            | "make"
            | "makes"
            | "support"
            | "supports"
            | "form"
            | "forms"
            | "part"
            | "parts"
            | "tool"
            | "tools"
            | "plan"
            | "plans"
            | "case"
            | "cases"
            | "value"
            | "values"
            | "level"
            | "levels"
            | "point"
            | "points"
            | "order"
            | "step"
            | "steps"
            | "process"
            | "processes"
            | "result"
            | "results"
            | "number"
            | "numbers"
            | "type"
            | "types"
            | "name"
            | "names"
            | "rule"
            | "rules"
            | "role"
            | "roles"
            | "team"
            | "teams"
            | "cost"
            | "costs"
            | "rate"
            | "rates"
            | "change"
            | "changes"
            | "read"
            | "reads"
            | "queue"
            | "queues"
            | "bound"
            | "bounds"
            | "bounded"
            | "flight"
            | "pace"
            | "paces"
            | "set"
            | "sets"
            | "whole"
            | "claimed"
            | "live"
            | "run"
            | "runs"
            | "running"
            | "used"
            | "use"
            | "uses"
            | "call"
            | "calls"
            | "claim"
            | "claims"
            | "show"
            | "shows"
            | "give"
            | "gives"
            | "help"
            | "helps"
            | "mean"
            | "means"
            | "require"
            | "requires"
            | "include"
            | "includes"
            // Ordinary business, engineering and transfer vocabulary: sharing one of these
            // words with an external definition does not make a sentence an external assertion.
            | "production"
            | "productions"
            | "manufacturing"
            | "manufacture"
            | "manufactured"
            | "factory"
            | "factories"
            | "lean"
            | "management"
            | "manage"
            | "managed"
            | "managing"
            | "visual"
            | "performance"
            | "perform"
            | "performs"
            | "performed"
            | "indicator"
            | "indicators"
            | "activity"
            | "activities"
            | "operation"
            | "operations"
            | "operational"
            | "improve"
            | "improves"
            | "improved"
            | "improvement"
            | "improvements"
            | "practice"
            | "practices"
            | "physical"
            | "daily"
            | "whether"
            | "ahead"
            | "late"
            | "schedule"
            | "purpose"
            | "attention"
            | "control"
            | "controls"
            | "controlled"
            | "behaviour"
            | "behaviours"
            | "behavior"
            | "behaviors"
            | "quality"
            | "efficiency"
            | "effective"
            | "delivery"
            | "product"
            | "products"
            | "service"
            | "services"
            | "business"
            | "engineering"
            | "industry"
            | "industrial"
            | "organisation"
            | "organizations"
            | "organisations"
            | "organization"
            | "measure"
            | "measures"
            | "measured"
            | "measurement"
            | "measurements"
            | "metric"
            | "metrics"
            | "outcome"
            | "outcomes"
            | "feedback"
            | "rework"
            | "latency"
            | "architecture"
            | "design"
            | "designs"
            | "designed"
            | "proposal"
            | "proposals"
            | "proposed"
            | "hypothesis"
            | "evidence"
            | "analysis"
            | "https"
            | "http"
            | "www"
            | "org"
            | "archive"
            | "terms"
            | "easy"
            | "spot"
            | "cards"
            | "cord"
            | "identification"
            | "standards"
            | "distinguishing"
            | "abnormalities"
            | "artifacts"
            | "artefacts"
            | "com"
    )
}

/// Phrases marking a sentence as conveyor design, requirement, recommendation or transfer
/// analysis rather than a substantive external assertion. Such a sentence is not flagged merely
/// for sharing ordinary domain vocabulary (`production`, `manufacturing`, `factory`, `lean`,
/// `board`, `status`, `theoretical`, `practitioner`) and is not forced to cite an external source
/// in the classical beat.
fn is_design_or_analysis_framing(visible: &str) -> bool {
    let lower = visible.to_ascii_lowercase();
    const PHRASES: &[&str] = &[
        // Recommendation / action framing.
        "for a leader",
        "leaders should",
        "the actionable step",
        "the first step is",
        "the second step is",
        "the next step is",
        "before committing",
        "should treat",
        "instrument the system",
        "these measurements",
        "empirical validation",
        "practical payoff",
        "theoretical advantage",
        "architectural proposal",
        "hypothesis to be tested",
        // Conveyor design / requirement attribution.
        "the design record",
        "a design record",
        "the design document",
        "a design document",
        "the specification",
        "the design proposes",
        "the design specifies",
        "the design identifies",
        "the design addresses",
        "the design ensures",
        "the design must ",
        "the design remains",
        "the design's",
        "a design that",
        "this design",
        "the design constraint",
        // Conveyor mechanism / engineering vocabulary.
        "computed read",
        "computed presence",
        "computed queues",
        "computed queue",
        "presence is a computed",
        "stored heartbeat",
        "stored-heartbeat",
        "stored signal",
        "heartbeat",
        "presence table",
        "presence entry",
        "event stream",
        "the stream adds",
        "tenant-wide topic",
        "sse surface",
        "run transition",
        "run state",
        "lease state",
        "crashed writer",
        "writer crashes",
        "writer has crashed",
        "crashes mid-operation",
        "distributed orchestration system",
        "distributed across processes",
        "separate surface",
        "ghost state",
        "ghost presence",
        "ghost row",
        "state of ai runs",
        "ai runs",
        "display layer",
        "feedback loop",
        "feedback loops",
        "feedback cycle",
        "feedback cycles",
        "rework",
        "latency",
        "projection lag",
        "event ordering",
        "second truth",
        // Transfer / analysis framing.
        "what does not transfer",
        "what transfers",
        "does not transfer",
        "transferable principle",
        "generalisable lesson",
        "generalizable lesson",
        "practitioner lesson",
        "this constraint",
        "no analogue",
        "no analog",
        "governing boundary",
        "does not automatically hold",
        "the same logic applies",
        "the claim would be proven wrong",
        "falsifier",
        "settle the question",
        "operating model design",
        "conveyor operating model",
    ];
    PHRASES.iter().any(|phrase| lower.contains(*phrase))
}

/// Whether `phrase` occurs in `text` on alphanumeric word boundaries.
fn contains_phrase(text: &str, phrase: &str) -> bool {
    let mut start = 0;
    while let Some(offset) = text[start..].find(phrase) {
        let index = start + offset;
        let end = index + phrase.len();
        let before = index == 0
            || !text[..index]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_alphanumeric());
        let after = end >= text.len()
            || !text[end..]
                .chars()
                .next()
                .is_some_and(|ch| ch.is_alphanumeric());
        if before && after {
            return true;
        }
        start = index + phrase.chars().next().map_or(1, |ch| ch.len_utf8());
    }
    false
}

/// Whether a sentence makes a substantive external/classical assertion requiring a citation.
pub(crate) fn requires_citation(
    visible: &str,
    beat: Option<&str>,
    external_vocab: &[String],
) -> bool {
    let norm = normalize(visible);
    if norm.is_empty() {
        return false;
    }
    if beat == Some("claim") {
        return false;
    }
    // A question is not an assertion.
    if visible.trim_end().ends_with('?') {
        return false;
    }
    // Conveyor design, requirement, recommendation and transfer-analysis framing is not an
    // external assertion, even when it carries ordinary domain words or the classical beat.
    if is_design_or_analysis_framing(visible) {
        return false;
    }
    if beat == Some("classical") {
        // Every remaining classical assertion must be cited.
        return true;
    }
    if has_external_cue(&norm) {
        return true;
    }
    // Shared distinctive external vocabulary needs at least two distinct non-generic matches:
    // one incidental overlap with an external definition is not a substantive assertion, while
    // a faithful paraphrase of several distinctive terms is. Generic words (`production`,
    // `manufacturing`, `factory`, `lean`, `board`, `status`, ...) are excluded from
    // `external_vocabulary` by `is_generic_vocabulary_term`.
    let mut matched: BTreeSet<String> = BTreeSet::new();
    for term in crate::evidence::distinctive_terms(visible) {
        if term.chars().count() < 4 {
            continue;
        }
        if external_vocab
            .iter()
            .any(|vocab| crate::evidence::terms_match(&term, vocab))
        {
            matched.insert(term);
        }
    }
    matched.len() >= 2
}

/// External-domain cue words and phrases that mark a sentence as a substantive external or
/// literature assertion. Ordinary business/engineering words (`lean`, `manufacturing`, `factory`,
/// `standardized`, `theoretical`, `framework`, `practitioner`) are not cues on their own; they
/// need their domain phrase or an explicit external attribution, and design/recommendation or
/// transfer-analysis framing is never an external cue.
pub fn has_external_cue(normalized: &str) -> bool {
    if is_design_or_analysis_framing(normalized) {
        return false;
    }
    let lower = normalized.to_lowercase();
    const WORDS: &[&str] = &[
        "classical",
        "kaizen",
        "gemba",
        "kanban",
        "andon",
        "toyota",
        "literature",
        "tradition",
        "theorist",
        "theorists",
        "scholar",
        "scholars",
        "scholarly",
        "practitioners",
    ];
    if WORDS.iter().any(|word| contains_phrase(&lower, word)) {
        return true;
    }
    const PHRASES: &[&str] = &[
        "lean enterprise institute",
        "lean post",
        "lean tradition",
        "lean literature",
        "lean manufacturing",
        "lean practice",
        "lean production",
        "lean visual management",
        "lean thinking",
        "classical tradition",
        "classical account",
        "classical assumption",
        "classical gemba",
        "traditional manufacturing",
        "traditional visual",
        "visual management",
        "standardized work",
        "standardised work",
        "factory floor",
        "factory board",
        "factory boards",
        "manufacturing studies",
        "manufacturing cell",
        "theoretical framework",
        "theoretical account",
        "theoretical literature",
    ];
    PHRASES.iter().any(|phrase| contains_phrase(&lower, phrase))
}

struct ArtefactRow<'a> {
    id: String,
    claim_norm: String,
    claim_text: String,
    artefact: &'a Artefact,
}

struct QuestionRow {
    text: String,
    text_norm: String,
}

/// The id a source claim carries under B04's identity: the merge-assigned `stable_id` when the
/// dossier has one, else the deterministic content id over the dossier slug and the claim.
fn claim_id(dossier: &Dossier, source_id: &str, claim: &SourceClaim) -> String {
    claim
        .stable_id
        .clone()
        .unwrap_or_else(|| claim.content_id(&dossier.meta.slug, source_id))
}

/// Resolve an artefact's claim reference (stable id or claim text) to the claim text it names
/// and that claim's id: a source claim or a source-less conveyor claim. An artefact that resolves
/// to no claim proves nothing under B04's model, so it is not an evidence row here (the dossier
/// validator names it separately).
fn resolve_claim(dossier: &Dossier, reference: &str) -> Option<(String, String)> {
    let wanted = normalize(reference);
    for source in &dossier.source {
        for claim in &source.claim {
            let id = claim_id(dossier, &source.id, claim);
            if id == reference
                || claim.stable_id.as_deref() == Some(reference)
                || normalize(&claim.text) == wanted
            {
                return Some((id, claim.text.clone()));
            }
        }
    }
    for claim in &dossier.conveyor_claim {
        let id = claim
            .stable_id
            .clone()
            .unwrap_or_else(|| claim.content_id(&dossier.meta.slug));
        if id == reference
            || claim.stable_id.as_deref() == Some(reference)
            || normalize(&claim.text) == wanted
        {
            return Some((id, claim.text.clone()));
        }
    }
    None
}

fn artefact_rows(dossier: &Dossier) -> Vec<ArtefactRow<'_>> {
    dossier
        .artefact
        .iter()
        .filter_map(|artefact| {
            let (id, text) = resolve_claim(dossier, &artefact.claim)?;
            Some(ArtefactRow {
                id,
                claim_norm: normalize(&text),
                claim_text: text,
                artefact,
            })
        })
        .collect()
}

fn question_rows(dossier: &Dossier) -> Vec<QuestionRow> {
    dossier
        .open_question
        .iter()
        .map(|question| QuestionRow {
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
            id: Some(row.id.clone()),
            text: row.claim_text.clone(),
            date: Some(row.artefact.date.clone()),
            note: row.artefact.note.clone(),
        })
        .collect()
}

/// The sentence mapping for a sentence supported by a dossier artefact, refusing an unbuilt
/// source presented as built or an observation date presented as the document date.
fn artefact_mapping(sentence: &str, visible: &str, artefact: &ArtefactRow<'_>) -> SentenceMapping {
    let metadata = CaptureMetadata::from_note(artefact.artefact.note.as_deref().unwrap_or(""));
    if let Some(reason) = observation_date_reason(visible, &artefact.artefact.date, &metadata) {
        return SentenceMapping {
            text: sentence.to_owned(),
            state: ClaimState::Failed,
            claim_id: Some(artefact.id.clone()),
            artefact: None,
            candidates: Vec::new(),
            reason: Some(reason),
        };
    }
    let built_phrase = built_as_fact(visible);
    if metadata.status_is_unbuilt()
        && !implementation_attributed(visible)
        && (built_phrase.is_some() || !design_attributed(visible))
    {
        return SentenceMapping {
            text: sentence.to_owned(),
            state: ClaimState::Failed,
            claim_id: Some(artefact.id.clone()),
            artefact: None,
            candidates: Vec::new(),
            reason: Some(unbuilt_as_built_reason(&metadata, built_phrase)),
        };
    }
    SentenceMapping {
        text: sentence.to_owned(),
        state: ClaimState::Resolved,
        claim_id: Some(artefact.id.clone()),
        artefact: Some(DatedArtefact {
            kind: artefact.artefact.kind.clone(),
            reference: artefact.artefact.reference.clone(),
            date: artefact.artefact.date.clone(),
        }),
        candidates: Vec::new(),
        reason: None,
    }
}

/// Whether a sentence restates an unbuilt artefact's claim word for word under an explicit design
/// attribution.
///
/// Only the attribution head may differ (`The design record specifies that …` against `The design
/// document dated <capture date> specifies that …`), and a date it states must be the capture's
/// own. Any other changed, added or missing word is not a reproduction.
fn reproduces_attributed_claim(visible: &str, artefact: &ArtefactRow<'_>) -> bool {
    let metadata = CaptureMetadata::from_note(artefact.artefact.note.as_deref().unwrap_or(""));
    if !metadata.status_is_unbuilt() {
        return false;
    }
    let Some((date, content)) = design_attribution(visible) else {
        return false;
    };
    let Some((_, claim_content)) = design_attribution(&artefact.claim_text) else {
        return false;
    };
    let date_matches = match date {
        Some(date) => metadata.document_date.as_deref() == Some(date.as_str()),
        None => true,
    };
    date_matches && content == claim_content
}

/// Split `The design record|document [dated D] specifies|states|proposes that <content>` into its
/// date and normalised content, ignoring the final full stop.
fn design_attribution(text: &str) -> Option<(Option<String>, String)> {
    use std::sync::OnceLock;
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let normalized = normalize(text);
    let body = normalized.trim_end_matches(['.', ' ']);
    let captures = RE
        .get_or_init(|| {
            regex::Regex::new(
                r"^(?:the|a) design (?:record|document)(?: dated (\d{4}-\d{2}-\d{2}))? (?:specifies|states|proposes) that (.+)$",
            )
            .expect("design-attribution regex")
        })
        .captures(body)?;
    Some((
        captures.get(1).map(|date| date.as_str().to_owned()),
        captures.get(2)?.as_str().to_owned(),
    ))
}

/// Whether a sentence presents a source's observation date as the source document's own date.
fn observation_date_reason(
    visible: &str,
    observation_date: &str,
    metadata: &CaptureMetadata,
) -> Option<String> {
    let capture_date = metadata.document_date.as_deref()?;
    if observation_date.trim().is_empty() || observation_date.trim() == capture_date {
        return None;
    }
    let lower = visible.to_ascii_lowercase();
    let date = observation_date.trim().to_ascii_lowercase();
    let names_it = [
        format!("dated {date}"),
        format!("dated on {date}"),
        format!("date: {date}"),
        format!("date {date}"),
    ]
    .iter()
    .any(|needle| lower.contains(needle));
    names_it.then(|| {
        format!(
            "observation_date_as_document_date: {observation_date} is the observation date, but \
             the captured source is dated {capture_date}; use the document date or omit it"
        )
    })
}

/// Whether a sentence explicitly attributes behaviour to a design, proposal or plan rather than
/// asserting it as built fact.
fn design_attributed(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    [
        "design document",
        "design record",
        "the design ",
        "the design's",
        "a design document",
        "design document dated",
        "design says",
        "the design proposes",
        "design proposes",
        "design specifies",
        "design describes",
        "design intends",
        "design states",
        "the specification",
        "specification",
        "the spec",
        "spec says",
        "spec states",
        "spec requires",
        "spec records",
        "specifies",
        "requirement",
        "requirements",
        "requires that",
        "records the requirement",
        "not a built state",
        "is designed",
        "designed to",
        "designed as",
        "designed for",
        "is proposed",
        "proposed design",
        "proposes",
        "proposal",
        "planned",
        "plan to",
        "is planned",
        "planned as",
        "intends to",
        "intended to",
        "aims to",
        "envisaged",
        "not built",
        "not yet built",
        "unbuilt",
        "draft",
        "on the unit's own branch",
        "on its own branch",
        "records nothing as built",
    ]
    .iter()
    .any(|phrase| lower.contains(phrase))
}

/// Whether a sentence cites built implementation evidence (a code path, commit or pull request)
/// that can back an implemented-behaviour claim even when the supporting artefact is a design or
/// adopted requirement record.
fn implementation_attributed(text: &str) -> bool {
    use std::sync::OnceLock;
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(
            r"(?i)(?:\b(?:crates|apps|migrations)/[A-Za-z0-9_./-]+\.(?:rs|sql|ts|tsx|js|jsx|py|toml|yaml|yml|json|sh)\b|\b(?:commit|sha)\s+[0-9a-f]{7,40}\b|\b(?:pull request|pr)\s*#\d+\b|\bimplemented in\s+(?:crates|apps|migrations)/)",
        )
        .expect("implementation-attribution regex")
    })
    .is_match(text)
}

/// Whether a sentence makes an absolutist or present-tense operational claim about conveyor's
/// mechanism/architecture (for example an "architectural guarantee", "the architecture prevents
/// drift", "the mechanism is sound" or "the computed-queue mechanism projects work status").
///
/// Against design-only or adopted-requirement evidence these must be attributed to the design or
/// requirement or backed by implementation evidence; they cannot stand as unqualified present
/// fact. Used by `candidate_guard` for unresolved sentences, while `artefact_mapping` rejects any
/// unattributed sentence against an unbuilt artefact.
///
/// Returns the matched phrase so the refusal can name it.
fn design_overclaim(text: &str) -> Option<&str> {
    use std::sync::OnceLock;
    static PATTERNS: OnceLock<Vec<regex::Regex>> = OnceLock::new();
    let patterns = PATTERNS.get_or_init(|| {
        [
            r"(?i)\barchitectural\s+guarantee\b",
            r"(?i)\b(?:the\s+)?(?:architecture|design|mechanism|system|computed[- ]queue(?:\s+mechanism)?|queue|stream|presence|surface|platform)\s+(?:guarantees?|prevents?|eliminates?|ensures?|projects?|publishes?|computes?|derives?|enforces?|surfaces?)\b",
            r"(?i)\b(?:guarantees?|prevents?|eliminates?)\s+(?:drift|stale\w*|disagreement|forgetting|inconsistency|conflict)\b",
            r"(?i)\b(?:guarantee|architecture|design|mechanism|system)\b[^.]*\b(?:is|are)\s+(?:sound|real\s+and\s+valuable|guaranteed|absolute|infallible)\b",
            r"(?i)\b(?:the\s+)?mechanism\s+is\s+sound\b",
        ]
        .iter()
        .map(|pattern| regex::Regex::new(pattern).expect("design-overclaim regex"))
        .collect()
    });
    patterns
        .iter()
        .find_map(|pattern| pattern.find(text))
        .map(|matched| matched.as_str())
}

/// The deterministic failure reason for an unbuilt/requirement artefact presented as built fact,
/// naming the phrase that triggered it when there is one.
fn unbuilt_as_built_reason(metadata: &CaptureMetadata, phrase: Option<&str>) -> String {
    let status = metadata.status.as_deref().unwrap_or("design");
    let reason = if metadata.status_is_requirement() {
        format!(
            "unbuilt_as_built: the supporting source has capture_status={status}; it records a \
             requirement or specification, not a built state; attribute it as requirement/design \
             or cite built implementation evidence (a crates/... path or commit), never state it \
             as built or working"
        )
    } else {
        format!(
            "unbuilt_as_built: the supporting source has capture_status={status}; describe it as \
             design/proposed and attribute it, never as built or working"
        )
    };
    match phrase {
        Some(phrase) => format!("{reason}; matched phrase: \"{phrase}\""),
        None => reason,
    }
}

/// The first phrase in a sentence that asserts built/working behaviour as present fact.
///
/// A match inside a subordinate clause opened by before/once/after/when/until/if states a
/// condition or a time, not a built state, so it is skipped; every other match still counts.
fn built_as_fact(text: &str) -> Option<&str> {
    use std::sync::OnceLock;
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(
            r"(?i)\b(?:works?\s+as\s+designed|the\s+(?:mechanism|system|feature|presence|stream|board)\s+works?|is\s+(?:now\s+)?(?:built|implemented|live|deployed|running|wired|complete)|has\s+been\s+(?:built|implemented|deployed|shipped)|currently\s+(?:runs?|works?|publishes?|projects?|implements?|does))\b",
        )
        .expect("built-as-fact regex")
    })
    .find_iter(text)
    .find(|matched| !in_subordinate_clause(text, matched.start(), matched.end()))
    .map(|matched| matched.as_str())
}

/// Lower-cased words with surrounding punctuation removed.
fn clause_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| {
            word.trim_matches(|ch: char| !ch.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

/// Whether words before a subordinator already carry a main-clause predicate: a finite auxiliary,
/// a design verb, or a leading imperative.
fn has_predicate(words: &[String]) -> bool {
    const FINITE: &[&str] = &[
        "is",
        "are",
        "was",
        "were",
        "be",
        "been",
        "will",
        "must",
        "should",
        "can",
        "could",
        "may",
        "might",
        "shall",
        "would",
        "has",
        "have",
        "had",
        "does",
        "do",
        "did",
        "specifies",
        "requires",
        "proposes",
        "describes",
        "states",
    ];
    const IMPERATIVE: &[&str] = &[
        "define",
        "measure",
        "identify",
        "record",
        "set",
        "establish",
        "agree",
        "run",
        "collect",
        "capture",
        "decide",
        "test",
        "write",
        "plan",
        "compare",
        "commit",
    ];
    words.iter().any(|word| FINITE.contains(&word.as_str()))
        || words
            .first()
            .is_some_and(|word| IMPERATIVE.contains(&word.as_str()))
}

/// Whether the built-state phrase at `start..end` is the predicate of a subordinate clause opened
/// by before/once/after/when/until/if.
///
/// This is a deterministic check with no parser, so it fails closed: the subordinator must sit in
/// the same punctuation-delimited clause, everything between it and the phrase must read as one
/// subject noun phrase, and a main clause must exist elsewhere in the sentence. `After review the
/// stream is live` and `The layer after the queue is live` are main-clause assertions and are not
/// exempt.
fn in_subordinate_clause(text: &str, start: usize, end: usize) -> bool {
    const SUBORDINATORS: &[&str] = &["before", "once", "after", "when", "until", "if"];
    const DETERMINERS: &[&str] = &[
        "the", "a", "an", "this", "that", "these", "those", "its", "their", "our", "your", "each",
        "every", "any",
    ];
    const PRONOUNS: &[&str] = &["it", "they", "he", "she", "we", "you"];
    const PREPOSITIONS: &[&str] = &["of", "in", "for", "to", "by", "with", "on", "from"];
    const COORDINATORS: &[&str] = &["and", "or", "but", "so", "yet", "then"];
    const FOCUS: &[&str] = &["even", "only"];
    const NOT_A_MAIN_CLAUSE: &[&str] = &[
        "and", "or", "but", "so", "yet", "then", "which", "who", "as", "with", "without",
        "because", "since", "while", "though", "although", "before", "once", "after", "when",
        "until", "if",
    ];
    let boundary = |source: &str, index: usize, ch: char| match ch {
        ',' | ';' | ':' | '—' | '–' | '(' | ')' => true,
        '.' | '!' | '?' => source[index + ch.len_utf8()..]
            .chars()
            .next()
            .is_none_or(char::is_whitespace),
        _ => false,
    };

    let before = &text[..start];
    let opening = before
        .char_indices()
        .filter(|(index, ch)| boundary(before, *index, *ch))
        .next_back();
    let (clause_start, soft_opening) = match opening {
        Some((index, ch)) => (
            index + ch.len_utf8(),
            matches!(ch, ',' | '—' | '–' | '(' | ')'),
        ),
        None => (0, false),
    };
    let words = clause_words(&before[clause_start..]);
    let Some(position) = words
        .iter()
        .rposition(|word| SUBORDINATORS.contains(&word.as_str()))
    else {
        return false;
    };
    let lead = &words[..position];
    let subject = &words[position + 1..];
    if lead.last().is_some_and(|word| word == "at") {
        // `at once` is an adverb, not a subordinator.
        return false;
    }

    // The subject between the subordinator and the phrase must be exactly one noun phrase. Some
    // phrases carry their own subject (`the mechanism works`).
    let phrase_has_subject = clause_words(&text[start..end])
        .first()
        .is_some_and(|word| word == "the");
    let one_subject = match subject {
        [] => phrase_has_subject,
        _ if phrase_has_subject => false,
        [_] => true,
        [first, rest @ ..] => {
            DETERMINERS.contains(&first.as_str())
                && rest.iter().enumerate().all(|(index, word)| {
                    let word = word.as_str();
                    // `subject[index]` is the word before `rest[index]`.
                    let after_preposition = PREPOSITIONS.contains(&subject[index].as_str());
                    !COORDINATORS.contains(&word)
                        && !["which", "who"].contains(&word)
                        && (after_preposition
                            || !(DETERMINERS.contains(&word) || PRONOUNS.contains(&word)))
                })
        }
    };
    if !one_subject {
        return false;
    }

    let coordinated = lead
        .iter()
        .any(|word| COORDINATORS.contains(&word.as_str()));
    let opens_clause = lead
        .iter()
        .all(|word| COORDINATORS.contains(&word.as_str()) || FOCUS.contains(&word.as_str()));
    if !opens_clause {
        // The main clause precedes in the same clause span. before/after/until are also
        // prepositions, so a lead with no predicate is one long subject.
        let prepositional = ["before", "after", "until"].contains(&words[position].as_str());
        return !prepositional || has_predicate(lead);
    }
    if soft_opening && !coordinated && has_predicate(&clause_words(&before[..clause_start])) {
        return true;
    }
    // A fronted subordinate clause needs its main clause after a comma or dash; without one the
    // matched phrase is itself the main predicate.
    let rest = &text[end..];
    rest.char_indices()
        .find(|(index, ch)| boundary(rest, *index, *ch))
        .is_some_and(|(index, ch)| {
            let main = clause_words(&rest[index + ch.len_utf8()..]);
            matches!(ch, ',' | '—' | '–')
                && main.len() >= 2
                && !NOT_A_MAIN_CLAUSE.contains(&main[0].as_str())
        })
}

/// Whether a sentence mentions a document/source date at all, so the observation-date guard does
/// not fire on an unrelated sentence that merely happens to share a candidate's date.
fn document_date_context(visible: &str) -> bool {
    let lower = visible.to_ascii_lowercase();
    [
        "document",
        "design record",
        "source",
        "capture",
        "paper",
        "report",
        "proposal",
        "specification",
        "dated ",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Tokens that can carry a subject match: short words and stopwords do not relate a sentence to
/// an artefact claim (`The dashboard is live` shares only `the`/`is` with an unrelated claim).
fn distinctive_tokens(normalized: &str) -> BTreeSet<String> {
    const STOPWORDS: &[&str] = &[
        "the", "and", "for", "with", "that", "this", "from", "into", "are", "was", "were", "has",
        "have", "had", "not", "but", "its", "their", "they", "them", "can", "will", "would",
        "should", "could", "may", "might", "must", "one", "two", "all", "any", "each", "every",
        "more", "most", "some", "such", "than", "then", "when", "where", "which", "who", "whom",
        "whose", "what", "why", "how", "is", "be", "been", "being", "as", "at", "by", "in", "of",
        "on", "or", "to", "an", "it", "he", "she", "we", "you", "i", "my", "our", "your", "his",
        "her", "does", "did", "do",
    ];
    tokens(normalized)
        .into_iter()
        .filter(|token| token.len() >= 3 && !STOPWORDS.contains(&token.as_str()))
        .collect()
}

/// Whether a sentence and a claim share a distinctive subject token.
fn shares_distinctive(sentence_norm: &str, claim_norm: &str) -> bool {
    !distinctive_tokens(sentence_norm).is_disjoint(&distinctive_tokens(claim_norm))
}

/// A deterministic refusal for an unresolved sentence whose dossier evidence is design material
/// and which presents it as built, or misstates an observation date as the document's.
///
/// All artefacts are considered, not only the top ranked candidates. In a mixed dossier (built
/// and design sources) the unbuilt-as-built guard fires only when the sentence shares a
/// distinctive token with design artefacts and no related built artefact; in an all-design
/// dossier it fires on a built-as-fact sentence without requiring lexical overlap (the live
/// pilot's "works as designed" shares no claim token with the design record's claim text).
fn candidate_guard(
    visible: &str,
    sentence_norm: &str,
    artefacts: &[ArtefactRow<'_>],
) -> Option<String> {
    if artefacts.is_empty() {
        return None;
    }
    let note_metadata = |row: &ArtefactRow<'_>| {
        CaptureMetadata::from_note(row.artefact.note.as_deref().unwrap_or(""))
    };
    let has_date_context = document_date_context(visible);
    for row in artefacts {
        if !has_date_context && !shares_distinctive(sentence_norm, &row.claim_norm) {
            continue;
        }
        let metadata = note_metadata(row);
        if let Some(reason) = observation_date_reason(visible, &row.artefact.date, &metadata) {
            return Some(reason);
        }
    }
    let phrase = built_as_fact(visible).or_else(|| {
        if design_attributed(visible) || implementation_attributed(visible) {
            None
        } else {
            design_overclaim(visible)
        }
    });
    if phrase.is_some() {
        let all_unbuilt = artefacts
            .iter()
            .all(|row| note_metadata(row).status_is_unbuilt());
        if all_unbuilt {
            let metadata = artefacts
                .iter()
                .map(note_metadata)
                .find(|metadata| metadata.status.is_some())
                .unwrap_or_default();
            return Some(unbuilt_as_built_reason(&metadata, phrase));
        }
        let related: Vec<&ArtefactRow<'_>> = artefacts
            .iter()
            .filter(|row| shares_distinctive(sentence_norm, &row.claim_norm))
            .collect();
        if !related.is_empty()
            && related
                .iter()
                .all(|row| note_metadata(row).status_is_unbuilt())
        {
            let metadata = related
                .iter()
                .copied()
                .map(note_metadata)
                .find(|metadata| metadata.status.is_some())
                .unwrap_or_default();
            return Some(unbuilt_as_built_reason(&metadata, phrase));
        }
    }
    None
}

/// One dossier open question that itself carries process commentary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DossierProcessLeak {
    /// The human row name (`open_question #1`).
    pub row: String,
    /// The dossier text that leaks process commentary.
    pub text: String,
    /// The process-leak label (`document truncation`, `internal spec identifier`, …).
    pub leak: &'static str,
}

/// The first dossier `[[open_question]]` whose text carries process commentary.
///
/// The review fixer edits article prose, not the dossier: when a dossier open question leaks
/// truncation/spec/read commentary the defect belongs to the dossier/research step. Review uses
/// this deterministic guard to fail fast with `dossier_process_leak` instead of looping the fixer.
pub fn dossier_process_leak(dossier_toml: &str) -> Option<DossierProcessLeak> {
    let root: toml::Value = toml::from_str(dossier_toml).ok()?;
    for (index, question) in root
        .get("open_question")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let Some(text) = question
            .get("text")
            .and_then(toml::Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
        else {
            continue;
        };
        if let Some(leak) = process_leak_reason(text) {
            return Some(DossierProcessLeak {
                row: format!("open_question {}", index + 1),
                text: text.to_owned(),
                leak,
            });
        }
    }
    None
}

/// A process-leak phrase in visible prose: truncation/extraction/word-count commentary, internal
/// spec identifiers or paths, and internal machinery vocabulary (BLOG-SPEC §3/§13 row 32).
pub fn process_leak_reason(visible: &str) -> Option<&'static str> {
    use std::sync::OnceLock;
    static PATTERNS: OnceLock<Vec<(regex::Regex, &'static str)>> = OnceLock::new();
    let patterns = PATTERNS.get_or_init(|| {
        let pattern = |regex: &str, label: &'static str| {
            (
                regex::Regex::new(regex).expect("process-leak regex compiles"),
                label,
            )
        };
        vec![
            pattern(r"(?i)\btruncat(?:e|ed|ion|ing)\b", "document truncation"),
            pattern(r"(?i)\bword[ _]count\b", "word count"),
            pattern(
                r"(?i)\b(?:under\s+\d+\s+words?|\d+\s+words?\s+(?:budget|limit|cap|maximum|max))\b",
                "word count",
            ),
            pattern(r"(?i)\(\s*\d+\s+words?\s*\)", "word count"),
            // Bare word-count commentary in capture/process context (`the captured page returned
            // only 44 words?`), without flagging ordinary prose such as `in other words` or an
            // essay-length statement. Only/just/merely and capture/return/extract verbs or page
            // nouns supply the process context.
            pattern(
                r"(?i)\b(?:captured?|capture|returned|retrieved|fetched|pages?|extract(?:ed|ion)?|excerpt|contains?|contained|yield(?:s|ed)?)\b[^.!?]{0,80}\b\d+\s+words?\b",
                "word count",
            ),
            pattern(
                r"(?i)\b\d+\s+words?\b[^.!?]{0,80}\b(?:captured?|capture|returned|retrieved|fetched|pages?|extract(?:ed|ion)?|excerpt)\b",
                "word count",
            ),
            pattern(r"(?i)\b(?:only|just|merely)\s+\d+\s+words?\b", "word count"),
            pattern(
                r"(?i)\b\d+\s*-\s*word\s+(?:capture|pages?|source|extract|excerpt|text)\b",
                "word count",
            ),
            pattern(
                r"(?i)\bcould not be (?:read|extracted|fetched|measured)\b",
                "unreadable-source commentary",
            ),
            pattern(r"(?i)\bSPEC_V2(?:\.md)?\b", "internal spec identifier"),
            pattern(r"(?i)\bBLOG-SPEC\b", "internal spec identifier"),
            pattern(r"(?i)\b[a-z0-9_./-]+\.md\b", "internal file path"),
            pattern(r"(?i)\bdossier\b", "internal vocabulary (dossier)"),
            pattern(r"(?i)\bchecker\b", "internal vocabulary (checker)"),
            pattern(
                r"(?i)\bminimal text content\b",
                "capture process commentary",
            ),
            pattern(r"(?i)\breturned minimal\b", "capture process commentary"),
            // Capture metadata is review machinery, never article prose (BLOG-SPEC §3): a
            // sentence narrating the capture status/date leaks the process the reader never sees.
            pattern(r"(?i)\bcapture[ _]status\b", "capture metadata vocabulary"),
            pattern(r"(?i)\bcapture[ _]date\b", "capture metadata vocabulary"),
            pattern(
                r"(?i)\bcapture[ _]metadata\b",
                "capture metadata vocabulary",
            ),
            pattern(r"(?i)\bcaptured as of\b", "capture metadata vocabulary"),
        ]
    });
    patterns
        .iter()
        .find_map(|(regex, label)| regex.is_match(visible).then_some(*label))
}

/// The end index of a closed marker body (`}}`), refusing a body that opens another `{{` before
/// closing; `None` means the marker is unclosed and must not swallow the following text.
fn closed_marker_end(body: &str) -> Option<usize> {
    let end = body.find("}}")?;
    if body[..end].contains("{{") {
        None
    } else {
        Some(end)
    }
}

/// The ids of every closed `{{claim:<stable-id>}}` marker in `text`, in order.
pub(crate) fn claim_marker_ids(text: &str) -> Vec<&str> {
    const OPEN: &str = "{{claim:";

    let mut ids = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        match closed_marker_end(after) {
            Some(end) => {
                let id = after[..end].trim();
                if !id.is_empty() {
                    ids.push(id);
                }
                rest = &after[end + 2..];
            }
            None => match after.find("{{") {
                Some(next) => rest = &after[next..],
                None => break,
            },
        }
    }
    ids
}

/// Remove closed `{{claim:…}}` and `{{cite:…}}` markers from a sentence before matching, so the
/// marker body never pollutes claim-text or candidate matching. An unclosed marker is left to the
/// renderer's refusal and never swallows text after it.
pub(crate) fn strip_markers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let body = &rest[start + 2..];
        let marker = body.starts_with("claim:") || body.starts_with("cite:");
        if marker && let Some(end) = closed_marker_end(body) {
            out.push_str(&rest[..start]);
            rest = &body[end + 2..];
            continue;
        }
        out.push_str(&rest[..start + 2]);
        rest = body;
    }
    out.push_str(rest);
    out
}

/// The index of the closing `}}` for a marker opened at `start` (just after `{{`), stopping at a
/// nested `{{` so an unclosed marker never poisons the rest of the body.
fn marker_close(chars: &[char], start: usize) -> Option<usize> {
    let mut index = start;
    while index + 1 < chars.len() {
        if chars[index] == '{' && chars[index + 1] == '{' {
            return None;
        }
        if chars[index] == '}' && chars[index + 1] == '}' {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// Whether a `.`/`!`/`?` at `index` ends a sentence: the next character (after any closing quote
/// or bracket) is whitespace or end of text, and a period is not part of a dotted identifier
/// (`run.queued`, `SPEC_V2.md`, `§4.7`, `www.lean.org`, `0.5`) or a common abbreviation.
fn is_sentence_boundary(chars: &[char], index: usize) -> bool {
    let character = chars[index];
    if character == '.' {
        let next = chars.get(index + 1).copied();
        if next.is_some_and(|next| {
            !next.is_whitespace()
                && !matches!(next, '"' | '\'' | ')' | ']' | '}' | '\u{201d}' | '\u{2019}')
        }) {
            return false;
        }
        if is_abbreviation_before_period(chars, index) {
            return false;
        }
    }
    let mut next = index + 1;
    while next < chars.len()
        && matches!(
            chars[next],
            '"' | '\'' | ')' | ']' | '}' | '\u{201d}' | '\u{2019}'
        )
    {
        next += 1;
    }
    next >= chars.len() || chars[next].is_whitespace()
}

/// A known abbreviation token (`ch.`, `pp.`, `e.g.`, `i.e.`, `fig.`, …) whose period precedes a
/// digit or lowercase continuation (`ch. 4`, `pp. 3-4`, `e.g. foo`) is not a sentence boundary.
fn is_abbreviation_before_period(chars: &[char], index: usize) -> bool {
    let start = chars[..index]
        .iter()
        .rposition(|character| character.is_whitespace() || matches!(character, '(' | '[' | '{'))
        .map(|position| position + 1)
        .unwrap_or(0);
    let token: String = chars[start..=index]
        .iter()
        .collect::<String>()
        .to_ascii_lowercase();
    let Some(next) = chars[index + 1..]
        .iter()
        .find(|character| !character.is_whitespace())
    else {
        return false;
    };
    match token.as_str() {
        "e.g." | "i.e." | "vs." => next.is_lowercase(),
        "ch." | "pp." | "p." | "fig." | "no." => next.is_ascii_digit(),
        "mr." | "mrs." | "ms." | "dr." | "st." => next.is_uppercase(),
        _ => false,
    }
}

/// Split visible body text into sentences on `.`/`!`/`?` boundaries, keeping any closed `{{…}}`
/// marker whole (a `ch. 2` inside a citation marker is not a sentence boundary), keeping dotted
/// identifiers whole (`run.queued`, `SPEC_V2.md §4.7`), and attaching a marker that follows a
/// sentence terminator to the sentence it cites.
pub(crate) fn split_sentences(body: &str) -> Vec<String> {
    let visible = visible_text(body);
    let chars: Vec<char> = visible.chars().collect();
    let mut sentences = Vec::new();
    let mut current = String::new();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '{'
            && chars.get(index + 1) == Some(&'{')
            && let Some(close) = marker_close(&chars, index + 2)
        {
            for extra in &chars[index..close + 2] {
                current.push(*extra);
            }
            index = close + 2;
            continue;
        }
        let character = chars[index];
        current.push(character);
        let marker_follows = matches!(character, '.' | '!' | '?')
            && chars.get(index + 1) == Some(&'{')
            && chars.get(index + 2) == Some(&'{')
            && chars.get(index + 3) == Some(&'c');
        if matches!(character, '.' | '!' | '?')
            && (marker_follows || is_sentence_boundary(&chars, index))
        {
            // Attach a following closed marker (and the whitespace before it) to this sentence so
            // the marker stays with the sentence it annotates instead of opening the next one.
            let mut end = index + 1;
            loop {
                let mut probe = end;
                while probe < chars.len() && chars[probe].is_whitespace() {
                    probe += 1;
                }
                if probe + 2 < chars.len()
                    && chars[probe] == '{'
                    && chars[probe + 1] == '{'
                    && chars[probe + 2] == 'c'
                    && let Some(close) = marker_close(&chars, probe + 2)
                {
                    end = close + 2;
                    continue;
                }
                break;
            }
            if end > index + 1 {
                for extra in &chars[index + 1..end] {
                    current.push(*extra);
                }
                index = end;
            } else {
                index += 1;
            }
            let trimmed = current.trim();
            if !trimmed.is_empty() {
                sentences.push(trimmed.to_string());
            }
            current.clear();
            continue;
        }
        index += 1;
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
