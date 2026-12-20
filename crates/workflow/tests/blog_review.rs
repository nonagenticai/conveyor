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
    ArticleSections, ClaimMapInput, ClaimState, Decision, EditorVerdict, FixerRequest, Row,
    Verdict, apply_fixer, changed_beats, claim_map, request_verdict,
};
use conveyor_workflow::blog_review::{
    EDITOR_SYSTEM, FIXER_SYSTEM, ReviewPlanIn, SENTENCE_CAP, VERIFIER_SYSTEM, VERIFIER_USER,
    agent_node_ids, review_definition, review_plan,
};
use conveyor_workflow::definition::{Definition, NodeKindTag};
use conveyor_workflow::engine::{Engine, NodeOutcome, RunStatus};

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
            id if id.starts_with("terminal_refuse") => engine
                .failed(&definition, id, "review_terminal_fail")
                .expect("advance"),
            // A clean draft: the plan routes into the loop, which has no unresolved sentence and
            // therefore zero iterations; the `done` edge still fires.
            "review.ok" | "converge.ok" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::Condition(true)))
                .expect("advance"),
            "sentences" => engine
                .succeeded(&definition, &id, Some(NodeOutcome::LoopItems(Vec::new())))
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
    // R08 adds exactly one loop — the per-sentence verifier fan-out, capped at SENTENCE_CAP. The
    // fixer bound stays structural: there is still no fix/apply/recheck loop and no fourth attempt.
    let loops: Vec<_> = definition
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKindTag::Loop)
        .collect();
    assert_eq!(loops.len(), 1, "only the sentence loop exists");
    assert_eq!(loops[0].id, "sentences");
    assert_eq!(loops[0].max_iterations, Some(SENTENCE_CAP));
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
    assert_eq!(action_of("convergence_refuse"), "blog.split_refuse");
    assert_eq!(action_of("certify"), "blog.review_certify");
    for attempt in 1..=3 {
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
        // The recheck consumes the typed CheckReport and the editor's verdict, never the fixer
        // request; the condition nodes compare the serialised Decision with `eq`.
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
                && !recheck_input.contains("nodes.editor.output.output")
                && !recheck_input.contains(&format!("nodes.fix{attempt}.output.output")),
            "recheck{attempt} derives the attempt from the check result and the fresh editor verdict: {recheck_input}"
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
            "editor1".to_string(),
            "fix2".to_string(),
            "editor2".to_string(),
            "fix3".to_string(),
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
        assert!(
            fix_input.contains(&format!("nodes.target{attempt}.output.beat"))
                && fix_input.contains(&format!("nodes.target{attempt}.output.dossier_slice"))
                && !fix_input.contains("run.inputs.dossier_slice")
                && !fix_input.contains("run.inputs.failing_beat")
                && !fix_input.contains("dossier_toml"),
            "fix{attempt} gets the derived beat and slice: {fix_input}"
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
