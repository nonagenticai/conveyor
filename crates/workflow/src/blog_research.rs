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

use conveyor_domain::research_evidence::{
    ArtifactLookupIn, BookQueryIn, MediaSearchIn, MediaTranscriptIn, PapersSearchIn, RepoReadIn,
    RepoSnapshotIn, WebCaptureIn,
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

/// The eight B03 actions that are the researcher's whole tool surface. R07 binds them; it does not
/// implement them (`crates/actions/src/integrations/research_evidence.rs`).
pub const RESEARCH_TOOLS: [&str; 8] = [
    "research.repo_snapshot",
    "research.repo_read",
    "research.book_query",
    "research.media_search",
    "research.media_transcript",
    "research.papers_search",
    "research.web_capture",
    "research.artifact_lookup",
];

/// The researcher's system instruction.
pub const RESEARCHER_SYSTEM: &str = "You are a blog researcher. Answer only the one research question you are given, using only the candidate sources listed. Never read or cite a source outside that list. A typed unavailable is recorded as an open question, never replaced by a substitute source. Return one JSON research reference: {\"source_id\": string, \"kind\": \"secondary\", \"capture\": {\"document_id\": string, \"url\": string}, \"claims\": [{\"text\": string, \"locator\": string}], and, when applicable, \"artefacts\": [{\"claim\": string, \"kind\": one of repo_path|pull_request|migration|metric|deployment, \"ref\": string, \"date\": \"YYYY-MM-DD\"}] and \"open_questions\": [string]}. The capture records the document_id research.web_capture returned and the url it captured. An artefact names one of this source's claims by exact text and records a dated conveyor output; a missing capture or a typed unavailable becomes an open question.";
/// The researcher's user prompt: it binds exactly this iteration's item.
pub const RESEARCHER_USER: &str = "Research item {{loops.research.item.id}}: {{loops.research.item.question}}. Candidate sources: {{loops.research.item.sources}}. Answer this question only from these sources, returning one JSON research reference with `source_id`, `capture` ({\"document_id\", \"url\"}), `kind`, `claims`, and, when applicable, `artefacts` and `open_questions`.";

/// The researcher's cap profile: 20 turns, 50 tool calls, 600 s (the live working configuration
/// after an 8-turn limit stopped the B-023 pilot).
pub const RESEARCHER_MAX_TURNS: u8 = 20;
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
pub const OUTLINE_SYSTEM: &str = r#"You are a blog outline planner. Given the brief (claim, rqs, series, audience, word_target) and the merged dossier TOML, partition the dossier's stable claim ids across the beats and write the article outline plus the manifest keys the article contract needs. Return ONLY a JSON object {"outline": string, "beat_claims": {"claim": [ids], "transfer": [ids], "mechanism": [ids], "frontier": [ids], plus optional "classical", "evidence", "action" when the dossier supports them}, "manifest": {"title": string (10-60 chars, no ": "), "description": string (110-160 chars), "roles": "role-id:primary|secondary|context, ..." using role-map.md ids, at most three primary, "topics": "2-5 comma-separated taxonomy.json topics", "evidence": one taxonomy.json evidence id, "share_text": standalone share copy (<=200 chars, max 2 hashtags, never "this article")}}. Every one of the four core beats needs at least one stable claim id from the dossier; use only ids present in the dossier; a beat slice must not name every claim in the dossier."#;

/// The outline planner's user prompt: the brief fields and the merged dossier TOML. The template
/// engine refuses an embedded array, so `rqs_text` carries the brief's research questions as the
/// scalar rendering of the brief's `rqs` array.
pub const OUTLINE_USER: &str = r#"Brief claim: {{run.inputs.claim}}. Brief rqs: {{run.inputs.rqs_text}}. Series: {{run.inputs.series}}. Audience: {{run.inputs.audience}}. Word target: {{run.inputs.word_target}}. Merged dossier TOML:
{{nodes.merge.output.dossier.toml}}
Write the article outline and manifest keys as the JSON object {"outline": string, "beat_claims": {"claim": [ids], "transfer": [ids], "mechanism": [ids], "frontier": [ids], optional "classical", "evidence", "action"}, "manifest": {"title": string, "description": string, "roles": string, "topics": string, "evidence": string, "share_text": string}}."#;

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

/// One research item: one question and only its own candidate source ids.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ResearchItem {
    /// The deterministic item id (`research-1` … `research-8`).
    pub id: String,
    /// The question this researcher answers.
    pub question: String,
    /// The candidate source/artefact ids only this item may read.
    pub source_ids: Vec<String>,
    /// `source_ids` joined for the prompt: a template cannot embed an array into a string, so the
    /// researcher's user message names this scalar rendering.
    pub sources: String,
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

/// Whether `name` is one of the eight research tools (the researcher's whole surface).
pub fn research_tool_permitted(name: &str) -> bool {
    RESEARCH_TOOLS.contains(&name)
}

/// Partition a brief into at most [`RESEARCH_ITEM_CAP`] research items, deterministically.
///
/// * The source pool is `sources ++ artefacts`, trimmed, de-duplicated and stably sorted, so the
///   same input always yields the same assignment regardless of map order.
/// * The question set is the explicit `questions`, else `rqs`, else the single `claim`.
/// * More questions than the cap, or than distinct sources, is a typed split naming the unplaced
///   questions; it never drops or groups one silently.
pub fn research_plan(input: &ResearchPlanIn) -> ResearchPlanResult {
    let cap = input
        .max_items
        .unwrap_or(RESEARCH_ITEM_CAP)
        .clamp(1, RESEARCH_ITEM_CAP) as usize;

    let mut pool: Vec<String> = input
        .sources
        .iter()
        .chain(input.artefacts.iter())
        .map(|id| id.trim())
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect();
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
            // Round-robin over the sorted pool: each source id lands in exactly one item, and
            // `pool.len() >= n` guarantees every item gets at least one.
            let source_ids: Vec<String> = pool
                .iter()
                .enumerate()
                .filter(|(slot, _)| slot % n == index)
                .map(|(_, id)| id.clone())
                .collect();
            ResearchItem {
                id: format!("research-{}", index + 1),
                question: question.clone(),
                sources: source_ids.join(", "),
                source_ids,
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
    /// Always `invalid_research_item`.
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

/// The bodies of fenced markdown code blocks tagged `json` or with no language.
fn fenced_json_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("```") {
        let after = &rest[start + 3..];
        let Some(end) = after.find("```") else {
            break;
        };
        let inner = &after[..end];
        let (language, body) = match inner.split_once('\n') {
            Some((first, body)) => (first.trim(), body),
            None => ("", inner.trim()),
        };
        if language.is_empty() || language.eq_ignore_ascii_case("json") {
            blocks.push(body.trim().to_owned());
        }
        rest = &after[end + 3..];
    }
    blocks
}

/// The index of the closing brace/bracket for a JSON value starting at `start`.
fn json_value_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut closers: Vec<u8> = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    for (offset, &byte) in bytes[start..].iter().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' => closers.push(b'}'),
            b'[' => closers.push(b']'),
            b'}' | b']' => {
                if closers.pop() != Some(byte) {
                    return None;
                }
                if closers.is_empty() {
                    return Some(start + offset);
                }
            }
            _ => {}
        }
    }
    None
}

