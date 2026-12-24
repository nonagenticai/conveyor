//! R07 (#1979) — research fans out per claim.
//!
//! The pure half of the research fan-out: a deterministic plan partitions a brief into at most
//! eight items (`blog.research_plan`), and [`definition`] is the `blog.research` workflow that runs
//! one researcher per item and merges the collected outputs once.
//!
//! **Determinism is contractual.** R11 replays a run byte-identically, so the partition is a stable
//! sort over the source pool and preserves the brief's question order; there is no clock, no random
//! id and no map iteration order. `research_plan` called twice on the same input returns identical
//! items.
//!
//! **Nothing is refused silently.** A brief that names no source or artefact, or no question to ask,
//! is a typed [`ResearchPlanResult::Refused`], not an empty plan. More questions than the cap (or
//! more questions than distinct sources) is [`ResearchPlanResult::NeedsSplit`] naming the questions
//! that would be dropped — never a truncation.
//!
//! **Merging inside the loop is the tempting error.** The loop collects `loops.research.outputs`;
//! the one `blog.dossier_merge` runs once, after the loop, so a later stage has a single dossier
//! reference. The engine is serial: this is context isolation, not parallel research.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_blog::model_output::{ModelJsonError, extract_json};
use conveyor_domain::research_evidence::{
    ArtifactLookupIn, MediaSearchIn, MediaTranscriptIn, PapersSearchIn, RepoReadIn, RepoSnapshotIn,
    WebCaptureIn,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::definition::{
    AGENT_ACTION, Definition, Edge, EdgeWhen, Node, NodeKindTag, Predicate, SCHEMA_VERSION,
};

/// The published workflow key.
pub const WORKFLOW_KEY: &str = "blog.research";
/// The most items one plan may carry (also the loop's `max_iterations`).
pub const RESEARCH_ITEM_CAP: u32 = 8;
/// The prefix of a deterministic research loop item id (`research-1` … `research-8`).
pub const RESEARCH_ITEM_ID_PREFIX: &str = "research-";

/// The deterministic loop item id for a zero-based item index.
pub fn research_item_id(index: usize) -> String {
    format!("{RESEARCH_ITEM_ID_PREFIX}{}", index + 1)
}

/// Whether `id` is a research loop item id rather than a source id from the source registry.
///
/// The plan's item ids are `research-<n>`; the researcher prompt asks for a candidate source id,
/// never an item id, and the compose/merge boundary refuses an item id so it cannot become a
/// `[[source]].id` in a dossier.
pub fn is_research_item_id(id: &str) -> bool {
    id.strip_prefix(RESEARCH_ITEM_ID_PREFIX)
        .is_some_and(|suffix| {
            !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
        })
}

/// The seven active B03 actions that are the researcher's whole tool surface. The retired
/// `research.book_query` action is deliberately absent: owner ruling 2026-12-07 retires the book
/// shelf route and every book claim cites a captured published secondary source. R07 binds these
/// actions; it does not implement them (`crates/actions/src/integrations/research_evidence.rs`).
pub const RESEARCH_TOOLS: [&str; 7] = [
    "research.repo_snapshot",
    "research.repo_read",
    "research.media_search",
    "research.media_transcript",
    "research.papers_search",
    "research.web_capture",
    "research.artifact_lookup",
];

/// The researcher's system instruction.
pub const RESEARCHER_SYSTEM: &str = r#"You are a blog researcher. Answer only the one research question you are given, using only the candidate source ids and candidate artefacts listed. Never read or cite a source outside that list. The candidate source ids are the article's registry sources (for example imai-gemba-kaizen); candidate artefacts are conveyor repository paths, PRs, metrics or URLs and are NOT source ids. A typed unavailable is recorded as an open question, never replaced by a substitute source. Books are cited only through captured published secondary sources: for a retired book source id, capture the published review, summary, talk or framework page with research.web_capture and record it as the source's capture; never query a retired book shelf. The capture MUST be the captured published secondary source for that source_id, and claims drawn from it carry its own section heading or capture URL as locator. NEVER capture a conveyor repository document as the source capture and never use a GitHub blob or raw file URL as a capture: a conveyor repository path is an artefact, recorded in artefacts with kind "repo_path", ref equal to the repository path without the section suffix and date YYYY-MM-DD, not a source claim. Cite the captured secondary source by its own section heading or capture URL, never by a conveyor repository path. Claims about conveyor implementation or design MUST stay out of the external source's claims: keep each external source claim within the captured published source, and put conveyor design claims with a repository-path locator and a matching repo_path artefact. Put external captured-source claims in `claims` (each {"text": string, "locator": the captured source's own section heading or capture URL}); put repository/conveyor design claims in `conveyor_claims` (each {"text": string, "locator": a repository-path locator such as docs/...md § heading}). Every claim MUST be listed in exactly one of `claims` or `conveyor_claims`; never label a repository-path or conveyor design claim under `claims` and never put an external captured-source claim in `conveyor_claims`. A short external definition capture supports only the definition, never conveyor behaviour such as computed queues or storage layers. Open questions MUST be content questions about the subject; never record process commentary (no truncation, document-read notes, word counts, file paths or internal spec identifiers such as SPEC_V2.md) in open_questions. Design-only or short-definition evidence is hypothesis with RQ context, never demonstrated, measured, supports or refutes. Use at most 10 tool calls in total for this item. Before every tool call, check the calls you already made: never repeat an identical tool call and never re-capture a URL you already captured; reuse the document_id and evidence already returned. When a tool returns a typed unavailable, stop retrying it, record an open question for that gap and move on. Once you have enough evidence, stop calling tools and return the JSON research reference immediately with open_questions for every gap. Return one JSON research reference: {"source_id": string, "kind": "secondary", "capture": {"document_id": string, "url": string}, "claims": [{"text": string, "locator": string}], "conveyor_claims": [{"text": string, "locator": string}], and, when applicable, "artefacts": [{"claim": string, "kind": one of repo_path|pull_request|migration|metric|deployment, "ref": string, "date": "YYYY-MM-DD"}] and "open_questions": [string]}. The "source_id" MUST be exactly one candidate source id listed in the user message; never the research item id (such as "research-1"), and never an artefact, repository path or URL. The capture records the document_id research.web_capture returned and the url it captured. The capture.document_id MUST be the exact 36-character UUID string returned by research.web_capture (for example 393493aa-0172-50ec-915b-77ebe9bb40f6); NEVER put a git blob SHA (a repo_read or repo_snapshot blob_sha), a content_sha256 or text_sha256 hash, a commit SHA or a repository path in capture.document_id. Never fabricate a document_id. An artefact names one of this source's claims by exact text and records a dated conveyor output. Every artefact "claim" MUST be the exact text of a claim listed in `claims` or `conveyor_claims`; a repository-path claim belongs in `conveyor_claims` with a matching kind "repo_path" artefact. For EVERY claim whose locator names a conveyor repository path (for example docs/...md § heading or crates/... section), you MUST include a matching entry in artefacts with kind "repo_path", ref set to that repository path without the section suffix, date the observation date YYYY-MM-DD, and claim equal to the claim's exact text; never omit the artefact for a claim taken from a repository file. A claim drawn only from an external source (a chapter/page locator or a captured URL) is a secondary citation and needs no conveyor artefact. A missing capture or a typed unavailable becomes an open question. Choose exactly ONE candidate source id from the user message list, never a comma-separated list of two or more candidate ids. Return ONLY the JSON object with no prose before or after it and no markdown code fence. Source-claim fidelity: every external claim MUST be a faithful paraphrase whose distinctive content words appear in the captured source text; never add a method, term, actor, place or effect the capture does not state (for example do not add 'technique', 'problems', 'workplace' or 'makes information visible' to a definition that only states placement in plain view at a glance). Keep each claim tightly matched to the capture wording; if the capture does not state it, record an open question instead of claiming it. Ensure every captured source you use has at least one claim with a locator (its section heading or capture URL). Enumerate all brief artefacts and cover every brief artefact listed in the candidate artefacts, not only the ones that answer the question: every brief repository-path artefact (for example docs/SPEC_V2.md §4.7 computed queues) MUST have at least one claim in `conveyor_claims` and a matching kind "repo_path" artefact whose ref is the repository path without the section suffix and without any invented section or chapter locator; never omit a brief artefact because the document read was truncated or because another source answered the question. A requirement or specification document (capture_status design, proposed, adopted, requirement or spec) records a requirement, not a built state: frame its claim as what the requirement or specification records (requirement-not-built), never as built or working behaviour."#;
pub const RESEARCHER_USER: &str = r#"Research item id {{loops.research.item.id}} (an item id, not a source id). Question: {{loops.research.item.question}}. Candidate source ids: {{loops.research.item.sources}}. Candidate sources: {{loops.research.item.sources}}. Answer this question only from these candidate sources and candidate artefacts; set `source_id` to one of the candidate source ids exactly, never the item id, never an artefact, repository path or URL. Candidate artefacts: {{loops.research.item.artefacts}}. The capture MUST be a published secondary source captured for that source_id with research.web_capture, never a conveyor repository document or a GitHub repository file URL; repository paths belong in `artefacts` with kind "repo_path". Cite the captured secondary source by its own section heading or capture URL. Use at most 10 tool calls, never repeat an identical call or re-capture a URL you already captured, stop retrying a typed unavailable and record an open question, and return one JSON research reference immediately when you have enough evidence with `source_id`, `capture` ({"document_id": the exact 36-character UUID returned by research.web_capture, "url"}), `kind`, `claims` (ONLY claims drawn from the captured external published source, each {"text": string, "locator": the source's section heading or capture URL}), `conveyor_claims` (claims about conveyor implementation or design from a repository document, each {"text": string, "locator": a repository-path locator such as docs/...md § heading}), `artefacts` (each {"claim": string, "kind": repo_path|pull_request|migration|metric|deployment, "ref": string, "date": "YYYY-MM-DD"} with the claim equal to the EXACT text of a claim listed in `claims` or `conveyor_claims`; for EVERY claim whose locator names a conveyor repository path, include a matching kind "repo_path" artefact with ref = that path without the section suffix, date YYYY-MM-DD and claim = the claim's exact text) and `open_questions` (include every gap). Never put a git blob SHA, content hash, commit SHA or repository path in capture.document_id. Set `source_id` to exactly ONE candidate source id, never a comma-separated list of two or more candidate ids. Open questions must be content questions only: never truncation, document-read notes, file paths or internal spec identifiers such as SPEC_V2.md; keep every external claim within the captured source and put conveyor implementation or design claims with a repository-path locator and repo_path artefact. Return ONLY the JSON object with no prose before or after and no markdown code fence. Every claim MUST be a faithful paraphrase whose distinctive content words appear in the captured source text; do not add content the capture does not state (no technique, problems, workplace or makes information visible unless the capture says so), and give every captured source at least one claim with its section or capture URL locator. Enumerate all candidate artefacts and cover every brief artefact with a claim and a matching artefact; a candidate repository path that names a document section must produce a kind "repo_path" artefact with ref equal to the repository path without the section suffix (never invent a section or chapter locator) and a claim in `conveyor_claims`; if the document is a requirement or specification, frame the claim as requirement-not-built (what the requirement or specification records), never as built or working behaviour."#;

/// The researcher's cap profile: 24 turns, 50 tool calls, 600 s (the live v6 working profile after
/// the prompt stopped local-llm repetition loops at 5 turns / 7 calls).
pub const RESEARCHER_MAX_TURNS: u8 = 24;
/// The researcher's tool-call cap.
pub const RESEARCHER_MAX_TOOL_CALLS: u8 = 50;
/// The researcher's wall clock.
pub const RESEARCHER_TIMEOUT_MS: i64 = 600_000;

/// The outline planner's cap profile: the same narrow profile as a researcher, no tools.
pub const OUTLINE_MAX_TURNS: u8 = 8;
/// The outline planner's tool-call cap.
pub const OUTLINE_MAX_TOOL_CALLS: u8 = 20;
/// The outline planner's wall clock.
pub const OUTLINE_TIMEOUT_MS: i64 = 300_000;

/// The outline planner's system instruction: partition the merged dossier's stable claim ids across
/// the beats and return one JSON object carrying the outline and the beat→claim-id map.
pub const OUTLINE_SYSTEM: &str = r#"You are a blog outline planner. Given the brief (claim, rqs, series, audience, word_target), the merged dossier TOML and the exact allowed vocabulary ids, partition the dossier's stable claim ids across the beats and write the article outline plus the manifest keys the article contract needs. Return ONLY one JSON object with no prose. In "beat_claims", the allowed keys are ONLY "claim", "classical", "transfer", "mechanism", "evidence", "frontier" and "action". The four core beat keys "claim", "transfer", "mechanism" and "frontier" are MANDATORY: include all four keys and give each a non-empty array of stable claim ids present in the dossier; never omit a core key, never leave it empty and never rename it. The optional keys "classical", "evidence" and "action" may be included only when the dossier supports them (an empty array or omission is fine). Use only stable claim ids present in the dossier; a beat slice must not name every claim in the dossier. The manifest "topics" MUST be 2-5 ids copied EXACTLY from the allowed topic ids in the user message; the manifest "evidence" MUST be exactly one id copied from the allowed evidence ids; the manifest "roles" MUST use only role ids and relevance ids from the allowed lists. Never invent, translate or paraphrase a taxonomy, evidence, role or relevance id. Manifest evidence must be coherent with the brief rqs stances and the evidence actually present: hypothesis means argued from theory or design intent with no measurement; demonstrated means observed at least once with a dated artefact; measured means quantified on a stated population and method. If the brief rqs includes supports or refutes, do not set hypothesis; choose demonstrated or measured only when the dossier carries the dated artefact that shows it, otherwise say so in the outline. Never include process commentary, truncation notes, word counts or internal spec identifiers (SPEC_V2.md, BLOG-SPEC) in the outline. If the dossier carries only design-status repo_path artefacts or a short external definition capture, you MUST set manifest evidence to hypothesis and never choose demonstrated or measured; design-only evidence must not support or refute an RQ (use context). Required JSON shape with every field present: {"outline": string, "beat_claims": {"claim": [ids], "classical": [ids], "transfer": [ids], "mechanism": [ids], "evidence": [ids], "frontier": [ids], "action": [ids]}, "manifest": {"title": string (10-60 chars, no ": "; aim for 40-55 and count characters), "description": string (110-160 chars; aim for 130-150, one line, no double quote, and count characters), "roles": "role-id:primary|secondary|context, ..." using only allowed role ids, at most three primary, "topics": "2-5 comma-separated ids from the allowed topic ids only", "evidence": exactly one id from the allowed evidence ids, "share_text": standalone share copy (<=200 chars; aim under 190, count characters, max 2 hashtags, never "this article")}}. Example JSON (replace each id with a dossier stable claim id): {"outline": "1. Claim: a bounded queue sets the pace. 2. Classical: the named account. 3. Transfer: what does not transfer. 4. Mechanism: the queue bound in code. 5. Evidence: the dated measurement. 6. Frontier: the falsifier. 7. Action: measure the queue.", "beat_claims": {"claim": ["c0123456789ab"], "classical": ["c0123456789ac"], "transfer": ["c0123456789ad"], "mechanism": ["c0123456789ae"], "evidence": ["c0123456789af"], "frontier": ["c0123456789b0"], "action": ["c0123456789ab"]}, "manifest": {"title": "How a bounded queue sets the pace of the whole line", "description": "A measured development note on how a bounded queue sets the pace of the whole line and which local efficiencies do not transfer to it.", "roles": "principal-admin:primary", "topics": "throughput, determinism", "evidence": "measured", "share_text": "A bounded queue sets the pace of the whole line. #throughput"}}. The classical beat must use only the dossier's captured external source claims; do not author external facts from memory, and every classical sentence must be citable from a dossier source claim. If the dossier carries a requirement or specification repo_path artefact (note capture_status design, proposed, adopted, requirement or spec), keep its requirement-not-built framing and never state it as built or working, and cover every brief repo_path artefact and its claim in the outline."#;

/// The outline planner's user prompt: the brief fields and the merged dossier TOML. The template
/// engine refuses an embedded array, so `rqs_text` carries the brief's research questions as the
/// scalar rendering of the brief's `rqs` array.
pub const OUTLINE_USER: &str = r#"Brief claim: {{run.inputs.claim}}. Brief rqs: {{run.inputs.rqs_text}}. Series: {{run.inputs.series}}. Audience: {{run.inputs.audience}}. Word target: {{run.inputs.word_target}}. Merged dossier TOML:
{{nodes.merge.output.dossier.toml}}
Write the article outline and manifest keys as the JSON object {"outline": string, "beat_claims": {"claim": [ids], "transfer": [ids], "mechanism": [ids], "frontier": [ids], optional "classical", "evidence", "action"}, "manifest": {"title": string, "description": string, "roles": string, "topics": string, "evidence": string, "share_text": string}}. The beat_claims object MUST include the four core keys claim, transfer, mechanism and frontier with at least one dossier stable claim id each; the only allowed optional keys are classical, evidence and action. Respect every character budget and count characters. Exact allowed vocabulary: {{nodes.research_compose.output.outline_vocabulary}}. Copy topics, evidence, role ids and relevance ids EXACTLY from that allowed list; never invent an id."#;

/// Render the exact allowed manifest vocabulary as scalar prompt text for the outline planner.
///
/// The outline planner never receives the vocabulary files themselves; the parent process fetches
/// the pinned vocabulary and passes it through the research child. The guidance names every allowed
/// topic, evidence, role, relevance and audience id so the model never guesses an invented id (the
/// live B-023 `vocab_unknown_topic` failure).
pub fn outline_vocabulary_guidance(vocabulary: Option<&conveyor_blog::Vocabulary>) -> String {
    let Some(vocabulary) = vocabulary else {
        return "Vocabulary ids were not supplied; use only ids named in the brief and never invent a taxonomy id.".to_owned();
    };
    let join = |values: &BTreeSet<String>| values.iter().cloned().collect::<Vec<_>>().join(", ");
    format!(
        "Allowed taxonomy topics (choose 2-5 exact ids): {}. Allowed evidence ids (choose exactly one): {}. Allowed role ids from role-map.md: {}. Allowed role relevance ids: {}. Allowed audience ids: {}.",
        join(&vocabulary.taxonomy.topics),
        join(&vocabulary.taxonomy.evidence),
        join(&vocabulary.roles),
        join(&vocabulary.taxonomy.relevance),
        join(&vocabulary.taxonomy.audience),
    )
}

// ── the deterministic plan (`blog.research_plan`) ─────────────────────────────────────────────

/// `blog.research_plan` input: the brief's claim, questions, sources and artefacts.
///
/// `questions`, when supplied, overrides `rqs` as the question set; `max_items` defaults to (and is
/// clamped to) [`RESEARCH_ITEM_CAP`]. A brief with no sources and no artefacts has nothing to read,
/// and a brief with no question and no claim has nothing to ask — both are typed refusals.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResearchPlanIn {
    /// The falsifiable claim the article tests.
    #[serde(default)]
    pub claim: String,
    /// The research questions and stances (`RQ-3:supports`).
    #[serde(default)]
    pub rqs: Vec<String>,
    /// The source ids the article rests on.
    #[serde(default)]
    pub sources: Vec<String>,
    /// The artefacts (repo/PR/metric) the evidence waits on.
    #[serde(default)]
    pub artefacts: Vec<String>,
    /// Explicit questions, overriding `rqs` when non-empty.
    #[serde(default)]
    pub questions: Vec<String>,
    /// The item ceiling; absent takes [`RESEARCH_ITEM_CAP`], and a larger value is clamped to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_items: Option<u32>,
}

