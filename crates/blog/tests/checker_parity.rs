//! Checker parity (issue #2811, parts P1, P2 and P3) — the rules match the homepage authority
//! `nonagentic_homepage/scripts/blog_check.py` at homepage commit `22b1cc1a` (blob
//! `fe454bde268f557f30c2a918c873a3d0e10fe294`).
//!
//! * `@verify=CP.1` — `research-exempt` is a reviewed exemption, not an author field.
//! * `@verify=CP.2` — every article names an existing dossier that passes the ledger, with no
//!   publication-date gate.
//! * `@verify=CP.3` — the dossier's artefacts and research questions cover the article.
//! * `@verify=CP.4` — a beat-label `h2` is refused by `blog.check`.
//! * `@verify=CP.5` — the claim must appear in the hero lede, not merely the body.
//! * `@verify=CP.6` — the lede claim comparison uses `_flat` normalisation.
//! * `@verify=CP.7` — citations require a resolvable locator.
//! * `@verify=CP.8` — repeated and digit-bearing section ids follow the homepage scan.
//! * `@verify=CP.9` — the questions block is 3–5 paired `<dt>`/`<dd>` pairs, answers ≤60 words.
//! * `@verify=CP.10` — a `fixture-` slug in `blog/` is an error.
//! * `@verify=CP.11` — `blog.check` emits no `share.self_reference`; `check_article` keeps B09's
//!   refinement.
//! * `@verify=CP.12` — the refreshed differential oracle and corpus cover every divergence D1–D8
//!   and the exact `check_dossier` ledger port.

#[path = "common/mod.rs"]
mod common;

use std::collections::BTreeMap;

use conveyor_blog::{
    ArticleInput, Beat, CheckInput, CheckReport, Draft, Question, RenderContract, Severity, check,
    check_article, manifest_parse, render,
};

const FIELDS_CLEAN: &str = "contract/fields-clean.html";
const SOURCES: &str = "homepage/sources.toml";

const CLEAN_CLAIM: &str = "A WIP limit raises completed throughput because finishing fewer things at once shortens the feedback loop.";
const CLEAN_LEDE: &str = r#"<p class="lede measure">A WIP limit raises completed throughput because finishing fewer things at once shortens the feedback loop.</p>"#;

fn clean() -> String {
    common::source(FIELDS_CLEAN)
}

/// The clean fixture with a dossier path that exists, so the research rules stay silent and a
/// test isolates the rule it exercises.
fn clean_with_research() -> String {
    with_manifest_line(&clean(), "research: research/fields-clean.toml")
}

fn with_manifest_line(source: &str, line: &str) -> String {
    source.replacen("sources: msp-5\n", &format!("sources: msp-5\n{line}\n"), 1)
}

fn run(
    slug: &str,
    source: &str,
    dossier_present: bool,
    dossier_toml: Option<&str>,
    sources_toml: Option<&str>,
) -> CheckReport {
    check(
        &CheckInput {
            slug: slug.to_string(),
            source: source.to_string(),
            og_cards: vec![format!("blog-{slug}")],
            dossier_toml: dossier_toml.map(str::to_string),
            dossier_present,
            sources_toml: sources_toml.map(str::to_string),
        },
        &common::vocabulary(),
    )
}

/// `@verify=CP.1`
#[test]
fn research_exempt_is_a_reviewed_exemption() {
    let vocabulary = common::vocabulary();
    let exempt_slug = "conveyor-as-a-game-of-life";

    // A manifest without research: that sets research-exempt: an exemplar reason, on the one
    // slug in the reviewed exemption constant.
    let exempt = with_manifest_line(
        &clean().replace(
            "og-slug: blog-fields-clean",
            "og-slug: blog-conveyor-as-a-game-of-life",
        ),
        "research-exempt: an exemplar reason",
    );

    // The manifest key set accepts research-exempt and does not demand research:.
    let parsed = manifest_parse(exempt_slug, &exempt);
    assert!(
        parsed.findings.is_empty(),
        "research-exempt is a known, conditional key: {:?}",
        parsed.findings
    );
    assert_eq!(
        parsed.fields.get("research-exempt").map(String::as_str),
        Some("an exemplar reason")
    );

    // The research requirement passes for the reviewed slug, in both engines.
    let report = run(exempt_slug, &exempt, false, None, None);
    assert!(
        report.findings.is_empty(),
        "the reviewed exemption passes the research rules: {:?}",
        report.findings
    );
    assert!(report.ok);
    let article = check_article(
        ArticleInput {
            slug: exempt_slug,
            source: &exempt,
            og_card_png: None,
            dossier_toml: None,
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article
            .findings
            .iter()
            .all(|finding| !finding.rule.starts_with("research.")),
        "check_article passes the reviewed exemption: {:?}",
        article.findings
    );

    // Any other slug carrying research-exempt is refused, naming the reviewed constant.
    let other = with_manifest_line(&clean(), "research-exempt: an exemplar reason");
    let report = run("fields-clean", &other, false, None, None);
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "research.exempt")
        .unwrap_or_else(|| panic!("research.exempt expected: {:?}", report.findings));
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(
        finding.message,
        "research-exempt is not available for 'fields-clean' — the exemption list is a reviewed \
         constant in scripts/blog_check.py, not a manifest field"
    );

    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &other,
            og_card_png: None,
            dossier_toml: None,
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article.findings.iter().any(|finding| {
            finding.rule == "research.exempt"
                && finding.message
                    == "research-exempt is not available for 'fields-clean' — the exemption \
                        list is a reviewed constant in scripts/blog_check.py, not a manifest field"
        }),
        "check_article agrees on research.exempt: {:?}",
        article.findings
    );
}

/// `@verify=CP.2`
#[test]
fn every_article_names_and_validates_its_dossier() {
    let clean = clean();
    assert!(
        clean.contains("published: 2026-12-01"),
        "the fixture is published before the old 2026-12-07 date gate"
    );

    // No research: and no reviewed exemption, published before 2026-12-07: there is no date
    // gate — research.required is emitted with the homepage message.
    let report = run("fields-clean", &clean, false, None, None);
    let required = report
        .findings
        .iter()
        .find(|finding| finding.rule == "research.required")
        .unwrap_or_else(|| panic!("research.required expected: {:?}", report.findings));
    assert_eq!(required.level, Severity::Error);
    assert_eq!(
        required.message,
        "no research: dossier — every article names its evidence file \
         (docs/blog/research/fields-clean.toml; see scripts/research.py)"
    );

    // A named dossier whose file is absent emits research.missing.
    let named = with_manifest_line(&clean, "research: research/fields-clean.toml");
    let report = run("fields-clean", &named, false, None, None);
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.rule == "research.missing"
                && finding.message == "research: 'research/fields-clean.toml' does not exist"),
        "{:?}",
        report.findings
    );
    assert!(
        !report
            .findings
            .iter()
            .any(|finding| finding.rule == "research.required"),
        "a named dossier satisfies the requirement even when absent: {:?}",
        report.findings
    );

    // A named dossier whose path is outside research/*.toml emits research.path.
    let bad_path = with_manifest_line(&clean, "research: docs/blog/research/fields-clean.toml");
    let report = run(
        "fields-clean",
        &bad_path,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.rule == "research.path"
                && finding.message
                    == "research: 'docs/blog/research/fields-clean.toml' must be a relative path \
                        under docs/blog/research/*.toml"),
        "{:?}",
        report.findings
    );

    // A present dossier whose claim fails the ledger surfaces the ledger finding.
    let invalid_dossier = r#"
[meta]
slug = "fields-clean"
title = "Fields clean"

[[source]]
id = "msp-5"