/// Every balanced `{...}`/`[...]` candidate in the text, including those surrounded by prose.
fn json_slices(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut slices = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if matches!(bytes[index], b'{' | b'[') {
            // An opener with no matching closer is malformed outer JSON; do not descend inside it
            // to recover a nested fragment as if it were the whole answer.
            let Some(end) = json_value_end(bytes, index) else {
                break;
            };
            slices.push(&text[index..=end]);
            index = end + 1;
        } else {
            index += 1;
        }
    }
    slices
}

/// A JSON value the composer can accept as a research item: an object or an array of objects.
fn is_research_shape(value: &Value) -> bool {
    match value {
        Value::Object(_) => true,
        Value::Array(entries) => !entries.is_empty() && entries.iter().all(Value::is_object),
        _ => false,
    }
}

/// One unambiguous candidate from a list: a research-shaped value wins over incidental JSON such
/// as a prose citation `[1]`; otherwise one value is accepted so the caller can issue its typed
/// non-object refusal, and more than one is an ambiguity error.
fn choose_candidate(mut candidates: Vec<Value>) -> Result<Option<Value>, String> {
    let shaped = candidates
        .iter()
        .filter(|value| is_research_shape(value))
        .count();
    if shaped == 1 {
        return Ok(candidates.into_iter().find(is_research_shape));
    }
    if shaped > 1 {
        return Err("found more than one JSON value".to_owned());
    }
    match candidates.len() {
        0 => Ok(None),
        1 => Ok(candidates.pop()),
        _ => Err("found more than one JSON value".to_owned()),
    }
}