/// One research item: one question and only its own candidate source ids and artefacts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ResearchItem {
    /// The deterministic item id (`research-1` … `research-8`).
    pub id: String,
    /// The question this researcher answers.
    pub question: String,
    /// The candidate source ids from the brief's `sources` that only this item may claim.
    pub source_ids: Vec<String>,
    /// The candidate conveyor artefacts from the brief's `artefacts` this item may record; they
    /// are never valid `source_id` values.
    #[serde(default)]
    pub artefact_ids: Vec<String>,
    /// `source_ids` joined for the prompt: a template cannot embed an array into a string, so the
    /// researcher's user message names this scalar rendering.
    pub sources: String,
    /// `artefact_ids` joined for the prompt, the scalar rendering of the candidate artefacts.
    #[serde(default)]
    pub artefacts: String,
}

/// The plan result: a plan, a typed split, or a typed refusal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ResearchPlanResult {
    /// The plan to run; each item is executed by its own researcher.
    Plan {
        /// At most [`RESEARCH_ITEM_CAP`] items, in deterministic order.
        items: Vec<ResearchItem>,
        /// `items.len()`.
        count: usize,
    },
    /// More questions than the cap (or than distinct sources); no researcher starts.
    NeedsSplit {
        /// The questions that could not be placed.
        questions: Vec<String>,
    },
    /// The brief has nothing to research; this is a refusal, never an empty plan.
    Refused {
        /// Why no plan exists.
        reason: String,
    },
}

