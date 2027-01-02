//! B06 (#1718) — drive the review rung **through the workflow**, not just the unit contract.
//!
//! This file is the single binding for scenarios B06.4 (the re-check is bounded at three attempts)
//! and B06.8 (the authoring run cannot certify its own draft): both are enforced by the graph in
//! `blog_review::review_definition` and by the review-gate actions its nodes name. The tests run
//! the graph through the engine, invoking the **real** `conveyor-blog` primitives
//! (`request_verdict`, `apply_fixer`) at each gate node. The post-certify chain's Decision
//! branching (Passed -> terminal render, Recheck -> next fix, Terminal -> refusal) is driven with
//! the real `blog.review_recheck` action in `crates/actions/tests/blog_seam_variable.rs`.

use conveyor_blog::{
    ArticleSections, Attempt, ClaimMapInput, ClaimState, Decision, EditorVerdict, FixerRequest,
    RecheckLoop, Row, SentenceMapping, Verdict, apply_fixer, changed_beats, claim_map,
    request_verdict,
};
use conveyor_domain::template::{StepOutcome, TemplateCtx};
use conveyor_workflow::blog_review::{
    EDITOR_SYSTEM, FIX_TARGET_CAP, FIXER_SYSTEM, ReviewConvergeIn, ReviewPlanIn, SENTENCE_CAP,
    VERIFIER_SYSTEM, VERIFIER_USER, agent_node_ids, review_converge, review_definition,
    review_plan,
};
use conveyor_workflow::definition::{Definition, EdgeWhen, NodeKindTag};
use conveyor_workflow::engine::{Engine, NodeOutcome, RecordedStep, RunStatus};
use conveyor_workflow::scheduler::{HostResult, Plan, Positions, apply, plan as sched_plan};
use serde_json::{Value, json};
use uuid::Uuid;

fn article_sections() -> ArticleSections {
    let mut beats = std::collections::BTreeMap::new();
    for beat in [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ] {
        beats.insert(beat.to_string(), format!("the {beat} beat"));
    }
    ArticleSections {
        order: beats.keys().cloned().collect(),
        beats,
    }
}

/// One engine driving of the review workflow. The host supplies each node's outcome, calling the
/// real review primitive for the gate nodes (`certify`, `apply.N`).
struct Driven {
    emitted: Vec<String>,
    status: RunStatus,
    last_decision: Option<Decision>,
    fix_scope_ok: bool,
    rechecks: u32,
}

/// Drive the graph with `pass_at` naming the attempt whose re-check passes (`None`: all three
/// attempts fail, so the third decision is `Terminal`).
fn drive(writer_run: &str, verifier_run: &str, pass_at: Option<u32>) -> Driven {
    let definition = review_definition();
    let mut engine = Engine::new(&definition).expect("the review graph has one start");
    let mut emitted = Vec::new();
    let mut last_decision = None;
    let mut fix_scope_ok = true;
    let mut rechecks = 0u32;

    loop {
        let advance = engine.advance(&definition);
        if advance.status.is_terminal() {
            return Driven {
                emitted,
                status: advance.status,
                last_decision,
                fix_scope_ok,
                rechecks,
            };
        }
        let Some(step) = advance.steps.first() else {
            return Driven {
                emitted,
                status: advance.status,
                last_decision,
                fix_scope_ok,
                rechecks,
            };
        };
        let id = step.node_id.clone();
        emitted.push(id.clone());
        match id.as_str() {
            "certify" => match request_verdict(writer_run, verifier_run) {
                Ok(()) => engine.succeeded(&definition, &id, None),
                Err(_) => engine.refused(&definition, &id, "self_certification_refused"),
            }
            .expect("the engine advances the certify node"),
            // This driver models a failing article: certify returned accepted=false with the
            // editor's fail verdict, so `clean` is false and `fixable` is true.
            "clean" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::Condition(false)))
                .expect("advance"),
            "fixable" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::Condition(true)))
                .expect("advance"),
            id if id.starts_with("render_clean") => {
                engine.succeeded(&definition, id, None).expect("advance")
            }
            id if id.starts_with("fixloop") => engine
                .succeeded(
                    &definition,
                    id,
                    Some(NodeOutcome::LoopItems(vec![json!({
                        "beat": "transfer",
                        "beat_text": "the transfer beat",
                        "dossier_slice": "slice-transfer",
                        "slice_document_id": "slice-transfer",
                        "source": "editor_row",
                        "evidence": "the transfer sentence was judged",
                        "reason": "the editor failed the transfer row",
                        "failures_text": "- [editor_row] the transfer sentence was judged",
                        "word_budget_text": "not measured"
                    })])),
                )
                .expect("advance"),
            id if id.starts_with("target") || id.starts_with("editor") => {
                engine.succeeded(&definition, id, None).expect("advance")
            }
            "unaccepted_refuse" => engine
                .failed(&definition, &id, "review_terminal_unverifiable")
                .expect("advance"),
            id if id.starts_with("apply") => {
                let sections = article_sections();
                let request = FixerRequest {
                    failing_beat: "transfer".to_string(),
                    replacement: "the transfer beat, rewritten".to_string(),
                    slice_claim_ids: vec!["c000000000001".to_string()],
                };
                let next = apply_fixer(&sections, &request).expect("a known beat");
                fix_scope_ok &= changed_beats(&sections, &next) == vec!["transfer".to_string()];
                engine.succeeded(&definition, id, None).expect("advance")
            }
            id if id.starts_with("recheck") => {
                rechecks += 1;
                last_decision = Some(if pass_at == Some(rechecks) {
                    Decision::Passed
                } else if rechecks >= 3 {
                    Decision::Terminal {
                        finding:
                            "the article still fails after 3 attempts; the last verdict was fail"
                                .to_string(),
                        last_verdict: "fail".to_string(),
                        attempts: 3,
                    }
                } else {
                    Decision::Recheck
                });
                engine.succeeded(&definition, id, None).expect("advance")
            }
            id if id.starts_with("passed") => {
                let passed = matches!(last_decision, Some(Decision::Passed));
                engine
                    .succeeded(&definition, id, Some(NodeOutcome::Condition(passed)))
                    .expect("advance")
            }
            id if id.starts_with("again") => {
                let again = matches!(last_decision, Some(Decision::Recheck));
                engine
                    .succeeded(&definition, id, Some(NodeOutcome::Condition(again)))
                    .expect("advance")
            }
            id if id.starts_with("terminal_refuse") || id.starts_with("split_refuse") => engine
                .failed(&definition, id, "review_terminal_fail")
                .expect("advance"),
            // A clean draft: the plan routes into the loop, which has no unresolved sentence and
            // therefore zero iterations; the `done` edge still fires. Each attempt's re-plan has
            // the same true branch when its claim map stays inside the sentence ceiling.
            "review.ok" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::Condition(true)))
                .expect("advance"),
            id if id.ends_with(".ok") => engine
                .succeeded(&definition, id, Some(NodeOutcome::Condition(true)))
                .expect("advance"),
            id if id.starts_with("sentences") => engine
                .succeeded(&definition, id, Some(NodeOutcome::LoopItems(Vec::new())))
                .expect("advance"),
            _ => engine.succeeded(&definition, &id, None).expect("advance"),
        }
    }
}

/// @verify=B06.8 — the authoring run cannot certify its own draft.
#[test]
fn b06_8_writer_cannot_certify_through_the_workflow() {
    // The certify node refuses a self-certifying run: the run fails before any fix attempt.
    let same = drive("run-authoring-1", "run-authoring-1", Some(1));
    assert_eq!(same.status, RunStatus::Failed, "{:?}", same.emitted);
    assert!(same.emitted.contains(&"certify".to_string()));
    assert!(
        !same.emitted.iter().any(|id| id.starts_with("fix")),
        "a refused certification stops before any fix: {:?}",
        same.emitted
    );

    // A fresh run passes the certify node and reaches the bounded correction chain.
    let fresh = drive("run-authoring-1", "run-editor-2", Some(1));
    assert!(fresh.emitted.contains(&"certify".to_string()));
    assert!(fresh.emitted.iter().any(|id| id == "fix1"));
}

