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
use conveyor_workflow::blog_review::{
    ReviewConvergeIn, ReviewPlanIn, WORKFLOW_KEY, review_converge, review_definition, review_plan,
};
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
            },
            Candidate {
                kind: "artefact".to_owned(),
                id: Some(format!("d{index:012}")),
                text: format!("second candidate {index}"),
                date: Some("2026-12-07".to_owned()),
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
        }],
        reason: Some("answered_from_open_question".to_owned()),
    });
    ClaimMapResult {
        slug: "r08".to_owned(),
        sentences,
        slice_claim_ids: (1..=6).map(|index| format!("c{index:012}")).collect(),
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
    }))
    .expect("the plan serialises");
    assert_eq!(plan_value["count"], 6, "six unresolved sentences");

    let inputs = json!({
        "vocabulary": {},
        "article": {},
        "slug": "r08",
        "body": "the article body",
        "dossier_toml": "unused by the host",
        "writer_run": "run-authoring-1",
        "sections": {"order": [], "beats": {}},
        "failing_beat": "transfer",
        "dossier_slice": "the sliced dossier",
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
                    "check" => json!({"evidence": {"first_40_words": "the first forty words"}}),
                    "claim_map" => map_value.clone(),
                    "review_plan" => plan_value.clone(),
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
                    id if id.starts_with("apply") => json!({"sections": {}, "changed_beats": []}),
                    id if id.starts_with("recheck") => {
                        json!({"state": {}, "decision": "terminal"})
                    }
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