/// Parse a research value from model text: pure JSON, JSON inside a fenced `json`/unlabelled
/// block, or one JSON object/array surrounded by prose. Ambiguous or absent JSON is an error.
fn parse_research_text(text: &str) -> Result<Value, String> {
    let trimmed = text.trim();
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        return Ok(value);
    }
    let fenced: Vec<Value> = fenced_json_blocks(trimmed)
        .into_iter()
        .filter_map(|block| serde_json::from_str::<Value>(&block).ok())
        .filter(|value| value.is_object() || value.is_array())
        .collect();
    if let Some(value) = choose_candidate(fenced)? {
        return Ok(value);
    }
    let surrounding: Vec<Value> = json_slices(trimmed)
        .into_iter()
        .filter_map(|slice| serde_json::from_str::<Value>(slice).ok())
        .filter(|value| value.is_object() || value.is_array())
        .collect();
    choose_candidate(surrounding)?.ok_or_else(|| "no JSON object or array found".to_owned())
}

/// Flatten the loop's collected outputs into one ordered list of research references.
///
/// A real loop output is `{"output": "<model text>"}`, where the model text is JSON — possibly
/// wrapped in prose or a fenced `json` block. For each item, take `item["output"]` (or the item
/// itself when there is no wrapper), parse the text with [`parse_research_text`], and accept an
/// object or an array of objects, flattening in iteration order. Anything else is [`Refusal`]
/// `invalid_research_item` naming the iteration index — never a silent drop and never a
/// non-object passed downstream.
pub fn compose_research(items: &[Value]) -> Result<Vec<Value>, Refusal> {
    let mut research = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let inner = item.get("output").unwrap_or(item);
        let parsed = match inner {
            Value::String(text) => parse_research_text(text).map_err(|error| {
                refuse(
                    index,
                    format!("research item {index} is not valid JSON: {error}"),
                )
            })?,
            other => other.clone(),
        };
        match parsed {
            Value::Object(_) => research.push(parsed),
            Value::Array(entries) => {
                for (offset, entry) in entries.into_iter().enumerate() {
                    if !entry.is_object() {
                        return Err(refuse(
                            index,
                            format!("research item {index} entry {offset} is not a JSON object"),
                        ));
                    }
                    research.push(entry);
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
        "research.book_query" => schemars::schema_for!(BookQueryIn),
        "research.media_search" => schemars::schema_for!(MediaSearchIn),
        "research.media_transcript" => schemars::schema_for!(MediaTranscriptIn),
        "research.papers_search" => schemars::schema_for!(PapersSearchIn),
        "research.web_capture" => schemars::schema_for!(WebCaptureIn),
        "research.artifact_lookup" => schemars::schema_for!(ArtifactLookupIn),
        other => unreachable!("{other:?} is not one of the eight research tools"),
    };
    serde_json::to_value(schema).expect("a JSON schema serialises")
}

/// One function-tool schema entry, as the model API expects it. The closed parameters are B03's,
/// projected from the shared domain types; this binds the eight names as the surface (R07.4 pins
/// the refusing gate).
fn tool_entry(name: &str) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": name,
            "parameters": tool_parameters(name)
        }
    })
}

/// The researcher's `tools` array: exactly the eight [`RESEARCH_TOOLS`] function schemas.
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
            json!({"items": "{{loops.research.outputs}}"}),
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
                "meta": {
                    "slug": "{{run.inputs.slug}}",
                    "title": "{{run.inputs.claim}}",
                    "series": "{{run.inputs.series}}",
                    "rqs": "{{run.inputs.rqs}}"
                }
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
                "outline_result": "{{nodes.outline.output.output}}"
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
