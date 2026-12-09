//! B05 (#1717) — divergent authoring: three fixed framings, a fresh judge, one gated draft.
//!
//! This module is the pure half of B05. The workflow document, the three deterministic tools and
//! the three agent definitions live here, with no I/O; `crates/actions` registers the tools as
//! read-only builtins and the workflow is seeded as the published `blog.divergent_authoring`.
//!
//! The shape is deliberately **three fixed slots** (`core.a`, `core.b`, `core.c`), not a loop:
//! `NodeOutcome::LoopItems(u32)` carries a count and cannot bind an iteration to a framing, so a
//! loop would repeat one framing three times and fake divergence. `blog.framings_plan` returns a
//! terminal `NEEDS-SPLIT` when a commission asks for more than [`FRAMING_CAP`]; it never drops a
//! requested framing silently.
//!
//! The two structural rules the prose used to state are deterministic here:
//! * a selected core's `transfer` beat must name a boundary (`boundary` present and in the beat),
//!   else [`check_merge_plan`] disqualifies it `boundary_missing`;
//! * a selected core's `frontier` beat must state a falsifier for the claim, else it is
//!   disqualified `falsifier_missing`.
//!   If no selected core qualifies, the verdict is `no_qualifying_core` and no draft is produced.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::definition::{
    AGENT_ACTION, Definition, Edge, EdgeWhen, Node, NodeKindTag, Predicate, SCHEMA_VERSION,
};

/// The published workflow key.
pub const WORKFLOW_KEY: &str = "blog.divergent_authoring";
/// The v1 framing ceiling. Lifts only with B08's `foreach`.
pub const FRAMING_CAP: u32 = 3;
/// The beats a framing writer may write (1, 3, 4, 6).
pub const CORE_BEATS: [&str; 4] = ["claim", "transfer", "mechanism", "frontier"];
/// The seven beats of the argument shape, in order.
pub const DRAFT_BEATS: [&str; 7] = [
    "claim",
    "classical",
    "transfer",
    "mechanism",
    "evidence",
    "frontier",
    "action",
];
/// The five judge rubric axes.
pub const RUBRIC_AXES: [&str; 5] = [
    "falsifiable_claim",
    "named_boundary",
    "evidence_coverage",
    "audience_fit",
    "retrieval_headings",
];
/// The questions block bounds.
pub const MIN_QUESTIONS: usize = 3;
/// The questions block bounds.
pub const MAX_QUESTIONS: usize = 5;
/// One answer's word cap.
pub const MAX_ANSWER_WORDS: usize = 60;
/// The prompt refusal code (mirrors `crates/domain/src/prompt.rs`).
pub const PROMPT_OVER_BUDGET: &str = "prompt_over_budget";

/// The narrow authoring profile (writers): 8 turns, 20 tool calls, 300 s.
pub const NARROW: AgentProfile = AgentProfile {
    max_turns: 8,
    max_tool_calls: 20,
    timeout_ms: 300_000,
};
/// The wide authoring profile (judge, synthesiser): 20 turns, 50 tool calls, 1200 s.
pub const WIDE: AgentProfile = AgentProfile {
    max_turns: 20,
    max_tool_calls: 50,
    timeout_ms: 1_200_000,
};

/// The three fixed framings (slot, framing id, what the writer argues from).
pub const FRAMINGS: [(&str, &str, &str); 3] = [
    (
        "A",
        "constraint-first",
        "Argue from the governing constraint: the process holds the controls, the resource bound, the licence boundary.",
    ),
    (
        "B",
        "practitioner-lesson",
        "Argue from a dated defect or measurement, generalised to a class of error and the rule that prevents the class.",
    ),
    (
        "C",
        "measured-mechanism",
        "Argue from a mechanism in code plus the measurement that shows it working.",
    ),
];

