//! R08 (#1979) — review converges claim by claim.
//!
//! R08.1 drives the real `blog.review` definition through the engine with a claim map of six
//! unresolved sentences: six fresh verifier rows run, each bound to one sentence and only its own
//! candidates. R08.4 parses the seeded catalogue and proves the seeded graph is the Rust builder
//! and is startable.

use std::collections::BTreeSet;
use std::path::PathBuf;

use conveyor_blog::{Candidate, ClaimMapResult, ClaimState, SentenceMapping};
use conveyor_domain::template::{StepOutcome, TemplateCtx};
use conveyor_workflow::blog::{
    ArgumentCore, AxisScores, BeatAssignment, BeatSource, CORE_BEATS, Commission, CoreSection,
    DRAFT_BEATS, FRAMING_CAP, FramingsPlanIn, FramingsPlanResult, Judgement, MergeVerdict,
    check_merge_plan, divergent_authoring_definition, framings_plan,
};
use conveyor_workflow::blog_review::{
    ReviewConvergeIn, ReviewPlanIn, WORKFLOW_KEY, review_converge, review_definition, review_plan,
};
use conveyor_workflow::engine::NodeOutcome;
use conveyor_workflow::scheduler::{HostResult, Plan, Positions};
use conveyor_workflow::{Definition, Engine, RunStatus};
use serde_json::{Value, json};
use uuid::Uuid;

fn sentence(state: ClaimState, index: usize) -> SentenceMapping {
    SentenceMapping {
        text: format!("unresolved claim sentence {index}"),
        state,
        claim_id: None,
        artefact: None,
        candidates: vec![
            Candidate {
                kind: "artefact".to_owned(),
                id: Some(format!("c{index:012}")),
                text: format!("candidate evidence {index}"),
                date: Some("2026-12-06".to_owned()),
                note: None,
            },
            Candidate {
                kind: "artefact".to_owned(),
                id: Some(format!("d{index:012}")),
                text: format!("second candidate {index}"),
                date: Some("2026-12-07".to_owned()),
                note: None,
            },
        ],
        reason: None,
    }
}

/// A claim map with six unresolved, one resolved and one failed (open-question) sentence.
fn claim_map_output() -> ClaimMapResult {
    let mut sentences: Vec<SentenceMapping> = (1..=6)
        .map(|index| sentence(ClaimState::Unresolved, index))
        .collect();
    sentences.push(SentenceMapping {
        text: "a resolved claim sentence".to_owned(),
        state: ClaimState::Resolved,
        claim_id: Some("c000000000099".to_owned()),
        artefact: None,
        candidates: Vec::new(),
        reason: None,
    });
    sentences.push(SentenceMapping {
        text: "a claim answered only by an open question".to_owned(),
        state: ClaimState::Failed,
        claim_id: None,
        artefact: None,
        candidates: vec![Candidate {
            kind: "open_question".to_owned(),
            id: None,
            text: "is this true?".to_owned(),
            date: None,
            note: None,
        }],
        reason: Some("answered_from_open_question".to_owned()),
    });
    ClaimMapResult {
        slug: "r08".to_owned(),
        sentences,
        slice_claim_ids: (1..=6).map(|index| format!("c{index:012}")).collect(),
        verbatim_claims: "none".to_owned(),
    }
}

fn ctx(inputs: &Value, rows: &[conveyor_workflow::engine::RecordedStep]) -> TemplateCtx {
    TemplateCtx {
        run: json!({"id": "run-review-1", "inputs": inputs}),
        steps: rows
            .iter()
            .map(|row| StepOutcome {
                output: row.output.clone(),
            })
            .collect(),
        card: json!({}),
        board: json!({}),
        process: json!({"key": WORKFLOW_KEY, "version": 1}),
        loops: json!({}),
        nodes: json!({}),
        position: rows.len() + 1,
    }
}

