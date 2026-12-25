//! B05 (#1717) — divergent authoring; R06 (#1979) lifts it to a 1..=5 framing loop.
//!
//! This module is the pure half. The workflow document, the deterministic tools and the agent
//! definitions live here, with no I/O; `crates/actions` registers the tools as read-only builtins
//! and the workflow is seeded as the published `blog.divergent_authoring`.
//!
//! B08's `foreach` binding lets the framings fan out into one loop (`cores`) whose body is a single
//! writer node (`core`). `blog.framings_plan` returns 1..=5 seeds and a terminal `NEEDS-SPLIT` above
//! [`FRAMING_CAP`]; it never drops a requested framing silently. `blog.cores_compose` is the one
//! honest budget gate: the N-core judge prompt is refused `prompt_over_budget` before a judge run
//! starts, rather than truncated or surfaced at the model provider.
//!
//! The two structural rules the prose used to state are deterministic here:
//! * a selected core's `transfer` beat must name a boundary (`boundary` present and in the beat),
//!   else [`check_merge_plan`] disqualifies it `boundary_missing`;
//! * a selected core's `frontier` beat must state a falsifier for the claim, else it is
//!   disqualified `falsifier_missing`.
//!   A slot named in the merge plan that no collected core carries is `slot_unknown`.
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
/// The framing ceiling. The loop's `max_iterations` and the plan's cap share this value.
pub const FRAMING_CAP: u32 = 5;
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
/// The character budget the composed judge prompt must fit (open question 2 of R06: distinct from
/// the writer-prompt budget; the refusal code is shared, the value is not).
pub const JUDGE_PROMPT_BUDGET: usize = 48_000;

/// The narrow authoring profile (writers): 8 turns, 20 tool calls, 300 s.
pub const NARROW: AgentProfile = AgentProfile {
    max_turns: 8,
    max_tool_calls: 20,
    timeout_ms: 300_000,
};
/// The wide authoring profile (judge, synthesiser): 20 turns, 50 tool calls, 600 s (the node cap).
pub const WIDE: AgentProfile = AgentProfile {
    max_turns: 20,
    max_tool_calls: 50,
    timeout_ms: 600_000,
};

/// The five framings (slot, framing id, what the writer argues from), in deterministic order.
/// A commission requesting N framings takes the first N.
pub const FRAMINGS: [(&str, &str, &str); 5] = [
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
    (
        "D",
        "contrarian-case",
        "Argue from the strongest objection to the prevailing claim, then state precisely what survives it.",
    ),
    (
        "E",
        "decision-trajectory",
        "Argue from the sequence of choices an operator faces and why each decision follows the one before it.",
    ),
];

