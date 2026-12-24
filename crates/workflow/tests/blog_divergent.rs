//! B05 (#1717) — divergent authoring: one to five framings (1..=5), a fresh judge, one gated draft.
//!
//! Each test carries exactly one `@verify=B05.N` tag. The pure engine in
//! [`conveyor_workflow::blog`] holds the three deterministic tools and the workflow document; the
//! seeded YAML is the real published workflow, and `definition_in_seed_matches_the_rust_builder`
//! keeps the two from drifting.

use std::collections::BTreeMap;
use std::path::PathBuf;

use conveyor_domain::template::{StepOutcome, TemplateCtx};
use conveyor_workflow::blog::{
    ArgumentCore, ArticleDraft, AxisScores, BeatAssignment, BeatSource, CORE_BEATS, CoreSection,
    DRAFT_BEATS, DraftSection, FRAMING_CAP, FRAMINGS, FramingsPlanIn, FramingsPlanResult,
    JUDGE_SYSTEM, Judgement, MAX_ANSWER_WORDS, MergeVerdict, PROMPT_OVER_BUDGET, QaPair,
    RUBRIC_AXES, SYNTHESISER_SYSTEM, WORKFLOW_KEY, WRITER_SYSTEM, WRITER_USER, WriterSlice,
    check_merge_plan, check_shape, divergent_authoring_definition, framings_plan,
    render_judge_prompt, render_writer_prompt,
};
use conveyor_workflow::engine::{NodeOutcome, RecordedStatus, RecordedStep};
use conveyor_workflow::scheduler::{Plan, Positions};
use conveyor_workflow::{AGENT_ACTION, Definition, Engine, NodeKindTag, RunStatus};
use uuid::Uuid;

/// One successful recorded step, for the scheduler replays below.
fn recorded(position: u32, node: &str, output: serde_json::Value) -> RecordedStep {
    RecordedStep {
        position,
        node_id: node.to_owned(),
        attempt: 1,
        status: RecordedStatus::Succeeded,
        input: serde_json::json!({}),
        output,
        duration_ms: 0,
        error: None,
        prompt_sha256: None,
        model_ref: None,
    }
}

/// Plan one scheduler tick from a recorded trace (the actions layer's pure half).
fn plan_once(definition: &Definition, rows: &[RecordedStep]) -> Plan {
    let mut engine = Engine::resume(definition, rows).expect("resumes the trace");
    let positions = Positions::new(rows);
    let ctx = TemplateCtx {
        run: serde_json::json!({"id": "run-1", "inputs": {}}),
        steps: rows
            .iter()
            .map(|row| StepOutcome {
                output: row.output.clone(),
            })
            .collect(),
        card: serde_json::json!({}),
        board: serde_json::json!({}),
        process: serde_json::json!({"key": WORKFLOW_KEY, "version": 1}),
        loops: serde_json::json!({}),
        nodes: serde_json::json!({}),
        position: rows.len() + 1,
    };
    conveyor_workflow::scheduler::plan(definition, &mut engine, Uuid::nil(), &ctx, &positions)
        .expect("plans")
}