/// @verify=R08.1
#[test]
fn one_verifier_per_sentence() {
    let definition = review_definition();
    let mut engine = Engine::new(&definition).expect("the review definition starts");

    let map = claim_map_output();
    let map_value = serde_json::to_value(&map).expect("the claim map serialises");
    let plan_value = serde_json::to_value(review_plan(&ReviewPlanIn {
        sentences: map.sentences.clone(),
        cleared: Vec::new(),
    }))
    .expect("the plan serialises");
    assert_eq!(plan_value["count"], 6, "six unresolved sentences");

    let beat_map: serde_json::Map<String, Value> = DRAFT_BEATS
        .iter()
        .map(|beat| ((*beat).to_owned(), json!(format!("the {beat} beat"))))
        .collect();
    let beat_slices: serde_json::Map<String, Value> = DRAFT_BEATS
        .iter()
        .map(|beat| ((*beat).to_owned(), json!(format!("slice-{beat}"))))
        .collect();
    let inputs = json!({
        "vocabulary": {},
        "article": {
            "slug": "r08",
            "source": "unused by the host",
            "og_cards": ["blog-r08"],
            "dossier_present": true
        },
        "slug": "r08",
        "body": "the article body",
        "dossier_toml": "unused by the host",
        "writer_run": "run-authoring-1",
        "sections": {"order": DRAFT_BEATS, "beats": Value::Object(beat_map)},
        "beat_slices": beat_slices,
        "contract": {
            "sources": "msp-5",
            "evidence": "measured",
            "rqs": "RQ-1:supports",
            "published": "2026-12-09"
        },
        "questions": [
            {"question": "Q1?", "answer": "A1."},
            {"question": "Q2?", "answer": "A2."},
            {"question": "Q3?", "answer": "A3."}
        ],
    });

    let mut rows: Vec<conveyor_workflow::engine::RecordedStep> = Vec::new();
    let mut verifier_inputs: Vec<(u32, Value)> = Vec::new();
    let mut converge_input: Option<Value> = None;

    for _ in 0..512 {
        let ctx = ctx(&inputs, &rows);
        let positions = Positions::new(&rows);
        let plan = conveyor_workflow::scheduler::plan(
            &definition,
            &mut engine,
            Uuid::nil(),
            &ctx,
            &positions,
        )
        .expect("plans a step");

        match plan {
            Plan::Execute(request) => {
                let output = match request.node_id.as_str() {
                    "check" => json!({
                        "slug": "r08",
                        "ok": true,
                        "findings": [],
                        "evidence": {"first_40_words": "the first forty words"}
                    }),
                    "claim_map" => map_value.clone(),
                    "review_plan" => plan_value.clone(),
                    "editor" => json!({
                        "output": serde_json::to_string(&json!({
                            "row": "transfer",
                            "verdict": "pass",
                            "quote": "a judged sentence",
                            "reason": "the row is met"
                        }))
                        .expect("editor verdict")
                    }),
                    "certify" => json!({"publication_state": "pass", "accepted": true}),
                    "verify" => {
                        let iteration = request
                            .iteration
                            .expect("a body node carries its iteration");
                        verifier_inputs.push((iteration, request.input.clone()));
                        // One pass verdict per sentence, as the model returns it.
                        let verdict = json!({
                            "sentence": map.sentences[(iteration - 1) as usize].text,
                            "verdict": "pass",
                            "reason": "",
                        });
                        json!({"output": serde_json::to_string(&verdict).expect("verdict")})
                    }
                    "converge" => {
                        converge_input = Some(request.input.clone());
                        let input =
                            serde_json::from_value::<ReviewConvergeIn>(request.input.clone())
                                .expect("the converge input resolves");
                        serde_json::to_value(review_converge(&input)).expect("converge output")
                    }
                    id if id.starts_with("fix") => json!({"output": "{}"}),
                    id if id.starts_with("apply") => {
                        let beat_map: serde_json::Map<String, Value> = DRAFT_BEATS
                            .iter()
                            .map(|beat| ((*beat).to_owned(), json!(format!("the {beat} beat"))))
                            .collect();
                        json!({
                            "sections": {"order": DRAFT_BEATS, "beats": Value::Object(beat_map)},
                            "changed_beats": [],
                            "unchanged_beats": [],
                            "progressed": true
                        })
                    }
                    id if id.starts_with("render") => json!({
                        "html": "<main id=\"main\"></main>",
                        "sha256": "sha-r08",
                        "document_id": format!("doc-{id}"),
                    }),
                    id if id.starts_with("check") => json!({
                        "slug": "r08",
                        "ok": true,
                        "findings": [],
                        "evidence": {"first_40_words": "the first forty words"},
                    }),
                    // The first recheck passes, so no second fix runs and `render_final1` ends
                    // the seeded graph as the last succeeded output.
                    id if id.starts_with("recheck") => json!({
                        "state": {"attempts": 1, "last": null, "passed": true},
                        "decision": "Passed",
                    }),
                    _ => json!({"output": "PASS"}),
                };
                let row = conveyor_workflow::scheduler::apply(
                    &definition,
                    &mut engine,
                    &request,
                    HostResult::succeeded(output),
                )
                .expect("applies the outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => {
                rows.push(row);
            }
            Plan::Finished(status) => {
                assert_eq!(status, RunStatus::Succeeded);
                break;
            }
            other => panic!("unexpected plan {other:?}"),
        }
    }

    assert_eq!(
        verifier_inputs.len(),
        6,
        "six fresh verifier rows exist, one per unresolved sentence; resolved and failed \
         sentences are not re-verified"
    );

    let planned = claim_map_output();
    let items: Vec<&SentenceMapping> = planned
        .sentences
        .iter()
        .filter(|sentence| sentence.state == ClaimState::Unresolved)
        .collect();

    for (iteration, input) in &verifier_inputs {
        let item = items[(*iteration as usize) - 1];
        let prompt = input["messages"][1]["content"]
            .as_str()
            .expect("the verifier's user prompt is a string");
        assert!(
            prompt.contains(&item.text),
            "iteration {iteration} carries its own sentence"
        );
        for candidate in &item.candidates {
            assert!(
                prompt.contains(&candidate.text),
                "iteration {iteration} carries its own candidate {}",
                candidate.text
            );
        }
        for other in &items {
            if other.text == item.text {
                continue;
            }
            assert!(
                !prompt.contains(&other.text),
                "iteration {iteration} leaks another sentence"
            );
            for candidate in &other.candidates {
                assert!(
                    !prompt.contains(&candidate.text),
                    "iteration {iteration} leaks another sentence's candidate"
                );
            }
        }
    }

    let converge_input = converge_input.expect("converge executed after the loop");
    assert_eq!(
        converge_input["verdicts"]
            .as_array()
            .expect("the loop outputs resolve into an array")
            .len(),
        6,
        "the loop collected one verdict per sentence"
    );
}

/// @verify=R08.4
#[test]
fn review_is_seeded_and_startable() {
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
        .expect("blog.review is seeded")
        .definition
        .clone();
    let rust = review_definition();

    // The seeded graph is startable: one start and a valid loop entry.
    Engine::new(&seeded).expect("the seeded blog.review is startable");
    assert!(
        !conveyed_loop_ids(&seeded).is_empty(),
        "the seeded graph carries the sentence loop"
    );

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
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shape(&seeded),
        shape(&rust),
        "node ids/kinds/actions/timeouts/input_templates/predicates/items drift"
    );
    assert_eq!(seeded.edges, rust.edges, "edges drift");
}