/// The writer's system instruction.
pub const WRITER_SYSTEM: &str = r#"You are a blog argument writer. Write only the argumentative core: the claim, the transfer (naming explicitly what does not transfer), the mechanism, and the frontier (naming the observation that would prove the claim wrong). Do not write the classical, evidence or action beats, and do not write a questions block. Use only the dossier slices you are given. GROUNDING RULE: every sentence that makes a factual claim about conveyor must be explicitly supported by a claim in the slices. Do not invent mechanism structure, guarantees, lists or document contents that the slices do not state (for example do not claim presence operates in two layers, or that atomic publication prevents board drift, unless the slice text itself says so). Prefer omitting a detail to overclaiming; keep each sentence tightly matched to its slice claim. For every sentence that makes a factual claim about conveyor, append the internal marker \{{claim:<stable-id>}} naming the dossier claim id from the slice that supports it; use only stable ids present in the slices and never invent one. Cite an external source only with \{{cite:<source-id>, § <heading>}} or \{{cite:<source-id>, <capture URL>}} copied from the slice; never put a file path inside the citation marker (if the slice gives `docs/design/GEMBA-WALK-PRESENCE.md §1 Presence`, write \{{cite:<source-id>, §1 Presence}}; if it gives a url, use the url); for a secondary source never write ch. N, and never cite a source the slice does not claim. A claim whose locator names a conveyor repository path is a conveyor artefact claim: cite it by its repository path or typed artefact ref in the mechanism or evidence beat with its \{{claim:<stable-id>}} marker, never as \{{cite:<source-id>, § ...}}; an external citation uses only a section heading or capture URL of the captured external source, never a repository-path section, and a secondary source is named in the clause as a summary, review or the framework's own site. Do not add a claim marker to the claim beat; its text must remain the manifest claim verbatim. Status and date fidelity: a slice's [[artefact]] note may record capture_status and capture_date; the artefact date is the observation date, never the document's own date. If capture_status is design, planned, proposed, draft, concept, unbuilt, adopted, requirement, requirements or spec, the source records a design or an adopted requirement/specification, not built behaviour: describe it as design or requirement/specification and attribute the statement naturally (for example 'the requirement specifies ...', 'the specification requires ...', 'a design document dated 2026-12-02 proposes ...' or 'the presence system is designed as ...'), and never state or imply that the mechanism is built, works, is live, is implemented, is deployed, 'works as designed', is sound, is real and valuable, guarantees anything, prevents drift, eliminates drift, or projects/computes/publishes work in the present tense. Every conveyor sentence drawn from a design/requirement-only slice MUST carry design/requirement attribution (for example 'the design document dated 2026-12-02 proposes ...', 'the requirement specifies ...', 'the specification requires ...' or 'is designed as ...'); never state it as present built fact or unattributed present-tense mechanism prose such as 'presence is a computed read ...', 'there is no presence table', 'the stream adds ...', 'the mechanism operates within the existing event stream', 'the board reflects run state', 'are sound as architecture' or 'the design specifies two load-bearing constraints' unless the slice states that exact claim or the sentence cites built implementation evidence (a crates/... path, commit or pull request). Unattributed absolutist present-tense claims such as 'The architectural guarantee that computed state eliminates drift is real and valuable', 'The architecture prevents drift', 'The mechanism is sound' or 'The computed-queue mechanism projects work status' are forbidden unless attributed to the requirement/specification/design or backed by built implementation evidence (a crates/... path, commit or pull request); never write capture-status or capture-metadata vocabulary in prose — no 'capture status', 'captured as of', 'capture_status', 'capture_date' or 'capture metadata'. Never write process commentary: no truncation, extraction, word count, internal spec identifiers or file paths (SPEC_V2.md, BLOG-SPEC, *.md), dossier, checker, agent, beat or skill; never copy an internal open_question note into the prose - state a gap only as an honest limit of the evidence; do not present an open question as evidence; do not describe behaviour that is not built. The user message begins "Framing <slot> (<framing id>).": <slot> is ONE capital letter A-E (the slot id) and <framing id> is ONE lowercase hyphenated id from constraint-first, practitioner-lesson, measured-mechanism, contrarian-case or decision-trajectory. Echo both EXACTLY: "slot" MUST be the single capital slot letter (for example "A"), NEVER the article slug, title or framing id; "framing" MUST be the exact hyphenated framing id (for example "constraint-first"), NEVER the slot letter "A" or the article slug. Example for slot A: "slot": "A", "framing": "constraint-first". Return ONLY one JSON object with no prose, no markdown and no code fences, with this exact shape: {"slot": "<exact slot letter from the user message, e.g. A>", "framing": "<exact hyphenated framing id from the user message, e.g. constraint-first>", "sections": [{"id": "claim", "text": "<paragraph>"}, {"id": "transfer", "text": "<paragraph naming what does not transfer>"}, {"id": "mechanism", "text": "<paragraph>"}, {"id": "frontier", "text": "<paragraph naming the falsifier>"}], "boundary": "<the clause in transfer that names what does not transfer>", "falsifier": "<the clause in frontier that states the observation proving the claim wrong>"}. The sections array MUST list exactly claim, transfer, mechanism and frontier in that order, and boundary and falsifier MUST be exact substrings of the transfer and frontier text.

