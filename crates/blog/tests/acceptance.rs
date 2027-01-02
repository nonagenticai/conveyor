//! B06 (issue #1718) — acceptance: the review rung refuses unsupported prose.
//!
//! Each scenario is tagged exactly once, on the file that is its binding proof:
//!
//! * Scenario B06.1 — [b06_1] the deterministic checker enforces the mechanical rows.
//! * Scenario B06.2 — [b06_2] the boundary row fails on a quoted transfer sentence.
//! * Scenario B06.3 — [b06_3] the fixer touches only the failing section.
//! * Scenario B06.5 — [b06_5] the deterministic checker never judges tone.
//! * Scenario B06.6 — [b06_6] row 5 joins claims to artefacts and escalates the unresolved.
//!
//! Scenario B06.4 (bounded re-check) and B06.8 (no self-certification) are bound by
//! `crates/workflow/tests/blog_review.rs`, which drives them through the engine (the stronger,
//! runtime proof); their unit-level checks live here without the tag.
//!
//! B06.7 (the differential) lives in `tests/parity.rs`.

use crate::common;

use std::collections::BTreeMap;

use conveyor_blog::{
    ArticleSections, Attempt, CheckInput, ClaimState, EditorVerdict, FixerRequest, RecheckLoop,
    Row, Verdict, VerdictError, apply_fixer, changed_beats, check, claim_map, request_verdict,
    validate_verdict,
};

/// Run `blog.check` over a fixture with its OG card present.
fn check_fixture(relative: &str, slug: &str) -> conveyor_blog::CheckReport {
    // Fixtures predate the unconditional research requirement; add a valid dossier path and
    // mark it present so these tests isolate the B06 row under test.
    let source = common::source(relative).replacen(
        "sources: msp-5\n",
        &format!("sources: msp-5\nresearch: research/{slug}.toml\n"),
        1,
    );
    let og_cards = vec![format!("blog-{slug}")];
    let input = CheckInput {
        slug: slug.to_string(),
        source,
        og_cards,
        dossier_toml: Some(common::CLEAN_DOSSIER.to_string()),
        dossier_present: true,
        sources_toml: None,
    };
    check(&input, &common::vocabulary())
}

/// `@verify=B06.1`
#[test]
fn b06_1() {
    // A conforming article (seven beats in order, manifest satisfies §6) returns zero findings.
    let clean = check_fixture("contract/fields-clean.html", "fields-clean");
    assert!(
        clean.findings.is_empty(),
        "the conforming article must be clean: {:?}",
        clean.findings
    );
    assert!(clean.ok);

    // A fixture with an out-of-order beat returns exactly one finding naming the beat.
    let out_of_order = check_fixture("b06/beats-out-of-order.html", "beats-out-of-order");
    assert_eq!(
        out_of_order.findings.len(),
        1,
        "exactly one finding for an out-of-order article: {:?}",
        out_of_order.findings
    );
    let finding = &out_of_order.findings[0];
    assert_eq!(finding.rule, "beats.order");
    assert!(
        finding.message.contains("transfer"),
        "the finding names the offending beat: {}",
        finding.message
    );
    assert!(!out_of_order.ok);
}

/// `@verify=B06.2`
#[test]
fn b06_2() {
    // A transfer section that only maps the framework, never stating what does not transfer.
    let transfer_sentence = "The counter-argument is real: fewer starts can look like less work even when more work is actually finished and accepted.";

    // A fresh editor judges row 3 FAIL and quotes the exact transfer sentence it judged.
    let verdict = EditorVerdict {
        row: Row::Transfer,
        verdict: Verdict::Fail,
        quote: transfer_sentence.to_string(),
        reason: "the transfer section maps the framework but never states what does not transfer"
            .to_string(),
        failures: Vec::new(),
    };
    assert!(validate_verdict(&verdict).is_ok());
    assert_eq!(verdict.verdict, Verdict::Fail);
    assert_eq!(verdict.row, Row::Transfer);
    assert_eq!(verdict.quote, transfer_sentence);

    // A verdict without a quote is refused.
    let no_quote = EditorVerdict {
        quote: String::new(),
        ..verdict
    };
    assert_eq!(validate_verdict(&no_quote), Err(VerdictError::MissingQuote));

    // A whitespace-only quote is still no quote.
    let blank_quote = EditorVerdict {
        quote: "   \n".to_string(),
        ..no_quote
    };
    assert_eq!(
        validate_verdict(&blank_quote),
        Err(VerdictError::MissingQuote)
    );
}

fn seven_beats() -> ArticleSections {
    let mut beats = BTreeMap::new();
    for beat in [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ] {
        beats.insert(beat.to_string(), format!("the {beat} beat, as written"));
    }
    ArticleSections {
        order: beats.keys().cloned().collect(),
        beats,
    }
}

