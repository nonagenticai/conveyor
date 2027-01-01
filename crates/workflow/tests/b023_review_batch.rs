//! B-023 review convergence: every failing beat is targeted and fixed in a round, and an unchanged
//! fixer round fails fast instead of looping identical text.

use std::collections::BTreeMap;

use conveyor_blog::{
    ArticleSections, Attempt, ClaimMapResult, ClaimState, EditorVerdict, FixerRequest, RecheckLoop,
    SentenceMapping, Verdict, apply_fixer, changed_beats,
};
use conveyor_domain::template::{StepOutcome, TemplateCtx};
use conveyor_workflow::blog_review::{
    ReviewConvergeIn, ReviewPlanIn, review_converge, review_definition, review_plan,
};
use conveyor_workflow::definition::Definition;
use conveyor_workflow::engine::{Engine, RecordedStep, RunStatus};
use conveyor_workflow::scheduler::{HostResult, Plan, Positions, apply, plan as sched_plan};
use serde_json::{Value, json};
use uuid::Uuid;

const BEATS: [&str; 6] = [
    "classical",
    "transfer",
    "mechanism",
    "evidence",
    "frontier",
    "action",
];

fn beat_sentence(beat: &str) -> String {
    format!("The {beat} sentence is a failing assertion.")
}