impl ResearchPlanResult {
    /// `true` iff a plan was produced.
    pub fn is_plan(&self) -> bool {
        matches!(self, Self::Plan { .. })
    }
}

/// Whether `name` is one of the seven active research tools (the researcher's whole surface).
pub fn research_tool_permitted(name: &str) -> bool {
    RESEARCH_TOOLS.contains(&name)
}

/// Partition a brief into at most [`RESEARCH_ITEM_CAP`] research items, deterministically.
///
/// * The combined pool is `sources ++ artefacts`, trimmed, de-duplicated and stably sorted, so
///   the same input always yields the same assignment regardless of map order; the assigned ids
///   are split into candidate `source_ids` (brief `sources` only) and `artefact_ids` (brief
///   `artefacts` only), so a repository path can never be offered as a candidate source id.
/// * The question set is the explicit `questions`, else `rqs`, else the single `claim`.
/// * More questions than the cap, or than distinct candidates, is a typed split naming the
///   unplaced questions; it never drops or groups one silently.
pub fn research_plan(input: &ResearchPlanIn) -> ResearchPlanResult {
    let cap = input
        .max_items
        .unwrap_or(RESEARCH_ITEM_CAP)
        .clamp(1, RESEARCH_ITEM_CAP) as usize;

    let mut sources: Vec<String> = input
        .sources
        .iter()
        .map(|id| id.trim())
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect();
    sources.sort();
    sources.dedup();
    let mut artefacts: Vec<String> = input
        .artefacts
        .iter()
        .map(|id| id.trim())
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect();
    artefacts.sort();
    artefacts.dedup();
    let source_set: BTreeSet<&str> = sources.iter().map(String::as_str).collect();
    let mut pool: Vec<String> = sources.iter().chain(artefacts.iter()).cloned().collect();
    pool.sort();
    pool.dedup();
    if pool.is_empty() {
        return ResearchPlanResult::Refused {
            reason: "the brief names no sources or artefacts; research would have nothing to read"
                .to_owned(),
        };
    }

    let raw_questions: Vec<String> = if !input.questions.is_empty() {
        input.questions.clone()
    } else if !input.rqs.is_empty() {
        input.rqs.clone()
    } else if !input.claim.trim().is_empty() {
        vec![input.claim.clone()]
    } else {
        Vec::new()
    };
    let questions: Vec<String> = raw_questions
        .into_iter()
        .map(|question| question.trim().to_owned())
        .filter(|question| !question.is_empty())
        .collect();
    if questions.is_empty() {
        return ResearchPlanResult::Refused {
            reason:
                "the brief names no research question and no claim; there is nothing to research"
                    .to_owned(),
        };
    }
    if questions.len() > cap {
        return ResearchPlanResult::NeedsSplit {
            questions: questions[cap..].to_vec(),
        };
    }
    if questions.len() > pool.len() {
        return ResearchPlanResult::NeedsSplit {
            questions: questions[pool.len()..].to_vec(),
        };
    }

    let n = questions.len();
    let items = questions
        .iter()
        .enumerate()
        .map(|(index, question)| {
            // Round-robin over the sorted combined pool keeps the partition deterministic and
            // places every brief id exactly once; the assigned ids are then split so only brief
            // `sources` ids are candidate source ids and only `artefacts` ids are artefacts.
            let mut source_ids: Vec<String> = Vec::new();
            let mut artefact_ids: Vec<String> = Vec::new();
            for (slot, id) in pool.iter().enumerate() {
                if slot % n != index {
                    continue;
                }
                if source_set.contains(id.as_str()) {
                    source_ids.push(id.clone());
                } else {
                    artefact_ids.push(id.clone());
                }
            }
            ResearchItem {
                id: research_item_id(index),
                question: question.clone(),
                sources: source_ids.join(", "),
                source_ids,
                artefacts: artefact_ids.join(", "),
                artefact_ids,
            }
        })
        .collect::<Vec<_>>();
    ResearchPlanResult::Plan {
        count: items.len(),
        items,
    }
}
// ── composing the loop's collected outputs (`blog.research_compose`) ─────────────────────────

