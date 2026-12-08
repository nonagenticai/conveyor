//! B06 (#1718) — drive the review rung **through the workflow**, not just the unit contract.
//!
//! This file is the single binding for scenarios B06.4 (the re-check is bounded at three attempts)
//! and B06.8 (the authoring run cannot certify its own draft): both are enforced by the graph in
//! `blog_review::review_definition` and by the review-gate actions its nodes name. The tests run
//! the graph through the engine, invoking the **real** `conveyor-blog` primitives
//! (`request_verdict`, `apply_fixer`, `RecheckLoop`) at each gate node, so the refusal and the
//! bound fire at runtime.

use conveyor_blog::{
    ArticleSections, Attempt, ClaimMapInput, ClaimState, Decision, EditorVerdict, FixerRequest,
    RecheckLoop, Row, Verdict, apply_fixer, changed_beats, claim_map, request_verdict,
};
use conveyor_workflow::blog_review::{agent_node_ids, review_definition};
use conveyor_workflow::definition::{Definition, NodeKindTag};
use conveyor_workflow::engine::{Engine, RunStatus};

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
/// real review primitive for the gate nodes (`certify`, `apply.N`, `recheck.N`).
struct Driven {
    emitted: Vec<String>,
    status: RunStatus,
    loop_state: RecheckLoop,
    last_decision: Option<Decision>,
    fix_scope_ok: bool,
}

fn drive(writer_run: &str, verifier_run: &str) -> Driven {
    let definition = review_definition();
    let mut engine = Engine::new(&definition).expect("the review graph has one start");
    let mut emitted = Vec::new();
    let mut loop_state = RecheckLoop::new();
    let mut last_decision = None;
    let mut fix_scope_ok = true;

    loop {
        let advance = engine.advance(&definition);
        if advance.status.is_terminal() {
            return Driven {
                emitted,
                status: advance.status,
                loop_state,
                last_decision,
                fix_scope_ok,
            };
        }
        let Some(step) = advance.steps.first() else {
            return Driven {
                emitted,
                status: advance.status,
                loop_state,
                last_decision,
                fix_scope_ok,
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
            id if id.starts_with("apply.") => {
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
            id if id.starts_with("recheck.") => {
                loop_state
                    .record(Attempt::StillFailing {
                        verdict: Verdict::Fail,
                        finding: "the transfer section still maps only".to_string(),
                    })
                    .expect("within the three-attempt bound");
                last_decision = Some(loop_state.decision());
                engine.succeeded(&definition, id, None).expect("advance")
            }
            _ => engine.succeeded(&definition, &id, None).expect("advance"),
        }
    }
}

/// @verify=B06.8 — the authoring run cannot certify its own draft.
#[test]
fn b06_8_writer_cannot_certify_through_the_workflow() {
    // The certify node refuses a self-certifying run: the run fails before any fix attempt.
    let same = drive("run-authoring-1", "run-authoring-1");
    assert_eq!(same.status, RunStatus::Failed, "{:?}", same.emitted);
    assert!(same.emitted.contains(&"certify".to_string()));
    assert!(
        !same.emitted.iter().any(|id| id.starts_with("fix.")),
        "a refused certification stops before any fix: {:?}",
        same.emitted
    );

    // A fresh run passes the certify node and reaches the bounded correction chain.
    let fresh = drive("run-authoring-1", "run-editor-2");
    assert!(fresh.emitted.contains(&"certify".to_string()));
    assert!(fresh.emitted.iter().any(|id| id == "fix.1"));
}

/// @verify=B06.4 — the re-check is bounded at three attempts, and no fourth is planned.
#[test]
fn b06_4_recheck_is_bounded_through_the_workflow() {
    let definition = review_definition();
    let driven = drive("run-authoring-1", "run-editor-2");

    // Exactly three re-check attempts ran, then the run completed.
    assert_eq!(
        driven
            .emitted
            .iter()
            .filter(|id| id.starts_with("recheck."))
            .count(),
        3,
        "{:?}",
        driven.emitted
    );
    assert_eq!(driven.status, RunStatus::Succeeded, "{:?}", driven.emitted);
    assert_eq!(driven.loop_state.attempts(), 3);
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
    for forbidden in ["fix.4", "apply.4", "recheck.4"] {
        assert!(
            definition.node(forbidden).is_none(),
            "a fourth attempt node {forbidden} must not exist"
        );
    }
    assert!(
        !definition
            .nodes
            .iter()
            .any(|node| node.kind == NodeKindTag::Loop),
        "the bound is structural, not an unbounded loop node"
    );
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
    assert_eq!(action_of("claim_map"), "blog.claim_map");
    assert_eq!(action_of("certify"), "blog.review_certify");
    for attempt in 1..=3 {
        assert_eq!(action_of(&format!("apply.{attempt}")), "blog.review_fix");
        assert_eq!(
            action_of(&format!("recheck.{attempt}")),
            "blog.review_recheck"
        );
    }
    assert_eq!(
        agent_node_ids(&definition),
        vec![
            "verifier".to_string(),
            "editor".to_string(),
            "fix.1".to_string(),
            "fix.2".to_string(),
            "fix.3".to_string()
        ]
    );

    // The row-5 escalation has a real home: a `blog-fact-verifier` node sits after `claim_map` and
    // is fed by its `sentences` output, and the claim map really produces an unresolved sentence
    // with candidate rows for it to decide.
    let verifier = definition
        .node("verifier")
        .expect("the fact-verifier node is in the graph");
    assert_eq!(
        verifier.action.as_deref(),
        Some(conveyor_workflow::AGENT_ACTION)
    );
    let verifier_input = serde_json::to_string(&verifier.input_template).expect("input json");
    assert!(
        verifier_input.contains("steps.2.output.sentences"),
        "the verifier consumes the claim map's sentences: {verifier_input}"
    );
    assert!(
        definition
            .edges
            .iter()
            .any(|edge| edge.from == "claim_map" && edge.to == "verifier"),
        "claim_map feeds the verifier"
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