[[source.claim]]
text = "A claim that names no chapter."
pages = "pp. 61–74"
"#;
    let sources = common::source(SOURCES);
    let report = run(
        "fields-clean",
        &named,
        true,
        Some(invalid_dossier),
        Some(&sources),
    );
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.rule == "research.dossier"
                && finding.level == Severity::Error
                && finding.message
                    == "docs/blog/research/fields-clean.toml: msp-5 claim 1: chapters must name \
                        the chapter, e.g. 'ch. 4'"),
        "the ledger finding is surfaced through blog.check: {:?}",
        report.findings
    );
}

/// `@verify=CP.3`
#[test]
fn artefacts_and_rq_stance_cover_the_article() {
    let sources = common::source(SOURCES);
    let dossier = r#"
[meta]
slug = "fields-clean"
title = "Fields clean"
rqs = ["RQ-1:supports"]

[[source]]
id = "msp-5"

[[source.claim]]
text = "A claim about the throughput result."
chapters = "ch. 4"
pages = "pp. 61–74"
stable_id = "c123456789012"

[[artefact]]
claim = "c123456789012"
kind = "pull_request"
ref = "nonagenticai/other#999"
date = "2026-12-01"
"#;
    let article = with_manifest_line(&clean(), "research: research/fields-clean.toml").replacen(
        "</main>",
        "<!-- refs: PR #123 github.com/nonagenticai/conveyor -->\n</main>",
        1,
    );
    let report = run(
        "fields-clean",
        &article,
        true,
        Some(dossier),
        Some(&sources),
    );

    let artefacts: Vec<_> = report
        .findings
        .iter()
        .filter(|finding| finding.rule == "research.artefacts")
        .collect();
    assert_eq!(
        artefacts.len(),
        2,
        "both uncovered refs are named: {artefacts:?}"
    );
    for finding in &artefacts {
        assert_eq!(finding.level, Severity::Error);
    }
    assert!(
        artefacts.iter().any(|finding| finding.message
            == "cites PR #123 but no dossier artefact names it (§13 row 5)"),
        "{artefacts:?}"
    );
    assert!(
        artefacts.iter().any(|finding| finding.message
            == "links github.com/nonagenticai/conveyor, which no dossier artefact names (§13 row 5)"),
        "{artefacts:?}"
    );

    let stance = report
        .findings
        .iter()
        .find(|finding| finding.rule == "research.rq_stance")
        .unwrap_or_else(|| panic!("research.rq_stance expected: {:?}", report.findings));
    assert_eq!(stance.level, Severity::Error);
    assert_eq!(
        stance.message,
        "rqs: ['RQ-2'] but the dossier records ['RQ-1']"
    );

    // A dossier whose artefact ref covers both references and whose meta rqs match emits
    // neither finding.
    let covering = dossier
        .replace("rqs = [\"RQ-1:supports\"]", "rqs = [\"RQ-2:complicates\"]")
        .replace("nonagenticai/other#999", "nonagenticai/conveyor#123");
    let report = run(
        "fields-clean",
        &article,
        true,
        Some(&covering),
        Some(&sources),
    );
    assert!(
        !report
            .findings
            .iter()
            .any(|finding| finding.rule == "research.artefacts"
                || finding.rule == "research.rq_stance"),
        "a covering dossier and matching rqs produce no parity findings: {:?}",
        report.findings
    );
}

/// `@verify=CP.4`
#[test]
fn parity_checker_refuses_a_beat_label_heading() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();

    // Positive: the clean article's reader-question h2s pass blog.check.
    let report = run(
        "fields-clean",
        &clean,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report.findings.is_empty(),
        "the clean article's question headings pass: {:?}",
        report.findings
    );
    assert!(report.ok);

    // Negative: a closed h2 that is the beat label is refused by blog.check with the homepage
    // rule id, error severity and exact message.
    let labelled = clean.replace("<h2>What is the evidence?</h2>", "<h2>The evidence</h2>");
    let report = run(
        "fields-clean",
        &labelled,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "a11y.heading_label")
        .unwrap_or_else(|| panic!("a11y.heading_label expected: {:?}", report.findings));
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(
        finding.message,
        "<h2> 'The evidence' is the beat label, not the question a reader would ask — §8.1 \
         requires the heading phrased as the question"
    );
    assert!(!report.ok);

    // check_article agrees on the same rule and message.
    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &labelled,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article.findings.iter().any(|finding| {
            finding.rule == "a11y.heading_label"
                && finding.level == Severity::Error
                && finding.message
                    == "<h2> 'The evidence' is the beat label, not the question a reader would ask — §8.1 requires the heading phrased as the question"
        }),
        "check_article agrees on a11y.heading_label: {:?}",
        article.findings
    );

    // An h2 that carries the label text but ends in `?` is accepted.
    let asked = clean.replace("<h2>What is the evidence?</h2>", "<h2>The evidence?</h2>");
    let report = run(
        "fields-clean",
        &asked,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.rule != "a11y.heading_label"),
        "an h2 ending in ? passes: {:?}",
        report.findings
    );

    // The renderer's question headings pass the same parity checker.
    let rendered = rendered_article();
    let report = run(
        "rendering-prose",
        &rendered,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.rule != "a11y.heading_label"),
        "the renderer's question headings pass blog.check: {:?}",
        report.findings
    );
}

/// A minimal article rendered by the real renderer, with manifest values the pinned vocabulary
/// accepts, for the CP.4 heading check.
fn rendered_article() -> String {
    let contract = RenderContract {
        title: "Rendering prose into one article".to_string(),
        description: "Deterministic rendering turns authored prose into the article shape the site consumes, with registered citations, the seven beats in order, and typed refusals.".to_string(),
        claim: "The site consumes one deterministic article shape.".to_string(),
        series: "development".to_string(),
        audience: "leader".to_string(),
        roles: "job-programme-manager:primary".to_string(),
        topics: "throughput, gates-and-approvals".to_string(),
        rqs: "RQ-2:complicates".to_string(),
        evidence: "demonstrated".to_string(),
        sources: "msp-5".to_string(),
        research: "research/rendering-prose.toml".to_string(),
        published: "2026-12-01".to_string(),
        updated: "2026-12-09".to_string(),
        og_slug: "blog-rendering-prose".to_string(),
        share_text: "A deterministic renderer turns prose into the article shape for every article in the programme.".to_string(),
        ..RenderContract::default()
    };
    let draft = Draft {
        beats: vec![
            Beat {
                id: "claim".to_string(),
                prose: "The site consumes one deterministic article shape. It then explains why that matters.".to_string(),
            },
            Beat {
                id: "classical".to_string(),
                prose: "The classical view treats rendering as a template problem and cites {{cite:msp-5, ch. 4}}.".to_string(),
            },
            Beat {
                id: "transfer".to_string(),
                prose: "The same shape transfers to every article in the programme.".to_string(),
            },
            Beat {
                id: "mechanism".to_string(),
                prose: "A fixed emitter turns prose into the shape from code.".to_string(),
            },
            Beat {
                id: "evidence".to_string(),
                prose: "The tests show the same input yields the same bytes.".to_string(),
            },
            Beat {
                id: "frontier".to_string(),
                prose: "The frontier is a renderer that refuses rather than guesses.".to_string(),
            },
            Beat {
                id: "action".to_string(),
                prose: "The team adopts one deterministic renderer for every article.".to_string(),
            },
        ],
        questions: vec![
            Question {
                question: "What does it emit?".to_string(),
                answer: "The fixed article shape.".to_string(),
            },
            Question {
                question: "Is it deterministic?".to_string(),
                answer: "Yes, byte for byte.".to_string(),
            },
            Question {
                question: "What does it refuse?".to_string(),
                answer: "Malformed drafts, with stable codes.".to_string(),
            },
        ],
    };
    render(&contract, &draft).expect("the rendered article")
}