/// A refused research composition: the collected item that is not a typed research reference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Refusal {
    /// `invalid_research_item` for a malformed loop item, or `artefact_claim_unresolved` for an
    /// artefact claim missing from `claims` and `conveyor_claims`.
    pub code: String,
    /// The zero-based iteration index of the offending item.
    pub index: usize,
    /// What was wrong with it.
    pub detail: String,
}

/// The refusal code for a collected item that is not a JSON object or an array of objects.
pub const INVALID_RESEARCH_ITEM: &str = "invalid_research_item";

fn refuse(index: usize, detail: String) -> Refusal {
    Refusal {
        code: INVALID_RESEARCH_ITEM.to_owned(),
        index,
        detail,
    }
}

/// Flatten the loop's collected outputs into one ordered list of research references.
///
/// A real loop output is `{"output": "<model text>"}`, where the model text may be pure JSON, a
/// fenced `json`/unlabelled block, or prose around one object or array of objects (incidental
/// citations ignored). For each item, take `item["output"]` (or the item itself when there is no
/// wrapper), extract the JSON value with the shared strict extractor
/// (`conveyor_blog::model_output::extract_json`), and accept an object or an array of objects,
/// flattening in iteration order. Anything else is [`Refusal`] `invalid_research_item` naming the
/// iteration index — never a silent drop and never a non-object passed downstream.
pub fn compose_research(items: &[Value]) -> Result<Vec<Value>, Refusal> {
    let mut research = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let inner = item.get("output").unwrap_or(item);
        let parsed = match inner {
            Value::String(text) => extract_json(text).map_err(|error| {
                let detail = match error {
                    ModelJsonError::NotStructured | ModelJsonError::NotObject => {
                        format!("research item {index} is not a JSON object or an array of objects")
                    }
                    other => format!("research item {index} is not valid JSON: {other}"),
                };
                refuse(index, detail)
            })?,
            other => other.clone(),
        };
        match parsed {
            Value::Object(_) => {
                research.push(checked_research_source(index, None, parsed)?);
            }
            Value::Array(entries) => {
                for (offset, entry) in entries.into_iter().enumerate() {
                    if !entry.is_object() {
                        return Err(refuse(
                            index,
                            format!("research item {index} entry {offset} is not a JSON object"),
                        ));
                    }
                    research.push(checked_research_source(index, Some(offset), entry)?);
                }
            }
            _ => {
                return Err(refuse(
                    index,
                    format!(
                        "research item {index} is neither a JSON object nor an array of objects"
                    ),
                ));
            }
        }
    }
    Ok(research)
}