/// Prove a false guard routes to the terminal `blog.split_refuse` and the run ends `Failed` — never
/// `Succeeded` with every downstream node still Pending.
fn assert_split_fails(definition: &Definition, rows: &[RecordedStep], condition: &str) {
    match plan_once(definition, rows) {
        Plan::Recorded(row) => {
            assert_eq!(row.node_id, condition);
            assert_eq!(
                row.output,
                serde_json::json!(false),
                "the guard took its false branch"
            );
        }
        _ => panic!("expected the guard {condition} to be recorded"),
    }
    let mut stopped = rows.to_vec();
    stopped.push(recorded(
        rows.len() as u32 + 1,
        condition,
        serde_json::json!(false),
    ));
    match plan_once(definition, &stopped) {
        Plan::Execute(request) => {
            assert_eq!(
                request.node_id, "split_refuse",
                "a false guard must reach the terminal refusal"
            );
        }
        _ => panic!("expected the graph to run split_refuse on the false branch"),
    }
    let mut refused = stopped;
    let mut failed = recorded(
        rows.len() as u32 + 2,
        "split_refuse",
        serde_json::json!(null),
    );
    failed.status = RecordedStatus::Failed;
    refused.push(failed);
    match plan_once(definition, &refused) {
        Plan::Finished(status) => assert_eq!(status, RunStatus::Failed),
        _ => panic!("expected the run to end Failed at split_refuse"),
    }
}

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
fn framings_write_only_the_core() {
    let plan = match framings_plan(&input(3)) {
        FramingsPlanResult::Plan { plan } => plan,
        other => panic!("a three-framing commission must produce a plan: {other:?}"),
    };
    assert_eq!(plan.seeds.len(), 3, "seeds A, B and C");
    let slot_ids: Vec<&str> = plan.seeds.iter().map(|slot| slot.slot.as_str()).collect();
    assert_eq!(slot_ids, ["A", "B", "C"]);
    for beat in CORE_BEATS {
        assert!(plan.beat_slices.contains_key(beat), "slice for {beat}");
    }

    // Each framing's core carries exactly the four core beats, in order.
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

    // R06: the framings fan out into one loop (`cores`) whose body is one writer agent (`core`).
    let definition = divergent_authoring_definition();
    let loop_node = definition
        .node("cores")
        .expect("the cores loop is declared");
    assert_eq!(loop_node.kind, NodeKindTag::Loop);
    assert_eq!(
        loop_node.items,
        Some(serde_json::json!("{{steps.1.output.plan.seeds}}"))
    );
    assert_eq!(loop_node.max_iterations, Some(FRAMING_CAP));
    let body = definition
        .node("core")
        .expect("the loop body writer is declared");
    assert_eq!(body.action.as_deref(), Some(AGENT_ACTION));
    assert!(
        definition.edges.iter().any(|edge| edge.from == "cores"
            && edge.to == "core"
            && edge.when.map(|when| when.as_str()) == Some("each")),
        "cores enters its body once per seed"
    );

    // The single writer prompt binds its own seed and the four core-beat slice ids.
    let user_prompt = definition
        .node("core")
        .and_then(|node| node.input_template.as_ref())
        .and_then(|input| input.get("messages"))
        .and_then(|messages| messages.get(1))
        .and_then(|message| message.get("content"))
        .and_then(serde_json::Value::as_str)
        .expect("core has a writer user prompt")
        .to_owned();
    assert!(user_prompt.contains("{{loops.cores.item.slot}}"));
    assert!(user_prompt.contains("{{loops.cores.item.argument_from}}"));

    // The five framings differ in substance, not just in the slot label.
    let mut guidance: Vec<&str> = FRAMINGS
        .iter()
        .map(|(_, _, argument_from)| *argument_from)
        .collect();
    let declared = guidance.len();
    guidance.sort_unstable();
    guidance.dedup();
    assert_eq!(
        guidance.len(),
        declared,
        "every framing argues from something distinct"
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
/// @verify=R06.2 — a commission above the frame cap (six requested, five allowed) is a typed
/// split: NEEDS-SPLIT carrying requested and cap, and no writer/judge/synthesiser starts.
#[test]
fn above_cap_framing_returns_needs_split() {
    // R06 lifted the cap to five; above five is still a terminal split, never a partial batch.
    let result = framings_plan(&input(6));
    assert!(result.is_needs_split());
    assert!(
        !result.is_plan(),
        "no plan, so no writer/judge/synthesiser starts"
    );
    match &result {
        FramingsPlanResult::NeedsSplit { requested, cap } => {
            assert_eq!(*requested, 6);
            assert_eq!(*cap, FRAMING_CAP);
        }
        other => panic!("an above-cap request returns NEEDS-SPLIT: {other:?}"),
    }
    assert_eq!(FRAMING_CAP, 5);

    // The workflow's loop caps at five and no writer runs off a needs_split plan.
    let definition = divergent_authoring_definition();
    assert_eq!(
        definition
            .node("cores")
            .and_then(|node| node.max_iterations),
        Some(5)
    );

    // Genuine terminal refusal: with a needs_split framings output the guard condition is false,
    // the graph runs `blog.split_refuse`, and the run ends Failed — no loop, judge or synthesiser
    // step executes and the run is never reported Succeeded.
    let rows = [recorded(
        1,
        "framings",
        serde_json::to_value(&result).expect("serialises"),
    )];
    assert_split_fails(&definition, &rows, "framings.ok");
}

/// @verify=B05.3
#[test]
fn fresh_judge_ranks_cores() {
    let cores = [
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
    assert_eq!(agent_nodes, ["core", "judge", "synthesise"]);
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
    let cores = [core(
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
    // The guard's ok:false takes merge.ok's false branch to the terminal `merge_refuse`; the
    // synthesiser is only on the true branch, so a rejected core never reaches a draft.
    let definition = divergent_authoring_definition();
    assert!(definition.edges.iter().any(|edge| edge.from == "merge.ok"
        && edge.to == "merge_refuse"
        && edge.when.map(|when| when.as_str()) == Some("false")));
    assert!(
        !definition
            .edges
            .iter()
            .any(|edge| edge.from == "merge.ok" && edge.to == "shape_guard")
    );
    assert!(definition.edges.iter().any(|edge| edge.from == "merge.ok"
        && edge.to == "synthesise"
        && edge.when.map(|when| when.as_str()) == Some("true")));
}

/// @verify=B05.6
#[test]
fn claim_falsifier_missing_rejected() {
    let cores = [core("A", Some("write-once storage"), None)];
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
    // No falsifier is not publishable; merge.ok's false branch stops at the terminal
    // `merge_refuse`, so no draft reaches the review handoff.
    let definition = divergent_authoring_definition();
    assert!(definition.edges.iter().any(|edge| edge.from == "merge.ok"
        && edge.to == "merge_refuse"
        && edge.when.map(|when| when.as_str()) == Some("false")));
    assert!(
        !definition
            .edges
            .iter()
            .any(|edge| edge.from == "merge.ok" && edge.to == "shape_guard")
    );
    assert!(definition.edges.iter().any(|edge| edge.from == "merge.ok"
        && edge.to == "synthesise"
        && edge.when.map(|when| when.as_str()) == Some("true")));
}

/// @verify=B05.7
/// @verify=R06.3 — an over-budget composed prompt is refused with the typed `prompt_over_budget`
/// error before the agent runs; this test drives the shared prompt-budget refusal.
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

/// @verify=BRO.11
#[test]
fn authoring_prompts_require_json_contracts() {
    for prompt in [WRITER_SYSTEM, JUDGE_SYSTEM, SYNTHESISER_SYSTEM] {
        assert!(prompt.contains("Return ONLY one JSON object"), "{prompt}");
        assert!(prompt.contains("no prose"), "{prompt}");
        assert!(prompt.contains("no code fences"), "{prompt}");
    }
    for key in [
        "\"slot\"",
        "\"framing\"",
        "\"sections\"",
        "\"boundary\"",
        "\"falsifier\"",
    ] {
        assert!(WRITER_SYSTEM.contains(key), "writer shape names {key}");
    }
    for key in [
        "\"ranking\"",
        "\"scores\"",
        "\"disqualifications\"",
        "\"merge_plan\"",
        "\"reconciliation_notes\"",
    ] {
        assert!(JUDGE_SYSTEM.contains(key), "judge shape names {key}");
    }
    for beat in DRAFT_BEATS {
        assert!(JUDGE_SYSTEM.contains(beat), "judge shape names beat {beat}");
        assert!(
            SYNTHESISER_SYSTEM.contains(beat),
            "synthesiser shape names beat {beat}"
        );
    }
    for key in ["\"sections\"", "\"questions\""] {
        assert!(SYNTHESISER_SYSTEM.contains(key), "synth shape names {key}");
    }
    assert!(WRITER_USER.contains("JSON ArgumentCore"));
    assert!(WRITER_USER.contains("no code fences"));
    let definition = divergent_authoring_definition();
    let synthesiser = definition
        .nodes
        .iter()
        .find(|node| node.id == "synthesise")
        .expect("synthesiser node");
    let template = synthesiser
        .input_template
        .as_ref()
        .expect("synthesise input template");
    let user = template["messages"][1]["content"]
        .as_str()
        .expect("synthesiser user content");
    assert!(user.contains("JSON ArticleDraft"), "{user}");
    assert!(user.contains("no code fences"), "{user}");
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
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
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
                    node.input_template.clone(),
                    node.predicate.clone(),
                    node.items.clone(),
                    node.max_iterations,
                    node.on_error.clone(),
                    node.max_attempts,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shape(&seeded),
        shape(&rust),
        "node ids/kinds/actions/timeouts/input_templates/predicates/loop fields drift"
    );
    assert_eq!(seeded.edges, rust.edges, "edges drift");
}

/// A split framings plan is a terminal refusal: the run ends Failed at `blog.split_refuse`, and no
/// writer, judge, synthesiser or shape guard runs.
#[test]
fn a_split_framings_plan_fails_the_run() {
    let definition = divergent_authoring_definition();
    let mut engine = Engine::new(&definition).expect("the authoring graph has one start");
    let mut emitted = Vec::new();
    let status;
    loop {
        let advance = engine.advance(&definition);
        if advance.status.is_terminal() {
            status = advance.status;
            break;
        }
        let Some(step) = advance.steps.first() else {
            status = advance.status;
            break;
        };
        let id = step.node_id.clone();
        emitted.push(id.clone());
        match id.as_str() {
            "framings.ok" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::Condition(false)))
                .expect("advance"),
            "split_refuse" => engine
                .failed(&definition, &id, "needs_split")
                .expect("advance"),
            _ => engine.succeeded(&definition, &id, None).expect("advance"),
        }
    }
    assert_eq!(status, RunStatus::Failed, "{emitted:?}");
    assert!(
        emitted.contains(&"split_refuse".to_string()),
        "the split reaches the terminal refusal node: {emitted:?}"
    );
    assert!(
        !emitted.iter().any(|id| id == "synthesise"),
        "no synthesiser runs on a split: {emitted:?}"
    );
    assert!(
        !emitted.iter().any(|id| id == "shape_guard"),
        "no draft is shaped on a split: {emitted:?}"
    );
}

/// Drive the authoring graph with a scripted merge verdict: `merge_ok` selects the merge guard's
/// outcome. Conditions and the loop are supplied by hand, so the graph runs without a model.
fn drive_merge(merge_ok: bool) -> (Vec<String>, RunStatus) {
    let definition = divergent_authoring_definition();
    let mut engine = Engine::new(&definition).expect("the authoring graph has one start");
    let mut emitted = Vec::new();
    loop {
        let advance = engine.advance(&definition);
        if advance.status.is_terminal() {
            return (emitted, advance.status);
        }
        let Some(step) = advance.steps.first() else {
            return (emitted, advance.status);
        };
        let id = step.node_id.clone();
        emitted.push(id.clone());
        match id.as_str() {
            "framings.ok" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::Condition(true)))
                .expect("advance"),
            "cores" => engine
                .succeeded(
                    &definition,
                    &id,
                    Some(NodeOutcome::LoopItems(vec![serde_json::json!({
                        "slot": "A",
                        "framing_id": "A"
                    })])),
                )
                .expect("advance"),
            "merge.ok" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::Condition(merge_ok)))
                .expect("advance"),
            "merge_refuse" => engine
                .failed(&definition, &id, "merge_disqualified")
                .expect("advance"),
            _ => engine.succeeded(&definition, &id, None).expect("advance"),
        }
    }
}

