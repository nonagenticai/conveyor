//! B-023 source-claim fidelity and citation-coverage guards over the homepage PR #354 audit
//! patterns.

use crate::common;

use conveyor_blog::evidence::{
    capture_claim_text, claim_grounded_in_capture, claim_unsupported_terms, clean_capture_text,
    missing_capture_claim_text,
};
use conveyor_blog::{
    ArticleInput, ArticleSections, CheckInput, ClaimMapInput, ClaimState, Severity,
    beat_for_check_finding, check, check_article, claim_map, normalize,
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
    assert!(
        missing_capture_claim_text(&[THIN_CLAIM.to_owned()], LEI_CAPTURE)
            .is_some_and(|text| text.starts_with("The placement in plain view")),
        "the research helper still reports the captured definition missing from the thin dossier"
    );
}

fn sections_with_beats(beats: &[(&str, &str)]) -> ArticleSections {
    ArticleSections {
        order: beats.iter().map(|(beat, _)| (*beat).to_owned()).collect(),
        beats: beats
            .iter()
            .map(|(beat, text)| ((*beat).to_owned(), (*text).to_owned()))
            .collect(),
    }
}

fn replace_article_section(article: &mut String, id: &str, body_html: &str) {
    let marker = format!("<section class=\"block\" id=\"{id}\">");
    let start = article
        .find(&marker)
        .unwrap_or_else(|| panic!("section {id} start"));
    let end = article[start..]
        .find("</section>")
        .map(|offset| start + offset + "</section>".len())
        .expect("section end");
    let heading = match id {
        "classical" => "What does the classical account say?",
        "action" => "What can you do next?",
        "transfer" => "What transfers, and what does not?",
        _ => "Section",
    };
    let replacement = format!(
        "<section class=\"block\" id=\"{id}\">\n    <div class=\"wrap\">\n      <div class=\"measure\">\n        <h2>{heading}</h2>\n        <p>{body_html}</p>\n      </div>\n    </div>\n  </section>"
    );
    article.replace_range(start..end, &replacement);
}