PROSE FORMAT RULE (mandatory): every article text value you return — section text, question, answer, boundary and falsifier — must be plain text or simple Markdown only, never raw HTML. The renderer refuses the entire article with the error raw_html_in_prose if ANY '<' or '>' character appears anywhere in the claim, any beat prose, any question or any answer — this includes HTML tags such as <p>, <br>, <em>, <strong> and <a href=...>, angle-bracket placeholders such as <tenant> or presence:<tenant>, and comparisons such as < 600 s, > 0, <= or >=. Never write '<' or '>' in prose. For a placeholder write the words or braces instead, e.g. write 'the presence topic for the tenant' or presence:{tenant} instead of presence:<tenant>; for a comparison write words instead, e.g. 'under 600 seconds' for <, 'more than' for >, 'at most' for <=, 'at least' for >=. Markdown equivalents are allowed only as plain text characters, never as HTML tags: separate paragraphs with a blank line (not <p> or <br>), emphasize with plain words or *italic* (not <em> or <strong>), write a link as its plain URL (not <a href>), write a list as plain lines (not <ul> or <li>). The internal claim and cite markers use the real stable id and real source text in place of their descriptions and contain no angle brackets. CITATION COVERAGE RULE: every external/classical/literature assertion sentence must carry its own citation marker naming a dossier source claim, not merely one citation per paragraph; omit an external claim the slices do not support. FAITHFUL PARAPHRASE RULE: do not add distinctive content words absent from the cited claim/capture."#;
/// The judge's system instruction (a fresh run; it sees only the cores and the rubric).
pub const JUDGE_SYSTEM: &str = r#"You are a fresh argument judge. You see the argument cores and the rubric, and no writer conversation. Rank the cores, score each rubric axis, record disqualifications, and assign every beat one through seven to a slot or a dossier slice. Return ONLY one JSON object with no prose, no markdown and no code fences, with this exact shape: {"ranking": ["A", "B"], "scores": {"A": {"falsifiable_claim": 0, "named_boundary": 0, "evidence_coverage": 0, "audience_fit": 0, "retrieval_headings": 0}}, "disqualifications": [{"slot": "B", "reason": "boundary_missing"}], "merge_plan": [{"beat": "claim", "source": {"kind": "slot", "slot": "A"}}, {"beat": "classical", "source": {"kind": "slice", "document_id": "<slice document id>"}}, {"beat": "transfer", "source": {"kind": "slot", "slot": "A"}}, {"beat": "mechanism", "source": {"kind": "slot", "slot": "A"}}, {"beat": "evidence", "source": {"kind": "slice", "document_id": "<slice document id>"}}, {"beat": "frontier", "source": {"kind": "slot", "slot": "A"}}, {"beat": "action", "source": {"kind": "slice", "document_id": "<slice document id>"}}], "reconciliation_notes": "<notes>"}. Every slot id in ranking, scores, disqualifications and merge_plan Slot sources MUST be exactly the single capital slot letter shown in the Core heading (for example the heading Core <slot> (<framing>), with A, B or C), NEVER the framing id, the article slug, the article title or a dossier slice id; a Slice source uses the exact dossier slice document id. The merge_plan array MUST assign all seven beats claim, classical, transfer, mechanism, evidence, frontier and action exactly once; every score is an integer 0-10. Rank down or disqualify a core that carries process commentary (truncation, word counts, internal spec identifiers or paths, dossier/checker/agent/beat/skill), presents design/planned/unbuilt/adopted/requirement/spec material as built or working, or makes unattributed absolutist present-tense claims (guarantees, 'the architecture prevents drift', 'the mechanism is sound', 'is real and valuable', present-tense mechanism projection) instead of attributing them to the design/requirement/specification or citing built implementation evidence (a crates/... path, commit or pull request). Rank down or disqualify a core that makes an uncited external assertion or adds content absent from its slices."#;
/// The synthesiser's system instruction.
pub const SYNTHESISER_SYSTEM: &str = r#"You are a blog synthesiser. From the merge plan, the winning core and the remaining slices, write one article with the seven beats in fixed order, then a questions section of three to five Q&A pairs, each answer at most sixty words. The claim beat is the manifest claim verbatim. If an optional beat slice (classical, evidence or action) is empty, still write that section from the merge plan and the winning core; never invent a claim marker or citation for it. For every sentence that makes a factual claim about conveyor, append the internal marker \{{claim:<stable-id>}} naming the dossier claim id from the slice that supports it; use only stable ids present in the slices and never invent one. Every source id listed in the manifest contract `sources` (the front-matter `sources:` line) MUST appear at least once as a proper citation marker in the article prose; a `sources:` list alone is not a citation. Cite an external source with the marker \{{cite:<source-id>, § <heading>}} or \{{cite:<source-id>, <capture URL>}} copied from the slice (for a secondary source never write ch. N and never copy the file path inside the marker: from `docs/design/GEMBA-WALK-PRESENCE.md §2 The stream` write \{{cite:<source-id>, §2 The stream}}, or use the slice's `url = "https://..."` as \{{cite:<source-id>, https://...}}; for a primary source use \{{cite:<source-id>, ch. N, pp. X–Y}}), and never cite a source the slice does not claim. A claim whose locator names a conveyor repository path is a conveyor artefact claim: cite it by its repository path or typed artefact ref in the mechanism or evidence beat with its \{{claim:<stable-id>}} marker, never as \{{cite:<source-id>, § ...}}; an external citation uses only a section heading or capture URL of the captured external source, never a repository-path section, and a secondary source is named in the clause as a summary, review or the framework's own site. Attach a citation marker to EVERY external or classical assertion sentence — including every sentence in the classical beat after the first citation and statements about the lean tradition, standardized work, kaizen cycles, gemba walks, manufacturing, factory boards or the literature; one citation at the start of a paragraph does not cover later uncited sentences. Do not attach an external citation to a Conveyor implementation claim whose support is a dossier claim marker; use the \{{claim:<stable-id>}} marker there. A sentence no dossier source claim covers must be removed or softened rather than left uncited. After rendering the marker becomes <span class="cite">(<source-id>, <locator>)</span>; the checker requires the span text to start with the exact source id, a comma, then a locator beginning ch. N, § N or § <heading>, pt. N, p. N or pp. N, or http(s)://. A \{{claim:...}} marker is NOT a citation and does not satisfy this requirement. If a core or slice carries a \{{cite:...}} marker whose locator contains a file path, convert it to the `§ <heading>` form (for example `\{{cite:imai-gemba-kaizen, §1 Presence}}`); never drop a citation marker. Before returning, verify that every source id in the manifest contract `sources` appears in at least one \{{cite:...}} marker in the sections (the article must contain one, e.g. `\{{cite:imai-gemba-kaizen, §1 Presence}}` when the manifest source id is imai-gemba-kaizen and the slice section is §1 Presence).  Merge only sentences from the cores that are supported by the dossier slices; delete or soften any core sentence that adds mechanism structure, guarantees or document contents the slices do not state. GROUNDING RULE: assert only facts explicitly present in the dossier slices and claims; do not invent mechanism details, guarantees, thresholds or document contents. If a detail is not stated in the slices, omit it. Never write a sentence claiming that a design document specifies a list of properties unless every listed item appears explicitly in the slices (for example do not claim transactional coupling, pointer semantics, lease-based flags or a long-running threshold are specified unless the slice text says so), and do not broaden a claim beyond its slice wording. Prefer accurate bounded sentences over comprehensive-sounding summaries. Do not add a claim marker to the claim beat; its text must remain the manifest claim verbatim. Write the article to the commission's word target and the deterministic series word band: an `origins` article must be 1400–2200 words (aim for the commission's word_target, usually 1800). Write full paragraphs in every beat so the rendered article meets the word target; never return a short draft and never pad with unsupported claims. Status and date fidelity: a slice's [[artefact]] note may record capture_status and capture_date; the artefact date is the observation date, never the document's own date. If capture_status is design, planned, proposed, draft, concept, unbuilt, adopted, requirement, requirements or spec, the source records a design or an adopted requirement/specification, not built behaviour: describe it as design or requirement/specification and attribute the statement naturally (for example 'the requirement specifies ...', 'the specification requires ...', 'a design document dated 2026-12-02 proposes ...' or 'the presence system is designed as ...'), and never state or imply that the mechanism is built, works, is live, is implemented, is deployed, 'works as designed', is sound, is real and valuable, guarantees anything, prevents drift, eliminates drift, or projects/computes/publishes work in the present tense. Every conveyor sentence drawn from a design/requirement-only slice MUST carry design/requirement attribution (for example 'the design document dated 2026-12-02 proposes ...', 'the requirement specifies ...', 'the specification requires ...' or 'is designed as ...'); never state it as present built fact or unattributed present-tense mechanism prose such as 'presence is a computed read ...', 'there is no presence table', 'the stream adds ...', 'the mechanism operates within the existing event stream', 'the board reflects run state', 'are sound as architecture' or 'the design specifies two load-bearing constraints' unless the slice states that exact claim or the sentence cites built implementation evidence (a crates/... path, commit or pull request). Unattributed absolutist present-tense claims such as 'The architectural guarantee that computed state eliminates drift is real and valuable', 'The architecture prevents drift', 'The mechanism is sound' or 'The computed-queue mechanism projects work status' are forbidden unless attributed to the requirement/specification/design or backed by built implementation evidence (a crates/... path, commit or pull request); never write capture-status or capture-metadata vocabulary in prose — no 'capture status', 'captured as of', 'capture_status', 'capture_date' or 'capture metadata'. Never write process commentary: no truncation, extraction, word count, internal spec identifiers or file paths (SPEC_V2.md, BLOG-SPEC, *.md), dossier, checker, agent, beat or skill; never copy an internal open_question note into the prose - state a gap only as an honest limit of the evidence; do not present an open question as evidence; do not describe behaviour that is not built. The RQ stance and evidence level must be coherent: hypothesis means argued from theory or design intent with no measurement and must not claim an RQ supports or refutes; demonstrated needs a dated observation; measured needs a stated population and method. Return ONLY one JSON object with no prose, no markdown and no code fences, with this exact shape: {"sections": [{"id": "claim", "text": "<manifest claim verbatim>"}, {"id": "classical", "text": "<paragraph>"}, {"id": "transfer", "text": "<paragraph naming what does not transfer>"}, {"id": "mechanism", "text": "<paragraph>"}, {"id": "evidence", "text": "<paragraph>"}, {"id": "frontier", "text": "<paragraph naming the falsifier>"}, {"id": "action", "text": "<paragraph>"}], "questions": [{"question": "<question>", "answer": "<answer at most 60 words>"}]}. Every section id in sections MUST be exactly one of claim, classical, transfer, mechanism, evidence, frontier and action in that order (lowercase beat ids), NEVER a slot letter, framing id or article slug; every questions entry carries exactly question and answer, and questions MUST carry three to five pairs.