/// A disqualified merge plan is a terminal refusal: the run ends Failed at `merge_refuse`, and no
/// synthesiser or render runs.
#[test]
fn a_disqualified_merge_fails_the_run() {
    let (emitted, status) = drive_merge(false);
    assert_eq!(status, RunStatus::Failed, "{emitted:?}");
    assert!(
        emitted.contains(&"merge_refuse".to_string()),
        "the disqualified merge reaches the terminal refusal node: {emitted:?}"
    );
    assert!(
        !emitted.iter().any(|id| id == "synthesise"),
        "no synthesiser runs on a disqualified merge: {emitted:?}"
    );
    assert!(
        !emitted.iter().any(|id| id == "render"),
        "nothing renders on a disqualified merge: {emitted:?}"
    );
}

/// A qualifying merge plan still runs the synthesiser; the refusal branch is not taken.
#[test]
fn a_qualifying_merge_reaches_the_synthesiser() {
    let (emitted, status) = drive_merge(true);
    assert!(
        emitted.contains(&"synthesise".to_string()),
        "a qualifying plan reaches the synthesiser: {emitted:?}"
    );
    assert!(
        !emitted.iter().any(|id| id == "merge_refuse"),
        "a qualifying plan never reaches the refusal node: {emitted:?}"
    );
    assert_eq!(status, RunStatus::Succeeded, "{emitted:?}");
}