/// @verify=B06.4 — the re-check is bounded at three attempts, and no fourth is planned.
#[test]
fn b06_4_recheck_is_bounded_through_the_workflow() {
    let definition = review_definition();
    let driven = drive("run-authoring-1", "run-editor-2", None);

    // Exactly three re-check attempts ran, then the third failing decision stopped the run.
    assert_eq!(
        driven
            .emitted
            .iter()
            .filter(|id| id.starts_with("recheck"))
            .count(),
        3,
        "{:?}",
        driven.emitted
    );
    assert_eq!(driven.status, RunStatus::Failed, "{:?}", driven.emitted);
    assert_eq!(driven.rechecks, 3);
    assert!(
        driven.emitted.contains(&"terminal_refuse3".to_string()),
        "the terminal decision reaches the typed refusal: {:?}",
        driven.emitted
    );
    assert!(
        !driven
            .emitted
            .iter()
            .any(|id| id.starts_with("render_final")),
        "a failed article is never rendered as the hand-off: {:?}",
        driven.emitted
    );
    assert!(
        driven.fix_scope_ok,
        "the fixer changed only the failing beat"
    );

    // The third attempt's decision is terminal and names the last verdict.
    match driven.last_decision {
        Some(Decision::Terminal {
            last_verdict,
            attempts,
            ..
        }) => {
            assert_eq!(attempts, 3);
            assert_eq!(last_verdict, "fail");
        }
        other => panic!("expected a terminal decision, got {other:?}"),
    }

    // No fourth attempt exists in the graph, and there is no unbounded loop node.
    for forbidden in ["fix4", "apply4", "recheck4"] {
        assert!(
            definition.node(forbidden).is_none(),
            "a fourth attempt node {forbidden} must not exist"
        );
    }
    // R08 adds the per-sentence verifier fan-out, capped at SENTENCE_CAP; the fixed article is
    // re-verified by the same fan-out on each attempt. Each fix round also has one bounded
    // per-beat target loop (FIX_TARGET_CAP), while the attempt bound stays structural: there is
    // still no fix/apply/recheck loop and no fourth attempt.
    let loops: Vec<_> = definition
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKindTag::Loop)
        .collect();
    assert_eq!(
        loops
            .iter()
            .map(|node| node.id.as_str())
            .collect::<Vec<_>>(),
        vec![
            "sentences",
            "fixloop1",
            "sentences1",
            "fixloop2",
            "sentences2",
            "fixloop3",
            "sentences3"
        ],
        "the sentence and per-beat fixer loops exist in graph order"
    );
    for loop_node in &loops {
        if loop_node.id.starts_with("sentences") {
            assert_eq!(
                loop_node.max_iterations,
                Some(SENTENCE_CAP),
                "{} keeps the sentence ceiling",
                loop_node.id
            );
        } else {
            assert_eq!(
                loop_node.max_iterations,
                Some(FIX_TARGET_CAP),
                "{} keeps the beat-target ceiling",
                loop_node.id
            );
        }
    }
}