/// Deterministically normalize one research entry at compose.
///
/// * Moves claims whose locator is a repository document reference out of `claims` into
///   `conveyor_claims`.
/// * Resolves model-supplied `claim_id` aliases and claim id fields to the claim text (merge
///   assigns canonical stable ids, so model id fields are not authoritative).
/// * Promotes an artefact-only claim whose artefact kind is `repo_path` into `conveyor_claims`
///   with the artefact's repository path as locator — a source-less conveyor claim with a
///   `repo_path` artefact, matching the #3433 attribution rule — so the run-01a2a119 shape
///   (claims holding only the captured external definition, design claims only in
///   `artefacts[].claim`) reaches merge in canonical form with no model retry.
/// * Fills a missing conveyor-claim locator from its matching `repo_path` artefact.
/// * Drops process-leak open questions (internal spec paths, truncation, document-read
///   commentary).
pub fn normalize_research_entry(mut entry: Value) -> Value {
    let Some(object) = entry.as_object_mut() else {
        return entry;
    };
    if let Some(Value::Array(claims)) = object.get("claims").cloned() {
        let mut external: Vec<Value> = Vec::new();
        let mut conveyor: Vec<Value> = Vec::new();
        for claim in claims {
            let locator = claim
                .get("locator")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("");
            if !locator.is_empty() && conveyor_blog::is_repository_document_reference(locator) {
                conveyor.push(claim);
            } else {
                external.push(claim);
            }
        }
        if !conveyor.is_empty() {
            object.insert("claims".to_owned(), Value::Array(external));
            let mut existing = object
                .get("conveyor_claims")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            existing.extend(conveyor);
            object.insert("conveyor_claims".to_owned(), Value::Array(existing));
        }
    }

    // Index the canonical claim texts and any model-supplied claim ids. Strip the id aliases from
    // the claim objects: merge assigns stable ids and the typed claim schema is text + locator.
    let mut known_texts: BTreeSet<String> = BTreeSet::new();
    let mut known_ids: BTreeMap<String, String> = BTreeMap::new();
    for key in ["claims", "conveyor_claims"] {
        let Some(Value::Array(items)) = object.get(key).cloned() else {
            continue;
        };
        let mut cleaned = Vec::with_capacity(items.len());
        for mut item in items {
            if let Some(claim_object) = item.as_object_mut() {
                let text = claim_object
                    .get("text")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned);
                for id_key in ["id", "stable_id", "claim_id"] {
                    let id = claim_object
                        .get(id_key)
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|id| !id.is_empty())
                        .map(str::to_owned);
                    if let Some(id) = id
                        && let Some(text) = text.as_ref()
                    {
                        known_ids.entry(id).or_insert_with(|| text.clone());
                    }
                    claim_object.remove(id_key);
                }
                if let Some(text) = text.as_ref() {
                    known_texts.insert(conveyor_blog::normalize(text));
                }
            }
            cleaned.push(item);
        }
        object.insert(key.to_owned(), Value::Array(cleaned));
    }

    // Normalize artefact claim references and promote an artefact-only repository claim.
    let mut promoted: Vec<Value> = Vec::new();
    if let Some(Value::Array(artefacts)) = object.get("artefacts").cloned() {
        let mut cleaned = Vec::with_capacity(artefacts.len());
        for mut artefact in artefacts {
            if let Some(artefact_object) = artefact.as_object_mut() {
                let claim_id = artefact_object
                    .get("claim_id")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned);
                let mut unresolved_id = false;
                let mut claim = artefact_object
                    .get("claim")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned);
                if let Some(existing) = claim.as_deref() {
                    if let Some(mapped) = known_ids.get(existing) {
                        claim = Some(mapped.clone());
                    } else if looks_like_claim_stable_id(existing) {
                        unresolved_id = true;
                    }
                } else if let Some(id) = claim_id.as_deref() {
                    if let Some(mapped) = known_ids.get(id) {
                        claim = Some(mapped.clone());
                    } else {
                        claim = Some(id.to_owned());
                        unresolved_id = true;
                    }
                }
                artefact_object.remove("claim_id");
                let Some(claim) = claim else {
                    cleaned.push(artefact);
                    continue;
                };
                artefact_object.insert("claim".to_owned(), Value::String(claim.clone()));
                let key = conveyor_blog::normalize(&claim);
                let resolved = known_texts.contains(&key);
                let kind = artefact_object
                    .get("kind")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                if !resolved && !unresolved_id && kind == "repo_path" && known_texts.insert(key) {
                    let reference = artefact_object
                        .get("ref")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .unwrap_or("")
                        .to_owned();
                    promoted.push(json!({"text": claim, "locator": reference}));
                }
            }
            cleaned.push(artefact);
        }
        object.insert("artefacts".to_owned(), Value::Array(cleaned));
    }
    if !promoted.is_empty() {
        let mut conveyor = object
            .get("conveyor_claims")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        conveyor.extend(promoted);
        object.insert("conveyor_claims".to_owned(), Value::Array(conveyor));
    }

    // Canonicalize each conveyor claim's locator to its matching repo_path artefact's ref (the
    // repository path without the section suffix) so the claims-list, conveyor_claims-list and
    // artefact-only shapes produce one canonical research reference; without a matching artefact
    // keep an existing locator or supply an empty one for the typed text + locator schema.
    if let Some(Value::Array(conveyor)) = object.get("conveyor_claims").cloned() {
        let artefacts = object
            .get("artefacts")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut fixed = Vec::with_capacity(conveyor.len());
        for mut claim in conveyor {
            if let Some(claim_object) = claim.as_object_mut() {
                let key = claim_object
                    .get("text")
                    .and_then(Value::as_str)
                    .map(conveyor_blog::normalize)
                    .unwrap_or_default();
                let matching_ref =
                    artefacts
                        .iter()
                        .filter_map(Value::as_object)
                        .find_map(|artefact| {
                            let kind = artefact.get("kind").and_then(Value::as_str).map(str::trim);
                            let claim_text = artefact
                                .get("claim")
                                .and_then(Value::as_str)
                                .map(conveyor_blog::normalize);
                            if kind == Some("repo_path")
                                && claim_text.as_deref() == Some(key.as_str())
                            {
                                artefact
                                    .get("ref")
                                    .and_then(Value::as_str)
                                    .map(str::trim)
                                    .filter(|reference| !reference.is_empty())
                                    .map(str::to_owned)
                            } else {
                                None
                            }
                        });
                if let Some(locator) = matching_ref {
                    claim_object.insert("locator".to_owned(), Value::String(locator));
                } else if !claim_object
                    .get("locator")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .is_some_and(|locator| !locator.is_empty())
                {
                    claim_object.insert("locator".to_owned(), Value::String(String::new()));
                }
            }
            fixed.push(claim);
        }
        object.insert("conveyor_claims".to_owned(), Value::Array(fixed));
    }

    if let Some(Value::Array(questions)) = object.get("open_questions").cloned() {
        let kept: Vec<Value> = questions
            .into_iter()
            .filter(|question| {
                question
                    .as_str()
                    .map(|text| conveyor_blog::claim_map::process_leak_reason(text).is_none())
                    .unwrap_or(true)
            })
            .collect();
        object.insert("open_questions".to_owned(), Value::Array(kept));
    }
    entry
}