fn conveyed_loop_ids(definition: &Definition) -> BTreeSet<String> {
    definition
        .nodes
        .iter()
        .filter(|node| node.kind == conveyor_workflow::definition::NodeKindTag::Loop)
        .map(|node| node.id.clone())
        .collect()
}

// ── R06: the variable-N fan-out ──────────────────────────────────────────────────────────

fn fanout_core(slot: &str, boundary: Option<&str>, falsifier: Option<&str>) -> ArgumentCore {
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

fn fanout_judgement(selected: &str, slots: &[&str]) -> Judgement {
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
        ranking: slots.iter().map(|slot| (*slot).to_owned()).collect(),
        scores: slots
            .iter()
            .map(|slot| ((*slot).to_owned(), scores.clone()))
            .collect(),
        disqualifications: Vec::new(),
        merge_plan,
        reconciliation_notes: String::new(),
    }
}

/// @verify=R06.4 — the merge guard derives its slot vocabulary from the collected cores: with five
/// cores it inspects all five, disqualifies a core with no boundary or falsifier, and refuses a
/// slot that is not in that set (`slot_unknown`), never a fixed A/B/C list.
#[test]
fn merge_guard_sees_n_cores() {
    let cores = vec![
        fanout_core(
            "A",
            Some("write-once storage"),
            Some("a faster non-bottleneck raises throughput"),
        ),
        fanout_core(
            "B",
            Some("the licence boundary"),
            Some("a cheaper licence changes the bound"),
        ),
        fanout_core(
            "C",
            Some("the queue depth"),
            Some("a shallower queue raises throughput"),
        ),
        fanout_core(
            "D",
            Some("the cache size"),
            Some("a smaller cache raises throughput"),
        ),
        fanout_core("E", None, None),
    ];
    assert_eq!(cores.len(), 5);

    // Each of the four bounded, falsifiable cores is visible to the guard and qualifies.
    for slot in ["A", "B", "C", "D"] {
        let result = check_merge_plan(&fanout_judgement(slot, &["A", "B", "C", "D", "E"]), &cores);
        assert!(result.ok, "{slot} qualifies: {result:?}");
        // One entry per selected core beat, all naming the same slot.
        assert!(
            !result.qualifying_slots.is_empty()
                && result.qualifying_slots.iter().all(|name| name == slot),
            "{slot}: {result:?}"
        );
        assert!(result.disqualifications.is_empty(), "{slot}: {result:?}");
    }

    // E carries neither a boundary nor a falsifier: the guard inspects the fifth core among the
    // five and disqualifies it, so no synthesiser start is licensed by that selection.
    let bad = check_merge_plan(&fanout_judgement("E", &["A", "B", "C", "D", "E"]), &cores);
    assert!(!bad.ok, "{bad:?}");
    assert_eq!(bad.verdict, MergeVerdict::NoQualifyingCore);
    assert_eq!(bad.reasons, vec!["boundary_missing".to_owned()]);
    assert!(
        bad.disqualifications
            .iter()
            .any(|entry| entry.slot == "E" && entry.reason == "boundary_missing"),
        "{bad:?}"
    );
    assert!(bad.qualifying_slots.is_empty(), "{bad:?}");

    // The vocabulary is the five collected cores, not a fixed list: a sixth slot is
    // `slot_unknown`, which proves E was resolved against the passed set.
    let unknown = check_merge_plan(&fanout_judgement("F", &["A", "B", "C", "D", "E"]), &cores);
    assert_eq!(unknown.reasons, vec!["slot_unknown".to_owned()]);
}

