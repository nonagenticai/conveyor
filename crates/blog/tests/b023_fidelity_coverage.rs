//! B-023 source-claim fidelity and citation-coverage guards over the homepage PR #354 audit
//! patterns.

use crate::common;

use conveyor_blog::evidence::{
    capture_claim_text, claim_grounded_in_capture, claim_unsupported_terms, clean_capture_text,
    missing_capture_claim_text,
};
use conveyor_blog::{
    ArticleInput, ArticleSections, CheckInput, ClaimMapInput, ClaimState, Severity, check,
    check_article, claim_map,
};
use std::collections::BTreeMap;

/// The real LEI visual-management capture text (with the scraper artifact stripped).
const LEI_CAPTURE: &str = "Visual Management - Lean Enterprise Institute\nVisual Management\nThe placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved.\nSee:\nAndon\n;\nJidoka";

const PR354_CLAIM: &str = "Visual management is defined by the Lean Enterprise Institute as a technique that makes information visible so that problems and status can be understood at a glance by anyone in the workplace.";
const FAITHFUL_CLAIM: &str = "The Lean Enterprise Institute's published lexicon defines visual management as the placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved.";
/// The live B-023 retry dossier's only lean.org source claim: an attribution-only sentence
/// that omits the captured 44-word definition.
const THIN_CLAIM: &str =
    "Visual Management is a term defined in the Lean Enterprise Institute lexicon.";

const LEI_URL: &str = "https://www.lean.org/lexicon-terms/visual-management/";

const PR354_CLASSICAL: &str = "The Lean Enterprise Institute defines visual management as a technique that makes information visible so that problems and status can be understood at a glance by anyone in the workplace {{cite:imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/}}. In traditional manufacturing, visual management is never a standalone intervention. It is one component of a broader management system that pairs visible status with standardized work, kaizen cycles of continuous improvement, and gemba walks in which leaders go to the actual place where work happens to observe conditions firsthand. The board on the factory floor shows the current state; the kaizen cycle uses that visibility to identify problems, test countermeasures, and establish new standards. The gemba walk grounds the observation in physical reality rather than relying on digital proxies. Visibility is the precondition that makes improvement possible, but it is not the improvement itself. The surrounding infrastructure of problem-solving routines, standard-setting discipline, and physical presence is what converts a visible board into a functioning management system. This distinction matters because the lean tradition has produced a strong association between visual management and operational improvement, and that association can lead practitioners to assume that deploying a visibility mechanism automatically delivers the outcomes that the surrounding system produces.";

fn lei_dossier() -> String {
    format!(
        r#"[meta]
slug = "fields-clean"
title = "Visual management visible without asking"
rqs = ["RQ-2:complicates"]

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"
url = "{LEI_URL}"

[[source.claim]]
text = "{FAITHFUL_CLAIM}"
kind = "secondary"
sections = "Visual Management definition"
url = "{LEI_URL}"

[[source.claim]]
text = "In a Lean Post article on daily management systems, Michael Ballé states that visual management supports lean practice with physical artifacts — kanban cards, an andon cord, visual identification, visual standards distinguishing OK from not-OK, and a board showing whether the team is ahead or late on the schedule — and that its purpose is to guide attention and make abnormalities easy to spot, not to control behaviour."
kind = "secondary"
sections = "Visual management at the gemba"
url = "https://www.lean.org/the-lean-post/articles/seeing-the-work-of-a-daily-management-system/"
"#
    )
}

/// The measured B-023 retry dossier: one thin attribution-only lean.org source claim.
fn thin_lei_dossier() -> String {
    format!(
        r#"[meta]
slug = "fields-clean"
title = "Visual management visible without asking"
rqs = ["RQ-2:complicates"]

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"
url = "{LEI_URL}"

[[source.claim]]
text = "{THIN_CLAIM}"
kind = "secondary"
sections = "Visual Management definition"
url = "{LEI_URL}"
"#
    )
}

fn sections_with_classical(text: &str) -> ArticleSections {
    ArticleSections {
        order: vec!["classical".to_owned()],
        beats: BTreeMap::from([("classical".to_owned(), text.to_owned())]),
    }
}