/// `@verify=CP.5`
#[test]
fn claim_must_appear_in_the_lede() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();

    // Positive: the lede repeats the claim, so neither engine complains.
    let report = run(
        "fields-clean",
        &clean,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report.findings.is_empty(),
        "the clean lede carries the claim: {:?}",
        report.findings
    );

    // The claim appears in the body (the claim beat) but not in the hero lede paragraph.
    let body_only = clean.replacen(
        CLEAN_LEDE,
        r#"<p class="lede measure">An opening that never states the manifest claim.</p>"#,
        1,
    );
    assert!(
        body_only.contains(CLEAN_CLAIM),
        "the claim still appears in the article body"
    );
    let report = run(
        "fields-clean",
        &body_only,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "claim.verbatim")
        .unwrap_or_else(|| panic!("claim.verbatim expected: {:?}", report.findings));
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(
        finding.message,
        "claim does not appear verbatim in the lede — it must repeat it word for word"
    );
    assert!(!report.ok);

    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &body_only,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article.findings.iter().any(|finding| {
            finding.rule == "claim.verbatim"
                && finding.level == Severity::Error
                && finding.message
                    == "claim does not appear verbatim in the lede — it must repeat it word for word"
        }),
        "check_article agrees on claim.verbatim for the lede: {:?}",
        article.findings
    );

    // No hero lede at all is distinguished with its own homepage message and rule id.
    let no_lede = clean.replacen(
        CLEAN_LEDE,
        r#"<div class="lede">An opening that is not a hero lede paragraph.</div>"#,
        1,
    );
    let report = run(
        "fields-clean",
        &no_lede,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "claim.lede")
        .unwrap_or_else(|| panic!("claim.lede expected: {:?}", report.findings));
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(
        finding.message,
        "no hero lede (<p class=\"lede\">) — the claim must open the article"
    );

    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &no_lede,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article.findings.iter().any(|finding| {
            finding.rule == "claim.lede"
                && finding.level == Severity::Error
                && finding.message
                    == "no hero lede (<p class=\"lede\">) — the claim must open the article"
        }),
        "check_article agrees on claim.lede: {:?}",
        article.findings
    );
}

/// `@verify=CP.6`
#[test]
fn lede_claim_comparison_uses_flat_normalisation() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();

    // The lede differs from the manifest claim only by a space before punctuation: `_flat`
    // removes it, so the verbatim rule passes in both engines.
    let spaced = clean.replacen(
        CLEAN_LEDE,
        r#"<p class="lede measure">A WIP limit raises completed throughput because finishing fewer things at once shortens the feedback loop .</p>"#,
        1,
    );
    let report = run(
        "fields-clean",
        &spaced,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report.findings.is_empty(),
        "whitespace before punctuation is flattened: {:?}",
        report.findings
    );
    assert!(report.ok);
    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &spaced,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article
            .findings
            .iter()
            .all(|finding| finding.rule != "claim.verbatim"),
        "check_article flattens whitespace before punctuation: {:?}",
        article.findings
    );

    // A real word change is still refused: `_flat` does not make the comparison loose.
    let changed = clean.replacen(
        CLEAN_LEDE,
        r#"<p class="lede measure">A WIP limit raises completed throughput because finishing fewer things at once lengthens the feedback loop .</p>"#,
        1,
    );
    let report = run(
        "fields-clean",
        &changed,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "claim.verbatim")
        .unwrap_or_else(|| panic!("claim.verbatim expected: {:?}", report.findings));
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(
        finding.message,
        "claim does not appear verbatim in the lede — it must repeat it word for word"
    );
}

/// `@verify=CP.7`
#[test]
fn citations_require_a_resolvable_locator() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();
    let original = "(msp-5, ch. 4, pp. 61–74)";
    assert!(
        clean.contains(original),
        "the fixture carries the baseline citation span"
    );

    // A dossier whose claims cover every homepage-resolvable locator form, so the locator rule
    // is isolated from the ledger's citation-coverage rule.
    let locator_dossier = r#"
[meta]
slug = "fields-clean"
title = "Fields clean"
rqs = ["RQ-2:complicates"]

[[source]]
id = "msp-5"

[[source.claim]]
text = "A claim covering the chapter and page locators."
chapters = "ch. 3"
pages = "pp. 1–100"

[[source.claim]]
text = "A claim with the section locator."
chapters = "ch. 4"
pages = "pp. 1–100"
sections = "§ 4"

[[source.claim]]
text = "A claim recording the captured url."
chapters = "ch. 4"
pages = "pp. 1–100"
url = "https://example.test/page"
"#;

    // Every homepage-resolvable locator counts as a citation of the registered source msp-5.
    for locator in [
        "ch. 3",
        "§ 4",
        "pt. 2",
        "p. 12",
        "pp. 12-14",
        "https://example.test/page",
    ] {
        let source = clean.replacen(original, &format!("(msp-5, {locator})"), 1);
        let report = run("fields-clean", &source, true, Some(locator_dossier), None);
        assert!(
            report.findings.is_empty(),
            "locator {locator:?} counts as a citation of msp-5: {:?}",
            report.findings
        );
        assert!(report.ok);
        let article = check_article(
            ArticleInput {
                slug: "fields-clean",
                source: &source,
                og_card_png: None,
                dossier_toml: Some(locator_dossier),
                dossier_present: true,
                sources_toml: None,
            },
            &vocabulary,
        );
        assert!(
            article
                .findings
                .iter()
                .all(|finding| !finding.rule.starts_with("sources.")),
            "check_article counts {locator:?} as a citation: {:?}",
            article.findings
        );
    }

    // A bare prefix is not a locator: `(msp-5, ch. )` and `(msp-5, § .)` cite nothing and yield
    // the declared-vs-cited finding.
    for bad in ["ch. ", "§ ."] {
        let source = clean.replacen(original, &format!("(msp-5, {bad})"), 1);
        let report = run(
            "fields-clean",
            &source,
            true,
            Some(common::CLEAN_DOSSIER),
            None,
        );
        let finding = report
            .findings
            .iter()
            .find(|finding| finding.rule == "sources.declared_not_cited")
            .unwrap_or_else(|| {
                panic!(
                    "sources.declared_not_cited expected for {bad:?}: {:?}",
                    report.findings
                )
            });
        assert_eq!(finding.level, Severity::Error);
        assert_eq!(
            finding.message,
            "lists 'msp-5' in sources: but never cites it (a book list is not a citation)"
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !(finding.rule == "sources.cited_not_declared"
                    && finding
                        .message
                        .starts_with("cites 'msp-5' but does not list it in sources:"))),
            "an unresolvable prefix cites no source in the manifest parity rule: {:?}",
            report.findings
        );
        let expected_ledger = if bad == "ch. " {
            "blog/fields-clean.html: citation (msp-5, ch. ) has no page range or section"
        } else {
            "blog/fields-clean.html: citation (msp-5, § .) is not covered by a dossier section \
             for 'msp-5'"
        };
        assert!(
            report.findings.iter().any(|finding| {
                finding.rule == "sources.cited_not_declared" && finding.message == expected_ledger
            }),
            "the ledger names the unresolvable prefix citation {bad:?}: {:?}",
            report.findings
        );
        assert!(!report.ok);

        let article = check_article(
            ArticleInput {
                slug: "fields-clean",
                source: &source,
                og_card_png: None,
                dossier_toml: Some(common::CLEAN_DOSSIER),
                dossier_present: true,
                sources_toml: None,
            },
            &vocabulary,
        );
        assert!(
            article.findings.iter().any(|finding| {
                finding.rule == "sources.citation_parity" && finding.message.contains("msp-5")
            }),
            "check_article treats {bad:?} as an uncited source: {:?}",
            article.findings
        );
    }
}

/// Replace the clean fixture's `<dl>` inside the questions section with `pairs`.
fn with_questions(clean: &str, pairs: &str) -> String {
    let start = clean
        .find("<dl>")
        .expect("the clean fixture has a questions <dl>");
    let end = clean
        .find("</dl>")
        .expect("the clean fixture closes its questions <dl>")
        + "</dl>".len();
    let block = format!("<dl>\n{pairs}\n        </dl>");
    format!("{}{}{}", &clean[..start], block, &clean[end..])
}