/// The gate nodes are wired to the review-gate actions, and the editor/fixer nodes are agents.
#[test]
fn the_review_graph_wires_the_gate_actions() {
    let definition = review_definition();
    let action_of = |id: &str| {
        definition
            .node(id)
            .and_then(|node| node.action.clone())
            .unwrap_or_default()
    };
    assert_eq!(action_of("check"), "blog.check");
    // Every blog.check node threads the run's dossier bytes into its `article` input, so the
    // ledger, artefact coverage and rq stance run at the first check and every re-check.
    for id in ["check", "check1", "check2", "check3"] {
        let node = definition.node(id).expect("the check node exists");
        let article = node
            .input_template
            .as_ref()
            .and_then(|template| template.get("article"))
            .unwrap_or_else(|| panic!("{id} carries an article input"));
        assert_eq!(
            article.get("dossier_toml"),
            Some(&serde_json::json!("{{run.inputs.dossier_toml}}")),
            "{id} receives the run's dossier bytes: {article}"
        );
    }
    assert_eq!(action_of("claim_map"), "blog.claim_map");
    assert_eq!(action_of("review_plan"), "blog.review_plan");
    assert_eq!(action_of("converge"), "blog.review_converge");
    assert!(
        definition.node("convergence_refuse").is_none(),
        "a failed convergence is fixed, not an immediate terminal refusal"
    );
    assert_eq!(action_of("certify"), "blog.review_certify");
    let fixable = definition
        .node("fixable")
        .and_then(|node| node.predicate.clone())
        .expect("fixable condition");
    assert!(
        serde_json::to_string(&fixable)
            .expect("predicate json")
            .contains("nodes.converge.output.ok"),
        "a failed convergence is fixable: {fixable:?}"
    );
    for attempt in 1..=3 {
        assert_eq!(action_of(&format!("claim_map{attempt}")), "blog.claim_map");
        assert_eq!(
            action_of(&format!("review_plan{attempt}")),
            "blog.review_plan"
        );
        let sentence_loop = definition
            .node(&format!("sentences{attempt}"))
            .expect("the per-attempt sentence loop exists");
        assert_eq!(sentence_loop.kind, NodeKindTag::Loop);
        assert_eq!(sentence_loop.max_iterations, Some(SENTENCE_CAP));
        assert_eq!(
            action_of(&format!("converge{attempt}")),
            "blog.review_converge"
        );
        assert_eq!(
            action_of(&format!("split_refuse{attempt}")),
            "blog.split_refuse"
        );
        let verify = definition
            .node(&format!("verify{attempt}"))
            .expect("the per-attempt verifier exists");
        assert_eq!(
            verify.action.as_deref(),
            Some(conveyor_workflow::AGENT_ACTION)
        );
        let verify_input =
            serde_json::to_string(&verify.input_template).expect("verify input json");
        assert!(
            verify_input.contains(&format!("loops.sentences{attempt}.item.text"))
                && verify_input.contains(&format!("loops.sentences{attempt}.item.candidates_text")),
            "verify{attempt} binds its own loop item: {verify_input}"
        );
        let converge_input = serde_json::to_string(
            &definition
                .node(&format!("converge{attempt}"))
                .expect("the per-attempt convergence exists")
                .input_template,
        )
        .expect("converge input json");
        assert!(
            converge_input.contains(&format!("nodes.claim_map{attempt}.output.sentences"))
                && converge_input.contains(&format!("loops.sentences{attempt}.outputs")),
            "converge{attempt} re-verifies the fixed claim map: {converge_input}"
        );
        let target_convergence = if attempt == 1 {
            "nodes.converge.output"
        } else {
            "nodes.converge1.output"
        };
        let target_input = serde_json::to_string(
            &definition
                .node(&format!("target{attempt}"))
                .expect("target exists")
                .input_template,
        )
        .expect("target input json");
        if attempt > 1 {
            // attempt 2 reads converge1, attempt 3 reads converge2
            let expected = if attempt == 2 {
                "nodes.converge1.output"
            } else {
                "nodes.converge2.output"
            };
            assert!(
                target_input.contains(expected),
                "target{attempt} derives from the latest convergence: {target_input}"
            );
        } else {
            assert!(
                target_input.contains(target_convergence),
                "target1 derives from the initial convergence: {target_input}"
            );
        }
        let fixloop = definition
            .node(&format!("fixloop{attempt}"))
            .expect("the per-attempt per-beat fixer loop exists");
        assert_eq!(fixloop.kind, NodeKindTag::Loop);
        assert_eq!(fixloop.max_iterations, Some(FIX_TARGET_CAP));
        assert_eq!(
            fixloop.items,
            Some(json!(format!(
                "{{{{nodes.target{attempt}.output.targets}}}}"
            ))),
            "fixloop{attempt} iterates the derived targets"
        );
        assert!(
            definition.edges.iter().any(|edge| {
                edge.from == format!("target{attempt}")
                    && edge.to == format!("fixloop{attempt}")
                    && edge.when.is_none()
            }),
            "target{attempt} enters fixloop{attempt}"
        );
        assert!(definition.edges.iter().any(|edge| {
            edge.from == format!("fixloop{attempt}")
                && edge.to == format!("fix{attempt}")
                && edge.when == Some(EdgeWhen::Each)
        }));
        assert!(definition.edges.iter().any(|edge| {
            edge.from == format!("fix{attempt}")
                && edge.to == format!("fixloop{attempt}")
                && edge.when.is_none()
        }));
        assert!(definition.edges.iter().any(|edge| {
            edge.from == format!("fixloop{attempt}")
                && edge.to == format!("apply{attempt}")
                && edge.when == Some(EdgeWhen::Done)
        }));
        let apply_input = serde_json::to_string(
            &definition
                .node(&format!("apply{attempt}"))
                .expect("the apply node exists")
                .input_template,
        )
        .expect("apply input json");
        assert!(
            apply_input.contains(&format!("loops.fixloop{attempt}.outputs")),
            "apply{attempt} applies the loop's per-beat fixer outputs: {apply_input}"
        );
        assert_eq!(action_of(&format!("apply{attempt}")), "blog.review_fix");
        assert_eq!(action_of(&format!("render{attempt}")), "blog.render");
        assert_eq!(action_of(&format!("check{attempt}")), "blog.check");
        assert_eq!(
            action_of(&format!("recheck{attempt}")),
            "blog.review_recheck"
        );
        assert_eq!(
            action_of(&format!("render_final{attempt}")),
            "blog.render",
            "each Passed branch ends at its terminal render node"
        );
        assert_eq!(
            action_of(&format!("terminal_refuse{attempt}")),
            "blog.split_refuse"
        );
        // The recheck consumes the typed CheckReport, the editor's verdict and the re-run
        // convergence, never the fixer request; conditions compare the Decision with `eq`.
        let recheck_input = serde_json::to_string(
            &definition
                .node(&format!("recheck{attempt}"))
                .expect("the recheck node exists")
                .input_template,
        )
        .expect("input json");
        assert!(
            recheck_input.contains(&format!("nodes.check{attempt}.output"))
                && recheck_input.contains(&format!("nodes.editor{attempt}.output.output"))
                && recheck_input.contains(&format!("nodes.converge{attempt}.output"))
                && !recheck_input.contains("nodes.editor.output.output")
                && !recheck_input.contains(&format!("nodes.fix{attempt}.output.output")),
            "recheck{attempt} derives the attempt from the check, editor verdict and convergence: {recheck_input}"
        );
        // The fresh editor re-runs on the fixed article text, not the pre-fix body.
        let editor_input = serde_json::to_string(
            &definition
                .node(&format!("editor{attempt}"))
                .expect("the fresh editor node exists")
                .input_template,
        )
        .expect("input json");
        assert!(
            editor_input.contains(&format!("nodes.render{attempt}.output.body"))
                && editor_input.contains(&format!(
                    "nodes.check{attempt}.output.evidence.first_40_words"
                )),
            "editor{attempt} judges the fixed article: {editor_input}"
        );
        assert_eq!(
            action_of(&format!("target{attempt}")),
            "blog.review_target",
            "each attempt derives its failing beat and slice from the actual failure"
        );
        let passed = definition
            .node(&format!("passed{attempt}"))
            .and_then(|node| node.predicate.clone())
            .expect("the passed condition exists");
        let again = definition
            .node(&format!("again{attempt}"))
            .and_then(|node| node.predicate.clone());
        assert_eq!(
            passed,
            conveyor_workflow::definition::Predicate::Eq {
                left: serde_json::json!(format!("{{{{nodes.recheck{attempt}.output.decision}}}}")),
                right: serde_json::json!("Passed"),
            }
        );
        if attempt < 3 {
            assert_eq!(
                again,
                Some(conveyor_workflow::definition::Predicate::Eq {
                    left: serde_json::json!(format!(
                        "{{{{nodes.recheck{attempt}.output.decision}}}}"
                    )),
                    right: serde_json::json!("Recheck"),
                })
            );
        }
    }
    assert_eq!(action_of("render_clean"), "blog.render");
    assert_eq!(action_of("unaccepted_refuse"), "blog.split_refuse");
    assert_eq!(
        agent_node_ids(&definition),
        vec![
            "verify".to_string(),
            "editor".to_string(),
            "fix1".to_string(),
            "verify1".to_string(),
            "editor1".to_string(),
            "fix2".to_string(),
            "verify2".to_string(),
            "editor2".to_string(),
            "fix3".to_string(),
            "verify3".to_string(),
            "editor3".to_string()
        ]
    );
    // The clean branch renders the authored sections without any fixer.
    let clean_render = serde_json::to_string(
        &definition
            .node("render_clean")
            .expect("render_clean")
            .input_template,
    )
    .expect("input json");
    assert!(
        clean_render.contains("run.inputs.sections.beats.transfer"),
        "render_clean renders the authored sections: {clean_render}"
    );
    // The fixer prompt reads the derived beat and minimal slice, never the whole dossier input.
    for attempt in 1..=3 {
        let fix_input = serde_json::to_string(
            &definition
                .node(&format!("fix{attempt}"))
                .expect("the fix node exists")
                .input_template,
        )
        .expect("input json");
        let item = format!("loops.fixloop{attempt}.item");
        assert!(
            fix_input.contains(&format!("{item}.beat"))
                && fix_input.contains(&format!("{item}.beat_text"))
                && fix_input.contains(&format!("{item}.evidence"))
                && fix_input.contains(&format!("{item}.reason"))
                && fix_input.contains(&format!("{item}.dossier_slice"))
                && fix_input.contains(&format!("{item}.failures_text"))
                && !fix_input.contains("run.inputs.dossier_slice")
                && !fix_input.contains("run.inputs.failing_beat")
                && !fix_input.contains("dossier_toml"),
            "fix{attempt} gets the derived beat, exact failing evidence, reason and slice: {fix_input}"
        );
    }

    // The row-5 escalation has a real home: the deterministic `review_plan` filters the claim
    // map's sentences, and one fresh `verify` node sits inside the `sentences` loop bound to its
    // own item only. The claim map really produces an unresolved sentence with candidate rows.
    let plan_node = definition
        .node("review_plan")
        .expect("the review plan is in the graph");
    let plan_input = serde_json::to_string(&plan_node.input_template).expect("input json");
    assert!(
        plan_input.contains("steps.2.output.sentences"),
        "review_plan consumes the claim map's sentences: {plan_input}"
    );
    let verify = definition
        .node("verify")
        .expect("the fact-verifier node is in the graph");
    assert_eq!(
        verify.action.as_deref(),
        Some(conveyor_workflow::AGENT_ACTION)
    );
    let verify_input = serde_json::to_string(&verify.input_template).expect("input json");
    assert!(
        verify_input.contains("loops.sentences.item.text")
            && verify_input.contains("loops.sentences.item.candidates_text"),
        "the verifier binds exactly one sentence and its candidates: {verify_input}"
    );
    assert!(
        definition
            .edges
            .iter()
            .any(|edge| edge.from == "claim_map" && edge.to == "review_plan")
            && definition
                .edges
                .iter()
                .any(|edge| edge.from == "review_plan" && edge.to == "review.ok"),
        "claim_map feeds the deterministic review plan"
    );
    let dossier = r#"
[meta]
slug = "b06-graph"
title = "B06 graph"

[[source]]
id = "conveyor-metrics"

[[source.claim]]
text = "Every conveyor metric figure is a read-time aggregate."
chapters = "ch. 9"
pages = "pp. 1–2"

[[artefact]]
claim = "Every conveyor metric figure is a read-time aggregate."
kind = "metric"
ref = "nonagenticai/conveyor crates/store/src/metrics.rs@a1b2c3"
date = "2026-12-06"
"#;
    let body = "Every conveyor metric figure is a read-time aggregate. The river runs past the old mill every spring.";
    let map = claim_map(&ClaimMapInput {
        slug: "b06-graph".to_string(),
        body: body.to_string(),
        dossier_toml: dossier.to_string(),
        sections: None,
    })
    .expect("the dossier parses");
    assert!(
        map.sentences
            .iter()
            .any(|sentence| sentence.state == ClaimState::Unresolved),
        "the claim map produces an unresolved sentence for the verifier"
    );
    let plan = review_plan(&ReviewPlanIn {
        sentences: map.sentences.clone(),
        cleared: Vec::new(),
    });
    assert!(
        plan.is_plan(),
        "the unresolved sentence yields a one-item verifier plan: {plan:?}"
    );

    // The editor and fixer are distinct agent nodes; the writer never runs the editor.
    let editor = EditorVerdict {
        row: Row::Transfer,
        verdict: Verdict::Fail,
        quote: "the transfer sentence".to_string(),
        reason: "only maps".to_string(),
        failures: Vec::new(),
    };
    assert!(conveyor_blog::validate_verdict(&editor).is_ok());
    let _ = Definition::encode(&definition).expect("the definition encodes");
}