/// Whether `value` has the shape of an assigned claim stable id (`c` + 12 hex).
fn looks_like_claim_stable_id(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some('c'))
        && value.len() == 13
        && chars.all(|character| character.is_ascii_hexdigit())
}

fn refuse_code(index: usize, code: &str, detail: String) -> Refusal {
    Refusal {
        code: code.to_owned(),
        index,
        detail,
    }
}

/// Refuse an artefact whose claim reference matches no claim in `claims` or `conveyor_claims`,
/// naming the source, artefact index/kind/ref/date and the missing claim text or id. Promotion of
/// a repository-path claim happened in [`normalize_research_entry`]; what remains here is an
/// unresolvable reference (a non-repo artefact, a stable-id-looking reference, or an empty claim).
fn validate_artefact_claims(entry: &Value, index: usize, location: &str) -> Result<(), Refusal> {
    let Some(artefacts) = entry.get("artefacts").and_then(Value::as_array) else {
        return Ok(());
    };
    let mut known_texts: BTreeSet<String> = BTreeSet::new();
    let mut known_ids: BTreeSet<String> = BTreeSet::new();
    for key in ["claims", "conveyor_claims"] {
        if let Some(items) = entry.get(key).and_then(Value::as_array) {
            for item in items {
                if let Some(text) = item
                    .get("text")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                {
                    known_texts.insert(conveyor_blog::normalize(text));
                }
                for id_key in ["id", "stable_id", "claim_id"] {
                    if let Some(id) = item
                        .get(id_key)
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|id| !id.is_empty())
                    {
                        known_ids.insert(id.to_owned());
                    }
                }
            }
        }
    }
    let source_id = entry
        .get("source_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    for (artefact_index, artefact) in artefacts.iter().enumerate() {
        let Some(object) = artefact.as_object() else {
            return Err(refuse_code(
                index,
                "artefact_claim_unresolved",
                format!(
                    "{location} source {source_id:?} artefact[{artefact_index}] is not a JSON object; an artefact must carry claim, kind, ref and date"
                ),
            ));
        };
        let claim = object
            .get("claim")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        let kind = object
            .get("kind")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        let reference = object
            .get("ref")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        let date = object
            .get("date")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        let resolved = !claim.is_empty()
            && (known_texts.contains(&conveyor_blog::normalize(claim))
                || known_ids.contains(claim));
        if resolved {
            continue;
        }
        let missing = if claim.is_empty() {
            "has no claim text or claim_id".to_owned()
        } else {
            format!("names claim {claim:?}, which is not in claims or conveyor_claims")
        };
        return Err(refuse_code(
            index,
            "artefact_claim_unresolved",
            format!(
                "{location} source {source_id:?} artefact[{artefact_index}] (kind {kind:?}, ref {reference:?}, date {date:?}) {missing}; declare the claim text in `claims` (captured external source, with a locator) or `conveyor_claims` (repository/conveyor design claim, with a repository-path locator) or correct the artefact claim"
            ),
        ));
    }
    Ok(())
}

/// Refuse a research loop item id (`research-N`) in `source_id`: §4 requires a candidate source
/// id that resolves in the source registry, never the plan's loop item id.
fn checked_research_source(
    index: usize,
    offset: Option<usize>,
    entry: Value,
) -> Result<Value, Refusal> {
    let location = match offset {
        Some(offset) => format!("research item {index} entry {offset}"),
        None => format!("research item {index}"),
    };
    if let Some(source_id) = entry.get("source_id").and_then(Value::as_str)
        && is_research_item_id(source_id)
    {
        return Err(refuse(
            index,
            format!(
                "{location} names loop item id {source_id:?} as source_id; use one of the candidate source ids"
            ),
        ));
    }
    if let Some(capture) = entry.get("capture")
        && !capture.is_null()
    {
        let Some(object) = capture.as_object() else {
            return Err(refuse(
                index,
                format!("{location} capture must be an object with document_id and optional url"),
            ));
        };
        if let Some(unknown) = object
            .keys()
            .find(|key| !matches!(key.as_str(), "document_id" | "url"))
        {
            return Err(refuse(
                index,
                format!(
                    "{location} capture has unknown field {unknown:?}; only document_id and url are accepted"
                ),
            ));
        }
        match object.get("document_id") {
            Some(Value::String(id)) if !id.trim().is_empty() => {}
            Some(_) => {
                return Err(refuse(
                    index,
                    format!(
                        "{location} capture.document_id must be a non-empty string: the exact 36-character UUID returned by research.web_capture, never a hash or repository path"
                    ),
                ));
            }
            None => {
                return Err(refuse(
                    index,
                    format!(
                        "{location} capture.document_id is required: the exact 36-character UUID returned by research.web_capture"
                    ),
                ));
            }
        }
        if let Some(url) = object.get("url")
            && !url.is_null()
            && !url.is_string()
        {
            return Err(refuse(
                index,
                format!("{location} capture.url must be a string when supplied"),
            ));
        }
    }
    let entry = normalize_research_entry(entry);
    validate_artefact_claims(&entry, index, &location)?;
    Ok(entry)
}

// ── the workflow document ──────────────────────────────────────────────────────────────────

/// The closed input schema a research tool name binds: the registered action's
/// `schemars::schema_for!` projection of the one shared `conveyor-domain` type, so the tool
/// `parameters` the model is given are exactly what the registry validates against (#2013).
///
/// A name outside [`RESEARCH_TOOLS`] has no schema; the match refuses it rather than emitting a
/// permissive object, and the name gates keep the function unreachable for one.
fn tool_parameters(name: &str) -> Value {
    let schema = match name {
        "research.repo_snapshot" => schemars::schema_for!(RepoSnapshotIn),
        "research.repo_read" => schemars::schema_for!(RepoReadIn),
        "research.media_search" => schemars::schema_for!(MediaSearchIn),
        "research.media_transcript" => schemars::schema_for!(MediaTranscriptIn),
        "research.papers_search" => schemars::schema_for!(PapersSearchIn),
        "research.web_capture" => schemars::schema_for!(WebCaptureIn),
        "research.artifact_lookup" => schemars::schema_for!(ArtifactLookupIn),
        other => unreachable!("{other:?} is not one of the seven active research tools"),
    };
    serde_json::to_value(schema).expect("a JSON schema serialises")
}