/// Two `<dt>`/`<dd>` pairs' worth of HTML: the question and answer lines.
fn pair(question: &str, answer: &str) -> String {
    format!("          <dt>{question}</dt>\n          <dd>{answer}</dd>")
}

/// `@verify=CP.8`
#[test]
fn repeated_and_digit_section_ids_match_the_homepage() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();
    assert!(
        run(
            "fields-clean",
            &clean,
            true,
            Some(common::CLEAN_DOSSIER),
            None
        )
        .findings
        .is_empty(),
        "the clean article has no repeated section ids"
    );

    // A digit-bearing id outside the seven beats (`rq-1`) is matched by `[a-z0-9-]+`: it is
    // scanned into the evidence sections and ignored by the beat order check.
    let digit = clean.replacen(
        "</main>",
        "<section class=\"block\" id=\"rq-1\"><p>An extra section with a digit id.</p></section>\n</main>",
        1,
    );
    let report = run(
        "fields-clean",
        &digit,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report.findings.is_empty(),
        "a digit-bearing id outside the beats is ignored by the beat checks: {:?}",
        report.findings
    );
    assert!(report.ok);
    assert!(
        report.evidence.sections.iter().any(|id| id == "rq-1"),
        "the digit-bearing id is scanned: {:?}",
        report.evidence.sections
    );
    assert_eq!(
        report.evidence.beats_present.len(),
        7,
        "the beat list still holds only the seven beats: {:?}",
        report.evidence.beats_present
    );
    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &digit,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article.evidence.sections.iter().any(|id| id == "rq-1"),
        "check_article scans the digit-bearing id too: {:?}",
        article.evidence.sections
    );

    // A repeated beat id and a repeated digit-bearing id are reported once, sorted and unique,
    // with the homepage message; the beat order check still sees the first occurrence.
    let repeated = digit.replacen(
        "<section class=\"block\" id=\"claim\">",
        "<section class=\"block\" id=\"claim\"></section>\n  <section class=\"block\" id=\"claim\">",
        1,
    );
    assert_eq!(
        repeated.matches("id=\"rq-1\"").count(),
        1,
        "the digit section is present once so far"
    );
    let repeated = repeated.replacen(
        "<p>An extra section with a digit id.</p>",
        "<p>An extra section with a digit id.</p></section>\n<section class=\"block\" id=\"rq-1\"><p>A second rq-1 block.</p>",
        1,
    );
    let report = run(
        "fields-clean",
        &repeated,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    let duplicates: Vec<_> = report
        .findings
        .iter()
        .filter(|finding| finding.rule == "section.repeated_id")
        .collect();
    assert_eq!(
        duplicates.len(),
        1,
        "one finding per repeated-id rule, not per occurrence: {:?}",
        report.findings
    );
    assert_eq!(duplicates[0].level, Severity::Error);
    assert_eq!(
        duplicates[0].message,
        "section id(s) appear more than once: claim, rq-1"
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.rule != "beats.missing" && finding.rule != "beats.order"),
        "a repeated id does not disturb the beat presence/order checks: {:?}",
        report.findings
    );
    assert!(!report.ok);

    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &repeated,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article.findings.iter().any(|finding| {
            finding.rule == "section.repeated_id"
                && finding.level == Severity::Error
                && finding.message == "section id(s) appear more than once: claim, rq-1"
        }),
        "check_article agrees on the repeated-id finding: {:?}",
        article.findings
    );
}

/// `@verify=CP.9`
#[test]
fn questions_block_shape_matches_the_homepage() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();
    assert!(
        run(
            "fields-clean",
            &clean,
            true,
            Some(common::CLEAN_DOSSIER),
            None
        )
        .findings
        .iter()
        .all(|finding| finding.rule != "questions.shape"),
        "the clean questions block has three short paired answers"
    );

    let q1 = "Does a cap on work in progress raise completions?";
    let a1 = "The ledger shows more completed units per week under the cap on this population, not fewer.";
    let q2 = "What does the piece fail to measure?";
    let a2 = "It does not separate the cap from the gate, so the two effects are confounded in this run.";
    let q3 = "Which research question does it touch?";
    let a3 = "It bears on the question about throughput rising with WIP limits and gates, without settling it.";

    let shape_findings = |report: &CheckReport| -> Vec<(Severity, String)> {
        report
            .findings
            .iter()
            .filter(|finding| finding.rule == "questions.shape")
            .map(|finding| (finding.level, finding.message.clone()))
            .collect()
    };

    // An unpaired <dt>: 4 asks, 3 answers.
    let unpaired = with_questions(
        &clean,
        &format!(
            "{}\n{}\n{}\n{}",
            pair(q1, a1),
            pair(q2, a2),
            pair(q3, a3),
            "          <dt>An extra question with no answer?</dt>"
        ),
    );
    let report = run(
        "fields-clean",
        &unpaired,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert_eq!(
        shape_findings(&report),
        vec![(
            Severity::Error,
            "the questions block has 4 <dt> and 3 <dd>; every question needs one answer"
                .to_string()
        )],
        "{:?}",
        report.findings
    );
    assert!(!report.ok);
    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &unpaired,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article.findings.iter().any(|finding| {
            finding.rule == "questions.shape"
                && finding.level == Severity::Error
                && finding.message
                    == "the questions block has 4 <dt> and 3 <dd>; every question needs one answer"
        }),
        "check_article agrees on the unpaired questions block: {:?}",
        article.findings
    );

    // Fewer than three pairs.
    let few = with_questions(&clean, &pair(q1, a1));
    let report = run(
        "fields-clean",
        &few,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert_eq!(
        shape_findings(&report),
        vec![(
            Severity::Error,
            "the questions block has 1 pairs; §8 requires 3–5".to_string()
        )],
        "{:?}",
        report.findings
    );

    // More than five pairs.
    let many_pairs = (1..=6)
        .map(|n| pair(&format!("Question {n}?"), "A short answer."))
        .collect::<Vec<_>>()
        .join("\n");
    let many = with_questions(&clean, &many_pairs);
    let report = run(
        "fields-clean",
        &many,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert_eq!(
        shape_findings(&report),
        vec![(
            Severity::Error,
            "the questions block has 6 pairs; §8 requires 3–5".to_string()
        )],
        "{:?}",
        report.findings
    );

    // A 60-word answer passes; a 61-word second answer is reported with its 1-based index.
    let sixty = vec!["word"; 60].join(" ");
    let at_cap = with_questions(
        &clean,
        &format!("{}\n{}\n{}", pair(q1, &sixty), pair(q2, a2), pair(q3, a3)),
    );
    let report = run(
        "fields-clean",
        &at_cap,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        shape_findings(&report).is_empty(),
        "a 60-word answer is within the cap: {:?}",
        report.findings
    );
    let sixty_one = vec!["word"; 61].join(" ");
    let over_cap = with_questions(
        &clean,
        &format!(
            "{}\n{}\n{}",
            pair(q1, a1),
            pair(q2, &sixty_one),
            pair(q3, a3)
        ),
    );
    let report = run(
        "fields-clean",
        &over_cap,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert_eq!(
        shape_findings(&report),
        vec![(
            Severity::Error,
            "questions answer 2 is 61 words; the cap is 60".to_string()
        )],
        "{:?}",
        report.findings
    );
    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &over_cap,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article.findings.iter().any(|finding| {
            finding.rule == "questions.shape"
                && finding.level == Severity::Error
                && finding.message == "questions answer 2 is 61 words; the cap is 60"
        }),
        "check_article agrees on the answer word cap: {:?}",
        article.findings
    );

    // Homepage emission order: unpaired, then count, then each long answer.
    let ordered = with_questions(
        &clean,
        &format!(
            "{}\n{}\n{}",
            pair(q1, &sixty_one),
            pair(q2, a2),
            "          <dt>No answer?</dt>\n          <dt>Another without an answer?</dt>"
        ),
    );
    let report = run(
        "fields-clean",
        &ordered,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert_eq!(
        shape_findings(&report),
        vec![
            (
                Severity::Error,
                "the questions block has 4 <dt> and 2 <dd>; every question needs one answer"
                    .to_string()
            ),
            (
                Severity::Error,
                "the questions block has 2 pairs; §8 requires 3–5".to_string()
            ),
            (
                Severity::Error,
                "questions answer 1 is 61 words; the cap is 60".to_string()
            ),
        ],
        "{:?}",
        report.findings
    );
}

/// `@verify=CP.10`
#[test]
fn fixture_slug_in_blog_is_an_error() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();
    let slug = "fixture-sample";
    let message = "fixture-sample.html is in blog/, the published directory — fixtures belong under docs/blog/fixtures/";

    // The parity checker refuses a fixture- slug with the homepage message at error severity,
    // and returns immediately (no other rule runs).
    let report = run(slug, &clean, true, Some(common::CLEAN_DOSSIER), None);
    assert_eq!(
        report.findings.len(),
        1,
        "the fixture slug is refused alone, as the homepage returns early: {:?}",
        report.findings
    );
    let finding = &report.findings[0];
    assert_eq!(finding.rule, "fixture.in_published_dir");
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(finding.message, message);
    assert!(!report.ok);

    // check_article agrees on rule, severity and message, and also returns early.
    let article = check_article(
        ArticleInput {
            slug,
            source: &clean,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert_eq!(
        article.findings.len(),
        1,
        "check_article refuses the fixture slug alone: {:?}",
        article.findings
    );
    let finding = &article.findings[0];
    assert_eq!(finding.rule, "fixture.in_published_dir");
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(finding.message, message);

    // A slug that merely contains "fixture-" later is not the homepage prefix check.
    let report = run(
        "my-fixture-sample",
        &clean,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.rule != "fixture.in_published_dir"),
        "only a fixture- prefix is refused: {:?}",
        report.findings
    );
}

/// `@verify=CP.11`
#[test]
fn share_self_reference_stays_out_of_the_parity_set() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();
    let original = "share-text: A WIP limit raises completed throughput by finishing fewer things at once. Eight weeks of the programme ledger show the method, the population and what still fails. #kanban #throughput";
    assert!(
        clean.contains(original),
        "the clean fixture carries the baseline share-text line"
    );
    let source = clean.replacen(
        original,
        "share-text: This article explains how a WIP limit raises completed throughput over eight weeks of ledger data. #kanban #throughput",
        1,
    );

    // blog.check (the parity engine) is no stricter than the homepage: no finding for a
    // share-text that says "this article".
    let report = run(
        "fields-clean",
        &source,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.rule != "share.self_reference"),
        "blog.check emits no share.self_reference finding: {:?}",
        report.findings
    );
    assert!(
        report.findings.is_empty(),
        "the otherwise clean article passes blog.check: {:?}",
        report.findings
    );
    assert!(report.ok);

    // check_article keeps the documented B09 refinement outside the parity comparator.
    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &source,
            og_card_png: None,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    let refined = article
        .findings
        .iter()
        .find(|finding| finding.rule == "share.self_reference")
        .unwrap_or_else(|| {
            panic!(
                "check_article keeps the B09 refinement: {:?}",
                article.findings
            )
        });
    assert_eq!(refined.level, Severity::Error);
    assert_eq!(
        refined.message,
        "share-text refers to 'this article'; a card must work with no context"
    );

    // B09 § Manifest rules records the refinement as sanctioned and names the authority.
    let b09 = std::fs::read_to_string(
        common::repo_root().join("docs/plans/blog/B09-content-contract.md"),
    )
    .expect("read B09");
    assert!(
        b09.contains("share.self_reference")
            && b09.contains("scripts/blog_check.py:540-548")
            && b09.contains("fe454bde268f")
            && b09.contains("parity comparator"),
        "B09 records the sanctioned refinement and its homepage authority"
    );
}