fn initial_sections() -> ArticleSections {
    let mut beats = BTreeMap::new();
    beats.insert(
        "claim".to_owned(),
        "Conveyor makes work visible without asking.".to_owned(),
    );
    for beat in BEATS {
        beats.insert(beat.to_owned(), beat_sentence(beat));
    }
    ArticleSections {
        order: [
            "claim",
            "classical",
            "transfer",
            "mechanism",
            "evidence",
            "frontier",
            "action",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        beats,
    }
}

fn review_inputs(sections: &ArticleSections) -> Value {
    let body = sections
        .order
        .iter()
        .filter_map(|beat| sections.beats.get(beat))
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n\n");
    let beat_slices: BTreeMap<String, String> = sections
        .order
        .iter()
        .map(|beat| (beat.clone(), format!("slice-{beat}")))
        .collect();
    json!({
        "vocabulary": {},
        "article": {
            "slug": "batch-review",
            "source": "<main>initial</main>",
            "og_cards": ["blog-batch-review"],
            "dossier_present": true,
            "dossier_toml": "[meta]\nslug = \"batch-review\"\ntitle = \"Batch review\"\n"
        },
        "slug": "batch-review",
        "body": body,
        "dossier_toml": "[meta]\nslug = \"batch-review\"\ntitle = \"Batch review\"\n",
        "beat_slices": beat_slices,
        "writer_run": "run-authoring-1",
        "sections": sections,
        "contract": {
            "sources": "msp-5",
            "evidence": "measured",
            "rqs": "RQ-1:supports",
            "published": "2026-12-09"
        },
        "questions": [
            {"question": "Why?", "answer": "Because the queue is bounded."},
            {"question": "What breaks it?", "answer": "An unbounded producer."},
            {"question": "How is it measured?", "answer": "By queue depth."}
        ]
    })
}

fn test_ctx(run_id: Uuid, inputs: &Value, rows: &[RecordedStep]) -> TemplateCtx {
    TemplateCtx {
        run: json!({"id": run_id.to_string(), "inputs": inputs}),
        steps: rows
            .iter()
            .map(|row| StepOutcome {
                output: row.output.clone(),
            })
            .collect(),
        card: json!({}),
        board: json!({}),
        process: json!({"key": "blog.review", "version": 1}),
        loops: json!({}),
        nodes: json!({}),
        position: rows.len() + 1,
    }
}

fn claim_map_value(sentences: &[String]) -> Value {
    let map = ClaimMapResult {
        slug: "batch-review".to_owned(),
        sentences: sentences
            .iter()
            .map(|sentence| SentenceMapping {
                text: sentence.clone(),
                state: ClaimState::Unresolved,
                claim_id: None,
                artefact: None,
                candidates: vec![conveyor_blog::Candidate {
                    kind: "artefact".to_owned(),
                    id: Some("c000000000001".to_owned()),
                    text: "A dated artefact supports the repaired sentence.".to_owned(),
                    date: Some("2026-12-19".to_owned()),
                    note: None,
                }],
                reason: None,
            })
            .collect(),
        slice_claim_ids: vec!["c000000000001".to_owned()],
        verbatim_claims: "none".to_owned(),
    };
    serde_json::to_value(&map).expect("claim map serialises")
}

fn editor_verdict(raw: &Value) -> EditorVerdict {
    match raw {
        Value::String(text) => serde_json::from_str(text).expect("editor verdict text"),
        other => serde_json::from_value(other.clone()).expect("EditorVerdict"),
    }
}

fn target_output(request: &Value) -> Value {
    let sections: ArticleSections =
        serde_json::from_value(request["sections"].clone()).expect("target sections parse");
    let mut targets: Vec<Value> = Vec::new();
    let mut failing = request["convergence"]["failing"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let editor = editor_verdict(&request["verdict"]);
    if editor.outcome() == Verdict::Fail {
        failing.extend(
            editor
                .findings()
                .into_iter()
                .map(|finding| json!({"sentence": finding.quote, "reason": finding.reason})),
        );
    }
    for failure in &failing {
        let sentence = failure["sentence"]
            .as_str()
            .expect("failing sentence")
            .to_owned();
        let reason = failure["reason"]
            .as_str()
            .expect("failing reason")
            .to_owned();
        let beat = sections
            .order
            .iter()
            .find(|beat| {
                sections
                    .beats
                    .get(*beat)
                    .is_some_and(|text| text.contains(&sentence))
            })
            .cloned()
            .expect("the failing sentence occurs in a beat");
        let beat_text = sections.beats.get(&beat).cloned().unwrap_or_default();
        let failures_text = format!("- [convergence] {sentence}\n  reason: {reason}");
        let item = json!({
            "beat": beat,
            "beat_text": beat_text,
            "dossier_slice": format!("slice body for {beat}"),
            "slice_document_id": format!("doc-{beat}"),
            "source": "convergence",
            "evidence": sentence.clone(),
            "reason": reason.clone(),
            "failures": [{
                "source": "convergence",
                "evidence": sentence,
                "reason": reason
            }],
            "failures_text": failures_text,
            "word_budget_text": "not measured"
        });
        if let Some(existing) = targets.iter_mut().find(|item| item["beat"] == beat) {
            if let Some(list) = existing["failures"].as_array_mut() {
                list.push(item["failures"][0].clone());
            }
            let extra = item["failures_text"].as_str().unwrap_or("");
            let old = existing["failures_text"].as_str().unwrap_or("").to_owned();
            existing["failures_text"] = json!(format!("{old}\n{extra}"));
        } else {
            targets.push(item);
        }
    }
    let first = targets.first().cloned().unwrap_or_else(|| json!({}));
    let mut output = first;
    output["targets"] = json!(targets);
    output
}

struct BatchRun {
    emitted: Vec<String>,
    fix_calls: Vec<(String, String, String)>,
    apply_outputs: Vec<Value>,
    status: RunStatus,
    rows: Vec<RecordedStep>,
    final_render_sections: Option<ArticleSections>,
}

/// Drive the bounded review graph for a six-beat (or three-beat) failing draft.
///
/// `all_unchanged` makes every fixer return the current beat text unchanged, so the apply action
/// refuses `review_fix_no_progress`. Otherwise only `classical` is unchanged in round 1 and fixed
/// in round 2.
fn drive_batch(all_unchanged: bool) -> BatchRun {
    drive_review(all_unchanged, &[])
}

/// [`drive_batch`] with an editor that, in every pass, fails the current text of each beat in
/// `editor_fails`.
fn drive_review(all_unchanged: bool, editor_fails: &[&str]) -> BatchRun {
    let definition: Definition = review_definition();
    let initial = initial_sections();
    let inputs = review_inputs(&initial);
    let initial_failing: Vec<String> = if all_unchanged {
        BEATS[..3].iter().map(|beat| beat_sentence(beat)).collect()
    } else {
        BEATS.iter().map(|beat| beat_sentence(beat)).collect()
    };
    let editor_pass = json!({
        "row": "transfer",
        "verdict": "pass",
        "quote": "The transfer sentence is a failing assertion.",
        "reason": "the boundary is named"
    });
    let editor_output = json!({
        "output": serde_json::to_string(&editor_pass).expect("editor json"),
        "turns": 1,
        "tool_calls": []
    });
    let check_output = json!({
        "ok": true,
        "slug": "batch-review",
        "findings": [],
        "evidence": {"first_40_words": "Conveyor makes work visible."}
    });
    let run_id = Uuid::now_v7();
    let mut engine = Engine::new(&definition).expect("the review graph starts");
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut run = BatchRun {
        emitted: Vec::new(),
        fix_calls: Vec::new(),
        apply_outputs: Vec::new(),
        status: RunStatus::Running,
        rows: Vec::new(),
        final_render_sections: None,
    };
    let mut current_sections = initial.clone();
    let mut attempt_number = 0usize;

    for _ in 0..1024 {
        let c = test_ctx(run_id, &inputs, &rows);
        let positions = Positions::new(&rows);
        let step = sched_plan(&definition, &mut engine, run_id, &c, &positions)
            .expect("plans a review step");
        match step {
            Plan::Execute(request) => {
                let id = request.node_id.clone();
                run.emitted.push(id.clone());
                let result: Result<Value, String> = match id.as_str() {
                    "check" => Ok(check_output.clone()),
                    id if id.starts_with("check") => Ok(check_output.clone()),
                    "claim_map" => Ok(claim_map_value(&initial_failing)),
                    id if id.starts_with("claim_map") => {
                        let remaining: Vec<String> = initial_failing
                            .iter()
                            .filter(|sentence| {
                                current_sections
                                    .beats
                                    .values()
                                    .any(|text| text.contains(sentence.as_str()))
                            })
                            .cloned()
                            .collect();
                        Ok(claim_map_value(&remaining))
                    }
                    id if id == "review_plan" || id.starts_with("review_plan") => {
                        let input: ReviewPlanIn = serde_json::from_value(request.input.clone())
                            .expect("the review_plan input resolves");
                        Ok(serde_json::to_value(review_plan(&input)).expect("plan json"))
                    }
                    id if id == "verify" || id.starts_with("verify") => {
                        let prompt = request.input["messages"][1]["content"]
                            .as_str()
                            .expect("the verifier user prompt");
                        let sentence = prompt
                            .strip_prefix("Unresolved sentence: ")
                            .and_then(|rest| rest.split_once(". Candidate rows:"))
                            .map(|(sentence, _)| sentence.to_owned())
                            .expect("the verifier prompt names its sentence");
                        Ok(json!({
                            "output": serde_json::to_string(&json!({
                                "sentence": sentence,
                                "verdict": "fail",
                                "reason": "the sentence still fails the fact gate",
                                "artefact": Value::Null
                            }))
                            .expect("verdict json"),
                            "turns": 1,
                            "tool_calls": []
                        }))
                    }
                    id if id == "converge" || id.starts_with("converge") => {
                        let input: ReviewConvergeIn = serde_json::from_value(request.input.clone())
                            .expect("the converge input resolves");
                        Ok(serde_json::to_value(review_converge(&input)).expect("converge json"))
                    }
                    id if id.starts_with("editor") && !editor_fails.is_empty() => {
                        let failures: Vec<Value> = editor_fails
                            .iter()
                            .map(|beat| {
                                json!({
                                    "row": "status_fidelity",
                                    "quote": current_sections.beats[*beat],
                                    "reason": format!("{beat} is stated as built")
                                })
                            })
                            .collect();
                        let verdict = json!({
                            "row": "status_fidelity",
                            "verdict": "fail",
                            "quote": failures[0]["quote"],
                            "reason": failures[0]["reason"],
                            "failures": failures
                        });
                        Ok(json!({"output": verdict.to_string(), "turns": 1, "tool_calls": []}))
                    }
                    id if id.starts_with("editor") => Ok(editor_output.clone()),
                    "certify" => {
                        let convergence_ok = request.input["convergence"]["ok"]
                            .as_bool()
                            .expect("certify carries the convergence result");
                        Ok(json!({
                            "publication_state": if convergence_ok { "pass" } else { "fail" },
                            "accepted": convergence_ok
                        }))
                    }
                    id if id.starts_with("certify_final") => {
                        Ok(json!({"publication_state": "pass", "accepted": true}))
                    }
                    id if id.starts_with("target") => {
                        let output = target_output(&request.input);
                        if id == "target1" {
                            attempt_number = 1;
                        } else if id == "target2" {
                            attempt_number = 2;
                        } else {
                            attempt_number = 3;
                        }
                        Ok(output)
                    }
                    id if id.starts_with("fixloop") => {
                        let targets = request.input["targets"]
                            .as_array()
                            .cloned()
                            .unwrap_or_default();
                        // The loop node is scheduled as a control node; this arm is unreachable
                        // because the host only sees action/agent requests.
                        Ok(json!({"foreach": targets}))
                    }
                    id if id.starts_with("fix") && !id.starts_with("fixloop") => {
                        let prompt = request.input["messages"][1]["content"]
                            .as_str()
                            .expect("the fixer user prompt")
                            .to_owned();
                        let beat = prompt
                            .split_once("Failing beat: ")
                            .and_then(|(_, rest)| rest.split_once(". Current beat text:"))
                            .map(|(beat, _)| beat.trim().to_owned())
                            .expect("the fixer prompt names the failing beat");
                        run.fix_calls
                            .push((id.to_owned(), beat.clone(), prompt.clone()));
                        let current = current_sections
                            .beats
                            .get(&beat)
                            .cloned()
                            .unwrap_or_default();
                        let unchanged_beat =
                            all_unchanged || (attempt_number == 1 && beat == "classical");
                        let replacement = if unchanged_beat {
                            current
                        } else if editor_fails.contains(&beat.as_str()) {
                            format!("Repaired {beat} beat in round {attempt_number}.")
                        } else {
                            format!("Repaired {beat} beat.")
                        };
                        let fixer = FixerRequest {
                            failing_beat: beat,
                            replacement,
                            slice_claim_ids: vec!["c000000000001".to_owned()],
                        };
                        Ok(json!({
                            "output": serde_json::to_string(&fixer).expect("fixer json"),
                            "turns": 1,
                            "tool_calls": []
                        }))
                    }
                    id if id.starts_with("apply") => {
                        let sections: ArticleSections =
                            serde_json::from_value(request.input["sections"].clone())
                                .expect("apply sections");
                        let requests = request.input["requests"]
                            .as_array()
                            .expect("the apply input carries the requests array");
                        let mut next = sections.clone();
                        let mut requested_beats = Vec::new();
                        for raw in requests {
                            let value = match raw.get("output") {
                                Some(inner) => inner.clone(),
                                None => raw.clone(),
                            };
                            let fixer: FixerRequest = match value {
                                Value::String(text) => {
                                    serde_json::from_str(&text).expect("fixer JSON text")
                                }
                                other => serde_json::from_value(other).expect("FixerRequest"),
                            };
                            if !requested_beats.contains(&fixer.failing_beat) {
                                requested_beats.push(fixer.failing_beat.clone());
                            }
                            next = apply_fixer(&next, &fixer).expect("known beat");
                        }
                        let changed = changed_beats(&sections, &next);
                        let unchanged: Vec<String> = requested_beats
                            .iter()
                            .filter(|beat| sections.beats.get(*beat) == next.beats.get(*beat))
                            .cloned()
                            .collect();
                        if changed.is_empty() {
                            Err("review_fix_no_progress".to_owned())
                        } else {
                            current_sections = next.clone();
                            let progressed = unchanged.is_empty();
                            let output = json!({
                                "sections": next,
                                "changed_beats": changed,
                                "unchanged_beats": unchanged,
                                "requested_beats": requested_beats,
                                "progressed": progressed
                            });
                            run.apply_outputs.push(output.clone());
                            Ok(output)
                        }
                    }
                    id if id.starts_with("render") => {
                        let section_list = request.input["draft"]["sections"]
                            .as_array()
                            .expect("render sections");
                        let mut beats = BTreeMap::new();
                        let mut order = Vec::new();
                        for section in section_list {
                            let beat = section["id"].as_str().expect("section id").to_owned();
                            let text = section["text"].as_str().expect("section text").to_owned();
                            order.push(beat.clone());
                            beats.insert(beat, text);
                        }
                        let sections = ArticleSections { order, beats };
                        let body = sections
                            .order
                            .iter()
                            .filter_map(|beat| sections.beats.get(beat))
                            .map(String::as_str)
                            .collect::<Vec<_>>()
                            .join("\n\n");
                        if id.starts_with("render_final") {
                            run.final_render_sections = Some(sections.clone());
                        }
                        Ok(json!({
                            "html": format!("<main id=\"main\">{body}</main>"),
                            "sha256": "sha-review",
                            "document_id": format!("doc-{id}"),
                            "sections": sections,
                            "questions": request.input["draft"]["questions"].clone(),
                            "body": body
                        }))
                    }
                    id if id.starts_with("recheck") => {
                        let mut state: RecheckLoop =
                            serde_json::from_value(request.input["state"].clone())
                                .unwrap_or_default();
                        let convergence_ok = request.input["convergence"]["ok"]
                            .as_bool()
                            .unwrap_or(false);
                        let check_ok = request.input["check"]["ok"].as_bool().unwrap_or(false);
                        let editor = editor_verdict(&request.input["verdict"]);
                        let attempt = if convergence_ok && check_ok && editor.outcome().clears() {
                            Attempt::Passed
                        } else if !convergence_ok {
                            Attempt::StillFailing {
                                verdict: Verdict::Fail,
                                finding: "the fact-verification gate failed sentences".to_owned(),
                            }
                        } else {
                            Attempt::StillFailing {
                                verdict: editor.outcome(),
                                finding: editor
                                    .findings()
                                    .iter()
                                    .map(|finding| finding.quote.as_str())
                                    .collect::<Vec<_>>()
                                    .join("; "),
                            }
                        };
                        state.record(attempt).expect("within the attempt bound");
                        let decision = state.decision();
                        Ok(json!({"state": state, "decision": decision}))
                    }
                    id if id.starts_with("terminal_refuse")
                        || id.starts_with("split_refuse")
                        || id == "unaccepted_refuse" =>
                    {
                        Err("review_terminal_fail".to_owned())
                    }
                    other => panic!("unexpected review node {other}"),
                };
                let host_result = match result {
                    Ok(output) => HostResult::succeeded(output),
                    Err(error) => HostResult::failed(error),
                };
                let row = apply(&definition, &mut engine, &request, host_result)
                    .expect("applies the outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => rows.push(row),
            Plan::Finished(status) => {
                run.status = status;
                run.rows = rows;
                run.final_render_sections = run.final_render_sections.or_else(|| {
                    if current_sections != initial {
                        Some(current_sections.clone())
                    } else {
                        None
                    }
                });
                return run;
            }
            other => panic!("unexpected review plan {other:?}"),
        }
    }
    panic!("the review run did not finish within 1024 steps");
}

/// @verify=B023ORCH.2
#[test]
fn multi_beat_findings_fix_each_beat_and_converge_after_unchanged_beat() {
    let run = drive_batch(false);
    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    assert!(
        !run.emitted
            .iter()
            .any(|id| id.starts_with("terminal_refuse")),
        "the multi-beat round converges before the terminal refusal: {:?}",
        run.emitted
    );

    // Round 1 runs the fixer once for every targeted beat (six beats in total).
    let round1_calls: Vec<&str> = run
        .fix_calls
        .iter()
        .filter(|(node, _, _)| node == "fix1")
        .map(|(_, beat, _)| beat.as_str())
        .collect();
    for beat in BEATS {
        assert!(
            round1_calls.contains(&beat),
            "round 1 attempts every failing beat, missing {beat}: {round1_calls:?}"
        );
    }
    assert_eq!(round1_calls.len(), BEATS.len());
    assert!(
        run.fix_calls
            .iter()
            .filter(|(node, beat, _)| node == "fix1" && beat == "classical")
            .all(|(_, _, prompt)| prompt.contains("failures_text")
                || prompt.contains("All failures recorded for this beat")),
        "the fixer prompt receives the per-beat failure list"
    );
    for (_, beat, prompt) in run.fix_calls.iter().filter(|(node, _, _)| node == "fix1") {
        assert!(
            prompt.contains(&format!("Dossier slice: slice body for {beat}.")),
            "the fixer prompt for {beat} carries a non-empty Dossier slice: {prompt}"
        );
    }
    // The apply action reports the five changed beats and the one unchanged beat.
    let apply1 = &run.apply_outputs[0];
    assert_eq!(
        apply1["changed_beats"].as_array().map(Vec::len),
        Some(5),
        "round 1 changes the five repaired beats: {apply1}"
    );
    assert_eq!(
        apply1["unchanged_beats"],
        json!(["classical"]),
        "round 1 reports the unchanged classical beat: {apply1}"
    );
    assert_eq!(
        apply1["progressed"],
        json!(false),
        "a partial batch reports no progress for the unchanged requested beat: {apply1}"
    );

    // Round 2 re-targets only the remaining classical beat, which the fixer repairs.
    let round2_calls: Vec<&str> = run
        .fix_calls
        .iter()
        .filter(|(node, _, _)| node == "fix2")
        .map(|(_, beat, _)| beat.as_str())
        .collect();
    assert_eq!(round2_calls, vec!["classical"]);
    assert!(
        run.emitted.contains(&"recheck2".to_string())
            && run.emitted.contains(&"render_final2".to_string()),
        "round 2 converges and renders the terminal hand-off: {:?}",
        run.emitted
    );
    let final_sections = run
        .final_render_sections
        .expect("the terminal render carries sections");
    assert_eq!(
        final_sections.beats.get("classical").map(String::as_str),
        Some("Repaired classical beat."),
        "the terminal render carries the round-2 classical repair"
    );
}

/// The all-unchanged round refuses with the no-progress class and never retries identical text.
/// (`crates/actions/tests/b023_review_batch.rs` carries the B023ORCH.3 binding.)
#[test]
fn all_unchanged_fixers_fail_fast_and_never_loop_identical() {
    let run = drive_batch(true);
    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.emitted);
    assert!(
        run.emitted.contains(&"apply1".to_string()),
        "the batch apply runs on round 1: {:?}",
        run.emitted
    );
    assert!(
        !run.emitted.iter().any(|id| id.starts_with("render1")
            || id.starts_with("recheck1")
            || id.starts_with("fix2")),
        "an unchanged round stops before rendering or retrying: {:?}",
        run.emitted
    );
    assert_eq!(
        run.fix_calls
            .iter()
            .filter(|(node, _, _)| node == "fix1")
            .count(),
        3,
        "round 1 still attempts every targeted beat before failing fast: {:?}",
        run.fix_calls
    );
    let failed_apply = run
        .rows
        .iter()
        .find(|row| row.node_id == "apply1")
        .expect("apply1 row exists");
    assert_eq!(
        failed_apply.error.as_deref(),
        Some("review_fix_no_progress"),
        "the no-progress refusal is recorded on the apply step: {:?}",
        failed_apply
    );
}

/// `@verify=B023ED.5` — a longer finding list does not buy a fourth round.
#[test]
fn editor_failures_stay_bounded_at_three_rounds() {
    let run = drive_review(false, &["mechanism", "action"]);
    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.emitted);
    for round in ["fix1", "fix2", "fix3"] {
        for beat in ["mechanism", "action"] {
            assert!(
                run.fix_calls
                    .iter()
                    .any(|(node, fixed, _)| node == round && fixed == beat),
                "{round} repairs {beat}: {:?}",
                run.emitted
            );
        }
    }
    let editors = run
        .emitted
        .iter()
        .filter(|id| id.starts_with("editor"))
        .count();
    assert_eq!(
        editors, 4,
        "the first pass and three rounds: {:?}",
        run.emitted
    );
    assert!(
        run.emitted.contains(&"terminal_refuse3".to_string()),
        "the third failure is terminal: {:?}",
        run.emitted
    );
    let recheck = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck3")
        .expect("recheck3 row");
    let finding = recheck.output["decision"]["Terminal"]["finding"]
        .as_str()
        .expect("the terminal finding");
    for beat in ["mechanism", "action"] {
        assert!(
            finding.contains(&format!("Repaired {beat} beat in round 3.")),
            "the final finding names every reported sentence: {finding}"
        );
    }
}