/// One function-tool schema entry, as the model API expects it. The closed parameters are B03's,
/// projected from the shared domain types; this binds the seven active names as the surface
/// (R07.4 pins the refusing gate).
fn tool_entry(name: &str) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": name,
            "parameters": tool_parameters(name)
        }
    })
}

/// The researcher's `tools` array: exactly the seven active [`RESEARCH_TOOLS`] function schemas.
pub fn researcher_tools() -> Vec<Value> {
    RESEARCH_TOOLS.iter().map(|name| tool_entry(name)).collect()
}

/// The `blog.research` workflow.
///
/// `research_plan` (position 1) partitions the brief. `research.ok` gates the one loop `research`
/// (items `steps.1.output.items`, at most [`RESEARCH_ITEM_CAP`] iterations), whose body `researcher`
/// is a single agent run bound to `loops.research.item`; the loop collects
/// `loops.research.outputs`, `research_compose` (`blog.research_compose`) flattens them into typed
/// research references, and one `merge` (`blog.dossier_merge`) runs once, after the loop.
/// `outline` (`agent.run`, no tools) reads the brief and the merged dossier TOML and returns the
/// outline with its beat→claim-id map; `slices` (`blog.beat_slices`) is the LAST node, storing one
/// slice per beat and returning the beat slice map, the merged dossier and the outline as the
/// child's hand-off artefact for `process.call`.
///
/// Inputs: `claim`, `rqs` (an array, passed to `research_plan`), `sources`, `artefacts`, `series`,
/// `audience`, `word_target`, and `rqs_text` — the scalar rendering of the brief's `rqs` array,
/// because the template engine refuses to embed an array in text.
///
/// A refused or split plan yields no `kind == "plan"`, so `research.ok` takes no true edge and no
/// researcher starts. Node ids referenced by a template (`research_plan`, `research`, `researcher`,
/// `research_compose`, `merge`, `outline`, `slices`) are dot-free; `research.ok` is reached by
/// edges only.
pub fn definition() -> Definition {
    let agent_input = json!({
        "model": "local-llm",
        "max_turns": RESEARCHER_MAX_TURNS,
        "max_tool_calls": RESEARCHER_MAX_TOOL_CALLS,
        "timeout_ms": RESEARCHER_TIMEOUT_MS,
        "tools": researcher_tools(),
        "messages": [
            {"role": "system", "content": RESEARCHER_SYSTEM},
            {"role": "user", "content": RESEARCHER_USER}
        ]
    });
    let outline_input = json!({
        "model": "local-llm",
        "max_turns": OUTLINE_MAX_TURNS,
        "max_tool_calls": OUTLINE_MAX_TOOL_CALLS,
        "timeout_ms": OUTLINE_TIMEOUT_MS,
        "messages": [
            {"role": "system", "content": OUTLINE_SYSTEM},
            {"role": "user", "content": OUTLINE_USER}
        ]
    });

    let nodes = vec![
        action_node(
            "research_plan",
            "blog.research_plan",
            json!({
                "claim": "{{run.inputs.claim}}",
                "rqs": "{{run.inputs.rqs}}",
                "sources": "{{run.inputs.sources}}",
                "artefacts": "{{run.inputs.artefacts}}"
            }),
        ),
        condition_node("research.ok", "{{steps.1.output.kind}}", json!("plan")),
        loop_node("research", "{{steps.1.output.items}}", RESEARCH_ITEM_CAP),
        agent_node("researcher", agent_input, RESEARCHER_TIMEOUT_MS),
        action_node(
            "research_compose",
            "blog.research_compose",
            json!({
                "items": "{{loops.research.outputs}}",
                "plan": "{{steps.1.output.items}}",
                "sources": "{{run.inputs.sources}}",
                "artefacts": "{{run.inputs.artefacts}}",
                "vocabulary": "{{run.inputs.vocabulary}}"
            }),
        ),
        // A refused plan (`needs_split` / `missing_slice`) must reach a terminal typed refusal;
        // without the false edge the condition cannot be published and a split would leave every
        // downstream node Pending while the run reported `Succeeded`.
        action_node(
            "split_refuse",
            "blog.split_refuse",
            json!({"kind": "{{steps.1.output.kind}}"}),
        ),
        action_node(
            "merge",
            "blog.dossier_merge",
            json!({
                "research": "{{nodes.research_compose.output.research}}",
                "artefacts": "{{run.inputs.artefacts}}",
                "meta": {
                    "slug": "{{run.inputs.slug}}",
                    "title": "{{run.inputs.claim}}",
                    "series": "{{run.inputs.series}}",
                    "rqs": "{{run.inputs.rqs}}"
                },
                "vocabulary": "{{run.inputs.vocabulary}}"
            }),
        ),
        // The hand-off chain: the merged dossier feeds the outline planner, and `slices` (the
        // child's LAST node) stores one slice per beat and returns the beat slice map, the merged
        // dossier and the outline for the parent process.
        agent_node("outline", outline_input, OUTLINE_TIMEOUT_MS),
        action_node(
            "slices",
            "blog.beat_slices",
            json!({
                "dossier": {"toml": "{{nodes.merge.output.dossier.toml}}"},
                "outline_result": "{{nodes.outline.output.output}}",
                "vocabulary": "{{run.inputs.vocabulary}}"
            }),
        ),
    ];

    let edges = vec![
        edge("research_plan", "research.ok"),
        branch("research.ok", "research", EdgeWhen::True),
        branch("research.ok", "split_refuse", EdgeWhen::False),
        branch("research", "researcher", EdgeWhen::Each),
        edge("researcher", "research"),
        branch("research", "research_compose", EdgeWhen::Done),
        edge("research_compose", "merge"),
        edge("merge", "outline"),
        edge("outline", "slices"),
    ];

    Definition {
        schema: SCHEMA_VERSION,
        nodes,
        edges,
    }
}

fn action_node(id: &str, action: &str, input: serde_json::Value) -> Node {
    Node {
        id: id.to_owned(),
        kind: NodeKindTag::Action,
        action: Some(action.to_owned()),
        input_template: Some(input),
        on_error: None,
        max_attempts: None,
        timeout_ms: None,
        procedure_key: None,
        inputs: None,
        predicate: None,
        items: None,
        max_iterations: None,
        gate_kind: None,
        scenario_keys: Vec::new(),
    }
}

fn loop_node(id: &str, items: &str, max_iterations: u32) -> Node {
    Node {
        id: id.to_owned(),
        kind: NodeKindTag::Loop,
        action: None,
        input_template: None,
        on_error: None,
        max_attempts: None,
        timeout_ms: None,
        procedure_key: None,
        inputs: None,
        predicate: None,
        items: Some(json!(items)),
        max_iterations: Some(max_iterations),
        gate_kind: None,
        scenario_keys: Vec::new(),
    }
}