/// `@verify=B06.3`
#[test]
fn b06_3() {
    let before = seven_beats();
    let request = FixerRequest {
        failing_beat: "transfer".to_string(),
        replacement: "the transfer beat, rewritten to state what does not transfer".to_string(),
        slice_claim_ids: vec!["c000000000001".to_string()],
    };
    let after = apply_fixer(&before, &request).expect("a known beat");

    // The transfer section changes ...
    assert_eq!(
        after.beats.get("transfer").map(String::as_str),
        Some("the transfer beat, rewritten to state what does not transfer")
    );
    // ... and every other beat is byte-identical.
    assert_eq!(changed_beats(&before, &after), vec!["transfer".to_string()]);
    for beat in [
        "claim",
        "classical",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ] {
        assert_eq!(
            before.beats.get(beat),
            after.beats.get(beat),
            "beat {beat} must be byte-identical"
        );
    }
    assert_eq!(before.order, after.order);
}

/// Unit-level check of the bounded loop. The scenario-4 binding is
/// `crates/workflow/tests/blog_review.rs`, which drives it through the engine.
#[test]
fn b06_4() {
    let mut loop_ = RecheckLoop::new();
    for _ in 0..3 {
        loop_
            .record(Attempt::StillFailing {
                verdict: Verdict::Fail,
                finding: "the transfer section still maps only".to_string(),
            })
            .expect("within budget");
    }
    assert_eq!(loop_.attempts(), 3);

    match loop_.decision() {
        conveyor_blog::Decision::Terminal {
            finding,
            last_verdict,
            attempts,
        } => {
            assert_eq!(attempts, 3);
            assert_eq!(
                last_verdict, "fail",
                "the terminal finding names the last verdict"
            );
            assert!(finding.contains("fail"), "names the verdict: {finding}");
            assert!(finding.contains('3'));
        }
        other => panic!("expected a terminal finding, got {other:?}"),
    }

    // No fourth attempt is planned.
    assert_eq!(
        loop_.record(Attempt::StillFailing {
            verdict: Verdict::Fail,
            finding: "a fourth attempt".to_string(),
        }),
        Err(conveyor_blog::LoopError::Exhausted)
    );
    assert_eq!(loop_.attempts(), 3);
}

/// `@verify=B06.5`
#[test]
fn b06_5() {
    // Hyperbolic prose that satisfies every mechanical rule.
    let report = check_fixture("contract/hyperbole-clean.html", "hyperbole-clean");
    assert!(
        report.findings.is_empty(),
        "the hyperbolic-but-legal article must be mechanically clean: {:?}",
        report.findings
    );
    // It emits no tone or argument verdict.
    for finding in &report.findings {
        let rule = finding.rule.to_ascii_lowercase();
        assert!(
            !rule.contains("tone") && !rule.contains("argument"),
            "the checker must never judge tone or argument: {rule}"
        );
    }
}

/// `@verify=B06.6`
#[test]
fn b06_6() {
    let dossier = r#"
[meta]
slug = "b06-claim-map"
title = "B06 claim map"

[[source]]
id = "conveyor-metrics"

[[source.claim]]
text = "Every conveyor metric figure is a read-time aggregate."
chapters = "ch. 9"
pages = "pp. 1–2"

[[artefact]]
claim = "Every conveyor metric figure is a read-time aggregate."
kind = "migration"
ref = "nonagenticai/conveyor crates/store/src/metrics.rs@a1b2c3"
date = "2026-12-06"

[[open_question]]
text = "The edition of the thirtieth-anniversary printing is not yet confirmed."
"#;
    let body = "Every conveyor metric figure is a read-time aggregate. The river runs past the old mill every spring. The edition of the thirtieth-anniversary printing is not yet confirmed.";
    let input = conveyor_blog::ClaimMapInput {
        slug: "b06-claim-map".to_string(),
        body: body.to_string(),
        dossier_toml: dossier.to_string(),
        sections: None,
    };
    let map = claim_map(&input).expect("the dossier parses");
    assert_eq!(map.sentences.len(), 3, "{:?}", map.sentences);

    // Sentence 1: resolved, names a dossier claim and a dated artefact.
    let resolved = &map.sentences[0];
    assert_eq!(resolved.state, ClaimState::Resolved);
    assert!(resolved.claim_id.is_some(), "names a dossier claim");
    let artefact = resolved
        .artefact
        .as_ref()
        .expect("a resolved sentence names a dated artefact");
    assert_eq!(artefact.date, "2026-12-06");
    assert!(!artefact.reference.is_empty());

    // Sentence 2: unresolved, carrying its exact sentence and candidate rows.
    let unresolved = &map.sentences[1];
    assert_eq!(unresolved.state, ClaimState::Unresolved);
    assert_eq!(
        unresolved.text,
        "The river runs past the old mill every spring."
    );
    assert!(
        !unresolved.candidates.is_empty(),
        "an unresolved sentence carries candidate rows to the verifier"
    );
    assert!(
        unresolved
            .candidates
            .iter()
            .any(|candidate| candidate.kind == "artefact")
    );

    // Sentence 3: answered from an open question is a failed assertion.
    let failed = &map.sentences[2];
    assert_eq!(failed.state, ClaimState::Failed);
    assert_eq!(
        failed.reason.as_deref(),
        Some("answered_from_open_question")
    );
    assert_eq!(failed.candidates[0].kind, "open_question");

    // The join into blog.dossier_slice: the claims a verifier or fixer needs.
    assert!(!map.slice_claim_ids.is_empty());
}