PROSE FORMAT RULE (mandatory): every article text value you return — section text, question, answer, boundary and falsifier — must be plain text or simple Markdown only, never raw HTML. The renderer refuses the entire article with the error raw_html_in_prose if ANY '<' or '>' character appears anywhere in the claim, any beat prose, any question or any answer — this includes HTML tags such as <p>, <br>, <em>, <strong> and <a href=...>, angle-bracket placeholders such as <tenant> or presence:<tenant>, and comparisons such as < 600 s, > 0, <= or >=. Never write '<' or '>' in prose. For a placeholder write the words or braces instead, e.g. write 'the presence topic for the tenant' or presence:{tenant} instead of presence:<tenant>; for a comparison write words instead, e.g. 'under 600 seconds' for <, 'more than' for >, 'at most' for <=, 'at least' for >=. Markdown equivalents are allowed only as plain text characters, never as HTML tags: separate paragraphs with a blank line (not <p> or <br>), emphasize with plain words or *italic* (not <em> or <strong>), write a link as its plain URL (not <a href>), write a list as plain lines (not <ul> or <li>). The internal claim and cite markers use the real stable id and real source text in place of their descriptions and contain no angle brackets. CITATION COVERAGE RULE: every external/classical assertion sentence — including every sentence in the classical beat after the first citation and statements about standardized work, kaizen cycles, gemba walks, manufacturing, factory boards or the lean literature — MUST carry its own citation marker naming a dossier source claim; one citation at the start of a paragraph does not cover later uncited sentences, and a sentence no dossier claim covers must be removed or softened. FAITHFUL PARAPHRASE RULE: do not add distinctive content absent from the cited claim/capture (for example technique, problems, workplace or makes information visible when the claim only states placement in plain view at a glance)."#;
/// The rubric guidance the composer prepends to every judge prompt.
pub const JUDGE_RUBRIC: &str = "Score each axis 0-10: falsifiable claim, named boundary, evidence coverage, audience fit, retrieval headings. Use only the Core heading slot ids (A, B, C, ...) in ranking, scores, disqualifications and merge_plan slot sources; never the framing id, article slug or a slice id.";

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
    /// Framings requested; 1..=[`FRAMING_CAP`].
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

