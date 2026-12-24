//! `@verify=BID.1`..`BID.5` — divergent-authoring core identity across the writer/judge/
//! synthesiser prompts and the deterministic repair of model-produced `ArgumentCore` identity
//! against the planned framing seeds (the live B-023 failure of 2026-12-20: every writer echoed
//! the article slug as `slot` and `A`/`B`/`C` as `framing`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use conveyor_domain::template::{StepOutcome, TemplateCtx, resolve};
use conveyor_workflow::blog::{
    ArgumentCore, AxisScores, BeatAssignment, BeatSource, CORE_BEATS, Commission, CoreSection,
    DRAFT_BEATS, FramingSlot, FramingsPlanIn, FramingsPlanResult, JUDGE_PROMPT_BUDGET,
    JUDGE_RUBRIC, JUDGE_SYSTEM, Judgement, MergeVerdict, SYNTHESISER_SYSTEM, WORKFLOW_KEY,
    WRITER_SYSTEM, WRITER_USER, check_merge_plan, compose_cores, divergent_authoring_definition,
    framings_plan, normalize_core_identities,
};
use conveyor_workflow::blog_review::{EDITOR_SYSTEM, FIXER_SYSTEM, VERIFIER_SYSTEM};
use conveyor_workflow::definition::Definition;
use serde_json::{Value, json};

fn planned_seeds(requested: u32) -> Vec<FramingSlot> {
    let mut beat_slices = BTreeMap::new();
    for beat in DRAFT_BEATS {
        beat_slices.insert(beat.to_owned(), format!("slice-{beat}"));
    }
    let input = FramingsPlanIn {
        commission: Commission {
            series: "origins".to_owned(),
            audience: "engineering leaders".to_owned(),
            word_target: 1800,
            requested_framings: requested,
        },
        outline: "An approved outline.".to_owned(),
        beat_slices,
    };
    match framings_plan(&input) {
        FramingsPlanResult::Plan { plan } => plan.seeds,
        other => panic!("framings_plan must produce a plan: {other:?}"),
    }
}