/// R01 (#1941): the shape guard gate sits before the render node; the render node is the
/// synthesiser's terminal hand-off so the child's last output is the `RenderOut`.
#[test]
fn render_node_follows_the_synthesiser() {
    let definition = divergent_authoring_definition();
    let render = definition
        .node("render")
        .expect("the render node is declared");
    assert_eq!(
        render.action.as_deref(),
        Some("blog.render"),
        "the render node calls blog.render"
    );
    assert!(
        definition
            .edges
            .iter()
            .any(|edge| edge.from == "synthesise" && edge.to == "shape_guard"),
        "synthesise feeds shape_guard"
    );
    assert!(
        definition
            .edges
            .iter()
            .any(|edge| edge.from == "shape_guard" && edge.to == "render"),
        "shape_guard feeds render"
    );
    assert!(
        !definition
            .edges
            .iter()
            .any(|edge| edge.from == "synthesise" && edge.to == "render"),
        "synthesise no longer edges directly to render"
    );
    assert!(
        !definition
            .edges
            .iter()
            .any(|edge| edge.from == "render" && edge.to == "shape_guard"),
        "render no longer precedes shape_guard"
    );
    assert!(
        definition.nodes.last().map(|node| node.id.as_str()) == Some("render"),
        "render is the last node"
    );
}