fn article_with_run7_sections(
    classical_html: &str,
    action_html: &str,
    transfer_html: &str,
) -> String {
    let mut article = common::source("contract/fields-clean.html")
        .replacen(
            "sources: msp-5\n",
            "sources: imai-gemba-kaizen\nresearch: research/fields-clean.toml\n",
            1,
        )
        .replace(r#"<span class="cite">(msp-5, ch. 4, pp. 61–74)</span>"#, "");
    replace_article_section(&mut article, "classical", classical_html);
    replace_article_section(&mut article, "action", action_html);
    replace_article_section(&mut article, "transfer", transfer_html);
    article
}

/// `@verify=B023COV.4` — the run-7 final draft design/recommendation/analysis sentences are not
/// external assertions, while genuine external/classical assertions still require a citation and
/// citing them clears coverage.
#[test]
fn requires_citation_classifies_run7_design_and_classical_sentences() {
    let dossier = lei_dossier();
    let design_sentences: &[(&str, &str)] = &[
        (
            "action",
            "For a leader evaluating this design, the first step is to instrument the system to measure whether computed presence actually prevents ghost states in production.",
        ),
        (
            "action",
            "For a leader evaluating this design, the first step is to instrument the system to measure whether the computed presence approach prevents ghost states in production.",
        ),
        (
            "action",
            "Without these measurements, the design remains an architectural proposal with a clear theoretical advantage over stored-heartbeat approaches but no demonstrated practical payoff.",
        ),
        (
            "transfer",
            "What does not transfer from lean visual management is the assumption that physical proximity to information is sufficient.",
        ),
        (
            "transfer",
            "In a manufacturing cell, the physical parts and indicators are themselves the work; a board showing the state of AI runs is a representation of work, not the work itself.",
        ),
        (
            "transfer",
            "In a factory, a shadow board does not go stale when a worker leaves; in a distributed orchestration system, a presence entry can become orphaned when a writer crashes mid-operation.",
        ),
        (
            "transfer",
            "This constraint — that visibility must survive the failure of the very process that generates it — has no analogue in the physical visual management tradition and is the governing boundary of the transfer.",
        ),
        (
            "transfer",
            "The design must therefore solve a problem that the classical tradition never had to face: the mechanism producing the visible state must itself be trustworthy, and a design that computes presence from live state rather than storing heartbeats addresses a specific failure mode that a simple display layer does not.",
        ),
        (
            "mechanism",
            "The practitioner lesson generalises: any visibility mechanism that relies on a separate heartbeat or presence table introduces a class of error where the board shows work as active after the writer has crashed.",
        ),
        (
            "classical",
            "It does not automatically hold when the work is distributed across processes that may crash, and the board is a separate surface entirely.",
        ),
    ];
    let external_sentences: &[(&str, &str)] = &[
        (
            "classical",
            "The Lean Enterprise Institute defines visual management as a technique that makes information visible so that problems and status can be understood at a glance by anyone in the workplace.",
        ),
        (
            "classical",
            "The lean tradition has long recognised that making work status legible without interrogation is a precondition for improvement, not a luxury.",
        ),
        (
            "classical",
            "The principle rests on a simple observation: when status is hidden, someone must ask, and asking introduces delay, interpretation, and political friction into what should be a direct read of reality.",
        ),
        (
            "classical",
            "The tradition treats visibility as a property of the physical environment: a board on the factory floor, a shadow outline for a tool, a coloured indicator on a machine.",
        ),
        (
            "classical",
            "The classical tradition therefore provides both the aspiration — visibility without asking — and the boundary condition that makes the transfer non-trivial.",
        ),
        (
            "classical",
            "This is the classical assumption that the Conveyor design must confront: in a manufacturing cell, the tool and the indicator share the same physical space, and the worker's body is the transport between them.",
        ),
    ];
    let mut beats: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (beat, text) in design_sentences.iter().chain(external_sentences.iter()) {
        beats
            .entry((*beat).to_owned())
            .or_default()
            .push((*text).to_owned());
    }
    let order = ["classical", "transfer", "mechanism", "action"];
    let sections = ArticleSections {
        order: order.iter().map(|beat| (*beat).to_owned()).collect(),
        beats: beats
            .into_iter()
            .map(|(beat, sentences)| (beat, sentences.join(" ")))
            .collect(),
    };
    let body = order
        .iter()
        .filter_map(|beat| sections.beats.get(*beat))
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    let map = claim_map(&ClaimMapInput {
        slug: "fields-clean".to_owned(),
        body,
        dossier_toml: dossier.clone(),
        sections: Some(sections.clone()),
    })
    .expect("the run-7 claim map parses");
    let uncited: Vec<&str> = map
        .sentences
        .iter()
        .filter(|sentence| {
            sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("uncited_external"))
        })
        .map(|sentence| sentence.text.as_str())
        .collect();
    for &(_, text) in design_sentences {
        assert!(
            !uncited
                .iter()
                .any(|found| found.contains(text) || text.contains(*found)),
            "design/recommendation/analysis sentence must not be uncited_external: {text}"
        );
    }
    for &(_, text) in external_sentences {
        assert!(
            uncited.iter().any(|found| found.contains(text)),
            "genuine external/classical assertion must still fail uncited_external: {text}\n{uncited:?}"
        );
    }

    let mut cited_beats = BTreeMap::new();
    for beat in order {
        let mut text = sections.beats.get(beat).cloned().unwrap_or_default();
        if beat == "classical" {
            for &(_, sentence) in external_sentences {
                text = text.replace(
                    sentence,
                    &format!(
                        "{sentence} {{{{cite:imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/}}}}"
                    ),
                );
            }
        }
        cited_beats.insert(beat.to_owned(), text);
    }
    let cited_sections = ArticleSections {
        order: order.iter().map(|beat| (*beat).to_owned()).collect(),
        beats: cited_beats,
    };
    let cited_body = order
        .iter()
        .filter_map(|beat| cited_sections.beats.get(*beat))
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    let cited_map = claim_map(&ClaimMapInput {
        slug: "fields-clean".to_owned(),
        body: cited_body,
        dossier_toml: dossier,
        sections: Some(cited_sections),
    })
    .expect("the cited run-7 claim map parses");
    assert!(
        cited_map.sentences.iter().all(|sentence| {
            !sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("uncited_external"))
        }),
        "citing every genuine assertion clears uncited_external: {:?}",
        cited_map
            .sentences
            .iter()
            .filter(|sentence| sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("uncited_external")))
            .collect::<Vec<_>>()
    );
}