/// One compared finding: `(level, slug, rule, message)`.
type ComparedFinding = (String, String, String, String);

fn level_str(level: Severity) -> &'static str {
    match level {
        Severity::Error => "error",
        Severity::Warn => "warn",
    }
}

fn fixture_findings<'a>(
    by_slug: &'a BTreeMap<String, Vec<ComparedFinding>>,
    slug: &str,
) -> &'a Vec<ComparedFinding> {
    by_slug
        .get(slug)
        .unwrap_or_else(|| panic!("corpus fixture '{slug}' is missing"))
}

/// `@verify=CP.12`
///
/// The differential corpus proves every divergence D1–D8 against the refreshed verbatim oracle
/// of homepage `scripts/blog_check.py:check_article` (homepage `22b1cc1a`, blog_check blob
/// `fe454bde268f`) plus its vendored `research.check_dossier` (blob `7cad71f332`), and now carries
/// failing-ledger dossiers compared message-for-message against the pure `conveyor_blog::ledger`
/// port (`research-ledger-failing`, `research-ledger-citation`, `research-ledger-declared`).
///
/// Message equality and boundary (documented, not hidden): for a valid-TOML dossier every
/// rule message matches homepage `check_dossier` (with dossiers shown at
/// `docs/blog/research/<file>.toml: …`, the homepage production prefix). Malformed dossier TOML is
/// the exception: the Rust port emits the local message `research: the dossier is not valid TOML`
/// because Python's `tomllib` error text is not portable. The pure ledger has no capture index:
/// `CheckInput` supplies no filesystem, `research/<slug>/web/index.json` or capture bytes, so it
/// enforces a secondary claim's `url` and locator rules but emits no capture-index or capture
/// file/size/sha256 finding (never fabricating `url … has no capture`). The oracle reads the
/// fixture capture index (empty) and would emit that finding for a secondary claim carrying a
/// `url`, so the differential fixtures carry no secondary claims or artefact capture urls and the
/// two sides agree on every fixture in the corpus.
#[test]
fn differential_corpus_covers_every_divergence() {
    let vocabulary = common::vocabulary();
    let oracle = common::Oracle::new("cp12");
    let fixtures = common::all_articles();
    assert!(
        fixtures.len() >= 30,
        "the differential corpus is missing divergence fixtures: {} articles",
        fixtures.len()
    );

    let mut clean = 0usize;
    let mut failing = 0usize;
    let mut by_slug: BTreeMap<String, Vec<ComparedFinding>> = BTreeMap::new();
    for path in &fixtures {
        let input = common::check_fixture_input(path);
        let slug = input.slug.clone();
        let report = check(&input, &vocabulary);
        if report.findings.is_empty() {
            clean += 1;
        } else {
            failing += 1;
        }

        let mut message_rule: BTreeMap<&str, &str> = BTreeMap::new();
        let mut rust_triples: Vec<ComparedFinding> = report
            .findings
            .iter()
            .map(|finding| {
                message_rule.insert(finding.message.as_str(), finding.rule.as_str());
                (
                    level_str(finding.level).to_string(),
                    finding.slug.clone(),
                    finding.rule.clone(),
                    finding.message.clone(),
                )
            })
            .collect();

        let python = oracle.findings(path);
        let mut python_triples: Vec<ComparedFinding> = Vec::new();
        for (level, oracle_slug, message) in python {
            let rule = message_rule.get(message.as_str()).unwrap_or_else(|| {
                panic!(
                    "{}: the Rust port does not produce the pinned message {:?} (a checker defect)",
                    path.display(),
                    message
                )
            });
            python_triples.push((level, oracle_slug, (*rule).to_string(), message));
        }

        rust_triples.sort();
        python_triples.sort();
        assert_eq!(
            rust_triples,
            python_triples,
            "{}: the finding set (level, slug, rule, message) diverges from the refreshed oracle",
            path.display()
        );
        by_slug.insert(slug, rust_triples);
    }
    assert_eq!(clean + failing, fixtures.len());
    assert!(clean > 0, "the corpus has no clean article");
    assert!(failing > 0, "the corpus has no failing article");

    let assert_error = |slug: &str, rule: &str, message: &str| {
        let expected = (
            "error".to_string(),
            slug.to_string(),
            rule.to_string(),
            message.to_string(),
        );
        let got = fixture_findings(&by_slug, slug);
        assert!(
            got.iter().any(|finding| finding == &expected),
            "{slug}: expected finding {expected:?}; got {got:?}"
        );
    };
    let source_of = |relative: &str| common::source(relative);

    // D1 — research-exempt: refused on any other slug, allowed for the reviewed exemplar.
    assert_error(
        "research-exempt-other",
        "research.exempt",
        "research-exempt is not available for 'research-exempt-other' — the exemption list is a \
         reviewed constant in scripts/blog_check.py, not a manifest field",
    );
    assert!(
        source_of("contract/research-exempt-other.html").contains("research-exempt: "),
        "the D1 refused fixture carries research-exempt"
    );
    assert!(
        fixture_findings(&by_slug, "conveyor-as-a-game-of-life").is_empty(),
        "the reviewed exemption passes the research requirement: {:?}",
        fixture_findings(&by_slug, "conveyor-as-a-game-of-life")
    );
    assert!(
        source_of("contract/conveyor-as-a-game-of-life.html").contains("research-exempt: "),
        "the D1 exempt fixture carries research-exempt"
    );

    // D2 — an unconditional research requirement, a clean dossier under both ledgers, artefact
    // coverage (§13 row 5) and rq-stance consistency.
    assert_error(
        "research-required",
        "research.required",
        "no research: dossier — every article names its evidence file \
         (docs/blog/research/research-required.toml; see scripts/research.py)",
    );
    assert!(
        source_of("contract/research-required.html").contains("published: 2026-12-01"),
        "the D2 required fixture is published before the old 2026-12-07 date gate"
    );
    assert!(
        fixture_findings(&by_slug, "research-clean").is_empty(),
        "the clean dossier fixture passes both checkers: {:?}",
        fixture_findings(&by_slug, "research-clean")
    );
    assert!(
        source_of("contract/research-clean.html")
            .contains("research: research/research-clean.toml"),
        "the D2 clean fixture names its dossier"
    );
    assert!(
        common::fixtures()
            .join("homepage/research/research-clean.toml")
            .is_file(),
        "the D2 clean fixture's dossier exists under the fixture home"
    );
    assert_error(
        "research-artefacts",
        "research.artefacts",
        "cites PR #123 but no dossier artefact names it (§13 row 5)",
    );
    assert_error(
        "research-artefacts",
        "research.artefacts",
        "links github.com/nonagenticai/conveyor, which no dossier artefact names (§13 row 5)",
    );
    assert_error(
        "research-rq-stance",
        "research.rq_stance",
        "rqs: ['RQ-2'] but the dossier records ['RQ-1']",
    );

    // D3 — a beat-label h2 is the homepage heading finding.
    assert_error(
        "heading-label",
        "a11y.heading_label",
        "<h2> 'The evidence' is the beat label, not the question a reader would ask — §8.1 \
         requires the heading phrased as the question",
    );

    // D4 — the claim must be in the hero lede; `_flat` accepts whitespace before punctuation.
    assert_error(
        "claim-lede-body",
        "claim.verbatim",
        "claim does not appear verbatim in the lede — it must repeat it word for word",
    );
    assert_error(
        "claim-no-lede",
        "claim.lede",
        "no hero lede (<p class=\"lede\">) — the claim must open the article",
    );
    assert!(
        fixture_findings(&by_slug, "claim-flat-whitespace").is_empty(),
        "whitespace before punctuation is flattened: {:?}",
        fixture_findings(&by_slug, "claim-flat-whitespace")
    );
    assert!(
        source_of("contract/claim-flat-whitespace.html").contains("feedback loop ."),
        "the D4 flat fixture carries the whitespace-before-punctuation lede"
    );

    // D5 — resolvable locators count as citations; prefix-only spans do not.
    let locator_source = source_of("contract/citation-locators.html");
    for locator in [
        "ch. 3",
        "§ 4",
        "pt. 2",
        "p. 12",
        "pp. 12–14",
        "https://example.test/page",
    ] {
        assert!(
            locator_source.contains(locator),
            "the D5 locator fixture carries {locator:?}"
        );
    }
    assert!(
        fixture_findings(&by_slug, "citation-locators")
            .iter()
            .all(|finding| !finding.2.starts_with("sources.")),
        "every resolvable locator counts as a citation: {:?}",
        fixture_findings(&by_slug, "citation-locators")
    );
    assert_error(
        "citation-prefix-only",
        "sources.declared_not_cited",
        "lists 'msp-5' in sources: but never cites it (a book list is not a citation)",
    );
    assert_error(
        "citation-prefix-only",
        "sources.declared_not_cited",
        "lists 'safe-6' in sources: but never cites it (a book list is not a citation)",
    );
    assert!(
        fixture_findings(&by_slug, "citation-prefix-only")
            .iter()
            .all(|finding| finding.2 != "sources.cited_not_declared"),
        "prefix-only citations cite no source: {:?}",
        fixture_findings(&by_slug, "citation-prefix-only")
    );

    // D6 — repeated/digit section ids and questions-block shape.
    assert_error(
        "sections-repeated",
        "section.repeated_id",
        "section id(s) appear more than once: claim, rq-1",
    );
    for message in [
        "the questions block has 3 <dt> and 2 <dd>; every question needs one answer",
        "the questions block has 2 pairs; §8 requires 3–5",
        "questions answer 1 is 61 words; the cap is 60",
    ] {
        assert_error("questions-shape", "questions.shape", message);
    }

    // D7 — a `fixture-` slug in blog/ is an error and returns early.
    assert_error(
        "fixture-sample",
        "fixture.in_published_dir",
        "fixture-sample.html is in blog/, the published directory — fixtures belong under \
         docs/blog/fixtures/",
    );
    assert_eq!(
        fixture_findings(&by_slug, "fixture-sample").len(),
        1,
        "the fixture- slug finding is emitted alone: {:?}",
        fixture_findings(&by_slug, "fixture-sample")
    );

    // Ledger — failing dossiers are compared message-for-message against the homepage
    // `research.check_dossier` port: structural ledger rule, citation coverage and a declared
    // source without a dossier claim.
    for (slug, dossier) in [
        ("research-ledger-failing", "research-ledger-failing.toml"),
        ("research-ledger-citation", "research-ledger-citation.toml"),
        ("research-ledger-declared", "research-ledger-declared.toml"),
    ] {
        assert!(
            source_of(&format!("contract/{slug}.html"))
                .contains(&format!("research: research/{dossier}")),
            "the {slug} fixture names its failing dossier"
        );
        assert!(
            common::fixtures()
                .join("homepage/research")
                .join(dossier)
                .is_file(),
            "the {slug} fixture's failing dossier exists under the fixture home"
        );
    }
    assert_error(
        "research-ledger-failing",
        "research.dossier",
        "docs/blog/research/research-ledger-failing.toml: msp-5 claim 1: pages must be a page or \
         range, e.g. 'pp. 31–33'",
    );
    assert_error(
        "research-ledger-failing",
        "sources.cited_not_declared",
        "blog/research-ledger-failing.html: citation (msp-5, ch. 4, pp. 61–74) is not covered by \
         a dossier claim for 'msp-5'",
    );
    assert_error(
        "research-ledger-citation",
        "sources.cited_not_declared",
        "blog/research-ledger-citation.html: citation (msp-5, ch. 5, pp. 1–2) is not covered by a \
         dossier claim for 'msp-5'",
    );
    assert_error(
        "research-ledger-declared",
        "sources.cited_not_declared",
        "docs/blog/research/research-ledger-declared.toml: the article lists 'safe-6' in sources: \
         but the dossier has no claim for it",
    );
    assert_error(
        "research-ledger-declared",
        "sources.cited_not_declared",
        "blog/research-ledger-declared.html: cites 'safe-6' but the dossier has no claim for it",
    );

    // D8 — share-text saying "this article" is clean under blog.check and equal to the oracle.
    assert!(
        source_of("contract/share-self-reference.html").contains("This article"),
        "the D8 fixture's share-text contains 'this article'"
    );
    assert!(
        fixture_findings(&by_slug, "share-self-reference").is_empty(),
        "blog.check emits no share.self_reference finding: {:?}",
        fixture_findings(&by_slug, "share-self-reference")
    );
    assert!(
        by_slug
            .values()
            .flatten()
            .all(|finding| finding.2 != "share.self_reference"),
        "no corpus fixture carries share.self_reference in the parity set"
    );
}

