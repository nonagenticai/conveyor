//! Unit 7 (G7) — compiled block layout and cache-hostile ordering detection.
//!
//! `compile_with_layout` is the same one renderer as `compile`, also reporting each rendered
//! block's source, size and volatility (whether it changes between calls with the same recipe).
//! `cache_hostile_layout` flags a layout where the first volatile block precedes substantial
//! stable text, so the stable suffix cannot be reused from a provider's prefix cache. It is a
//! Medium-confidence flag, never a blocking finding.

use conveyor_domain::memory::{MemoryKind, MemoryLine, MemorySource, StepMemoryLine};
use conveyor_domain::prompt::{
    Block, CACHE_HOSTILE_MIN_TAIL_CHARS, CapabilityFacts, CardFacts, KnowledgeFacts, KnowledgeHit,
    ProcessFacts, ProjectFacts, PromptDefinition, PromptFacts, PromptSection, PromptSource,
    StepFacts, cache_hostile_layout, compile, compile_with_layout,
};
use conveyor_domain::prompt_audit::{Confidence, FindingAction, Pattern};
use serde_json::json;
use uuid::Uuid;

fn section(position: i32, source: PromptSource, template: &str) -> PromptSection {
    PromptSection {
        position,
        source,
        required: false,
        template: template.to_owned(),
        selector: json!({}),
        budget_chars: None,
    }
}

fn recipe() -> PromptDefinition {
    PromptDefinition {
        key: "agent".to_owned(),
        version: 1,
        title: "Agent".to_owned(),
        sections: vec![
            section(1, PromptSource::System, "You act only by calling tools."),
            section(2, PromptSource::Process, ""),
            section(3, PromptSource::Capability, ""),
            section(4, PromptSource::Role, ""),
            section(5, PromptSource::Knowledge, ""),
            section(6, PromptSource::Memory, ""),
            section(7, PromptSource::ProjectCard, ""),
        ],
        budget_chars: None,
    }
}

fn full_facts() -> PromptFacts {
    PromptFacts {
        process: Some(ProcessFacts {
            key: "review".to_owned(),
            title: "Review".to_owned(),
            description: "Review a change".to_owned(),
            version: 2,
            steps: vec![(1, "cards.get".to_owned(), None)],
        }),
        step: Some(StepFacts {
            position: 1,
            attempt: 1,
            action: "cards.get".to_owned(),
            node_id: None,
            on_result: Some("fail".to_owned()),
            action_text: None,
            input: None,
            outputs: Vec::new(),
            gate: None,
        }),
        capability: Some(CapabilityFacts {
            id: Uuid::nil(),
            key: "analysis".to_owned(),
            title: "Analysis".to_owned(),
            agent_key: "resolver".to_owned(),
            model_ref: "model-x".to_owned(),
            intended_role: "reviewer".to_owned(),
            allowed_actions: vec!["cards.get".to_owned()],
            max_iterations: 8,
            timeout_secs: 300,
        }),
        project: Some(ProjectFacts {
            key: "site".to_owned(),
            title: "Website".to_owned(),
            description: String::new(),
            problem_statement: String::new(),
            desired_outcome: String::new(),
        }),
        card: Some(CardFacts {
            id: "0195".to_owned(),
            name: "Fix the header".to_owned(),
            description: "Repair the page header".to_owned(),
            list_name: Some("In progress".to_owned()),
        }),
        knowledge: KnowledgeFacts {
            packs: vec!["pack@1".to_owned()],
            hits: vec![KnowledgeHit {
                id: "hit-1".to_owned(),
                text: "the pinned passage".to_owned(),
            }],
        },
        prior_steps: vec![StepMemoryLine {
            id: "1.1".to_owned(),
            action: "cards.get".to_owned(),
            status: "succeeded".to_owned(),
            body: "the header regressed before".to_owned(),
        }],
        memory: vec![MemoryLine {
            id: Uuid::from_u128(7),
            kind: MemoryKind::Fact,
            source: MemorySource::Human,
            body: "the header regressed before".to_owned(),
            created_at: chrono::DateTime::<chrono::Utc>::from_timestamp(0, 0).expect("epoch"),
        }],
    }
}

fn block(source: PromptSource, chars: u32, volatile: bool) -> Block {
    Block {
        source,
        position: 0,
        chars,
        volatile,
    }
}