/// `@verify=B023FID.1`
#[test]
fn external_claim_fidelity_rejects_unsupported_content_and_accepts_faithful_paraphrase() {
    let missing = claim_unsupported_terms(PR354_CLAIM, LEI_CAPTURE);
    for term in [
        "technique",
        "problems",
        "workplace",
        "information",
        "visible",
        "makes",
    ] {
        assert!(
            missing.iter().any(|found| found == term),
            "unsupported term {term:?} is reported: {missing:?}"
        );
    }
    assert!(
        !claim_grounded_in_capture(PR354_CLAIM, LEI_CAPTURE),
        "the PR #354 wording exceeds the capture"
    );

    for faithful in [
        FAITHFUL_CLAIM,
        "Visual management is the placement in plain view of tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved.",
        "Visual management places tools, parts, production activities and indicators in plain view so the status of the system is understood at a glance.",
    ] {
        let missing = claim_unsupported_terms(faithful, LEI_CAPTURE);
        assert!(
            missing.is_empty(),
            "faithful paraphrase {faithful:?} must pass, unsupported: {missing:?}"
        );
        assert!(claim_grounded_in_capture(faithful, LEI_CAPTURE));
    }

    // The extraction helper picks the definition sentence and strips the stray MU artifact.
    let cleaned = clean_capture_text(&format!("MU\n{LEI_CAPTURE}"));
    assert!(!cleaned.starts_with("MU"));
    let extracted = capture_claim_text(&cleaned).expect("a claim sentence");
    assert!(
        extracted.starts_with("The placement in plain view"),
        "the extracted claim is the definition sentence: {extracted:?}"
    );
}

/// `@verify=B023COV.1`
#[test]
fn claim_map_fails_uncited_external_sentences() {
    let dossier = lei_dossier();
    let sections = sections_with_classical(PR354_CLASSICAL);
    let map = claim_map(&ClaimMapInput {
        slug: "fields-clean".to_owned(),
        body: PR354_CLASSICAL.to_owned(),
        dossier_toml: dossier.clone(),
        sections: Some(sections),
    })
    .expect("claim map parses");
    let first = map.sentences.first().expect("cited definition sentence");
    assert!(
        first.text.contains("{{cite:imai-gemba-kaizen"),
        "the definition sentence keeps its citation marker: {first:?}"
    );
    assert_ne!(
        first.state,
        ClaimState::Failed,
        "the cited definition sentence is not failed as uncited: {first:?}"
    );
    let uncited: Vec<_> = map
        .sentences
        .iter()
        .filter(|sentence| {
            sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("uncited_external"))
        })
        .collect();
    assert!(
        uncited.len() >= 6,
        "the uncited classical assertions fail uncited_external: {:?}",
        map.sentences
    );
    for text in [
        "In traditional manufacturing, visual management is never a standalone intervention.",
        "kaizen",
        "gemba",
        "lean tradition",
    ] {
        assert!(
            uncited.iter().any(|sentence| sentence.text.contains(text)),
            "the uncited paragraph sentence naming {text:?} fails: {:?}",
            uncited.iter().map(|s| &s.text).collect::<Vec<_>>()
        );
    }

    // Every external assertion sentence cited from a dossier source claim passes coverage.
    let cited_paragraph = PR354_CLASSICAL
        .split(". ")
        .map(|sentence| {
            if sentence.contains("{{cite:") {
                sentence.to_owned()
            } else {
                format!("{sentence} {{{{cite:imai-gemba-kaizen, {LEI_URL}}}}}")
            }
        })
        .collect::<Vec<_>>()
        .join(". ");
    let cited = claim_map(&ClaimMapInput {
        slug: "fields-clean".to_owned(),
        body: cited_paragraph.clone(),
        dossier_toml: dossier.clone(),
        sections: Some(sections_with_classical(&cited_paragraph)),
    })
    .expect("cited claim map parses");
    assert!(
        cited.sentences.iter().all(|sentence| {
            !sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("uncited_external"))
        }),
        "every cited external sentence passes coverage: {:?}",
        cited.sentences
    );

    // A citation naming a source with no dossier claim does not cover the sentence.
    let unknown = "In traditional manufacturing, visual management is never a standalone intervention {{cite:ghost-source, § x}}.";
    let unknown_map = claim_map(&ClaimMapInput {
        slug: "fields-clean".to_owned(),
        body: unknown.to_owned(),
        dossier_toml: dossier,
        sections: Some(sections_with_classical(unknown)),
    })
    .expect("unknown-citation map parses");
    assert!(
        unknown_map.sentences.iter().any(|sentence| {
            sentence.state == ClaimState::Failed
                && sentence
                    .reason
                    .as_deref()
                    .is_some_and(|reason| reason.starts_with("uncited_external"))
        }),
        "a citation to a source with no dossier claim fails uncited_external: {:?}",
        unknown_map.sentences
    );
}