fn fanout_input(requested: u32) -> FramingsPlanIn {
    let mut beat_slices = std::collections::BTreeMap::new();
    for beat in DRAFT_BEATS {
        beat_slices.insert((*beat).to_owned(), format!("slice-{beat}"));
    }
    FramingsPlanIn {
        commission: Commission {
            series: "origins".to_owned(),
            audience: "engineering leaders".to_owned(),
            word_target: 1800,
            requested_framings: requested,
        },
        outline:
            "1. Claim\n2. Classical\n3. Transfer\n4. Mechanism\n5. Evidence\n6. Frontier\n7. Action"
                .to_owned(),
        beat_slices,
    }
}

/// Drive the authoring graph with a single seed: the loop body runs once, then the composer, judge
/// and synthesiser follow.
fn drive_one_framing() -> (Vec<String>, RunStatus) {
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
                    Some(NodeOutcome::LoopItems(vec![json!({
                        "slot": "A",
                        "framing_id": "A"
                    })])),
                )
                .expect("advance"),
            "merge.ok" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::Condition(true)))
                .expect("advance"),
            _ => engine.succeeded(&definition, &id, None).expect("advance"),
        }
    }
}

/// @verify=R06.5 — a one-framing commission is explicit: one seed, one writer iteration, one core,
/// and the judge and synthesiser still run; the plan records one divergence slot.
#[test]
fn one_framing_is_explicit() {
    let plan = match framings_plan(&fanout_input(1)) {
        FramingsPlanResult::Plan { plan } => plan,
        other => panic!("a one-framing commission must produce a plan: {other:?}"),
    };
    assert_eq!(
        plan.divergence_slots, 1,
        "the plan records one divergence slot"
    );
    assert_eq!(plan.seeds.len(), 1);
    assert_eq!(plan.seeds[0].slot, "A");

    // The loop binds the plan's seeds, so one seed is one writer iteration (the cap is not a
    // floor); the judge and synthesiser are downstream of the same composer either way.
    let definition = divergent_authoring_definition();
    assert_eq!(
        definition.node("cores").and_then(|node| node.items.clone()),
        Some(json!("{{steps.1.output.plan.seeds}}"))
    );
    assert_eq!(
        definition
            .node("cores")
            .and_then(|node| node.max_iterations),
        Some(FRAMING_CAP)
    );

    let (emitted, status) = drive_one_framing();
    assert_eq!(status, RunStatus::Succeeded, "{emitted:?}");
    assert_eq!(
        emitted.iter().filter(|id| id.as_str() == "core").count(),
        1,
        "one writer iteration: {emitted:?}"
    );
    for node in ["cores_compose", "judge", "synthesise"] {
        assert!(
            emitted.iter().any(|id| id == node),
            "{node} runs after the single core: {emitted:?}"
        );
    }
}