#[test]
// @verify=PROMPT-U7
fn rendered_blocks_carry_their_authored_recipe_positions() {
    // Deliberately not in recipe order: the renderer reorders sections by trust rank, while each
    // block keeps the position its recipe section was authored at.
    let recipe = PromptDefinition {
        key: "agent".to_owned(),
        version: 1,
        title: "Agent".to_owned(),
        sections: vec![
            section(4, PromptSource::ProjectCard, ""),
            section(9, PromptSource::System, "You act only by calling tools."),
            section(2, PromptSource::Process, ""),
            section(7, PromptSource::Memory, ""),
        ],
        budget_chars: None,
    };
    let (_, layout) = compile_with_layout(&recipe, &full_facts()).expect("compile");
    let placed: Vec<(PromptSource, i32)> = layout
        .iter()
        .map(|block| (block.source, block.position))
        .collect();
    assert_eq!(
        placed,
        vec![
            (PromptSource::System, 9),
            (PromptSource::Process, 2),
            (PromptSource::Memory, 7),
            (PromptSource::ProjectCard, 4),
        ],
        "trust order reorders the blocks, but each keeps its authored position"
    );
}

#[test]
fn duplicate_kind_sections_keep_distinct_positions_in_the_layout() {
    let recipe = PromptDefinition {
        key: "agent".to_owned(),
        version: 1,
        title: "Agent".to_owned(),
        sections: vec![
            section(3, PromptSource::System, "first instruction"),
            section(1, PromptSource::System, "second instruction"),
        ],
        budget_chars: None,
    };
    let (_, layout) = compile_with_layout(&recipe, &PromptFacts::default()).expect("compile");
    let placed: Vec<(PromptSource, i32)> = layout
        .iter()
        .map(|block| (block.source, block.position))
        .collect();
    assert_eq!(
        placed,
        vec![(PromptSource::System, 1), (PromptSource::System, 3)],
        "same-rank sections are ordered by their authored position"
    );
}

#[test]
fn volatile_and_stable_sources_are_classified_by_the_facts_they_render() {
    let (_, layout) = compile_with_layout(&recipe(), &full_facts()).expect("compile");
    let pairs: Vec<(PromptSource, bool)> = layout
        .iter()
        .map(|block| (block.source, block.volatile))
        .collect();
    assert_eq!(
        pairs,
        vec![
            (PromptSource::System, false),
            (PromptSource::Process, true),
            (PromptSource::Capability, false),
            (PromptSource::Role, false),
            (PromptSource::Knowledge, true),
            (PromptSource::Memory, true),
            (PromptSource::ProjectCard, true),
        ],
        "trust order preserved and only the fact-bearing sections volatile"
    );
}

#[test]
fn stable_sources_stay_stable_when_the_per_run_facts_are_absent() {
    let mut facts = full_facts();
    facts.step = None;
    facts.knowledge.hits.clear();
    facts.memory.clear();
    facts.prior_steps.clear();
    facts.card = None;
    let (_, layout) = compile_with_layout(&recipe(), &facts).expect("compile");
    let pairs: Vec<(PromptSource, bool)> = layout
        .iter()
        .map(|block| (block.source, block.volatile))
        .collect();
    // Memory renders nothing without rows or prior steps, so it is absent; Knowledge still
    // renders its pack list (stable), and ProjectCard renders the project without the card.
    assert_eq!(
        pairs,
        vec![
            (PromptSource::System, false),
            (PromptSource::Process, false),
            (PromptSource::Capability, false),
            (PromptSource::Role, false),
            (PromptSource::Knowledge, false),
            (PromptSource::ProjectCard, false),
        ]
    );
}

#[test]
fn memory_is_volatile_with_only_prior_steps_or_only_rows() {
    let prior_only = PromptFacts {
        prior_steps: vec![StepMemoryLine {
            id: "1.1".to_owned(),
            action: "cards.get".to_owned(),
            status: "succeeded".to_owned(),
            body: "ok".to_owned(),
        }],
        ..PromptFacts::default()
    };
    let (_, layout) = compile_with_layout(&recipe(), &prior_only).expect("compile");
    let memory = layout
        .iter()
        .find(|block| block.source == PromptSource::Memory)
        .expect("memory block");
    assert!(memory.volatile, "prior steps change between calls");

    let rows_only = PromptFacts {
        memory: vec![MemoryLine {
            id: Uuid::from_u128(7),
            kind: MemoryKind::Fact,
            source: MemorySource::Human,
            body: "a memory row".to_owned(),
            created_at: chrono::DateTime::<chrono::Utc>::from_timestamp(0, 0).expect("epoch"),
        }],
        ..PromptFacts::default()
    };
    let (_, layout) = compile_with_layout(&recipe(), &rows_only).expect("compile");
    let memory = layout
        .iter()
        .find(|block| block.source == PromptSource::Memory)
        .expect("memory block");
    assert!(memory.volatile, "memory rows change between calls");
}