/// `@verify=B023COV.6` — ordinary business/engineering vocabulary and transfer cues do not mark
/// a sentence external; substantive domain assertions still do.
#[test]
fn generic_vocabulary_and_transfer_cues_do_not_flag_engineering_sentences() {
    let generic_sentences = [
        "For a leader evaluating this design, the first step is to instrument the system to measure whether computed presence actually prevents ghost states in production.",
        "Without these measurements, the design remains an architectural proposal with a clear theoretical advantage over stored-heartbeat approaches but no demonstrated practical payoff.",
        "The practitioner lesson generalises: any visibility mechanism that relies on a separate heartbeat or presence table introduces a class of error where the board shows work as active after the writer has crashed.",
        "In a manufacturing cell, the physical parts and indicators are themselves the work; a board showing the state of AI runs is a representation of work, not the work itself.",
        "The production line records status on a board.",
        "Manufacturing teams review factory metrics and operational status.",
        "A lean process uses a standard board to track status.",
    ];
    let external_sentences = [
        "Kaizen cycles pair visible status with daily improvement.",
        "The gemba walk observes conditions firsthand.",
        "The andon cord signals a production condition.",
        "Standardized work makes status understood at a glance.",
        "Lean manufacturing practice expects visible production activities.",
        "Visual management places tools in plain view.",
    ];
    for sentence in generic_sentences {
        assert!(
            !conveyor_blog::claim_map::has_external_cue(&normalize(sentence)),
            "generic/design sentence is not an external cue: {sentence}"
        );
    }
    for sentence in external_sentences {
        assert!(
            conveyor_blog::claim_map::has_external_cue(&normalize(sentence)),
            "substantive external assertion is still an external cue: {sentence}"
        );
    }
    let generic_text = generic_sentences.join(" ");
    let external_text = external_sentences.join(" ");
    let sections = sections_with_beats(&[
        ("action", generic_text.as_str()),
        ("evidence", external_text.as_str()),
    ]);
    let map = claim_map(&ClaimMapInput {
        slug: "fields-clean".to_owned(),
        body: format!("{generic_text} {external_text}"),
        dossier_toml: lei_dossier(),
        sections: Some(sections),
    })
    .expect("the generic/external claim map parses");
    let uncited: Vec<&str> = map
        .sentences
        .iter()
        .filter(|sentence| {
            sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("uncited_external"))
        })
        .map(|sentence| sentence.text.as_str())
        .collect();
    for sentence in generic_sentences {
        assert!(
            !uncited.iter().any(|found| found.contains(sentence)),
            "generic sentence must not fail uncited_external: {sentence}\n{uncited:?}"
        );
    }
    for sentence in external_sentences {
        assert!(
            uncited.iter().any(|found| found.contains(sentence)),
            "external sentence must fail uncited_external: {sentence}\n{uncited:?}"
        );
    }
}