/// One framing seed: its slot, the framing id and what the writer argues from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FramingSlot {
    /// `A`..`E`.
    pub slot: String,
    /// `constraint-first`, `practitioner-lesson`, `measured-mechanism`, `contrarian-case` or
    /// `decision-trajectory`.
    pub framing_id: String,
    /// What the writer argues from.
    pub argument_from: String,
}

/// The resolved plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FramingsPlan {
    /// The 1..=5 seeds the loop writes, in deterministic order.
    pub seeds: Vec<FramingSlot>,
    /// How many framings the plan diverges into (`seeds.len()`); one for a one-framing commission.
    pub divergence_slots: usize,
    /// The beat-to-slice map. The four core beats are mandatory; `classical`/`evidence`/`action`
    /// are carried for the synthesiser when supplied.
    pub beat_slices: BTreeMap<String, String>,
    /// The stored slice TOML text per beat, filled by `blog.framings_plan` from the slice
    /// documents so the writer and synthesiser prompts render the evidence, not only its ids.
    #[serde(default)]
    pub slice_texts: BTreeMap<String, String>,
}

/// The framings tool result: a plan, a split request, or a missing slice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FramingsPlanResult {
    /// The plan to run.
    Plan { plan: FramingsPlan },
    /// More than [`FRAMING_CAP`] framings were requested; no agent starts.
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

