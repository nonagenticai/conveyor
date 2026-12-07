//! B05 (#1717) — divergent authoring: three fixed framings, a fresh judge, one gated draft.
//!
//! Each test carries exactly one `@verify=B05.N` tag. The pure engine in
//! [`conveyor_workflow::blog`] holds the three deterministic tools and the workflow document; the
//! seeded YAML is the real published workflow, and `definition_in_seed_matches_the_rust_builder`
//! keeps the two from drifting.

use std::collections::BTreeMap;
use std::path::PathBuf;

use conveyor_workflow::blog::{
    ArgumentCore, ArticleDraft, AxisScores, BeatAssignment, BeatSource, CORE_BEATS, CoreSection,
    DRAFT_BEATS, DraftSection, FRAMING_CAP, FramingsPlanIn, FramingsPlanResult, Judgement,
    MAX_ANSWER_WORDS, MergeVerdict, PROMPT_OVER_BUDGET, QaPair, RUBRIC_AXES, WORKFLOW_KEY,
    WriterSlice, check_merge_plan, check_shape, core_node_ids, divergent_authoring_definition,
    framings_plan, render_judge_prompt, render_writer_prompt,
};
use conveyor_workflow::{AGENT_ACTION, Definition, NodeKindTag};

/// A commission requesting `framings` framings and a seven-beat slice map.
fn input(framings: u32) -> FramingsPlanIn {
    let mut beat_slices = BTreeMap::new();
    for beat in DRAFT_BEATS {
        beat_slices.insert(beat.to_owned(), format!("slice-{beat}"));
    }
    FramingsPlanIn {
        commission: conveyor_workflow::blog::Commission {
            series: "origins".to_owned(),
            audience: "engineering leaders".to_owned(),
            word_target: 1800,
            requested_framings: framings,
        },
        outline:
            "1. Claim\n2. Classical\n3. Transfer\n4. Mechanism\n5. Evidence\n6. Frontier\n7. Action"
                .to_owned(),
        beat_slices,
    }
}

/// One argument core; `boundary`/`falsifier` are named inside their beats.
fn core(slot: &str, boundary: Option<&str>, falsifier: Option<&str>) -> ArgumentCore {
    let transfer = match boundary {
        Some(boundary) => {
            format!("Conveyor keeps the constraint, but {boundary} does not transfer.")
        }
        None => "Conveyor keeps the constraint and the analogy holds.".to_owned(),
    };
    let frontier = match falsifier {
        Some(falsifier) => format!("The claim would be disproved if {falsifier}."),
        None => "No observation is named that could disprove the claim.".to_owned(),
    };
    ArgumentCore {
        slot: slot.to_owned(),
        framing: "constraint-first".to_owned(),
        sections: vec![
            CoreSection {
                id: "claim".to_owned(),
                text: "The goal is throughput, not local efficiency.".to_owned(),
            },
            CoreSection {
                id: "transfer".to_owned(),
                text: transfer,
            },
            CoreSection {
                id: "mechanism".to_owned(),
                text: "A bounded queue sets the pace of the whole system.".to_owned(),
            },
            CoreSection {
                id: "frontier".to_owned(),
                text: frontier,
            },
        ],
        boundary: boundary.map(str::to_owned),
        falsifier: falsifier.map(str::to_owned),
    }
}

/// A judgement that assigns every beat; the four core beats come from `selected`.
fn judgement(selected: &str) -> Judgement {
    let scores = AxisScores {
        falsifiable_claim: 8,
        named_boundary: 7,
        evidence_coverage: 6,
        audience_fit: 5,
        retrieval_headings: 4,
    };
    let merge_plan = DRAFT_BEATS
        .iter()
        .map(|beat| BeatAssignment {
            beat: (*beat).to_owned(),
            source: if CORE_BEATS.contains(beat) {
                BeatSource::Slot {
                    slot: selected.to_owned(),
                }
            } else {
                BeatSource::Slice {
                    document_id: format!("slice-{beat}"),
                }
            },
        })
        .collect();
    Judgement {
        ranking: vec!["A".to_owned(), "B".to_owned(), "C".to_owned()],
        scores: ["A", "B", "C"]
            .iter()
            .map(|slot| ((*slot).to_owned(), scores.clone()))
            .collect(),
        disqualifications: Vec::new(),
        merge_plan,
        reconciliation_notes: "A carries the claim; B sharpens the mechanism.".to_owned(),
    }
}