/// The writer's system instruction.
pub const WRITER_SYSTEM: &str = "You are a blog argument writer. Write only the argumentative core: the claim, the transfer (naming explicitly what does not transfer), the mechanism, and the frontier (naming the observation that would prove the claim wrong). Do not write the classical, evidence or action beats, and do not write a questions block. Use only the dossier slices you are given.";
/// The judge's system instruction (a fresh run; it sees only the cores and the rubric).
pub const JUDGE_SYSTEM: &str = "You are a fresh argument judge. You see three argument cores and the rubric, and no writer conversation. Rank the cores, score each rubric axis, record disqualifications, and assign every beat one through seven to a slot or a dossier slice.";
/// The synthesiser's system instruction.
pub const SYNTHESISER_SYSTEM: &str = "You are a blog synthesiser. From the merge plan, the winning core and the remaining slices, write one article with the seven beats in fixed order, then a questions section of three to five Q&A pairs, each answer at most sixty words. The claim beat is the manifest claim verbatim.";

/// One agent's cap profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentProfile {
    /// Turns allowed.
    pub max_turns: u8,
    /// Tool calls allowed.
    pub max_tool_calls: u8,
    /// Wall clock, milliseconds.
    pub timeout_ms: i64,
}

/// One authoring agent: the name, its profile and its system instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentDefinition {
    /// The agent name (`blog-argument-writer`, …).
    pub name: &'static str,
    /// Its cap profile.
    pub profile: AgentProfile,
    /// Its system instruction.
    pub system: &'static str,
}

/// The three agents B05 owns.
pub fn agents() -> [AgentDefinition; 3] {
    [
        AgentDefinition {
            name: "blog-argument-writer",
            profile: NARROW,
            system: WRITER_SYSTEM,
        },
        AgentDefinition {
            name: "blog-argument-judge",
            profile: WIDE,
            system: JUDGE_SYSTEM,
        },
        AgentDefinition {
            name: "blog-synthesiser",
            profile: WIDE,
            system: SYNTHESISER_SYSTEM,
        },
    ]
}

// ── framings plan (tool `blog.framings_plan`) ───────────────────────────────────────────────

/// The commission B05 authors from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Commission {
    /// `origins`, `progress`, `research` or `development`.
    pub series: String,
    /// The audience the piece serves.
    pub audience: String,
    /// The word target.
    pub word_target: u32,
    /// Framings requested; v1 always pays three (the open-question default).
    #[serde(default = "default_framings")]
    pub requested_framings: u32,
}

fn default_framings() -> u32 {
    FRAMING_CAP
}

/// The framings tool input.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FramingsPlanIn {
    /// The commission (series, audience, word target, requested count).
    pub commission: Commission,
    /// The approved outline.
    pub outline: String,
    /// The dossier slice id per beat.
    pub beat_slices: BTreeMap<String, String>,
}

/// One fixed framing seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FramingSlot {
    /// `A`, `B` or `C`.
    pub slot: String,
    /// `constraint-first`, `practitioner-lesson` or `measured-mechanism`.
    pub framing: String,
    /// What the writer argues from.
    pub guidance: String,
}

/// The resolved plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FramingsPlan {
    /// The three fixed slots.
    pub slots: Vec<FramingSlot>,
    /// The beat-to-slice map. The four core beats are mandatory; `classical`/`evidence`/`action`
    /// are carried for the synthesiser when supplied.
    pub beat_slices: BTreeMap<String, String>,
}

/// The framings tool result: a plan, a split request, or a missing slice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FramingsPlanResult {
    /// The plan to run.
    Plan { plan: FramingsPlan },
    /// A fourth framing was requested; no agent starts.
    NeedsSplit { requested: u32, cap: u32 },
    /// A core beat has no slice row.
    MissingSlice { beat: String },
}

impl FramingsPlanResult {
    /// `true` iff a plan was produced.
    pub fn is_plan(&self) -> bool {
        matches!(self, Self::Plan { .. })
    }
    /// `true` iff the result is the terminal split request.
    pub fn is_needs_split(&self) -> bool {
        matches!(self, Self::NeedsSplit { .. })
    }
}