/// The dossier-presence semantics are closed and homepage-faithful in both engines:
/// absent → `research.missing` alone (no ledger, even with bytes supplied); present without
/// bytes → `research.dossier` (never a silent pass); present with bytes → the ledger runs.
#[test]
fn dossier_presence_semantics_are_closed() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();
    let card = common::clean_card();
    let missing_message = "research: 'research/fields-clean.toml' does not exist";
    let no_bytes_message = "research: dossier 'research/fields-clean.toml' is marked present but \
                            its bytes were not supplied — cannot validate the ledger";
    let dirty = r#"
[meta]
slug = "fields-clean"
title = "Fields clean"
rqs = ["RQ-1:supports"]

[[source]]
id = "not-a-registered-source"

[[source.claim]]
text = "A claim that names no chapter."
pages = "pp. 61–74"
"#;
    let ledger_rules = [
        "research.dossier",
        "sources.unknown",
        "research.rq_stance",
        "research.artefacts",
    ];

    // 1. Absent dossier: only `research.missing`, even when bytes are supplied — the ledger never
    // runs, so the dirty bytes produce no ledger finding.
    let report = run("fields-clean", &clean, false, Some(dirty), None);
    let missing = report
        .findings
        .iter()
        .find(|finding| finding.rule == "research.missing")
        .unwrap_or_else(|| panic!("research.missing expected: {:?}", report.findings));
    assert_eq!(missing.level, Severity::Error);
    assert_eq!(missing.message, missing_message);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| !ledger_rules.contains(&finding.rule.as_str())),
        "bytes supplied with dossier_present=false must produce no ledger findings: {:?}",
        report.findings
    );

    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean,
            og_card_png: Some(&card),
            dossier_toml: Some(dirty),
            dossier_present: false,
            sources_toml: None,
        },
        &vocabulary,
    );
    let missing = article
        .findings
        .iter()
        .find(|finding| finding.rule == "research.missing")
        .unwrap_or_else(|| panic!("research.missing expected: {:?}", article.findings));
    assert_eq!(missing.level, Severity::Error);
    assert_eq!(missing.message, missing_message);
    assert!(
        article
            .findings
            .iter()
            .all(|finding| !ledger_rules.contains(&finding.rule.as_str())),
        "bytes supplied with dossier_present=false must produce no ledger findings: {:?}",
        article.findings
    );

    // 2. Present without bytes: `research.dossier` is an error in both engines; no silent pass.
    let report = run("fields-clean", &clean, true, None, None);
    let refused = report
        .findings
        .iter()
        .find(|finding| finding.rule == "research.dossier")
        .unwrap_or_else(|| panic!("research.dossier expected: {:?}", report.findings));
    assert_eq!(refused.level, Severity::Error);
    assert_eq!(refused.message, no_bytes_message);
    assert!(!report.ok);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.rule != "research.missing"),
        "a present dossier is not research.missing: {:?}",
        report.findings
    );

    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean,
            og_card_png: Some(&card),
            dossier_toml: None,
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    let refused = article
        .findings
        .iter()
        .find(|finding| finding.rule == "research.dossier")
        .unwrap_or_else(|| panic!("research.dossier expected: {:?}", article.findings));
    assert_eq!(refused.level, Severity::Error);
    assert_eq!(refused.message, no_bytes_message);
    assert_eq!(
        article
            .evidence
            .field_verdicts
            .get("research")
            .map(String::as_str),
        Some("failed")
    );

    // 3. Present with bytes: the ledger runs. Dirty bytes surface ledger findings; clean bytes
    // leave both engines silent.
    let report = run("fields-clean", &clean, true, Some(dirty), None);
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.rule == "research.dossier"),
        "dirty dossier ledger finding expected: {:?}",
        report.findings
    );
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.rule == "sources.unknown"),
        "unregistered source expected: {:?}",
        report.findings
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.rule != "research.missing"),
        "a present dossier is not research.missing: {:?}",
        report.findings
    );
    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean,
            og_card_png: Some(&card),
            dossier_toml: Some(dirty),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article
            .findings
            .iter()
            .any(|finding| finding.rule == "research.dossier"),
        "dirty dossier ledger finding expected: {:?}",
        article.findings
    );
    assert!(
        article
            .findings
            .iter()
            .any(|finding| finding.rule == "sources.unknown"),
        "unregistered source expected: {:?}",
        article.findings
    );

    let report = run(
        "fields-clean",
        &clean,
        true,
        Some(common::CLEAN_DOSSIER),
        None,
    );
    assert!(
        report.findings.is_empty(),
        "clean bytes with present true pass: {:?}",
        report.findings
    );
    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean,
            og_card_png: Some(&card),
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        article.findings.is_empty(),
        "clean bytes with present true pass: {:?}",
        article.findings
    );
}