/// @verify=B05.1
#[test]
fn three_framings_core_only() {
    let plan = match framings_plan(&input(3)) {
        FramingsPlanResult::Plan { plan } => plan,
        other => panic!("a three-framing commission must produce a plan: {other:?}"),
    };
    assert_eq!(plan.slots.len(), 3, "slots A, B and C");
    let slot_ids: Vec<&str> = plan.slots.iter().map(|slot| slot.slot.as_str()).collect();
    assert_eq!(slot_ids, ["A", "B", "C"]);
    for beat in CORE_BEATS {
        assert!(plan.beat_slices.contains_key(beat), "slice for {beat}");
    }

    // Each slot's core carries exactly the four core beats, in order.
    for slot in ["A", "B", "C"] {
        let core = core(
            slot,
            Some("write-once storage"),
            Some("a faster non-bottleneck raises throughput"),
        );
        assert!(core.is_core_only(), "slot {slot} is core-only");
        assert_eq!(
            core.section_ids(),
            ["claim", "transfer", "mechanism", "frontier"]
        );
        for forbidden in ["classical", "evidence", "action", "questions"] {
            assert!(
                !core.section_ids().iter().any(|id| id == forbidden),
                "slot {slot} must not write {forbidden}"
            );
        }
    }

    // Three fixed procedure nodes, each one agent.run; no loop.
    let definition = divergent_authoring_definition();
    assert_eq!(core_node_ids(&definition), ["core.a", "core.b", "core.c"]);
    let core_runs = definition
        .nodes
        .iter()
        .filter(|node| node.id.starts_with("core."))
        .filter(|node| node.action.as_deref() == Some(AGENT_ACTION))
        .count();
    assert_eq!(core_runs, 3, "every slot is exactly one agent.run");
    assert!(
        !definition
            .nodes
            .iter()
            .any(|node| node.kind == NodeKindTag::Loop),
        "the v1 shape is three fixed nodes, not a loop"
    );
    // No draft producer precedes the synthesiser node.
    let synthesis = definition
        .nodes
        .iter()
        .position(|node| node.id == "synthesise")
        .unwrap();
    assert!(
        definition
            .nodes
            .iter()
            .take(synthesis)
            .all(|node| node.action.as_deref() != Some("documents.create")),
        "no draft is written before the synthesiser"
    );
}

/// @verify=B05.2
#[test]
fn fourth_framing_returns_needs_split() {
    let result = framings_plan(&input(4));
    assert!(result.is_needs_split());
    assert!(
        !result.is_plan(),
        "no plan, so no writer/judge/synthesiser starts"
    );
    match &result {
        FramingsPlanResult::NeedsSplit { requested, cap } => {
            assert_eq!(*requested, 4);
            assert_eq!(*cap, FRAMING_CAP);
        }
        other => panic!("a fourth framing returns NEEDS-SPLIT: {other:?}"),
    }

    // The workflow declares three fixed A/B/C nodes and no loop; no item-binding loop exists.
    let definition = divergent_authoring_definition();
    assert_eq!(
        core_node_ids(&definition),
        ["core.a", "core.b", "core.c"],
        "three fixed procedure nodes A, B and C"
    );
    assert!(
        !definition
            .nodes
            .iter()
            .any(|node| node.kind == NodeKindTag::Loop)
    );
}

/// @verify=B05.3
#[test]
fn fresh_judge_ranks_cores() {
    let cores = vec![
        core(
            "A",
            Some("write-once storage"),
            Some("a faster non-bottleneck raises throughput"),
        ),
        core(
            "B",
            Some("the licence boundary"),
            Some("a cheaper licence changes the bound"),
        ),
        core(
            "C",
            Some("the queue depth"),
            Some("a shallower queue raises throughput"),
        ),
    ];
    let prompt = render_judge_prompt(&cores, "Score each axis 0-10.");
    for axis in RUBRIC_AXES {
        assert!(
            prompt.contains(axis),
            "the rubric axis {axis} is in the judge prompt"
        );
    }
    for core in &cores {
        assert!(
            prompt.contains(core.sections[0].text.as_str()),
            "core {} is in the judge prompt",
            core.slot
        );
    }
    // The judge sees cores and rubric only: no writer conversation or reasoning.
    for forbidden in ["assistant:", "transcript", "writer message", "reasoning:"] {
        assert!(
            !prompt.to_lowercase().contains(forbidden),
            "the judge prompt must not carry {forbidden}"
        );
    }

    // The verdict has five axis scores and seven beat assignments.
    let verdict = judgement("A");
    assert!(verdict.has_five_axis_scores());
    assert!(verdict.assigns_every_beat());

    // Each agent.run is its own node, so the judge's run id differs from every writer's.
    let definition = divergent_authoring_definition();
    let agent_nodes: Vec<&str> = definition
        .nodes
        .iter()
        .filter(|node| node.action.as_deref() == Some(AGENT_ACTION))
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(
        agent_nodes,
        ["core.a", "core.b", "core.c", "judge", "synthesise"]
    );
}