/// `@verify=B023COV.5` — blog.check flags only genuine classical assertions in the run-7 shape,
/// does not force an exempt analysis sentence through the classical section rule, names the
/// section for review routing, and citations clear coverage; the PR354 count stays at least six.
#[test]
fn check_external_uncited_ignores_run7_design_sentences() {
    let dossier = lei_dossier();
    let classical = [
        "The Lean Enterprise Institute defines visual management as a technique that makes information visible so that problems and status can be understood at a glance by anyone in the workplace.",
        "The tradition treats visibility as a property of the physical environment: a board on the factory floor, a shadow outline for a tool, a coloured indicator on a machine.",
        "The classical tradition therefore provides both the aspiration — visibility without asking — and the boundary condition that makes the transfer non-trivial.",
        "It does not automatically hold when the work is distributed across processes that may crash, and the board is a separate surface entirely.",
    ];
    let action = [
        "For a leader evaluating this design, the first step is to instrument the system to measure whether computed presence actually prevents ghost states in production.",
        "For a leader evaluating this design, the first step is to instrument the system to measure whether the computed presence approach prevents ghost states in production.",
        "Without these measurements, the design remains an architectural proposal with a clear theoretical advantage over stored-heartbeat approaches but no demonstrated practical payoff.",
    ];
    let transfer = [
        "What does not transfer from lean visual management is the assumption that physical proximity to information is sufficient.",
        "In a manufacturing cell, the physical parts and indicators are themselves the work; a board showing the state of AI runs is a representation of work, not the work itself.",
        "In a factory, a shadow board does not go stale when a worker leaves; in a distributed orchestration system, a presence entry can become orphaned when a writer crashes mid-operation.",
        "The design must therefore solve a problem that the classical tradition never had to face: the mechanism producing the visible state must itself be trustworthy, and a design that computes presence from live state rather than storing heartbeats addresses a specific failure mode that a simple display layer does not.",
    ];
    let article =
        article_with_run7_sections(&classical.join(" "), &action.join(" "), &transfer.join(" "));
    let report = run_check(&article, &dossier);
    let findings: Vec<&_> = report
        .findings
        .iter()
        .filter(|finding| finding.rule == "sources.external_uncited")
        .collect();
    assert!(
        !findings.is_empty(),
        "the genuine classical assertions fail: {:?}",
        report.findings
    );
    for needle in [
        "The Lean Enterprise Institute defines visual management",
        "The tradition treats visibility",
        "The classical tradition therefore provides",
    ] {
        assert!(
            findings
                .iter()
                .any(|finding| finding.message.contains(needle)),
            "genuine classical assertion is reported: {needle}\n{:?}",
            findings
                .iter()
                .map(|finding| &finding.message)
                .collect::<Vec<_>>()
        );
    }
    for sentence in [
        classical[3],
        action[0],
        action[1],
        action[2],
        transfer[0],
        transfer[1],
        transfer[2],
        transfer[3],
    ] {
        assert!(
            !findings
                .iter()
                .any(|finding| finding.message.contains(sentence)),
            "design/recommendation/analysis sentence must not be external_uncited: {sentence}"
        );
    }
    let classical_message = findings
        .iter()
        .find(|finding| finding.message.contains("The tradition treats visibility"))
        .expect("classical finding")
        .message
        .clone();
    assert!(classical_message.contains("section 'classical'"));
    assert_eq!(
        beat_for_check_finding("sources.external_uncited", &classical_message),
        Some("classical".to_owned())
    );

    let cite = r#"<span class="cite">(imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/)</span>"#;
    let cited_html = classical
        .iter()
        .map(|sentence| format!("{sentence} {cite}"))
        .collect::<Vec<_>>()
        .join(" ");
    let cited = run_check(
        &article_with_run7_sections(&cited_html, &action.join(" "), &transfer.join(" ")),
        &dossier,
    );
    assert!(
        cited
            .findings
            .iter()
            .all(|finding| finding.rule != "sources.external_uncited"),
        "citing every genuine assertion clears sources.external_uncited: {:?}",
        cited.findings
    );

    let pr354_html = PR354_CLASSICAL.replace(
        "{{cite:imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/}}",
        cite,
    );
    let pr354 = run_check(&article_with_classical(&pr354_html), &dossier);
    let pr354_external = pr354
        .findings
        .iter()
        .filter(|finding| finding.rule == "sources.external_uncited")
        .count();
    assert!(
        pr354_external >= 6,
        "the PR354 classical coverage count stays at least six: {pr354_external}"
    );
}