/// Drive the review graph along the split branch: the plan is a typed `needs_split`, so
/// `review.ok` is false and the graph reaches the terminal refusal node.
fn drive_split() -> (Vec<String>, RunStatus) {
    let definition = review_definition();
    let mut engine = Engine::new(&definition).expect("the review graph has one start");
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
            "review.ok" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::Condition(false)))
                .expect("advance"),
            "split_refuse" => engine
                .failed(&definition, &id, "needs_split")
                .expect("advance"),
            _ => engine.succeeded(&definition, &id, None).expect("advance"),
        }
    }
}

/// A split plan is a terminal refusal: the run ends Failed, never Succeeded with no review.
#[test]
fn an_above_cap_plan_fails_the_run_and_never_reaches_the_editor() {
    let (emitted, status) = drive_split();
    assert_eq!(status, RunStatus::Failed, "{emitted:?}");
    assert!(
        emitted.contains(&"split_refuse".to_string()),
        "the split reaches the terminal refusal node: {emitted:?}"
    );
    assert!(
        !emitted.iter().any(|id| id == "editor"),
        "no editor runs on a split: {emitted:?}"
    );
    assert!(
        !emitted.iter().any(|id| id == "certify"),
        "nothing is certified on a split: {emitted:?}"
    );
}

/// A true plan still runs the reviewer; the split branch is not taken.
#[test]
fn a_true_plan_still_runs_the_reviewer() {
    let driven = drive("run-authoring-1", "run-editor-2", Some(1));
    assert!(
        driven.emitted.iter().any(|id| id == "editor"),
        "the reviewer runs on a true plan: {:?}",
        driven.emitted
    );
    assert!(
        !driven.emitted.iter().any(|id| id == "split_refuse"),
        "a true plan never reaches the refusal node: {:?}",
        driven.emitted
    );
}

/// @verify=BRO.12
#[test]
fn review_prompts_require_json_contracts() {
    for prompt in [EDITOR_SYSTEM, VERIFIER_SYSTEM, FIXER_SYSTEM, VERIFIER_USER] {
        assert!(prompt.contains("JSON"), "{prompt}");
        assert!(prompt.contains("no prose"), "{prompt}");
        assert!(
            prompt.contains("no code fences") || prompt.contains("no prose and no markdown"),
            "{prompt}"
        );
    }
    for key in ["\"row\"", "\"verdict\"", "\"quote\"", "\"reason\""] {
        assert!(EDITOR_SYSTEM.contains(key), "editor shape names {key}");
    }
    for key in ["\"failing_beat\"", "\"replacement\"", "\"slice_claim_ids\""] {
        assert!(FIXER_SYSTEM.contains(key), "fixer shape names {key}");
    }
    let definition = review_definition();
    for (id, marker) in [
        ("verify", "JSON"),
        ("editor", "EditorVerdict"),
        ("fix1", "FixerRequest"),
    ] {
        let node = definition
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("review node {id}"));
        let template = node.input_template.as_ref().expect("input template");
        let system = template["messages"][0]["content"]
            .as_str()
            .expect("system content");
        let user = template["messages"][1]["content"]
            .as_str()
            .expect("user content");
        assert!(system.contains("JSON"), "{id} system is JSON-only");
        assert!(user.contains(marker), "{id} user names {marker}: {user}");
        assert!(
            user.contains("no prose") || user.contains("no markdown"),
            "{id} user forbids prose: {user}"
        );
    }
}

// ── convergence failure → bounded fixer → re-verification ────────────────────────────────────

const UNSUPPORTED_SENTENCE: &str = "The mechanism operates in two layers.";
const UNSUPPORTED_REASON: &str = "none of the candidate artefacts supports a two-layer mechanism";
const FIXED_MECHANISM: &str = "The mechanism is visible in presence streams and computed queues.";
const MECHANISM_BEAT: &str =
    "Presence is projected from live state. The mechanism operates in two layers.";

fn review_inputs(initial: &ArticleSections) -> Value {
    let body = initial
        .order
        .iter()
        .filter_map(|beat| initial.beats.get(beat))
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n\n");
    let beat_slices: std::collections::BTreeMap<String, String> = [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ]
    .into_iter()
    .map(|beat| (beat.to_owned(), format!("slice-{beat}")))
    .collect();
    json!({
        "vocabulary": {},
        "article": {
            "slug": "convergence-review",
            "source": "<main>initial</main>",
            "og_cards": ["blog-convergence-review"],
            "dossier_present": true,
            "dossier_toml": "[meta]\nslug = \"convergence-review\"\ntitle = \"Convergence\"\n"
        },
        "slug": "convergence-review",
        "body": body,
        "dossier_toml": "[meta]\nslug = \"convergence-review\"\ntitle = \"Convergence\"\n",
        "beat_slices": beat_slices,
        "writer_run": "run-authoring-1",
        "sections": initial,
        "contract": {
            "sources": "msp-5",
            "evidence": "measured",
            "rqs": "RQ-1:supports",
            "published": "2026-12-09"
        },
        "questions": [
            {"question": "Why two layers?", "answer": "They are visible in the queue."},
            {"question": "What breaks it?", "answer": "An unbounded producer."},
            {"question": "How is it measured?", "answer": "By queue depth."}
        ]
    })
}