/// @verify=B05.4
#[test]
fn synthesiser_writes_fixed_section_order() {
    let claim = "The goal is throughput, not local efficiency.";
    let mut draft = ArticleDraft {
        sections: DRAFT_BEATS
            .iter()
            .map(|beat| DraftSection {
                id: (*beat).to_owned(),
                text: if *beat == "claim" {
                    claim.to_owned()
                } else {
                    format!("The {beat} beat.")
                },
            })
            .collect(),
        questions: (1..=3)
            .map(|index| QaPair {
                question: format!("Question {index}?"),
                answer: "short answer".to_owned(),
            })
            .collect(),
    };
    let report = check_shape(&draft, claim);
    assert!(report.ok, "the fixed shape passes: {report:?}");
    assert_eq!(report.section_ids, DRAFT_BEATS);
    assert!(report.sections_ok);
    assert!((3..=5).contains(&report.questions), "questions in 3..=5");
    assert!(report.questions_ok);
    assert!(report.max_answer_words <= MAX_ANSWER_WORDS);
    assert!(report.answers_ok);
    assert!(report.claim_matches);

    // Wrong order is refused.
    draft.sections.swap(0, 1);
    assert!(!check_shape(&draft, claim).ok);
}

/// @verify=B05.5
#[test]
fn transfer_boundary_missing_rejected() {
    let cores = vec![core(
        "A",
        None,
        Some("a faster non-bottleneck raises throughput"),
    )];
    let result = check_merge_plan(&judgement("A"), &cores);
    assert!(!result.ok, "an unbounded transfer is rejected");
    assert_eq!(result.reasons, vec!["boundary_missing".to_owned()]);
    assert_eq!(result.verdict, MergeVerdict::NoQualifyingCore);
    assert!(result.qualifying_slots.is_empty());
    assert!(
        result
            .disqualifications
            .iter()
            .any(|entry| entry.slot == "A" && entry.reason == "boundary_missing")
    );
    // No qualifying core means no draft is produced; the guard is the stop.
    assert!(!result.ok);
}

/// @verify=B05.6
#[test]
fn claim_falsifier_missing_rejected() {
    let cores = vec![core("A", Some("write-once storage"), None)];
    let result = check_merge_plan(&judgement("A"), &cores);
    assert!(!result.ok, "a claim with no falsifier is not publishable");
    assert_eq!(result.reasons, vec!["falsifier_missing".to_owned()]);
    assert_eq!(result.verdict, MergeVerdict::NoQualifyingCore);
    assert!(result.qualifying_slots.is_empty());
    assert!(
        result
            .disqualifications
            .iter()
            .any(|entry| entry.slot == "A" && entry.reason == "falsifier_missing")
    );
    // The review handoff is empty because no draft exists.
    assert!(!result.ok);
}

/// @verify=B05.7
#[test]
fn writer_slice_context_and_budget_refusal() {
    let mut slices = BTreeMap::new();
    for beat in DRAFT_BEATS {
        slices.insert(
            beat.to_owned(),
            WriterSlice {
                document_id: format!("slice-{beat}"),
                text: if CORE_BEATS.contains(&beat) {
                    format!("evidence for {beat}")
                } else {
                    "WHOLE_DOSSIER_MARKER".to_owned()
                },
            },
        );
    }
    let outline = "The approved outline.";
    let prompt = render_writer_prompt(outline, &slices, 10_000).expect("a prompt");
    for beat in CORE_BEATS {
        assert!(
            prompt.contains(format!("slice-{beat}").as_str()),
            "the writer sees the {beat} slice"
        );
    }
    for beat in ["classical", "evidence", "action"] {
        assert!(
            !prompt.contains(format!("slice-{beat}").as_str()),
            "the writer must not see the {beat} slice"
        );
    }
    assert!(
        !prompt.contains("WHOLE_DOSSIER_MARKER"),
        "the whole dossier is never referenced"
    );
    assert!(prompt.contains(outline), "the outline is present");

    let refusal = render_writer_prompt(outline, &slices, 10).expect_err("over budget");
    assert_eq!(refusal.code, PROMPT_OVER_BUDGET);
    assert!(refusal.measured > refusal.limit);
}

/// The seeded YAML is the real published workflow; this keeps it in step with the Rust builder.
#[test]
fn definition_in_seed_matches_the_rust_builder() {
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_yaml::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.divergent_authoring is seeded")
        .definition
        .clone();
    let rust = divergent_authoring_definition();

    assert_eq!(seeded.schema, rust.schema);
    let shape = |definition: &Definition| {
        definition
            .nodes
            .iter()
            .map(|node| {
                (
                    node.id.clone(),
                    node.kind,
                    node.action.clone(),
                    node.timeout_ms,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shape(&seeded),
        shape(&rust),
        "node ids/kinds/actions/timeouts drift"
    );
    assert_eq!(seeded.edges, rust.edges, "edges drift");
}