#[test]
fn compile_with_layout_produces_the_same_compiled_prompt_and_tiles_the_text() {
    let facts = full_facts();
    let (compiled, layout) = compile_with_layout(&recipe(), &facts).expect("compile");
    let direct = compile(&recipe(), &facts).expect("compile");
    assert_eq!(
        compiled, direct,
        "one renderer: identical text, hash and identity"
    );

    let chars: Vec<char> = compiled.text.chars().collect();
    let mut start = 0usize;
    for block in &layout {
        let width = usize::try_from(block.chars).expect("fits");
        assert!(start + width <= chars.len());
        let piece: String = chars[start..start + width].iter().collect();
        assert!(
            piece.starts_with("## "),
            "each block begins at its heading: {piece:?}"
        );
        start += width + 2; // every block but the last is followed by "\n\n"
    }
    assert_eq!(
        start.saturating_sub(2),
        chars.len(),
        "the blocks plus separators tile the whole compiled text"
    );
    let summed: u32 = layout
        .iter()
        .map(|block| block.chars)
        .sum::<u32>()
        .saturating_add(2 * u32::try_from(layout.len() - 1).expect("fits"));
    assert_eq!(usize::try_from(summed).expect("fits"), chars.len());
}

#[test]
fn the_tail_threshold_is_inclusive_and_one_char_under_is_not_flagged() {
    assert_eq!(CACHE_HOSTILE_MIN_TAIL_CHARS, 1024);
    let flagged = vec![
        block(PromptSource::System, 100, false),
        block(PromptSource::Process, 50, true),
        block(PromptSource::ProjectCard, 1024, false),
    ];
    // 100 + 2 + 50 + 2 + 1024
    let total = 1178;
    let finding = cache_hostile_layout(&flagged, total).expect("flagged at 1024");
    assert_eq!(finding.source, PromptSource::Process);
    assert_eq!(finding.offset, 102, "100 chars then the 2-char separator");
    assert_eq!(finding.tail_chars, 1024);
    assert_eq!(finding.total_chars, total);

    let under = vec![
        block(PromptSource::System, 100, false),
        block(PromptSource::Process, 50, true),
        block(PromptSource::ProjectCard, 1023, false),
    ];
    assert_eq!(cache_hostile_layout(&under, 1177), None);
}

#[test]
fn a_tail_under_one_tenth_of_the_prompt_is_not_flagged() {
    // total = 95_000 + 2 + 1024 = 96_026; total / 10 = 9602 > 1024.
    let blocks = vec![
        block(PromptSource::Process, 95_000, true),
        block(PromptSource::ProjectCard, 1024, false),
    ];
    assert_eq!(cache_hostile_layout(&blocks, 96_026), None);

    // total = 9214 + 2 + 1024 = 10_240; total / 10 = 1024 == tail: flagged.
    let at_one_tenth = vec![
        block(PromptSource::Process, 9_214, true),
        block(PromptSource::ProjectCard, 1024, false),
    ];
    let finding = cache_hostile_layout(&at_one_tenth, 10_240).expect("exactly one tenth");
    assert_eq!(finding.offset, 0);
    assert_eq!(finding.tail_chars, 1024);

    // total = 9224 + 2 + 1024 = 10_250; total / 10 = 1025 > 1024: not flagged.
    let under_one_tenth = vec![
        block(PromptSource::Process, 9_224, true),
        block(PromptSource::ProjectCard, 1024, false),
    ];
    assert_eq!(cache_hostile_layout(&under_one_tenth, 10_250), None);

    // Exact integer comparison: 1024 * 10 = 10_240, so 10_240 is exactly one tenth and 10_241 is
    // just under it. The old `total_chars / 10` floor rounded 10_241..10_249 down to 1024 and
    // flagged them wrongly; 1,024 of 10,245 is under 10% and must not be flagged either.
    let exact = vec![
        block(PromptSource::Process, 9_214, true),
        block(PromptSource::ProjectCard, 1024, false),
    ];
    assert!(cache_hostile_layout(&exact, 10_240).is_some());
    assert_eq!(cache_hostile_layout(&exact, 10_241), None);
    assert_eq!(cache_hostile_layout(&exact, 10_245), None);
    assert_eq!(cache_hostile_layout(&exact, 10_249), None);
}

#[test]
fn no_volatile_block_or_no_later_stable_block_is_never_flagged() {
    let all_stable = vec![
        block(PromptSource::System, 5000, false),
        block(PromptSource::Capability, 5000, false),
    ];
    assert_eq!(cache_hostile_layout(&all_stable, 10_002), None);

    let volatile_at_end = vec![
        block(PromptSource::System, 5000, false),
        block(PromptSource::Process, 5000, true),
    ];
    assert_eq!(cache_hostile_layout(&volatile_at_end, 10_002), None);

    let volatile_tail = vec![
        block(PromptSource::System, 100, false),
        block(PromptSource::Process, 5000, true),
        block(PromptSource::Knowledge, 5000, true),
    ];
    assert_eq!(cache_hostile_layout(&volatile_tail, 10_104), None);
}