/// With no `sources.toml` supplied, the ledger resolves the dossier's `[[source]].id` against
/// the pinned vocabulary's source registry, so an unregistered dossier source is caught.
#[test]
fn unregistered_dossier_source_is_caught_from_vocabulary() {
    let vocabulary = common::vocabulary();
    let clean = clean_with_research();
    let card = common::clean_card();
    let dossier = r#"
[meta]
slug = "fields-clean"
title = "Fields clean"
rqs = ["RQ-2:complicates"]

[[source]]
id = "not-a-registered-source"

[[source.claim]]
text = "A claim about the throughput result."
chapters = "ch. 4"
pages = "pp. 61–74"
"#;
    let report = run("fields-clean", &clean, true, Some(dossier), None);
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "sources.unknown")
        .unwrap_or_else(|| panic!("sources.unknown expected: {:?}", report.findings));
    assert_eq!(finding.level, Severity::Error);
    assert!(
        finding.message.contains("not-a-registered-source"),
        "the finding names the unregistered source: {}",
        finding.message
    );

    let article = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean,
            og_card_png: Some(&card),
            dossier_toml: Some(dossier),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    let finding = article
        .findings
        .iter()
        .find(|finding| finding.rule == "sources.unknown")
        .unwrap_or_else(|| panic!("sources.unknown expected: {:?}", article.findings));
    assert_eq!(finding.level, Severity::Error);
    assert!(
        finding.message.contains("not-a-registered-source"),
        "the finding names the unregistered source: {}",
        finding.message
    );
}