/// @verify=BLR.4 — the verifier verdict parses model text through the shared strict extractor:
/// fenced `json`/unlabelled blocks and prose-wrapped objects with incidental citations pass, and
/// malformed or non-object text still fails the sentence.
#[test]
fn verifier_verdict_accepts_fenced_and_prose_json() {
    let sentences: Vec<SentenceMapping> = (1..=3)
        .map(|index| sentence(ClaimState::Unresolved, index))
        .collect();
    let verdicts = vec![
        json!({
            "output": "```json\n{\"sentence\":\"unresolved claim sentence 1\",\"verdict\":\"pass\",\"reason\":\"artefact one\"}\n```"
        }),
        json!({
            "output": "As shown in [1], the verdict is {\"sentence\":\"unresolved claim sentence 2\",\"verdict\":\"pass\",\"reason\":\"artefact two\"}."
        }),
        json!({
            "output": "Result:\n```\n{\"sentence\":\"unresolved claim sentence 3\",\"verdict\":\"pass\",\"reason\":\"artefact three\"}\n```\nDone."
        }),
    ];
    let out = review_converge(&ReviewConvergeIn {
        sentences: sentences.clone(),
        verdicts,
        cleared: Vec::new(),
    });
    assert!(out.ok, "all wrapped verdicts pass: {:?}", out.failing);
    assert_eq!(out.resolved, 3);

    for (label, output) in [
        (
            "malformed",
            "```json\n{\"sentence\": \"x\", \"verdict\": }\n```",
        ),
        ("non-object", "```json\n[\"not\", \"an\", \"object\"]\n```"),
        ("scalar", "42"),
    ] {
        let out = review_converge(&ReviewConvergeIn {
            sentences: vec![sentence(ClaimState::Unresolved, 1)],
            verdicts: vec![json!({"output": output})],
            cleared: Vec::new(),
        });
        assert!(!out.ok, "{label}: a bad verdict must fail the sentence");
        assert_eq!(out.failing.len(), 1, "{label}: {:?}", out.failing);
        assert!(
            out.failing[0].reason.contains("did not parse"),
            "{label}: the reason names the parse failure: {}",
            out.failing[0].reason
        );
    }
}