fn article_with_classical(classical_html: &str) -> String {
    let base = common::source("contract/fields-clean.html");
    let base = base.replacen(
        "sources: msp-5\n",
        "sources: imai-gemba-kaizen\nresearch: research/fields-clean.toml\n",
        1,
    );
    let start = base
        .find("<section class=\"block\" id=\"classical\">")
        .expect("classical section start");
    let end = base[start..]
        .find("</section>")
        .map(|offset| start + offset + "</section>".len())
        .expect("classical section end");
    let replacement = format!(
        "<section class=\"block\" id=\"classical\">\n    <div class=\"wrap\">\n      <div class=\"measure\">\n        <h2>What does the classical account say?</h2>\n        <p>{classical_html}</p>\n      </div>\n    </div>\n  </section>"
    );
    format!("{}{}{}", &base[..start], replacement, &base[end..])
}

fn run_check(source: &str, dossier: &str) -> conveyor_blog::CheckReport {
    check(
        &CheckInput {
            slug: "fields-clean".to_owned(),
            source: source.to_owned(),
            og_cards: vec!["blog-fields-clean".to_owned()],
            dossier_toml: Some(dossier.to_owned()),
            dossier_present: true,
            sources_toml: None,
        },
        &common::vocabulary(),
    )
}

/// `@verify=B023COV.2`
#[test]
fn check_reports_uncited_classical_assertions() {
    let dossier = lei_dossier();
    let uncited_html = PR354_CLASSICAL
        .replace(
            "{{cite:imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/}}",
            r#"<span class="cite">(imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/)</span>"#,
        );
    let report = run_check(&article_with_classical(&uncited_html), &dossier);
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "sources.external_uncited")
        .unwrap_or_else(|| panic!("sources.external_uncited expected: {:?}", report.findings));
    assert_eq!(finding.level, Severity::Error);
    assert!(
        finding.message.contains("In traditional manufacturing")
            || finding.message.contains("gemba")
            || finding.message.contains("kaizen"),
        "the finding names the uncited classical assertion: {}",
        finding.message
    );

    // Every sentence carrying its own citation span clears the coverage rule.
    let cited_html = PR354_CLASSICAL
        .split(". ")
        .map(|sentence| {
            if sentence.contains("{{cite:") {
                sentence.replace(
                    "{{cite:imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/}}",
                    r#"<span class="cite">(imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/)</span>"#,
                )
            } else {
                format!(
                    r#"{sentence} <span class="cite">(imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/)</span>"#
                )
            }
        })
        .collect::<Vec<_>>()
        .join(". ");
    let cited = run_check(&article_with_classical(&cited_html), &dossier);
    assert!(
        cited
            .findings
            .iter()
            .all(|finding| finding.rule != "sources.external_uncited"),
        "fully cited classical assertions emit no sources.external_uncited: {:?}",
        cited.findings
    );

    // The existing clean fixture (not sharing external source vocabulary) stays clean.
    let clean = common::source("contract/fields-clean.html").replacen(
        "sources: msp-5\n",
        "sources: msp-5\nresearch: research/fields-clean.toml\n",
        1,
    );
    let report = run_check(&clean, common::CLEAN_DOSSIER);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.rule != "sources.external_uncited"),
        "the clean fixture emits no external_uncited finding: {:?}",
        report.findings
    );
    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &common::vocabulary(),
    );
    assert!(
        article
            .findings
            .iter()
            .all(|finding| finding.rule != "sources.external_uncited"),
        "check_article keeps the clean fixture clean: {:?}",
        article.findings
    );
}