/// Build a `Vocabulary` from the pinned fixture files with a caller-supplied `sources.toml`, so a
/// test can exercise the ledger's live fallback (no `sources_toml` on the check input) with
/// registry metadata (`kind`, `form`) the pinned fixture sources.toml does not carry.
fn vocabulary_with_sources(sources_toml: &str) -> conveyor_blog::Vocabulary {
    let home = common::fixtures().join("homepage");
    let read = |name: &str| std::fs::read_to_string(home.join(name)).expect("read fixture");
    conveyor_blog::load_vocabulary(&conveyor_blog::VocabularyInput {
        content_ref: "test-pin".to_owned(),
        taxonomy_json: read("taxonomy-pinned.json"),
        role_map_md: read("role-map.md"),
        research_questions_md: read("research-questions.md"),
        sources_toml: sources_toml.to_owned(),
        build_py: read("build.py"),
    })
    .expect("the vocabulary builds from the supplied sources.toml")
}

fn ledger_messages(
    vocabulary: &conveyor_blog::Vocabulary,
    slug: &str,
    dossier: &str,
) -> Vec<String> {
    ledger_messages_with_sources(vocabulary, slug, dossier, None)
}

fn ledger_messages_with_sources(
    vocabulary: &conveyor_blog::Vocabulary,
    slug: &str,
    dossier: &str,
    sources_toml: Option<&str>,
) -> Vec<String> {
    let source = format!("<!--build\nresearch: research/{slug}.toml\n-->\n<p>A note.</p>\n");
    check(
        &CheckInput {
            slug: slug.to_owned(),
            source,
            og_cards: Vec::new(),
            dossier_toml: Some(dossier.to_owned()),
            dossier_present: true,
            sources_toml: sources_toml.map(str::to_owned),
        },
        vocabulary,
    )
    .findings
    .into_iter()
    .filter(|finding| {
        finding
            .message
            .starts_with(&format!("docs/blog/research/{slug}.toml:"))
    })
    .map(|finding| finding.message)
    .collect()
}

/// The live `blog.check` path supplies no `sources.toml`, so the ledger's fallback registry must
/// use the pinned vocabulary's parsed source metadata: a `form = "paper"` primary passes the
/// chapter rule on pages alone and still requires a secondary corroboration; a registry
/// `kind = "secondary"` source routes its claims through the secondary rules.
#[test]
fn ledger_fallback_uses_vocabulary_source_metadata() {
    let vocabulary = vocabulary_with_sources(
        r#"
[paper-1]
id = "paper-1"
kind = "primary"
form = "paper"

[secondary-1]
id = "secondary-1"
kind = "secondary"
"#,
    );

    // `form = "paper"`: a primary claim with pages and no chapter is accepted by the chapter rule,
    // but the paper corroboration rule still requires a captured secondary claim.
    let paper_primary = r#"
[meta]
slug = "paper-fallback"
title = "Paper fallback"

[[source]]
id = "paper-1"

[[source.claim]]
text = "A directly read paper claim."
pages = "pp. 10-12"
"#;
    let messages = ledger_messages(&vocabulary, "paper-fallback", paper_primary);
    assert!(
        messages
            .iter()
            .all(|message| !message.contains("chapters must name the chapter")),
        "form = paper accepts a page-only primary: {messages:?}"
    );
    assert!(
        messages.iter().any(|message| {
            message
                == "docs/blog/research/paper-fallback.toml: source 'paper-1' is a directly-read \
                    paper (form = \"paper\"); it also needs a captured review/summary as a \
                    secondary corroboration (its url plus a § heading, or its own pages) — \
                    capture it with `python3 scripts/research.py web <url> --slug paper-fallback`"
        }),
        "a directly-read paper still requires corroboration: {messages:?}"
    );

    // With the corroborating secondary claim the paper rule passes; the pure port has no capture
    // index, so it enforces the secondary url/locator but emits no `has no capture` finding.
    let paper_corroborated = format!(
        "{paper_primary}
[[source.claim]]
text = \"A captured review of the paper.\"
kind = \"secondary\"
url = \"https://example.test/paper-review\"
sections = \"§ Abstract\"
"
    );
    let messages = ledger_messages(&vocabulary, "paper-fallback", &paper_corroborated);
    assert!(
        messages.is_empty(),
        "a corroborated paper is clean under the pure ledger: {messages:?}"
    );

    // Registry `kind = "secondary"` routes a claim with no per-claim kind through the secondary
    // rules: it requires the captured url and a capture-supported locator, not the primary
    // pages/chapter rules.
    let secondary_dossier = r#"
[meta]
slug = "secondary-fallback"
title = "Secondary fallback"

[[source]]
id = "secondary-1"

[[source.claim]]
text = "A claim read second-hand."
pages = "pp. 10-12"
"#;
    let messages = ledger_messages(&vocabulary, "secondary-fallback", secondary_dossier);
    assert!(
        messages.iter().any(|message| {
            message
                == "docs/blog/research/secondary-fallback.toml: secondary-1 claim 1: a secondary \
                    claim needs the captured url — run `python3 scripts/research.py web <url> \
                    --slug secondary-fallback` and record `url = \"<url>\"`"
        }),
        "a registry secondary claim requires a url: {messages:?}"
    );
    assert!(
        messages.iter().any(|message| {
            message
                == "docs/blog/research/secondary-fallback.toml: secondary-1 claim 1: a secondary \
                    claim needs a locator the capture supports — a `sections` heading, or the \
                    capture's chapter and page range (see \
                    docs/blog/research/secondary-fallback/web/)"
        }),
        "a registry secondary claim requires a capture-supported locator: {messages:?}"
    );
    assert!(
        messages
            .iter()
            .all(|message| !message.contains("chapters must name the chapter")),
        "a registry secondary claim is not held to the primary chapter rule: {messages:?}"
    );
    assert!(
        messages
            .iter()
            .all(|message| !message.contains("pages must be a page or range")),
        "a registry secondary claim is not held to the primary page rule: {messages:?}"
    );

    // With its url and section locator the registry secondary claim is clean; the missing
    // capture index is the documented boundary and fabricates no finding.
    let secondary_ok = r#"
[meta]
slug = "secondary-fallback"
title = "Secondary fallback"

[[source]]
id = "secondary-1"

[[source.claim]]
text = "A claim read second-hand."
url = "https://example.test/secondary"
sections = "§ Results"
"#;
    let messages = ledger_messages(&vocabulary, "secondary-fallback", secondary_ok);
    assert!(
        messages.is_empty(),
        "a secondary claim with url and section passes the pure ledger: {messages:?}"
    );
}

/// A malformed registry value (`form = 3`) is preserved by the vocabulary loader, not coerced to
/// absent: the live fallback registry emits the same homepage finding the explicit `sources.toml`
/// registry does, including the raw malformed value in the message.
#[test]
fn ledger_fallback_matches_explicit_sources_toml_on_malformed_form() {
    let sources = r#"
[weird-form]
id = "weird-form"
form = 3

[weird-kind]
id = "weird-kind"
kind = 3
"#;
    let vocabulary = vocabulary_with_sources(sources);
    let dossier = r#"
[meta]
slug = "malformed-form"
title = "Malformed form"

[[source]]
id = "weird-form"

[[source.claim]]
text = "A claim from a malformed-form source."
chapters = "ch. 1"
pages = "pp. 1-2"

[[source]]
id = "weird-kind"

[[source.claim]]
text = "A claim from a malformed-kind source."
chapters = "ch. 1"
pages = "pp. 1-2"
"#;
    let fallback = ledger_messages_with_sources(&vocabulary, "malformed-form", dossier, None);
    let explicit =
        ledger_messages_with_sources(&vocabulary, "malformed-form", dossier, Some(sources));
    let expected = "docs/blog/research/malformed-form.toml: source 'weird-form' has form 3; \
                    form must be paper or book";
    assert!(
        fallback.iter().any(|message| message == expected),
        "the live fallback emits the homepage malformed-form finding: {fallback:?}"
    );
    assert_eq!(
        fallback, explicit,
        "the vocabulary fallback registry and an explicit sources.toml agree on malformed values"
    );
}