/// Resolve the three fixed framings and the beat-to-slice map.
pub fn framings_plan(input: &FramingsPlanIn) -> FramingsPlanResult {
    if input.commission.requested_framings > FRAMING_CAP {
        return FramingsPlanResult::NeedsSplit {
            requested: input.commission.requested_framings,
            cap: FRAMING_CAP,
        };
    }
    let mut beat_slices = BTreeMap::new();
    for (beat, slice) in &input.beat_slices {
        if !slice.trim().is_empty() {
            beat_slices.insert(beat.clone(), slice.clone());
        }
    }
    for beat in CORE_BEATS {
        if !beat_slices.contains_key(beat) {
            return FramingsPlanResult::MissingSlice {
                beat: beat.to_owned(),
            };
        }
    }
    FramingsPlanResult::Plan {
        plan: FramingsPlan {
            slots: FRAMINGS
                .iter()
                .map(|(slot, framing, guidance)| FramingSlot {
                    slot: (*slot).to_owned(),
                    framing: (*framing).to_owned(),
                    guidance: (*guidance).to_owned(),
                })
                .collect(),
            beat_slices,
        },
    }
}

// ── argument core (`blog.argument_core`) ────────────────────────────────────────────────────

/// One core section.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CoreSection {
    /// The beat id.
    pub id: String,
    /// The written text.
    pub text: String,
}

/// One framing's argumentative core: only claim, transfer, mechanism and frontier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ArgumentCore {
    /// The slot that wrote it (`A`/`B`/`C`).
    pub slot: String,
    /// The framing id.
    pub framing: String,
    /// The four sections.
    pub sections: Vec<CoreSection>,
    /// The clause naming what does not transfer (must appear in `transfer`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary: Option<String>,
    /// The observation that would prove the claim wrong (must appear in `frontier`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub falsifier: Option<String>,
}

impl ArgumentCore {
    /// The section ids, in order.
    pub fn section_ids(&self) -> Vec<String> {
        self.sections
            .iter()
            .map(|section| section.id.clone())
            .collect()
    }
    /// `true` iff the core carries exactly the four core beats, in order.
    pub fn is_core_only(&self) -> bool {
        self.section_ids() == CORE_BEATS.map(str::to_owned)
    }
    fn section(&self, id: &str) -> Option<&CoreSection> {
        self.sections.iter().find(|section| section.id == id)
    }
}

// ── judgement (`blog.judgement`) ────────────────────────────────────────────────────────────

/// One score per rubric axis (`0..=10`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AxisScores {
    /// Falsifiable claim.
    pub falsifiable_claim: u8,
    /// Named boundary.
    pub named_boundary: u8,
    /// Evidence coverage.
    pub evidence_coverage: u8,
    /// Audience fit.
    pub audience_fit: u8,
    /// Retrieval-friendly headings.
    pub retrieval_headings: u8,
}

/// One disqualification the judge recorded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Disqualification {
    /// The slot.
    pub slot: String,
    /// `boundary_missing` or `falsifier_missing`.
    pub reason: String,
}

/// Where one beat comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BeatSource {
    /// From a framing slot's core.
    Slot { slot: String },
    /// From a dossier slice.
    Slice { document_id: String },
}

/// One beat's assignment in the merge plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BeatAssignment {
    /// The beat id.
    pub beat: String,
    /// Where it comes from.
    pub source: BeatSource,
}

/// The judge's verdict document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Judgement {
    /// The ranking of A/B/C.
    pub ranking: Vec<String>,
    /// One five-axis score per slot.
    pub scores: BTreeMap<String, AxisScores>,
    /// The judge's disqualifications.
    pub disqualifications: Vec<Disqualification>,
    /// Every beat 1..=7 assigned to a slot or a slice.
    pub merge_plan: Vec<BeatAssignment>,
    /// Notes reconciling the three cores.
    pub reconciliation_notes: String,
}