/// `@verify=B023SUB.1` — the live B-023 retry thin attribution claim is accepted by the
/// overclaim guard but omits the capture's definition; `missing_capture_claim_text` returns the
/// 44-word definition sentence verbatim, leaves a faithful paraphrase alone, and keeps the
/// empty-claims extraction fallback.
#[test]
fn thin_attribution_claim_requires_the_captured_definition() {
    let missing = missing_capture_claim_text(&[THIN_CLAIM.to_owned()], LEI_CAPTURE)
        .expect("the thin attribution claim requires the captured definition");
    assert!(
        missing.starts_with("The placement in plain view"),
        "the extracted claim is the capture definition sentence: {missing:?}"
    );
    assert!(
        claim_unsupported_terms(&missing, LEI_CAPTURE).is_empty(),
        "the verbatim captured sentence is grounded in its capture: {missing:?}"
    );

    assert!(
        missing_capture_claim_text(&[FAITHFUL_CLAIM.to_owned()], LEI_CAPTURE).is_none(),
        "a faithful paraphrase covering the definition needs no duplicate claim"
    );
    let empty = missing_capture_claim_text(&[], LEI_CAPTURE)
        .expect("an empty claim list keeps the capture extraction fallback");
    assert!(
        empty.starts_with("The placement in plain view"),
        "the empty-claims fallback is unchanged: {empty:?}"
    );

    // A capture whose definition sentence names the source still treats an attribution-only
    // claim as thin (it shares only the name words, below the substantive threshold), while a
    // faithful paraphrase passes.
    let named_capture = "Visual management is the placement in plain view of tools, parts, production activities and indicators of production performance so that work status is understood at a glance by everyone in the workplace.";
    assert!(
        missing_capture_claim_text(&[THIN_CLAIM.to_owned()], named_capture)
            .is_some_and(|text| text == named_capture),
        "a thin attribution against a source-named definition is still thin"
    );
    assert!(
        missing_capture_claim_text(
            &["Visual management places work status in plain view so status is understood at a glance."
                .to_owned()],
            named_capture
        )
        .is_none(),
        "a faithful short paraphrase passes"
    );
}

/// `@verify=B023REPRO.1` — reproduces the live thin-dossier draft: 0 cite spans, classical
/// assertions, `sources.declared_not_cited` plus `sources.external_uncited`, `claim_map`
/// `uncited_external` failures, deterministic clearance once each sentence cites the single
/// source, and `missing_capture_claim_text` still reporting the definition missing.
#[test]
fn thin_dossier_draft_coverage_and_capture_definition() {
    let dossier = thin_lei_dossier();
    let uncited_classical = PR354_CLASSICAL.replace(
        " {{cite:imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/}}",
        "",
    );
    let uncited_html = article_with_classical(&uncited_classical)
        .replace(r#"<span class="cite">(msp-5, ch. 4, pp. 61–74)</span>"#, "");
    let report = run_check(&uncited_html, &dossier);
    let rules: Vec<&str> = report.findings.iter().map(|f| f.rule.as_str()).collect();
    assert!(
        rules.contains(&"sources.declared_not_cited"),
        "the uncited draft fails sources.declared_not_cited: {:?}",
        report.findings
    );
    let external_uncited = report
        .findings
        .iter()
        .filter(|finding| finding.rule == "sources.external_uncited")
        .count();
    assert!(
        external_uncited >= 6,
        "the uncited classical assertions emit sources.external_uncited: {:?}",
        report.findings
    );
    assert!(
        !uncited_html.contains("class=\"cite\""),
        "the reproduced draft carries 0 cite spans"
    );

    let map = claim_map(&ClaimMapInput {
        slug: "fields-clean".to_owned(),
        body: uncited_classical.clone(),
        dossier_toml: dossier.clone(),
        sections: Some(sections_with_classical(&uncited_classical)),
    })
    .expect("the thin-dossier claim map parses");
    let uncited_failures = map
        .sentences
        .iter()
        .filter(|sentence| {
            sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("uncited_external"))
        })
        .count();
    assert!(
        uncited_failures >= 6,
        "the claim map fails the uncited classical assertions: {:?}",
        map.sentences
    );

    // Citing the single thin source on every sentence clears the deterministic coverage rules,
    // but the definition is still absent from the dossier the fixer can cite.
    let cited_html = uncited_classical
        .split(". ")
        .map(|sentence| {
            format!(r#"{sentence} <span class="cite">(imai-gemba-kaizen, {LEI_URL})</span>"#)
        })
        .collect::<Vec<_>>()
        .join(". ");
    let cited = run_check(
        &article_with_classical(&cited_html)
            .replace(r#"<span class="cite">(msp-5, ch. 4, pp. 61–74)</span>"#, ""),
        &dossier,
    );
    assert!(
        cited
            .findings
            .iter()
            .all(|finding| !finding.rule.starts_with("sources.")),
        "sentence-level citations to the single source clear the deterministic sources rules: {:?}",
        cited.findings
    );
    assert_eq!(
        missing_capture_claim_text(&[THIN_CLAIM.to_owned()], LEI_CAPTURE)
            .as_deref()
            .map(|text| text.starts_with("The placement in plain view")),
        Some(true),
        "the research helper still reports the captured definition missing from the thin dossier"
    );
}