#[test]
fn the_first_volatile_block_sets_the_offset_and_only_later_stable_blocks_form_the_tail() {
    let blocks = vec![
        block(PromptSource::System, 100, false),
        block(PromptSource::Process, 50, true),
        block(PromptSource::Capability, 600, false),
        block(PromptSource::Knowledge, 30, true),
        block(PromptSource::ProjectCard, 500, false),
    ];
    // 100 + 2 + 50 + 2 + 600 + 2 + 30 + 2 + 500
    let total = 1288;
    let finding = cache_hostile_layout(&blocks, total).expect("flagged");
    assert_eq!(finding.source, PromptSource::Process);
    assert_eq!(
        finding.offset, 102,
        "only blocks before the first volatile count"
    );
    assert_eq!(
        finding.tail_chars, 1100,
        "both later stable blocks, not the leading stable block"
    );
    assert_eq!(finding.total_chars, total);

    let evidence = finding.evidence();
    assert!(evidence.contains("process"), "{evidence}");
    assert!(evidence.contains("102"), "{evidence}");
    assert!(evidence.contains("1100"), "{evidence}");
    assert!(evidence.contains("1288"), "{evidence}");

    assert_eq!(finding.pattern(), Pattern::CacheHostileOrder);
    assert_eq!(finding.action(), FindingAction::Flag);
    assert_eq!(finding.confidence(), Confidence::Medium);
    assert_ne!(
        finding.confidence(),
        Confidence::High,
        "Medium confidence never blocks the activation gate"
    );
}

#[test]
fn a_volatile_process_before_a_long_stable_role_is_flagged_end_to_end() {
    let mut facts = full_facts();
    facts.capability.as_mut().expect("capability").intended_role = "r".repeat(1200);
    let (_, layout) = compile_with_layout(&recipe(), &facts).expect("compile");
    let total: u32 = layout
        .iter()
        .map(|block| block.chars)
        .sum::<u32>()
        .saturating_add(2 * u32::try_from(layout.len() - 1).expect("fits"));
    let finding = cache_hostile_layout(&layout, total).expect("flagged end to end");
    assert_eq!(finding.source, PromptSource::Process);
    assert_eq!(
        finding.offset,
        layout[0].chars + 2,
        "the stable System block precedes the volatile Process block"
    );
    let expected_tail: u32 = layout[2..]
        .iter()
        .filter(|block| !block.volatile)
        .map(|block| block.chars)
        .sum();
    assert_eq!(finding.tail_chars, expected_tail);
    assert!(finding.tail_chars >= CACHE_HOSTILE_MIN_TAIL_CHARS);

    // Without a step executing, the Process block is stable and nothing is flagged.
    facts.step = None;
    let (_, stable_layout) = compile_with_layout(&recipe(), &facts).expect("compile");
    let stable_total: u32 = stable_layout
        .iter()
        .map(|block| block.chars)
        .sum::<u32>()
        .saturating_add(2 * u32::try_from(stable_layout.len() - 1).expect("fits"));
    assert_eq!(cache_hostile_layout(&stable_layout, stable_total), None);
}

/// The compiled prompt of `full_facts` with the executor's allowed actions replaced.
fn compiled_with_actions(actions: &[&str]) -> String {
    let mut facts = full_facts();
    facts
        .capability
        .as_mut()
        .expect("the capability facts")
        .allowed_actions = actions.iter().map(|action| (*action).to_owned()).collect();
    compile(&recipe(), &facts).expect("compile").text
}

/// @verify=TOOLLESS.1 — an empty surface is explained, so the model does the work in its reply
/// instead of reporting a missing permission (#4592).
#[test]
fn a_toolless_executor_is_told_to_answer_in_its_reply() {
    let text = compiled_with_actions(&[]);
    assert!(text.contains("allowed actions: none"), "{text}");
    assert!(text.contains("This step has no tools"), "{text}");
    assert!(text.contains("put its full result in your reply"), "{text}");
}

/// @verify=TOOLLESS.2 — an executor with tools keeps the section it had.
#[test]
fn an_executor_with_tools_keeps_its_capability_section() {
    let text = compiled_with_actions(&["cards.get"]);
    assert!(
        text.contains(
            "## Capability\nkey: analysis\ntitle: Analysis\nexecutor: resolver\n\
             model: model-x\nallowed actions: cards.get\nlimits: 8 turns, 300 s\n"
        ),
        "{text}"
    );
    assert!(!text.contains("This step has no tools"), "{text}");
}

/// @verify=TOOLLESS.3 — the note never invites a claimed action: an executor that cannot act is
/// told to say an asked-for action was not done.
#[test]
fn a_toolless_executor_is_told_not_to_claim_an_action() {
    let text = compiled_with_actions(&[]);
    assert!(text.contains("never say that you did"), "{text}");
    assert!(text.contains("say plainly that it was not done"), "{text}");
    assert!(!text.contains("finished work"), "{text}");
}