impl Judgement {
    /// Every scored slot carries the five rubric axes (the [`AxisScores`] struct is exactly five).
    pub fn has_five_axis_scores(&self) -> bool {
        !self.scores.is_empty()
    }
    /// Every beat 1..=7 appears exactly once.
    pub fn assigns_every_beat(&self) -> bool {
        for beat in DRAFT_BEATS {
            if self
                .merge_plan
                .iter()
                .filter(|row| row.beat == beat)
                .count()
                != 1
            {
                return false;
            }
        }
        self.merge_plan.len() == DRAFT_BEATS.len()
    }
}

// ── merge guard (tool `blog.check_merge_plan`) ──────────────────────────────────────────────

/// The merge guard's verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MergeVerdict {
    /// At least one selected core qualifies and every beat is assigned.
    Pass,
    /// No selected core qualifies.
    NoQualifyingCore,
    /// A beat is unassigned.
    BeatUnassigned,
}

/// The merge guard result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MergeGuardResult {
    /// `true` iff the verdict is [`MergeVerdict::Pass`].
    pub ok: bool,
    /// The verdict.
    pub verdict: MergeVerdict,
    /// The distinct disqualification reasons (`boundary_missing`, `falsifier_missing`).
    pub reasons: Vec<String>,
    /// Every selected core the guard disqualified.
    pub disqualifications: Vec<Disqualification>,
    /// The selected slots that qualify.
    pub qualifying_slots: Vec<String>,
    /// The beats left unassigned.
    pub beat_unassigned: Vec<String>,
}

/// Check the merge plan: every beat assigned, every selected core bounded and falsifiable.
pub fn check_merge_plan(judgement: &Judgement, cores: &[ArgumentCore]) -> MergeGuardResult {
    let beat_unassigned: Vec<String> = DRAFT_BEATS
        .iter()
        .filter(|beat| !judgement.merge_plan.iter().any(|row| &row.beat == *beat))
        .map(|beat| (*beat).to_owned())
        .collect();

    let selected: Vec<&str> = judgement
        .merge_plan
        .iter()
        .filter_map(|row| match &row.source {
            BeatSource::Slot { slot } => Some(slot.as_str()),
            BeatSource::Slice { .. } => None,
        })
        .collect();

    let mut disqualifications = Vec::new();
    let mut qualifying_slots = Vec::new();
    for slot in &selected {
        let Some(core) = cores.iter().find(|core| core.slot == *slot) else {
            disqualifications.push(Disqualification {
                slot: (*slot).to_owned(),
                reason: "core_missing".to_owned(),
            });
            continue;
        };
        if !names_boundary(core) {
            disqualifications.push(Disqualification {
                slot: (*slot).to_owned(),
                reason: "boundary_missing".to_owned(),
            });
            continue;
        }
        if !states_falsifier(core) {
            disqualifications.push(Disqualification {
                slot: (*slot).to_owned(),
                reason: "falsifier_missing".to_owned(),
            });
            continue;
        }
        qualifying_slots.push((*slot).to_owned());
    }
    let mut reasons: Vec<String> = disqualifications
        .iter()
        .map(|entry| entry.reason.clone())
        .collect();
    reasons.sort();
    reasons.dedup();

    let verdict = if !beat_unassigned.is_empty() {
        MergeVerdict::BeatUnassigned
    } else if qualifying_slots.is_empty() {
        MergeVerdict::NoQualifyingCore
    } else {
        MergeVerdict::Pass
    };
    MergeGuardResult {
        ok: verdict == MergeVerdict::Pass,
        verdict,
        reasons,
        disqualifications,
        qualifying_slots,
        beat_unassigned,
    }
}

fn section_text<'a>(core: &'a ArgumentCore, id: &str) -> &'a str {
    core.section(id)
        .map(|section| section.text.as_str())
        .unwrap_or("")
}

/// The transfer beat names what does not transfer: a non-empty `boundary` that appears in it.
fn names_boundary(core: &ArgumentCore) -> bool {
    let transfer = section_text(core, "transfer").to_lowercase();
    match &core.boundary {
        Some(boundary) if !boundary.trim().is_empty() => {
            transfer.contains(&boundary.trim().to_lowercase())
        }
        _ => false,
    }
}