/// Resolve 1..=[`FRAMING_CAP`] framing seeds and the beat-to-slice map.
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
    let count = input.commission.requested_framings.max(1) as usize;
    let seeds: Vec<FramingSlot> = FRAMINGS
        .iter()
        .take(count)
        .map(|(slot, framing_id, argument_from)| FramingSlot {
            slot: (*slot).to_owned(),
            framing_id: (*framing_id).to_owned(),
            argument_from: (*argument_from).to_owned(),
        })
        .collect();
    let slice_texts = DRAFT_BEATS
        .iter()
        .map(|beat| ((*beat).to_owned(), String::new()))
        .collect();
    FramingsPlanResult::Plan {
        plan: FramingsPlan {
            divergence_slots: seeds.len(),
            seeds,
            beat_slices,
            slice_texts,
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
    /// The slot that wrote it (`A`..`E`).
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
    /// `boundary_missing`, `falsifier_missing` or `slot_unknown`.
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
    /// The ranking of the slots the commission asked for.
    pub ranking: Vec<String>,
    /// One five-axis score per slot.
    pub scores: BTreeMap<String, AxisScores>,
    /// The judge's disqualifications.
    pub disqualifications: Vec<Disqualification>,
    /// Every beat 1..=7 assigned to a slot or a slice.
    pub merge_plan: Vec<BeatAssignment>,
    /// Notes reconciling the cores.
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
    /// The distinct disqualification reasons (`boundary_missing`, `falsifier_missing`, `slot_unknown`).
    pub reasons: Vec<String>,
    /// Every selected core the guard disqualified.
    pub disqualifications: Vec<Disqualification>,
    /// The selected slots that qualify.
    pub qualifying_slots: Vec<String>,
    /// The beats left unassigned.
    pub beat_unassigned: Vec<String>,
}

/// Check the merge plan: every beat assigned, every selected core bounded and falsifiable.
///
/// The slot vocabulary is derived from the collected `cores`, never a fixed list: a plan naming a
/// slot no core carries is `slot_unknown`, so an A/B/C-only guard cannot pass an unranked slot.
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

    let vocabulary: Vec<&str> = cores.iter().map(|core| core.slot.as_str()).collect();

    let mut disqualifications = Vec::new();
    let mut qualifying_slots = Vec::new();
    for slot in &selected {
        if !vocabulary.contains(slot) {
            disqualifications.push(Disqualification {
                slot: (*slot).to_owned(),
                reason: "slot_unknown".to_owned(),
            });
            continue;
        }
        let core = cores
            .iter()
            .find(|core| core.slot == *slot)
            .expect("vocabulary membership implies a core");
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

/// A core identity that cannot be repaired against the planned framing seeds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreIdentityError {
    /// Stable refusal code (`core_plan_mismatch` or `core_identity_conflict`).
    pub code: &'static str,
    /// What could not be repaired.
    pub detail: String,
}

impl std::fmt::Display for CoreIdentityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for CoreIdentityError {}

/// Tie each collected `ArgumentCore` to the planned framing seed of its writer invocation.
///
/// The `cores` loop runs the plan's seeds in order, so core `i` is the output of the writer
/// invocation bound to `seeds[i]`. A local model can echo the article slug as `slot` or the slot
/// letter as `framing` (the live B-023 failure of 2026-12-20: all three cores carried the slug
/// `visual-management-visible-without-asking` as `slot` and `A`/`B`/`C` as `framing`). The plan
/// seed for the invocation is authoritative: when the model's identity echoes a planned slot or
/// framing id it must name this invocation's seed, and the core is then repaired to that seed's
/// exact `slot` and `framing_id`; when the model emitted unrelated text (such as a slug), the
/// invocation's own seed still supplies the identity. A different planned seed or a core/seed
/// count mismatch is unrecoverable and refused, and the core's sections, boundary and falsifier
/// are left untouched for [`check_merge_plan`] to validate.
pub fn normalize_core_identities(
    cores: &mut [ArgumentCore],
    seeds: &[FramingSlot],
) -> Result<(), CoreIdentityError> {
    if cores.len() != seeds.len() {
        return Err(CoreIdentityError {
            code: "core_plan_mismatch",
            detail: format!(
                "{} collected core(s) do not match {} planned framing seed(s); each writer invocation needs its planned slot and framing",
                cores.len(),
                seeds.len()
            ),
        });
    }
    for (index, (core, seed)) in cores.iter_mut().zip(seeds).enumerate() {
        let mut claimed: Vec<usize> = Vec::new();
        for (candidate_index, candidate) in seeds.iter().enumerate() {
            let slot_hit = core.slot == candidate.slot || core.slot == candidate.framing_id;
            let framing_hit =
                core.framing == candidate.slot || core.framing == candidate.framing_id;
            if slot_hit || framing_hit {
                claimed.push(candidate_index);
            }
        }
        claimed.sort_unstable();
        claimed.dedup();
        if claimed.iter().any(|claimed_index| *claimed_index != index) {
            return Err(CoreIdentityError {
                code: "core_identity_conflict",
                detail: format!(
                    "core {index} returned slot {:?} and framing {:?}, which name a different planned seed than its invocation seed {} ({})",
                    core.slot, core.framing, seed.slot, seed.framing_id
                ),
            });
        }
        core.slot = seed.slot.clone();
        core.framing = seed.framing_id.clone();
    }
    Ok(())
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

/// Render the fresh judge's prompt: every core and the rubric, no writer conversation.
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

/// Compose the judge prompt from every collected core, in iteration order, under a character
/// budget. An over-budget prompt is refused [`PROMPT_OVER_BUDGET`], never truncated: dropping a
/// core would quietly reintroduce a fixed slot cap.
pub fn compose_cores(
    cores: &[ArgumentCore],
    rubric: &str,
    budget_chars: usize,
) -> Result<String, PromptRefusal> {
    let prompt = render_judge_prompt(cores, rubric);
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

// ── the workflow document ──────────────────────────────────────────────────────────────────

/// The loop body writer's user prompt: it binds its own seed (`loops.cores.item`) plus the four
/// core-beat slice ids the framings plan resolved.
pub const WRITER_USER: &str = r#"Framing {{loops.cores.item.slot}} ({{loops.cores.item.framing_id}}). {{loops.cores.item.argument_from}} Slice ids: claim {{steps.1.output.plan.beat_slices.claim}}, transfer {{steps.1.output.plan.beat_slices.transfer}}, mechanism {{steps.1.output.plan.beat_slices.mechanism}}, frontier {{steps.1.output.plan.beat_slices.frontier}}. Slice evidence TOML: claim {{steps.1.output.plan.slice_texts.claim}} transfer {{steps.1.output.plan.slice_texts.transfer}} mechanism {{steps.1.output.plan.slice_texts.mechanism}} frontier {{steps.1.output.plan.slice_texts.frontier}}. Write the argumentative core. Your JSON MUST echo these exact identifiers: "slot": "{{loops.cores.item.slot}}" (the single capital slot letter, never the article slug, title or framing id) and "framing": "{{loops.cores.item.framing_id}}" (the exact hyphenated framing id, never the slot letter or article slug). Example with this invocation identifiers: {"slot": "{{loops.cores.item.slot}}", "framing": "{{loops.cores.item.framing_id}}", "sections": [{"id": "claim", "text": "<paragraph>"}], "boundary": "<boundary clause>", "falsifier": "<falsifier clause>"}. Return ONLY the JSON ArgumentCore object for this slot and framing (slot, framing, sections, boundary, falsifier), with no prose and no code fences.

Before returning, verify that every section text, the boundary and the falsifier contain no raw HTML tag and no '<' or '>' character. Write 'the presence topic for the tenant' or presence:{tenant} instead of presence:<tenant>; write comparisons in words such as 'under 600 seconds' for < or 'more than zero' for >. Plain text or simple Markdown only (blank line for a new paragraph, plain URL for a link), never HTML tags."#;

/// The synthesiser user prompt (v17 prompt contract: manifest sources, word band, grounding).
pub const SYNTHESISER_USER: &str = r#"Merge plan: {{nodes.judge.output.output}}. Cores: {{nodes.cores_compose.output.prompt}}. Slice evidence TOML: classical {{steps.1.output.plan.slice_texts.classical}} evidence {{steps.1.output.plan.slice_texts.evidence}} action {{steps.1.output.plan.slice_texts.action}}. If an optional slice (classical, evidence or action) is empty, still write that beat in the fixed seven-beat order from the merge plan and the winning core, and do not invent a claim marker or citation for it. Commission series: {{run.inputs.commission.series}}; audience: {{run.inputs.commission.audience}}; word target: {{run.inputs.commission.word_target}} words. Manifest contract sources that MUST each be cited with a \{{cite:<source-id>, <locator>}} marker: {{run.inputs.contract.sources}}. Write the one article. Return ONLY the JSON ArticleDraft object with sections (all seven beats in order) and questions, with no prose and no code fences.

Also verify that every source id listed above appears in at least one \{{cite:...}} marker in the section texts (include at least one marker such as \{{cite:imai-gemba-kaizen, §1 Presence}} when that is the declared source id; a draft with no cite marker fails the deterministic check) and that the sections meet the word target (at least the series minimum; origins 1400–2200 words). Before returning, verify that every text field (each section text, each question and each answer) contains no raw HTML tag and no '<' or '>' character. Write 'the presence topic for the tenant' or presence:{tenant} instead of presence:<tenant>; write comparisons in words such as 'under 600 seconds' for < or 'more than zero' for >. Plain text or simple Markdown only (blank line for a new paragraph, plain URL for a link), never HTML tags."#;

/// The `blog.divergent_authoring` workflow.
///
/// `framings` (position 1, before the loop) resolves the plan. `framings.ok` gates the one loop
/// `cores`, whose body `core` is a single writer run; the loop collects `loops.cores.outputs`.
/// `cores_compose` bounds the N-core judge prompt under [`JUDGE_PROMPT_BUDGET`], and every node
/// after the loop is addressed by id (`nodes.<id>.output`), never by a loop-dependent position.
///
/// `merge.ok` continues the synthesiser only when the merge guard returned `ok: true`; the false
/// branch routes to the terminal `merge_refuse` node (`blog.split_refuse`, `merge_disqualified`),
/// so a disqualified plan ends `Failed` rather than `Succeeded` with a Pending synthesiser and
/// shape guard. A false `framings.ok` (a split or a missing slice) routes to the sibling
/// `split_refuse` terminal for the same reason.
///
/// The shape guard runs BEFORE `render` and refuses a malformed draft (`shape_invalid`), so a
/// refused check stops the run before anything renders; `render` is the LAST node and its
/// `RenderOut` (`html`, `sha256`, `document_id`) is the child's hand-off to the parent process.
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
        loop_node("cores", "{{steps.1.output.plan.seeds}}", FRAMING_CAP),
        agent_node(
            "core",
            agent_input(NARROW, WRITER_SYSTEM, WRITER_USER),
            node_timeout(NARROW),
        ),
        action_node(
            "cores_compose",
            "blog.cores_compose",
            json!({
                "cores": "{{loops.cores.outputs}}",
                "plan": "{{steps.1.output.plan.seeds}}",
                "rubric": JUDGE_RUBRIC
            }),
        ),
        agent_node(
            "judge",
            agent_input(WIDE, JUDGE_SYSTEM, "{{nodes.cores_compose.output.prompt}}"),
            node_timeout(WIDE),
        ),
        action_node(
            "merge_guard",
            "blog.check_merge_plan",
            json!({
                "judgement": "{{nodes.judge.output.output}}",
                "cores": "{{loops.cores.outputs}}",
                "plan": "{{steps.1.output.plan.seeds}}"
            }),
        ),
        condition_node("merge.ok", "{{nodes.merge_guard.output.ok}}", json!(true)),
        agent_node(
            "synthesise",
            agent_input(WIDE, SYNTHESISER_SYSTEM, SYNTHESISER_USER),
            node_timeout(WIDE),
        ),
        action_node(
            "shape_guard",
            "blog.check_shape",
            json!({
                "draft": "{{nodes.synthesise.output.output}}",
                "manifest_claim": "{{run.inputs.claim}}"
            }),
        ),
        // A frozen or split framings plan is a terminal refusal: the run ends `Failed`, never
        // `Succeeded` with a Pending synthesiser and shape guard. The node input carries the
        // plan's requested count and the cap it exceeded.
        action_node(
            "split_refuse",
            "blog.split_refuse",
            json!({
                "kind": "{{steps.1.output.kind}}",
                "requested": "{{steps.1.output.requested}}",
                "cap": "{{steps.1.output.cap}}"
            }),
        ),
        // A disqualified merge plan is a terminal refusal too: `merge.ok` false routes here, so the
        // run ends Failed rather than Succeeded with a Pending synthesiser and shape guard. The
        // detail is the whole merge-guard result.
        action_node(
            "merge_refuse",
            "blog.split_refuse",
            json!({
                "code": "merge_disqualified",
                "detail": "{{nodes.merge_guard.output}}"
            }),
        ),
        // The hand-off: the shape guard refuses a malformed draft before anything is rendered, and
        // `render` is the LAST node so the child's last succeeded output is its `RenderOut`
        // (`document_id`, `sha256`, `html`).
        action_node(
            "render",
            "blog.render",
            json!({
                "contract": "{{run.inputs.contract}}",
                "draft": "{{nodes.synthesise.output.output}}"
            }),
        ),
    ];

    let edges = vec![
        edge("framings", "framings.ok"),
        branch("framings.ok", "cores", EdgeWhen::True),
        branch("framings.ok", "split_refuse", EdgeWhen::False),
        branch("cores", "core", EdgeWhen::Each),
        edge("core", "cores"),
        branch("cores", "cores_compose", EdgeWhen::Done),
        edge("cores_compose", "judge"),
        edge("judge", "merge_guard"),
        edge("merge_guard", "merge.ok"),
        branch("merge.ok", "synthesise", EdgeWhen::True),
        branch("merge.ok", "merge_refuse", EdgeWhen::False),
        edge("synthesise", "shape_guard"),
        edge("shape_guard", "render"),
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