fn convergence_sections() -> ArticleSections {
    let mut beats = std::collections::BTreeMap::new();
    beats.insert(
        "claim".to_owned(),
        "Conveyor makes work visible.".to_owned(),
    );
    beats.insert(
        "classical".to_owned(),
        "The classical account maps local speed.".to_owned(),
    );
    beats.insert(
        "transfer".to_owned(),
        "The analogy does not transfer past local speed.".to_owned(),
    );
    beats.insert("mechanism".to_owned(), MECHANISM_BEAT.to_owned());
    beats.insert(
        "evidence".to_owned(),
        "The measurement holds for the queue.".to_owned(),
    );
    beats.insert(
        "frontier".to_owned(),
        "A shallower queue would falsify the claim.".to_owned(),
    );
    beats.insert(
        "action".to_owned(),
        "Measure the queue, not the station.".to_owned(),
    );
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

struct ConvergenceRun {
    emitted: Vec<String>,
    rows: Vec<RecordedStep>,
    status: RunStatus,
    fix_prompts: Vec<(String, String)>,
    claim_map_inputs: std::collections::BTreeMap<String, Value>,
    recheck_inputs: std::collections::BTreeMap<String, Value>,
    target_outputs: std::collections::BTreeMap<String, Value>,
    render_inputs: std::collections::BTreeMap<String, Value>,
    changed_beats: Vec<(String, Vec<String>)>,
}

fn sentence_map(sentence: &str, state: ClaimState) -> serde_json::Value {
    let map = conveyor_blog::ClaimMapResult {
        slug: "convergence-review".to_owned(),
        sentences: vec![SentenceMapping {
            text: sentence.to_owned(),
            state,
            claim_id: None,
            artefact: None,
            candidates: vec![conveyor_blog::Candidate {
                kind: "artefact".to_owned(),
                id: Some("c000000000001".to_owned()),
                text: "Presence is projected from live run and lease state.".to_owned(),
                date: Some("2026-12-19".to_owned()),
                note: None,
            }],
            reason: None,
        }],
        slice_claim_ids: vec!["c000000000001".to_owned()],
        verbatim_claims: "none".to_owned(),
    };
    serde_json::to_value(&map).expect("claim map serialises")
}

/// Drive the review graph through the scheduler with production-shaped outputs. `fix_succeeds`
/// makes the re-run verifier clear the fixed sentence; when false every attempt keeps failing the
/// same sentence so the bounded chain reaches its terminal refusal.
fn drive_convergence_review(fix_succeeds: bool) -> ConvergenceRun {
    let definition = review_definition();
    let initial = convergence_sections();
    let inputs = review_inputs(&initial);
    let initial_map = sentence_map(UNSUPPORTED_SENTENCE, ClaimState::Unresolved);
    let fixed_map = initial_map.clone();
    let editor_pass = json!({
        "row": "transfer",
        "verdict": "pass",
        "quote": "The analogy does not transfer past local speed.",
        "reason": "the boundary is named"
    });
    let editor_output = json!({
        "output": serde_json::to_string(&editor_pass).expect("editor json"),
        "turns": 1,
        "tool_calls": []
    });
    let check_output = json!({
        "slug": "convergence-review",
        "ok": true,
        "findings": [],
        "evidence": {"first_40_words": "Conveyor makes work visible."}
    });
    let run_id = Uuid::now_v7();
    let mut engine = Engine::new(&definition).expect("the review graph starts");
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut run = ConvergenceRun {
        emitted: Vec::new(),
        rows: Vec::new(),
        status: RunStatus::Running,
        fix_prompts: Vec::new(),
        claim_map_inputs: std::collections::BTreeMap::new(),
        recheck_inputs: std::collections::BTreeMap::new(),
        target_outputs: std::collections::BTreeMap::new(),
        render_inputs: std::collections::BTreeMap::new(),
        changed_beats: Vec::new(),
    };

    for _ in 0..512 {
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
                    "claim_map" => {
                        run.claim_map_inputs
                            .insert(id.clone(), request.input.clone());
                        Ok(initial_map.clone())
                    }
                    id if id.starts_with("claim_map") => {
                        run.claim_map_inputs
                            .insert(id.to_owned(), request.input.clone());
                        Ok(fixed_map.clone())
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
                        let (verdict, reason) = if id == "verify" || !fix_succeeds {
                            ("fail", UNSUPPORTED_REASON)
                        } else {
                            ("pass", "a dated artefact supports the fixed sentence")
                        };
                        Ok(json!({
                            "output": serde_json::to_string(&json!({
                                "sentence": sentence,
                                "verdict": verdict,
                                "reason": reason,
                                "artefact": if verdict == "pass" { json!("c000000000001") } else { Value::Null },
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
                    "editor" | "editor1" | "editor2" | "editor3" => Ok(editor_output.clone()),
                    "certify" => {
                        let convergence_ok = request.input["convergence"]["ok"]
                            .as_bool()
                            .expect("certify carries the convergence result");
                        Ok(json!({
                            "publication_state": "pass",
                            "accepted": convergence_ok
                        }))
                    }
                    id if id.starts_with("target") => {
                        let convergence = &request.input["convergence"];
                        let failing = &convergence["failing"][0];
                        let sentence = failing["sentence"]
                            .as_str()
                            .expect("the failing sentence")
                            .to_owned();
                        let reason = failing["reason"].as_str().expect("the reason").to_owned();
                        let sections: ArticleSections =
                            serde_json::from_value(request.input["sections"].clone())
                                .expect("target sections");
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
                        let failures_text =
                            format!("- [convergence] {sentence}\n  reason: {reason}");
                        let target = json!({
                            "beat": beat,
                            "beat_text": beat_text,
                            "dossier_slice": format!("slice body for {beat}"),
                            "slice_document_id": "doc-slice",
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
                        let mut output = target.clone();
                        output["targets"] = json!([target]);
                        run.target_outputs.insert(id.to_owned(), output.clone());
                        Ok(output)
                    }
                    id if id.starts_with("fix") && !id.starts_with("fix_") => {
                        let prompt = request.input["messages"][1]["content"]
                            .as_str()
                            .expect("the fixer user prompt")
                            .to_owned();
                        run.fix_prompts.push((id.to_owned(), prompt.clone()));
                        let beat = prompt
                            .split_once("Failing beat: ")
                            .and_then(|(_, rest)| rest.split_once(". Current beat text:"))
                            .map(|(beat, _)| beat.trim().to_owned())
                            .expect("the fixer prompt names the failing beat");
                        let replacement = if beat == "mechanism" {
                            if fix_succeeds {
                                FIXED_MECHANISM.to_owned()
                            } else {
                                // An unfixable beat keeps the unsupported assertion so the next
                                // target can still locate it in the fixed sections.
                                format!("{UNSUPPORTED_SENTENCE} The mechanism was restated.")
                            }
                        } else {
                            format!("The {beat} beat is rewritten.")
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
                            .expect("the apply input carries the per-beat requests array");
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
                        let unchanged_beats: Vec<String> = requested_beats
                            .iter()
                            .filter(|beat| sections.beats.get(*beat) == next.beats.get(*beat))
                            .cloned()
                            .collect();
                        let progressed = unchanged_beats.is_empty();
                        run.changed_beats.push((id.to_owned(), changed.clone()));
                        Ok(json!({
                            "sections": next,
                            "changed_beats": changed,
                            "unchanged_beats": unchanged_beats,
                            "requested_beats": requested_beats,
                            "progressed": progressed
                        }))
                    }
                    id if id.starts_with("render") => {
                        run.render_inputs
                            .insert(id.to_owned(), request.input.clone());
                        let section_list = request.input["draft"]["sections"]
                            .as_array()
                            .expect("render sections");
                        let mut beats = std::collections::BTreeMap::new();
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
                        run.recheck_inputs
                            .insert(id.to_owned(), request.input.clone());
                        let mut state: RecheckLoop =
                            serde_json::from_value(request.input["state"].clone())
                                .unwrap_or_default();
                        let editor: EditorVerdict = match &request.input["verdict"] {
                            Value::String(text) => {
                                serde_json::from_str(text).expect("editor verdict text")
                            }
                            other => serde_json::from_value(other.clone()).expect("EditorVerdict"),
                        };
                        let convergence: Option<conveyor_workflow::blog_review::ReviewConvergeOut> =
                            serde_json::from_value(request.input["convergence"].clone()).ok();
                        let check_ok = request.input["check"]["ok"].as_bool().unwrap_or(false);
                        let attempt = match &convergence {
                            Some(result) if !result.ok => {
                                let detail = result
                                    .failing
                                    .iter()
                                    .map(|failing| {
                                        format!("'{}' ({})", failing.sentence, failing.reason)
                                    })
                                    .collect::<Vec<_>>()
                                    .join("; ");
                                Attempt::StillFailing {
                                    verdict: Verdict::Fail,
                                    finding: format!(
                                        "the fact-verification gate failed {} sentence(s): {detail}",
                                        result.failing.len()
                                    ),
                                }
                            }
                            _ if check_ok && editor.verdict.clears() => Attempt::Passed,
                            _ => Attempt::StillFailing {
                                verdict: editor.verdict,
                                finding: editor.reason.clone(),
                            },
                        };
                        state.record(attempt).expect("within the attempt bound");
                        let decision = state.decision();
                        Ok(json!({"state": state, "decision": decision}))
                    }
                    id if id.starts_with("certify_final") => {
                        Ok(json!({"publication_state": "pass", "accepted": true}))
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
                run.rows = rows;
                run.status = status;
                return run;
            }
            other => panic!("unexpected review plan {other:?}"),
        }
    }
    panic!("the review run did not finish within 512 steps");
}

/// @verify=BRC.1
#[test]
fn convergence_failure_feeds_the_fixer_and_reverifies() {
    let run = drive_convergence_review(true);
    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    for ran in [
        "target1",
        "fix1",
        "apply1",
        "render1",
        "check1",
        "claim_map1",
        "review_plan1",
        "verify1",
        "converge1",
        "editor1",
        "recheck1",
        "certify_final1",
        "render_final1",
    ] {
        assert!(
            run.emitted.contains(&ran.to_string()),
            "the convergence loop runs {ran}: {:?}",
            run.emitted
        );
    }
    assert!(
        !run.emitted
            .iter()
            .any(|id| id.starts_with("terminal_refuse")),
        "a fixed convergence never reaches the terminal refusal: {:?}",
        run.emitted
    );

    let target1 = &run.target_outputs["target1"];
    assert_eq!(target1["source"], json!("convergence"));
    assert_eq!(target1["beat"], json!("mechanism"));
    assert_eq!(target1["evidence"], json!(UNSUPPORTED_SENTENCE));
    assert_eq!(target1["reason"], json!(UNSUPPORTED_REASON));

    let (_, prompt) = &run.fix_prompts[0];
    assert!(prompt.contains("Failing beat: mechanism"), "{prompt}");
    assert!(
        prompt.contains(UNSUPPORTED_SENTENCE),
        "the fixer sees the exact unsupported sentence: {prompt}"
    );
    assert!(
        prompt.contains(UNSUPPORTED_REASON),
        "the fixer sees the verifier's reason: {prompt}"
    );
    assert!(
        prompt.contains(MECHANISM_BEAT),
        "the fixer sees the current beat text so supported prose is preserved: {prompt}"
    );
    assert!(
        prompt.contains("slice body for mechanism"),
        "the fixer sees only the failing beat's slice: {prompt}"
    );

    assert_eq!(
        run.changed_beats,
        vec![("apply1".to_owned(), vec!["mechanism".to_owned()])],
        "the fixer edit changes only the failing beat"
    );
    let claim_map1 = &run.claim_map_inputs["claim_map1"];
    let body = claim_map1["body"].as_str().expect("claim_map1 body");
    assert!(
        body.contains(FIXED_MECHANISM),
        "the re-verification claim map runs on the fixed body: {body}"
    );
    assert!(
        !body.contains(UNSUPPORTED_SENTENCE),
        "the unsupported sentence is gone from the fixed body: {body}"
    );
    assert_eq!(
        run.recheck_inputs["recheck1"]["convergence"]["ok"],
        json!(true),
        "recheck1 consumes the re-run convergence: {}",
        run.recheck_inputs["recheck1"]
    );
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render_final1");
    let final_render = &run.render_inputs["render_final1"];
    assert_eq!(
        final_render["draft"]["sections"][3]["text"],
        json!(FIXED_MECHANISM),
        "the terminal render carries the fixed mechanism beat"
    );
}

/// @verify=BRC.3
#[test]
fn unfixable_convergence_refuses_after_three_attempts() {
    let run = drive_convergence_review(false);
    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.emitted);
    assert_eq!(
        run.emitted
            .iter()
            .filter(|id| id.starts_with("recheck"))
            .count(),
        3,
        "exactly three bounded attempts run: {:?}",
        run.emitted
    );
    assert_eq!(
        run.emitted
            .iter()
            .filter(|id| id.starts_with("fix") && !id.starts_with("fix_"))
            .count(),
        3,
        "exactly three fixer attempts run: {:?}",
        run.emitted
    );
    assert!(
        run.emitted.contains(&"terminal_refuse3".to_string()),
        "the persistent failure ends at the terminal refusal: {:?}",
        run.emitted
    );
    assert!(
        !run.emitted.iter().any(|id| id.starts_with("render_final")),
        "no failed article is rendered: {:?}",
        run.emitted
    );
    for (id, prompt) in &run.fix_prompts {
        assert!(
            prompt.contains(UNSUPPORTED_SENTENCE) && prompt.contains(UNSUPPORTED_REASON),
            "{id} carries the exact sentence and reason on every attempt: {prompt}"
        );
    }
    let recheck3 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck3")
        .expect("recheck3 ran");
    let finding = recheck3.output["decision"]["Terminal"]["finding"]
        .as_str()
        .expect("the terminal decision names a finding");
    assert!(
        finding.contains(UNSUPPORTED_SENTENCE) && finding.contains(UNSUPPORTED_REASON),
        "the terminal finding names the failed sentence and reason: {finding}"
    );
    assert_eq!(
        recheck3.output["decision"]["Terminal"]["last_verdict"],
        json!("fail")
    );
}

/// @verify=BRC.4
#[test]
fn split_plan_still_refuses_without_fixer() {
    let definition = review_definition();
    let initial = convergence_sections();
    let inputs = review_inputs(&initial);
    // More unresolved sentences than SENTENCE_CAP: the real review_plan returns needs_split.
    let sentences: Vec<SentenceMapping> = (0..=SENTENCE_CAP)
        .map(|index| SentenceMapping {
            text: format!("Conveyor claim sentence {index}."),
            state: ClaimState::Unresolved,
            claim_id: None,
            artefact: None,
            candidates: vec![conveyor_blog::Candidate {
                kind: "artefact".to_owned(),
                id: Some(format!("c{index:012}")),
                text: "An artefact row.".to_owned(),
                date: Some("2026-12-19".to_owned()),
                note: None,
            }],
            reason: None,
        })
        .collect();
    let map = conveyor_blog::ClaimMapResult {
        slug: "convergence-review".to_owned(),
        sentences,
        slice_claim_ids: Vec::new(),
        verbatim_claims: "none".to_owned(),
    };
    let map_value = serde_json::to_value(&map).expect("claim map json");
    let run_id = Uuid::now_v7();
    let mut engine = Engine::new(&definition).expect("the review graph starts");
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut emitted: Vec<String> = Vec::new();
    let mut status = RunStatus::Running;
    for _ in 0..128 {
        let c = test_ctx(run_id, &inputs, &rows);
        let positions = Positions::new(&rows);
        let step = sched_plan(&definition, &mut engine, run_id, &c, &positions)
            .expect("plans a split review step");
        match step {
            Plan::Execute(request) => {
                let id = request.node_id.clone();
                emitted.push(id.clone());
                let result = match id.as_str() {
                    "check" => HostResult::succeeded(json!({
                        "slug": "convergence-review",
                        "ok": true,
                        "findings": [],
                        "evidence": {"first_40_words": "Conveyor makes work visible."}
                    })),
                    "claim_map" => HostResult::succeeded(map_value.clone()),
                    id if id == "review_plan" || id.starts_with("review_plan") => {
                        let input: ReviewPlanIn = serde_json::from_value(request.input.clone())
                            .expect("review_plan input");
                        HostResult::succeeded(
                            serde_json::to_value(review_plan(&input)).expect("plan json"),
                        )
                    }
                    "split_refuse" => HostResult::failed("needs_split"),
                    other => panic!("a split review must not run {other}"),
                };
                let row = apply(&definition, &mut engine, &request, result).expect("apply outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => rows.push(row),
            Plan::Finished(finished) => {
                status = finished;
                break;
            }
            other => panic!("unexpected split plan {other:?}"),
        }
    }
    assert_eq!(status, RunStatus::Failed, "{emitted:?}");
    assert!(emitted.contains(&"split_refuse".to_string()));
    assert!(
        !emitted
            .iter()
            .any(|id| id == "verify" || id.starts_with("target") || id.starts_with("fix")),
        "no verifier or fixer runs on a split: {emitted:?}"
    );
}

/// `@verify=B023CIT.2` — the review editor and fixer prompts carry the live v11 citation rule
/// (manifest declared sources, marker contract, checker locator rule and fail/repair contract),
/// the seeded `blog.review` mirrors the Rust builder, and `passedN` routes through a
/// `certify_finalN` (`blog.review_certify`) node before `render_finalN`.
/// `@verify=B023REV.3` — the prompts carry the repository-path exception and the seeded
/// `blog.review` mirrors the Rust builder.
#[test]
fn review_prompts_require_declared_source_citation_and_fixer_repair() {
    for marker in [
        "Citation rule enforced by the deterministic checker: every source id listed in the manifest contract `sources` field (the front-matter `sources:` line) MUST appear at least once as a proper citation in the article body; a book list in `sources:` is not a citation.",
        "The declared source ids are given in the user message; only those ids are declared.",
        "(for a secondary source never write ch. N; for a primary source \\{{cite:<source-id>, ch. N, pp. X–Y}})",
        "which renders as <span class=\"cite\">(<source-id>, <locator>)</span>",
        "A \\{{claim:...}} marker is NOT a citation.",
        "Judge only whether every declared source id appears at least once as such a citation marker anywhere in the article.",
        "Do not fail a row because a citation attributes a sentence to one source rather than another, and do not require or invent any source id that is not in the declared manifest sources list.",
        "If a declared source id has no citation marker anywhere, return verdict `fail`, row `evidence` (row 6), quoting the exact sentence where that source's citation belongs",
        "Repository-path citation rule: a dossier claim whose `sections` locator is a conveyor repository path",
        "never ask for a `§` citation derived from that repository path",
    ] {
        assert!(
            EDITOR_SYSTEM.contains(marker),
            "EDITOR_SYSTEM is missing {marker:?}: {EDITOR_SYSTEM}"
        );
    }
    for marker in [
        "CITATION FIX RULE: when the failing evidence is a citation finding — Failure source is `check_finding` with a message like `lists '<source-id>' in sources: but never cites it (a book list is not a citation)` or rule `sources.declared_not_cited`, `sources.cited_not_declared`, `sources.citation_outside_span`",
        "you MUST put a proper citation marker for that exact source id in the `replacement` text; do not merely reword prose and never drop the source.",
        "Do not copy the file path into the marker",
        "Copy the exact source id and locator from the Dossier slice's declared [[source]] claim for that source",
        "never hard-code or reuse a source id, URL or section example from these instructions or from memory",
        "WORD BAND RULE",
        "Before returning, check that each [[source]] id in the Dossier slice appears at least once as a \\{{cite:...}} marker in the replacement.",
        "A \\{{claim:...}} marker is NOT a citation.",
        "NEVER derive a section citation from a repository-path claim",
        "Exception: a source whose slice claim locator is a repository path has no external section citation",
    ] {
        assert!(
            FIXER_SYSTEM.contains(marker),
            "FIXER_SYSTEM is missing {marker:?}: {FIXER_SYSTEM}"
        );
    }
    assert!(
        FIXER_SYSTEM.contains(r"\{{cite:<source-id>, § <heading>}}"),
        "the template-escaped citation marker stays escaped: {FIXER_SYSTEM}"
    );
    assert!(
        VERIFIER_SYSTEM
            .contains("When failing with reason process_leak, name the leaking process term"),
        "VERIFIER_SYSTEM names the leaking process term: {VERIFIER_SYSTEM}"
    );

    let definition = review_definition();
    let system_of = |id: &str| {
        definition
            .node(id)
            .unwrap_or_else(|| panic!("review node {id}"))
            .input_template
            .as_ref()
            .expect("input template")["messages"][0]["content"]
            .as_str()
            .expect("system content")
            .to_owned()
    };
    let user_of = |id: &str| {
        definition
            .node(id)
            .unwrap_or_else(|| panic!("review node {id}"))
            .input_template
            .as_ref()
            .expect("input template")["messages"][1]["content"]
            .as_str()
            .expect("user content")
            .to_owned()
    };
    for (id, body, first40, claim_map) in [
        (
            "editor",
            "{{run.inputs.body}}",
            "{{steps.1.output.evidence.first_40_words}}",
            "claim_map",
        ),
        (
            "editor1",
            "{{nodes.render1.output.body}}",
            "{{nodes.check1.output.evidence.first_40_words}}",
            "claim_map1",
        ),
        (
            "editor2",
            "{{nodes.render2.output.body}}",
            "{{nodes.check2.output.evidence.first_40_words}}",
            "claim_map2",
        ),
        (
            "editor3",
            "{{nodes.render3.output.body}}",
            "{{nodes.check3.output.evidence.first_40_words}}",
            "claim_map3",
        ),
    ] {
        assert_eq!(system_of(id), EDITOR_SYSTEM, "{id} carries EDITOR_SYSTEM");
        let user = user_of(id);
        let expected_prefix = format!(
            "Article: {body}. First 40 words: {first40}. Manifest sources: {{{{run.inputs.contract.sources}}}}. Evidence level: {{{{run.inputs.contract.evidence}}}}. RQ stances: {{{{run.inputs.contract.rqs}}}}. Published: {{{{run.inputs.contract.published}}}}. Dossier (capture metadata in [[artefact]] note): {{{{run.inputs.dossier_toml}}}}. Sentences confirmed as attributed dossier claims (status_fidelity passes on these; 'none' when empty): {{{{nodes.{claim_map}.output.verbatim_claims}}}}. Apply rows 3, 6, 12, status_fidelity and process_leak; quote the sentence you judged. Return ONLY the JSON EditorVerdict object (row, verdict, quote, reason, failures), with every failing sentence in `failures`, with no prose and no code fences. Declared manifest `sources:` ids: {{{{run.inputs.contract.sources}}}}. Verify every declared source id listed there appears as a citation marker \\{{{{cite:<source-id>, ...}}}} (or rendered <span class=\"cite\">(<source-id>, ...)</span>) in the article; if one is missing, return row `evidence`, verdict fail, quoting where the citation belongs; if all declared ids are cited, do not fail on this rule."
        );
        assert_eq!(user, expected_prefix, "{id} user prompt matches v11");
    }
    for (id, loop_id, attempt) in [
        ("fix1", "fixloop1", 1),
        ("fix2", "fixloop2", 2),
        ("fix3", "fixloop3", 3),
    ] {
        assert_eq!(system_of(id), FIXER_SYSTEM, "{id} carries FIXER_SYSTEM");
        let user = user_of(id);
        assert!(
            user.starts_with(&format!(
                "Attempt {attempt}/3. Failing beat: {{{{loops.{loop_id}.item.beat}}}}. Current beat text: {{{{loops.{loop_id}.item.beat_text}}}}. Failure source: {{{{loops.{loop_id}.item.source}}}}. Failing evidence: {{{{loops.{loop_id}.item.evidence}}}}. Reason: {{{{loops.{loop_id}.item.reason}}}}. Dossier slice: {{{{loops.{loop_id}.item.dossier_slice}}}}. All failures recorded for this beat: {{{{loops.{loop_id}.item.failures_text}}}}."
            )),
            "{id} user prompt binds attempt {attempt}/{loop_id}: {user}"
        );
        for marker in [
            "If Failure source is check_finding or the Failing evidence names a declared source that is never cited, your replacement MUST include that source's \\{{cite:<source-id>, <locator>}} marker copied verbatim from the Dossier slice's declared claim for that source; rewording prose without a cite marker does not fix the finding.",
            "Never hard-code or reuse a source id, URL or section example from these instructions or from memory",
            "Declared manifest `sources:` ids: {{run.inputs.contract.sources}}. Every source declared there must be cited.",
            "never write a § citation derived from that path",
            "with the exact URL string copied verbatim from the slice's declared claim when present",
            "WORD BAND RULE: do not reduce the article below the series minimum word count",
        ] {
            assert!(
                user.contains(marker),
                "{id} user prompt is missing {marker:?}: {user}"
            );
        }
    }

    // The fix-loop pass must certify its passing review before the terminal render.
    for n in 1..=3 {
        let id = format!("certify_final{n}");
        let node = definition
            .node(&id)
            .unwrap_or_else(|| panic!("{id} exists"));
        assert_eq!(
            node.action.as_deref(),
            Some("blog.review_certify"),
            "{id} is a review certify action"
        );
        let template = node.input_template.as_ref().expect("certify_final input");
        assert_eq!(template["writer_run"], json!("{{run.inputs.writer_run}}"));
        assert_eq!(template["verifier_run"], json!("{{run.id}}"));
        assert_eq!(
            template["verdict"],
            json!(format!("{{{{nodes.editor{n}.output.output}}}}"))
        );
        assert_eq!(
            template["convergence"],
            json!(format!("{{{{nodes.converge{n}.output}}}}"))
        );
        assert_eq!(
            template["dossier_toml"],
            json!("{{run.inputs.dossier_toml}}")
        );
        let passed = format!("passed{n}");
        let render = format!("render_final{n}");
        assert!(
            definition.edges.iter().any(|edge| {
                edge.from == passed && edge.to == id && edge.when == Some(EdgeWhen::True)
            }),
            "{passed} routes true to {id}: {:?}",
            definition.edges
        );
        assert!(
            definition
                .edges
                .iter()
                .any(|edge| edge.from == id && edge.to == render && edge.when.is_none()),
            "{id} routes to {render}: {:?}",
            definition.edges
        );
        assert!(
            !definition
                .edges
                .iter()
                .any(|edge| edge.from == passed && edge.to == render),
            "{passed} never skips certification straight to {render}"
        );
    }

    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == "blog.review")
        .expect("blog.review is seeded")
        .definition
        .clone();
    assert_eq!(
        seeded, definition,
        "the seeded blog.review mirrors the builder"
    );
    for id in ["editor", "editor1", "editor2", "editor3"] {
        let system = seeded
            .node(id)
            .expect("seeded editor")
            .input_template
            .as_ref()
            .expect("seeded editor input")["messages"][0]["content"]
            .as_str()
            .expect("seeded editor system content");
        assert!(
            system.contains("A \\{{claim:...}} marker is NOT a citation."),
            "the seeded {id} carries the citation rule: {system}"
        );
    }
    for id in ["fix1", "fix2", "fix3"] {
        let system = seeded
            .node(id)
            .expect("seeded fixer")
            .input_template
            .as_ref()
            .expect("seeded fixer input")["messages"][0]["content"]
            .as_str()
            .expect("seeded fixer system content");
        assert!(
            system.contains("CITATION FIX RULE")
                && system.contains(
                    "Copy the exact source id and locator from the Dossier slice's declared [[source]] claim for that source"
                )
                && system.contains("WORD BAND RULE"),
            "the seeded {id} carries the citation fix rule: {system}"
        );
    }
    for n in 1..=3 {
        let id = format!("certify_final{n}");
        assert_eq!(
            seeded.node(&id).and_then(|node| node.action.as_deref()),
            Some("blog.review_certify"),
            "the seeded workflow carries {id}"
        );
    }
}

/// `@verify=B023REV.6`, `@verify=B023REV.7` — the bounded fix loop plans only unresolved
/// sentences not cleared in an earlier attempt, carries cleared unchanged sentences across
/// attempts transitively, and always re-verifies changed or previously failed sentences.
#[test]
fn convergence_loop_carries_cleared_sentences_across_attempts() {
    let sentence = |text: &str| SentenceMapping {
        text: text.to_owned(),
        state: ClaimState::Unresolved,
        claim_id: None,
        artefact: None,
        candidates: vec![conveyor_blog::Candidate {
            kind: "artefact".to_owned(),
            id: Some("c000000000001".to_owned()),
            text: "Presence is projected from live run and lease state.".to_owned(),
            date: Some("2026-12-19".to_owned()),
            note: None,
        }],
        reason: None,
    };
    let pass = |text: &str| {
        json!({"output": serde_json::to_string(&json!({
            "sentence": text,
            "verdict": "pass",
            "reason": "a dated artefact supports it"
        })).expect("verdict json")})
    };
    let fail = |text: &str| {
        json!({"output": serde_json::to_string(&json!({
            "sentence": text,
            "verdict": "fail",
            "reason": "no dated artefact supports it"
        })).expect("verdict json")})
    };

    // Attempt 0: A clears, B fails.
    let a = sentence("Sentence A is supported.");
    let b = sentence("Sentence B is unsupported.");
    let first = review_converge(&ReviewConvergeIn {
        sentences: vec![a.clone(), b.clone()],
        verdicts: vec![pass(&a.text), fail(&b.text)],
        cleared: Vec::new(),
    });
    assert!(!first.ok);
    assert_eq!(first.failing.len(), 1);
    assert_eq!(first.cleared, vec![a.text.clone()]);

    // Attempt 1 plans only B (A's text is unchanged and cleared); B gains a verdict and fails
    // again; a newly appearing sentence C is also planned only when it is new.
    let plan1 = review_plan(&ReviewPlanIn {
        sentences: vec![a.clone(), b.clone()],
        cleared: first.cleared.clone(),
    });
    match plan1 {
        conveyor_workflow::blog_review::ReviewPlanResult::Plan { items, count } => {
            assert_eq!(count, 1, "only the failed sentence is planned again");
            assert_eq!(items[0].text, b.text);
        }
        other => panic!("expected a plan: {other:?}"),
    }
    let b_changed = sentence("Sentence B is now supported.");
    let second = review_converge(&ReviewConvergeIn {
        sentences: vec![a.clone(), b_changed.clone()],
        verdicts: vec![pass(&b_changed.text)],
        cleared: first.cleared.clone(),
    });
    assert!(second.ok, "{:?}", second.failing);
    assert_eq!(second.resolved, 2);
    assert_eq!(
        second.cleared,
        vec![a.text.clone(), b_changed.text.clone()],
        "A carried and the changed B verified now both clear"
    );

    // Attempt 2 sees A and B unchanged and C new: only C is planned; A and B are carried
    // transitively through the prior convergence's cleared union.
    let c = sentence("Sentence C is new.");
    let plan2 = review_plan(&ReviewPlanIn {
        sentences: vec![a.clone(), b_changed.clone(), c.clone()],
        cleared: second.cleared.clone(),
    });
    match plan2 {
        conveyor_workflow::blog_review::ReviewPlanResult::Plan { items, count } => {
            assert_eq!(count, 1, "only the new sentence C is verified");
            assert_eq!(items[0].text, c.text);
        }
        other => panic!("expected a plan: {other:?}"),
    }
    let third = review_converge(&ReviewConvergeIn {
        sentences: vec![a, b_changed, c.clone()],
        verdicts: vec![pass(&c.text)],
        cleared: second.cleared.clone(),
    });
    assert!(third.ok, "{:?}", third.failing);
    assert_eq!(third.resolved, 3);
    assert_eq!(third.cleared.len(), 3);

    // A sentence whose text changed back to a text not in the prior cleared set is planned and
    // needs a fresh verdict again (every final sentence verified at least once).
    let returned = sentence("Sentence B is unsupported.");
    let plan_back = review_plan(&ReviewPlanIn {
        sentences: vec![returned.clone()],
        cleared: third.cleared.clone(),
    });
    match plan_back {
        conveyor_workflow::blog_review::ReviewPlanResult::Plan { items, count } => {
            assert_eq!(count, 1, "a changed-back sentence is verified again");
            assert_eq!(items[0].text, returned.text);
        }
        other => panic!("expected a plan: {other:?}"),
    }

    // The graph threads each prior convergence's cleared union into the next plan and converge.
    let definition = review_definition();
    let input_of = |id: &str| {
        definition
            .node(id)
            .and_then(|node| node.input_template.clone())
            .expect("node input")
    };
    assert_eq!(
        input_of("review_plan1")["cleared"],
        json!("{{nodes.converge.output.cleared}}")
    );
    assert_eq!(
        input_of("converge1")["cleared"],
        json!("{{nodes.converge.output.cleared}}")
    );
    assert_eq!(
        input_of("review_plan2")["cleared"],
        json!("{{nodes.converge1.output.cleared}}")
    );
    assert_eq!(
        input_of("converge2")["cleared"],
        json!("{{nodes.converge1.output.cleared}}")
    );
    assert_eq!(
        input_of("review_plan3")["cleared"],
        json!("{{nodes.converge2.output.cleared}}")
    );
    assert_eq!(
        input_of("converge3")["cleared"],
        json!("{{nodes.converge2.output.cleared}}")
    );
}