/// The frontier beat states the observation that would prove the claim wrong.
fn states_falsifier(core: &ArgumentCore) -> bool {
    let frontier = section_text(core, "frontier").to_lowercase();
    match &core.falsifier {
        Some(falsifier) if !falsifier.trim().is_empty() => {
            frontier.contains(&falsifier.trim().to_lowercase())
        }
        _ => false,
    }
}

// ── shape guard (tool `blog.check_shape`) ───────────────────────────────────────────────────

/// One draft section.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DraftSection {
    /// The section id.
    pub id: String,
    /// The rendered text.
    pub text: String,
}

/// One closing Q&A pair.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct QaPair {
    /// The question.
    pub question: String,
    /// The answer.
    pub answer: String,
}

/// The one article draft.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ArticleDraft {
    /// The seven beats, in order.
    pub sections: Vec<DraftSection>,
    /// The closing questions block.
    pub questions: Vec<QaPair>,
}

/// The shape guard result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ShapeReport {
    /// The section ids the draft carries, in order.
    pub section_ids: Vec<String>,
    /// The seven ids are exactly [`DRAFT_BEATS`], in order.
    pub sections_ok: bool,
    /// How many Q&A pairs the draft closes with.
    pub questions: usize,
    /// `MIN_QUESTIONS..=MAX_QUESTIONS`.
    pub questions_ok: bool,
    /// The longest answer, in words.
    pub max_answer_words: usize,
    /// Every answer is at most [`MAX_ANSWER_WORDS`].
    pub answers_ok: bool,
    /// The claim section equals the manifest claim verbatim.
    pub claim_matches: bool,
    /// All of the above.
    pub ok: bool,
}

/// Check the article's fixed shape and the claim/manifest equality.
pub fn check_shape(draft: &ArticleDraft, manifest_claim: &str) -> ShapeReport {
    let section_ids: Vec<String> = draft
        .sections
        .iter()
        .map(|section| section.id.clone())
        .collect();
    let sections_ok = section_ids == DRAFT_BEATS.map(str::to_owned);
    let questions = draft.questions.len();
    let questions_ok = (MIN_QUESTIONS..=MAX_QUESTIONS).contains(&questions);
    let max_answer_words = draft
        .questions
        .iter()
        .map(|pair| pair.answer.split_whitespace().count())
        .max()
        .unwrap_or(0);
    let answers_ok = max_answer_words <= MAX_ANSWER_WORDS;
    let claim_matches = draft
        .sections
        .first()
        .map(|section| section.id == "claim" && section.text.trim() == manifest_claim.trim())
        .unwrap_or(false);
    ShapeReport {
        section_ids,
        sections_ok,
        questions,
        questions_ok,
        max_answer_words,
        answers_ok,
        claim_matches,
        ok: sections_ok && questions_ok && answers_ok && claim_matches,
    }
}

impl ShapeReport {
    /// All four checks hold.
    pub fn passes(&self) -> bool {
        self.ok
    }
}

// ── writer context (B05.7) ──────────────────────────────────────────────────────────────────

/// One dossier slice a writer may see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WriterSlice {
    /// The slice document id (from B04's `blog.dossier_slice`).
    pub document_id: String,
    /// The slice text.
    pub text: String,
}

/// A refused prompt: the measured size and the budget it exceeded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PromptRefusal {
    /// Always [`PROMPT_OVER_BUDGET`].
    pub code: String,
    /// The rendered size, in characters.
    pub measured: usize,
    /// The budget.
    pub limit: usize,
}