fn core_with(
    slot: &str,
    framing: &str,
    boundary: Option<&str>,
    falsifier: Option<&str>,
) -> ArgumentCore {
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
        framing: framing.to_owned(),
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

fn judgement_over(slots: &[&str]) -> Judgement {
    let scores = AxisScores {
        falsifiable_claim: 8,
        named_boundary: 7,
        evidence_coverage: 6,
        audience_fit: 5,
        retrieval_headings: 4,
    };
    let mut core_index = 0usize;
    let merge_plan = DRAFT_BEATS
        .iter()
        .map(|beat| {
            let source = if CORE_BEATS.contains(beat) {
                let slot = slots[core_index % slots.len()].to_owned();
                core_index += 1;
                BeatSource::Slot { slot }
            } else {
                BeatSource::Slice {
                    document_id: format!("slice-{beat}"),
                }
            };
            BeatAssignment {
                beat: (*beat).to_owned(),
                source,
            }
        })
        .collect();
    Judgement {
        ranking: slots.iter().map(|slot| (*slot).to_owned()).collect(),
        scores: slots
            .iter()
            .map(|slot| ((*slot).to_owned(), scores.clone()))
            .collect(),
        disqualifications: Vec::new(),
        merge_plan,
        reconciliation_notes: "one core per planned slot".to_owned(),
    }
}

fn template_ctx() -> TemplateCtx {
    let seeds: Value = serde_json::to_value(planned_seeds(3)).expect("seeds serialise");
    TemplateCtx {
        run: json!({
            "inputs": {
                "commission": {
                    "series": "origins",
                    "audience": "engineering leaders",
                    "word_target": 1800,
                    "requested_framings": 3
                },
                "outline": "An approved outline.",
                "beat_slices": {
                    "claim": "slice-claim",
                    "classical": "slice-classical",
                    "transfer": "slice-transfer",
                    "mechanism": "slice-mechanism",
                    "evidence": "slice-evidence",
                    "frontier": "slice-frontier",
                    "action": "slice-action"
                },
                "claim": "A falsifiable claim.",
                "contract": {"sources": "msp-5"}
            }
        }),
        steps: vec![StepOutcome {
            output: json!({
                "kind": "plan",
                "plan": {
                    "seeds": seeds,
                    "divergence_slots": 3,
                    "beat_slices": {
                        "claim": "slice-claim",
                        "classical": "slice-classical",
                        "transfer": "slice-transfer",
                        "mechanism": "slice-mechanism",
                        "evidence": "slice-evidence",
                        "frontier": "slice-frontier",
                        "action": "slice-action"
                    },
                    "slice_texts": {
                        "claim": "CLAIM_SLICE_TEXT",
                        "classical": "CLASSICAL_SLICE_TEXT",
                        "transfer": "TRANSFER_SLICE_TEXT",
                        "mechanism": "MECHANISM_SLICE_TEXT",
                        "evidence": "EVIDENCE_SLICE_TEXT",
                        "frontier": "FRONTIER_SLICE_TEXT",
                        "action": "ACTION_SLICE_TEXT"
                    }
                }
            }),
        }],
        card: json!({}),
        board: json!({}),
        process: json!({"key": WORKFLOW_KEY, "version": 1}),
        loops: json!({
            "cores": {
                "item": {
                    "slot": "A",
                    "framing_id": "constraint-first",
                    "argument_from": "Argue from the governing constraint."
                },
                "outputs": []
            }
        }),
        nodes: json!({
            "judge": {"output": {"output": "JUDGE_JSON"}},
            "cores_compose": {"output": {"prompt": "CORES_PROMPT"}}
        }),
        position: 2,
    }
}

fn seeded_divergent() -> Definition {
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
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    envelope
        .workflows
        .into_iter()
        .find(|spec| spec.key == WORKFLOW_KEY)
        .expect("blog.divergent_authoring is seeded")
        .definition
}

/// @verify=BID.1
#[test]
fn writer_prompt_pins_exact_slot_and_framing() {
    for marker in [
        "single capital slot letter",
        "NEVER the article slug",
        "NEVER the slot letter",
        "constraint-first",
        "practitioner-lesson",
        "measured-mechanism",
        "contrarian-case",
        "decision-trajectory",
        "\"slot\": \"A\", \"framing\": \"constraint-first\"",
    ] {
        assert!(
            WRITER_SYSTEM.contains(marker),
            "WRITER_SYSTEM is missing {marker:?}: {WRITER_SYSTEM}"
        );
    }
    for marker in [
        "Your JSON MUST echo these exact identifiers",
        "\"slot\": \"{{loops.cores.item.slot}}\"",
        "\"framing\": \"{{loops.cores.item.framing_id}}\"",
        "never the article slug",
        "never the slot letter",
    ] {
        assert!(
            WRITER_USER.contains(marker),
            "WRITER_USER is missing {marker:?}: {WRITER_USER}"
        );
    }

    let definition = divergent_authoring_definition();
    let node = definition.node("core").expect("core node");
    let template = node.input_template.as_ref().expect("core input template");
    let ctx = template_ctx();
    let resolved = resolve(template, &ctx).expect("core template resolves");
    let system = resolved["messages"][0]["content"]
        .as_str()
        .expect("core system content");
    let user = resolved["messages"][1]["content"]
        .as_str()
        .expect("core user content");
    assert!(system.contains("single capital slot letter"), "{system}");
    assert!(
        system.contains("NEVER the article slug") && system.contains("NEVER the slot letter"),
        "{system}"
    );
    assert!(
        !system.contains("\\{{claim:"),
        "the resolved system loses the template escape: {system}"
    );
    assert!(user.contains("Framing A (constraint-first)"), "{user}");
    assert!(user.contains("\"slot\": \"A\""), "{user}");
    assert!(user.contains("\"framing\": \"constraint-first\""), "{user}");
    assert!(
        user.contains("never the article slug") && user.contains("never the slot letter"),
        "{user}"
    );

    // The seeded workflow mirrors the Rust builder prompts byte-for-byte.
    let seeded = seeded_divergent();
    let seeded_node = seeded.node("core").expect("seeded core node");
    assert_eq!(
        seeded_node.input_template, node.input_template,
        "seeded core prompt drifts from the Rust builder"
    );
}

/// @verify=BID.2
#[test]
fn judge_and_synthesiser_prompts_pin_identifiers() {
    for marker in [
        "Core heading",
        "single capital slot letter",
        "NEVER the framing id",
        "article slug",
        "dossier slice id",
    ] {
        assert!(
            JUDGE_SYSTEM.contains(marker),
            "JUDGE_SYSTEM is missing {marker:?}: {JUDGE_SYSTEM}"
        );
    }
    assert!(
        JUDGE_RUBRIC.contains("Core heading slot ids")
            && JUDGE_RUBRIC.contains("never the framing id"),
        "JUDGE_RUBRIC pins the slot vocabulary: {JUDGE_RUBRIC}"
    );
    for marker in [
        "Every section id in sections MUST be exactly one of claim, classical, transfer, mechanism, evidence, frontier and action",
        "lowercase beat ids",
        "NEVER a slot letter, framing id or article slug",
    ] {
        assert!(
            SYNTHESISER_SYSTEM.contains(marker),
            "SYNTHESISER_SYSTEM is missing {marker:?}: {SYNTHESISER_SYSTEM}"
        );
    }

    // Review prompts were checked for the same confusion: each pins its closed identifier set.
    for (label, prompt, markers) in [
        (
            "EDITOR_SYSTEM",
            EDITOR_SYSTEM,
            &[
                "one of transfer, evidence, first_forty_words",
                "one of pass, fail, unverifiable",
            ][..],
        ),
        (
            "VERIFIER_SYSTEM",
            VERIFIER_SYSTEM,
            &["one of pass, fail, unverifiable"][..],
        ),
        (
            "FIXER_SYSTEM",
            FIXER_SYSTEM,
            &["<the failing beat id>", "<claim ids from the given slice>"][..],
        ),
    ] {
        for marker in markers {
            assert!(
                prompt.contains(marker),
                "{label} is missing {marker:?}: {prompt}"
            );
        }
    }

    let definition = divergent_authoring_definition();
    let seeded = seeded_divergent();
    for id in ["judge", "synthesise"] {
        let node = definition.node(id).unwrap_or_else(|| panic!("{id} node"));
        let seeded_node = seeded
            .node(id)
            .unwrap_or_else(|| panic!("seeded {id} node"));
        assert_eq!(
            seeded_node.input_template, node.input_template,
            "seeded {id} prompt drifts from the Rust builder"
        );
    }
}

/// @verify=BID.3
#[test]
fn live_slug_letter_confusion_is_repaired() {
    let seeds = planned_seeds(3);
    let slug = "visual-management-visible-without-asking";
    let boundary = "write-once storage";
    let falsifier = "a faster non-bottleneck raises throughput";
    let mut cores: Vec<ArgumentCore> = ["A", "B", "C"]
        .iter()
        .map(|letter| core_with(slug, letter, Some(boundary), Some(falsifier)))
        .collect();
    normalize_core_identities(&mut cores, &seeds).expect("the live confusion is repaired");
    let identities: Vec<(&str, &str)> = cores
        .iter()
        .map(|core| (core.slot.as_str(), core.framing.as_str()))
        .collect();
    assert_eq!(
        identities,
        vec![
            ("A", "constraint-first"),
            ("B", "practitioner-lesson"),
            ("C", "measured-mechanism")
        ]
    );

    let prompt = compose_cores(&cores, JUDGE_RUBRIC, JUDGE_PROMPT_BUDGET).expect("composed prompt");
    for heading in [
        "## Core A (constraint-first)",
        "## Core B (practitioner-lesson)",
        "## Core C (measured-mechanism)",
    ] {
        assert!(prompt.contains(heading), "missing {heading:?}: {prompt}");
    }
    assert!(
        !prompt.contains(slug),
        "the judge prompt no longer carries the slug as a Core heading: {prompt}"
    );

    let guard = check_merge_plan(&judgement_over(&["A", "B", "C"]), &cores);
    assert!(
        guard.ok,
        "the repaired cores pass the merge guard: {guard:?}"
    );
    assert_eq!(guard.verdict, MergeVerdict::Pass);
    for slot in ["A", "B", "C"] {
        assert!(
            guard.qualifying_slots.iter().any(|name| name == slot),
            "slot {slot} qualifies: {guard:?}"
        );
    }

    // The swapped identifier case (framing id as slot, slot letter as framing) repairs the same.
    let mut swapped = vec![
        core_with("constraint-first", "A", Some(boundary), Some(falsifier)),
        core_with("practitioner-lesson", "B", Some(boundary), Some(falsifier)),
    ];
    let two = planned_seeds(2);
    normalize_core_identities(&mut swapped, &two).expect("swapped identifiers repair");
    assert_eq!(swapped[0].slot, "A");
    assert_eq!(swapped[0].framing, "constraint-first");
    assert_eq!(swapped[1].slot, "B");
    assert_eq!(swapped[1].framing, "practitioner-lesson");
}

/// @verify=BID.4
#[test]
fn correct_identities_preserved_and_invalid_refused() {
    let seeds = planned_seeds(2);
    let boundary = "write-once storage";
    let falsifier = "a faster non-bottleneck raises throughput";
    let mut cores = vec![
        core_with("A", "constraint-first", Some(boundary), Some(falsifier)),
        core_with("B", "practitioner-lesson", Some(boundary), Some(falsifier)),
    ];
    normalize_core_identities(&mut cores, &seeds).expect("correct identities normalise");
    assert_eq!(cores[0].slot, "A");
    assert_eq!(cores[0].framing, "constraint-first");
    assert_eq!(cores[1].slot, "B");
    assert_eq!(cores[1].framing, "practitioner-lesson");

    // A core count different from the plan seed count is unrecoverable.
    let mut short = vec![core_with(
        "A",
        "constraint-first",
        Some(boundary),
        Some(falsifier),
    )];
    let mismatch = normalize_core_identities(&mut short, &seeds).expect_err("count mismatch");
    assert_eq!(mismatch.code, "core_plan_mismatch");

    // A core naming another planned slot or framing is unrecoverable.
    let mut conflict = vec![
        core_with("B", "practitioner-lesson", Some(boundary), Some(falsifier)),
        core_with("A", "constraint-first", Some(boundary), Some(falsifier)),
    ];
    let refused = normalize_core_identities(&mut conflict, &seeds).expect_err("conflict");
    assert_eq!(refused.code, "core_identity_conflict");

    // Identity repair never hides an unusable core: a missing boundary still disqualifies.
    let one = planned_seeds(1);
    let mut unbounded = vec![core_with(
        "visual-management-visible-without-asking",
        "A",
        None,
        Some(falsifier),
    )];
    normalize_core_identities(&mut unbounded, &one).expect("identity repairs for one seed");
    assert_eq!(unbounded[0].slot, "A");
    let guard = check_merge_plan(&judgement_over(&["A"]), &unbounded);
    assert!(!guard.ok, "an unbounded transfer still fails: {guard:?}");
    assert_eq!(guard.verdict, MergeVerdict::NoQualifyingCore);
    assert_eq!(guard.reasons, vec!["boundary_missing".to_owned()]);
    assert!(guard.qualifying_slots.is_empty());
}

/// @verify=BID.5
#[test]
fn workflow_passes_plan_seeds_to_compose_and_guard() {
    let definition = divergent_authoring_definition();
    let seeded = seeded_divergent();
    let ctx = template_ctx();
    for id in ["cores_compose", "merge_guard"] {
        let node = definition.node(id).unwrap_or_else(|| panic!("{id} node"));
        let template = node
            .input_template
            .as_ref()
            .unwrap_or_else(|| panic!("{id} input template"));
        assert_eq!(
            template.get("plan"),
            Some(&json!("{{steps.1.output.plan.seeds}}")),
            "{id} carries the plan seeds reference"
        );
        let resolved = resolve(template, &ctx).expect("input resolves");
        let plan = resolved["plan"].as_array().expect("resolved plan seeds");
        assert_eq!(plan.len(), 3, "{id} receives the three planned seeds");
        assert_eq!(plan[0]["slot"], json!("A"));
        assert_eq!(plan[0]["framing_id"], json!("constraint-first"));

        let seeded_node = seeded
            .node(id)
            .unwrap_or_else(|| panic!("seeded {id} node"));
        assert_eq!(
            seeded_node.input_template, node.input_template,
            "seeded {id} input drifts from the Rust builder"
        );
    }
}