/// Unit-level check of self-certification refusal. The scenario-8 binding is
/// `crates/workflow/tests/blog_review.rs`, which drives it through the engine.
#[test]
fn b06_8() {
    // The L2 judgement is refused within the authoring run that produced the draft.
    assert_eq!(
        request_verdict("run-authoring-123", "run-authoring-123"),
        Err(conveyor_blog::CertificationError::SameRun)
    );
    // A fresh run may return a verdict.
    assert!(request_verdict("run-authoring-123", "run-editor-456").is_ok());

    // A fresh editor's verdict is PASS, FAIL or UNVERIFIABLE, with quoted evidence.
    let unverifiable = EditorVerdict {
        row: Row::Evidence,
        verdict: Verdict::Unverifiable,
        quote: "The gate is where a defect that should have been caught is caught.".to_string(),
        reason: "the dossier does not settle the evidence level".to_string(),
        failures: Vec::new(),
    };
    assert!(validate_verdict(&unverifiable).is_ok());
    assert_eq!(unverifiable.verdict, Verdict::Unverifiable);

    // UNVERIFIABLE is recorded, never converted to PASS.
    assert_eq!(unverifiable.verdict.publication_state(), "unverifiable");
    assert!(!unverifiable.verdict.clears());
    for verdict in [Verdict::Pass, Verdict::Fail, Verdict::Unverifiable] {
        assert_eq!(verdict.publication_state(), verdict_expected(verdict));
    }
}

fn verdict_expected(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Pass => "pass",
        Verdict::Fail => "fail",
        Verdict::Unverifiable => "unverifiable",
    }
}

/// Row 5's join is correct **end-to-end**: only real claim ids (`c…`) enter `slice_claim_ids`, an
/// open-question answer stays a `failed` verdict, and driving `blog.dossier_slice` over the join
/// never returns `UnknownClaimId`.
#[test]
fn claim_map_to_dossier_slice_never_yields_unknown_claim_id() {
    let dossier = r#"
[meta]
slug = "b06-join"
title = "B06 join"

[[source]]
id = "conveyor-metrics"

[[source.claim]]
text = "Every conveyor metric figure is a read-time aggregate."
chapters = "ch. 9"
pages = "pp. 1–2"

[[source]]
id = "conveyor-scheduler"

[[source.claim]]
text = "The scheduler drains the queue in document order."
chapters = "ch. 10"
pages = "pp. 3–4"

[[artefact]]
claim = "Every conveyor metric figure is a read-time aggregate."
kind = "metric"
ref = "nonagenticai/conveyor crates/store/src/metrics.rs@a1b2c3"
date = "2026-12-06"

[[artefact]]
claim = "The scheduler drains the queue in document order."
kind = "repo_path"
ref = "nonagenticai/conveyor crates/workflow/src/scheduler.rs@d4e5f6"
date = "2026-12-05"

[[open_question]]
text = "The edition of the thirtieth-anniversary printing is not yet confirmed."
"#;
    let body = "Every conveyor metric figure is a read-time aggregate. The edition of the thirtieth-anniversary printing is not yet confirmed.";
    let map = claim_map(&conveyor_blog::ClaimMapInput {
        slug: "b06-join".to_string(),
        body: body.to_string(),
        dossier_toml: dossier.to_string(),
        sections: None,
    })
    .expect("the dossier parses");

    // The open-question answer stays a failed verdict and contributes no slice id.
    let failed = map
        .sentences
        .iter()
        .find(|sentence| sentence.state == ClaimState::Failed)
        .expect("the open-question sentence is a failed assertion");
    assert_eq!(
        failed.reason.as_deref(),
        Some("answered_from_open_question")
    );
    assert!(
        map.slice_claim_ids.iter().all(|id| !id.starts_with('q')),
        "no open-question id enters the slice: {:?}",
        map.slice_claim_ids
    );
    assert!(
        map.slice_claim_ids.iter().all(|id| id.starts_with('c')),
        "only real claim ids enter the slice: {:?}",
        map.slice_claim_ids
    );

    // Driving blog.dossier_slice over the join never returns an unknown claim id. `slice` selects
    // by the assigned stable id, so it runs on the merged dossier; merge's stable id is the same
    // content id `claim_map` computes, which is what makes the join clean.
    let parsed = conveyor_blog::Dossier::parse_toml(dossier).expect("the dossier parses");
    let merged = conveyor_blog::merge::merge(&[parsed]);
    let sliced = conveyor_blog::slice::slice(&merged.dossier, &map.slice_claim_ids, None);
    assert!(
        !matches!(sliced, Err(conveyor_blog::slice::SliceError::Unknown(_))),
        "claim_map→dossier_slice returned an unknown claim id: {:?}",
        sliced
    );
    assert!(
        sliced.is_ok(),
        "the join must slice cleanly: {:?}",
        sliced.err()
    );
}