/// Render a writer's prompt from the outline and exactly the four core-beat slices.
///
/// Slices for `classical`, `evidence` or `action` are ignored: a writer writes only 1/3/4/6. The
/// whole dossier is never referenced. An over-budget prompt is refused, never truncated.
pub fn render_writer_prompt(
    outline: &str,
    slices: &BTreeMap<String, WriterSlice>,
    budget_chars: usize,
) -> Result<String, PromptRefusal> {
    let mut prompt = String::new();
    prompt.push_str("## Outline\n");
    prompt.push_str(outline.trim_end());
    prompt.push('\n');
    for beat in CORE_BEATS {
        let Some(slice) = slices.get(beat) else {
            continue;
        };
        prompt.push_str(&format!(
            "\n## {beat} (slice {})\n{}\n",
            slice.document_id,
            slice.text.trim_end()
        ));
    }
    let measured = prompt.chars().count();
    if measured > budget_chars {
        return Err(PromptRefusal {
            code: PROMPT_OVER_BUDGET.to_owned(),
            measured,
            limit: budget_chars,
        });
    }
    Ok(prompt)
}

/// Render the fresh judge's prompt: the three cores and the rubric, no writer conversation.
pub fn render_judge_prompt(cores: &[ArgumentCore], rubric: &str) -> String {
    let mut prompt = String::new();
    prompt.push_str("## Rubric axes\n");
    prompt.push_str(rubric.trim_end());
    prompt.push('\n');
    for axis in RUBRIC_AXES {
        prompt.push_str(&format!("- {axis}\n"));
    }
    for core in cores {
        prompt.push_str(&format!("\n## Core {} ({})\n", core.slot, core.framing));
        for section in &core.sections {
            prompt.push_str(&format!("### {}\n{}\n", section.id, section.text));
        }
    }
    prompt
}

// ── the workflow document ──────────────────────────────────────────────────────────────────

/// The core writers' user prompts. Each carries its slot's own guidance, so the three prompts
/// differ in substance, not just in the slot label.
pub const WRITER_USER_A: &str = "Framing A (constraint-first). Argue from the governing constraint: the process holds the controls, the resource bound, the licence boundary. Slice ids: claim {{steps.1.output.plan.beat_slices.claim}}, transfer {{steps.1.output.plan.beat_slices.transfer}}, mechanism {{steps.1.output.plan.beat_slices.mechanism}}, frontier {{steps.1.output.plan.beat_slices.frontier}}. Write the argumentative core.";
/// See [`WRITER_USER_A`]; slot B argues from a dated defect.
pub const WRITER_USER_B: &str = "Framing B (practitioner-lesson). Argue from a dated defect or measurement, generalised to a class of error and the rule that prevents the class. Slice ids: claim {{steps.1.output.plan.beat_slices.claim}}, transfer {{steps.1.output.plan.beat_slices.transfer}}, mechanism {{steps.1.output.plan.beat_slices.mechanism}}, frontier {{steps.1.output.plan.beat_slices.frontier}}. Write the argumentative core.";
/// See [`WRITER_USER_A`]; slot C argues from a measured mechanism.
pub const WRITER_USER_C: &str = "Framing C (measured-mechanism). Argue from a mechanism in code plus the measurement that shows it working. Slice ids: claim {{steps.1.output.plan.beat_slices.claim}}, transfer {{steps.1.output.plan.beat_slices.transfer}}, mechanism {{steps.1.output.plan.beat_slices.mechanism}}, frontier {{steps.1.output.plan.beat_slices.frontier}}. Write the argumentative core.";