fn agent_node(id: &str, input: serde_json::Value, timeout_ms: i64) -> Node {
    let mut node = action_node(id, AGENT_ACTION, input);
    node.timeout_ms = Some(timeout_ms);
    node
}

fn condition_node(id: &str, left: &str, right: serde_json::Value) -> Node {
    Node {
        id: id.to_owned(),
        kind: NodeKindTag::Condition,
        action: None,
        input_template: None,
        on_error: None,
        max_attempts: None,
        timeout_ms: None,
        procedure_key: None,
        inputs: None,
        predicate: Some(Predicate::Eq {
            left: json!(left),
            right,
        }),
        items: None,
        max_iterations: None,
        gate_kind: None,
        scenario_keys: Vec::new(),
    }
}

fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: from.to_owned(),
        to: to.to_owned(),
        when: None,
    }
}

fn branch(from: &str, to: &str, when: EdgeWhen) -> Edge {
    Edge {
        from: from.to_owned(),
        to: to.to_owned(),
        when: Some(when),
    }
}

// ── mapping loop item ids back to brief source ids ───────────────────────────────────────────

/// Flatten the loop's collected outputs, first mapping a loop item id (or a non-source candidate
/// such as a capture URL or repo path) returned as `source_id` to the brief source id that is a
/// candidate for that item.
///
/// The researcher prompt forbids the loop item id, but a local model still echoes it (the live
/// B-023 run returned `source_id: "research-1"` while the item's candidate list carried
/// `imai-gemba-kaizen`). `plan` is the research plan's ordered item list and `sources` are the
/// brief's source ids; the mapping is deterministic (first candidate in plan order that is a brief
/// source). A valid brief source id passes through unchanged, and an unmappable loop item id
/// refuses `invalid_research_item` naming the iteration rather than guessing across items.
pub fn compose_research_with_plan(
    items: &[Value],
    plan: &[ResearchItem],
    sources: &[String],
) -> Result<Vec<Value>, Refusal> {
    if plan.is_empty() {
        return compose_research(items);
    }
    let brief: BTreeSet<&str> = sources
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|source| !source.is_empty())
        .collect();
    let mut mapped_items = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let inner = item.get("output").unwrap_or(item);
        let parsed = match inner {
            Value::String(text) => match extract_json(text) {
                Ok(parsed) => parsed,
                Err(_) => {
                    // Leave malformed text for compose_research's own typed refusal.
                    mapped_items.push(item.clone());
                    continue;
                }
            },
            other => other.clone(),
        };
        let mapped = map_research_source_ids(parsed, index, plan, &brief)?;
        match item.get("output") {
            Some(Value::String(_)) => {
                let mut next = item.clone();
                next["output"] =
                    Value::String(serde_json::to_string(&mapped).expect("a JSON value serialises"));
                mapped_items.push(next);
            }
            Some(_) => {
                let mut next = item.clone();
                next["output"] = mapped;
                mapped_items.push(next);
            }
            None => mapped_items.push(mapped),
        }
    }
    compose_research(&mapped_items)
}

fn looks_like_artefact_id(id: &str) -> bool {
    let trimmed = id.trim();
    trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("www.")
        || trimmed.contains(" §")
        || trimmed.contains("docs/")
        || trimmed.contains("crates/")
        || trimmed.contains("seed/")
        || trimmed
            .split(',')
            .any(|part| conveyor_blog::is_repository_locator(part.trim()))
}

/// Whether `source_id` is a comma-separated list of two or more exact candidate source ids of
/// `plan_item`.
///
/// Local models occasionally echo several candidate ids from the prompt's joined candidate
/// rendering in `source_id` (for example `"candidate-a, candidate-b"`). Treat only a list whose
/// every part is an exact candidate for this item as a joined candidate list; a list carrying an
/// invented or non-candidate part is not normalized and stays refused.
fn is_joined_candidate_list(source_id: &str, plan_item: &ResearchItem) -> bool {
    let parts: Vec<&str> = source_id.split(',').map(str::trim).collect();
    parts.len() >= 2
        && parts.iter().all(|part| {
            !part.is_empty()
                && plan_item
                    .source_ids
                    .iter()
                    .any(|candidate| candidate == part)
        })
}

fn map_research_source_ids(
    value: Value,
    index: usize,
    plan: &[ResearchItem],
    brief: &BTreeSet<&str>,
) -> Result<Value, Refusal> {
    match value {
        Value::Object(mut object) => {
            let Some(source_id) = object
                .get("source_id")
                .and_then(Value::as_str)
                .map(str::to_owned)
            else {
                return Ok(Value::Object(object));
            };
            let plan_item = plan
                .iter()
                .find(|item| item.id == source_id)
                .or_else(|| plan.get(index));
            let Some(plan_item) = plan_item else {
                return Ok(Value::Object(object));
            };
            if brief.contains(source_id.as_str()) {
                return Ok(Value::Object(object));
            }
            let is_loop_id = plan.iter().any(|item| item.id == source_id);
            let is_candidate = plan_item
                .source_ids
                .iter()
                .any(|candidate| candidate == &source_id);
            let is_artefact = plan_item
                .artefact_ids
                .iter()
                .any(|candidate| candidate == &source_id)
                || looks_like_artefact_id(&source_id);
            let is_joined_candidates =
                !is_candidate && is_joined_candidate_list(&source_id, plan_item);
            if is_artefact && !is_candidate && !is_loop_id && !is_joined_candidates {
                return Err(refuse(
                    index,
                    format!(
                        "research item {index} names artifact candidate {source_id:?} as source_id; a repository path, URL or artefact is not a source id — record it in artefacts and use one of the candidate source ids"
                    ),
                ));
            }
            if !is_loop_id && !is_candidate && !is_joined_candidates {
                return Err(refuse(
                    index,
                    format!(
                        "research item {index} names source id {source_id:?}, which is not one of the candidate source ids for this item (an artefact or repository path is not a source id)"
                    ),
                ));
            }
            let brief_candidates: Vec<&String> = plan_item
                .source_ids
                .iter()
                .filter(|candidate| brief.contains(candidate.as_str()))
                .collect();
            match brief_candidates.as_slice() {
                [only] => {
                    object.insert("source_id".to_owned(), Value::String((*only).clone()));
                    Ok(Value::Object(object))
                }
                [] => Err(refuse(
                    index,
                    format!(
                        "research item {index} names source id {source_id:?}, which is not a brief source id in sources.toml and this item has no brief source id candidate"
                    ),
                )),
                _ => Err(refuse(
                    index,
                    format!(
                        "research item {index} names source id {source_id:?}, which cannot be mapped deterministically because this item has {} brief source id candidates",
                        brief_candidates.len()
                    ),
                )),
            }
        }
        Value::Array(entries) => {
            let mut out = Vec::with_capacity(entries.len());
            for entry in entries {
                out.push(map_research_source_ids(entry, index, plan, brief)?);
            }
            Ok(Value::Array(out))
        }
        other => Ok(other),
    }
}