/// The `blog.divergent_authoring` workflow.
///
/// The guards are real engine `condition` nodes, not unconditional edges: `framings.ok` continues
/// only when the plan's `kind` is `plan`, and `merge.ok` continues only when the merge guard
/// returned `ok: true`. Each false branch routes to the `shape.guard` join, which also waits on
/// `synthesise`; a false guard leaves the synthesiser Pending, so the join is never ready and the
/// run ends with no writer/judge/synthesiser child and no draft.
pub fn divergent_authoring_definition() -> Definition {
    let node_timeout =
        |profile: AgentProfile| profile.timeout_ms.min(crate::definition::MAX_TIMEOUT_MS);
    let agent_input = |profile: AgentProfile, system: &str, user: &str| {
        json!({
            "model": "local-llm",
            "max_turns": profile.max_turns,
            "max_tool_calls": profile.max_tool_calls,
            "timeout_ms": profile.timeout_ms,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user}
            ]
        })
    };

    let nodes = vec![
        action_node(
            "framings",
            "blog.framings_plan",
            json!({
                "commission": "{{run.inputs.commission}}",
                "outline": "{{run.inputs.outline}}",
                "beat_slices": "{{run.inputs.beat_slices}}"
            }),
        ),
        condition_node("framings.ok", "{{steps.1.output.kind}}", json!("plan")),
        agent_node(
            "core.a",
            agent_input(NARROW, WRITER_SYSTEM, WRITER_USER_A),
            node_timeout(NARROW),
        ),
        agent_node(
            "core.b",
            agent_input(NARROW, WRITER_SYSTEM, WRITER_USER_B),
            node_timeout(NARROW),
        ),
        agent_node(
            "core.c",
            agent_input(NARROW, WRITER_SYSTEM, WRITER_USER_C),
            node_timeout(NARROW),
        ),
        agent_node(
            "judge",
            agent_input(
                WIDE,
                JUDGE_SYSTEM,
                "Cores A/B/C: {{steps.3.output.output}} | {{steps.4.output.output}} | {{steps.5.output.output}}. Rank them, score the five axes, and assign every beat one to seven.",
            ),
            node_timeout(WIDE),
        ),
        action_node(
            "merge.guard",
            "blog.check_merge_plan",
            json!({
                "judgement": "{{steps.6.output.output}}",
                "cores": ["{{steps.3.output.output}}", "{{steps.4.output.output}}", "{{steps.5.output.output}}"]
            }),
        ),
        condition_node("merge.ok", "{{steps.7.output.ok}}", json!(true)),
        agent_node(
            "synthesise",
            agent_input(
                WIDE,
                SYNTHESISER_SYSTEM,
                "Merge plan: {{steps.6.output.output}}. Selected cores: {{steps.3.output.output}} | {{steps.4.output.output}} | {{steps.5.output.output}}. Slices: classical {{steps.1.output.plan.beat_slices.classical}}, evidence {{steps.1.output.plan.beat_slices.evidence}}, action {{steps.1.output.plan.beat_slices.action}}. Write the one article.",
            ),
            node_timeout(WIDE),
        ),
        action_node(
            "shape.guard",
            "blog.check_shape",
            json!({
                "draft": "{{steps.9.output.output}}",
                "manifest_claim": "{{run.inputs.claim}}"
            }),
        ),
        action_node(
            "render",
            "blog.render",
            json!({
                "contract": "{{run.inputs.contract}}",
                "draft": "{{steps.9.output.output}}"
            }),
        ),
    ];

    let edges = vec![
        edge("framings", "framings.ok"),
        branch("framings.ok", "core.a", EdgeWhen::True),
        branch("framings.ok", "shape.guard", EdgeWhen::False),
        edge("core.a", "core.b"),
        edge("core.b", "core.c"),
        edge("core.c", "judge"),
        edge("judge", "merge.guard"),
        edge("merge.guard", "merge.ok"),
        branch("merge.ok", "synthesise", EdgeWhen::True),
        branch("merge.ok", "shape.guard", EdgeWhen::False),
        edge("synthesise", "render"),
        edge("render", "shape.guard"),
    ];

    Definition {
        schema: SCHEMA_VERSION,
        nodes,
        edges,
    }
}

/// The three core nodes (A, B, C) the workflow declares, in order.
pub fn core_node_ids(definition: &Definition) -> Vec<String> {
    definition
        .nodes
        .iter()
        .filter(|node| node.id.starts_with("core."))
        .map(|node| node.id.clone())
        .collect()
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

fn agent_node(id: &str, input: serde_json::Value, timeout_ms: i64) -> Node {
    let mut node = action_node(id, AGENT_ACTION, input);
    node.timeout_ms = Some(timeout_ms);
    node
}

/// A real engine guard: a `condition` node whose predicate gates the next node.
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
