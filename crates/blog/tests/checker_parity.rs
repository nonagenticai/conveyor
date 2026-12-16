//! Checker parity (issue #2811, parts P1 and P2) — the rules match the homepage authority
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

mod common;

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
    let report = run("fields-clean", &bad_path, true, None, None);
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
                && finding.message.contains("chapter")),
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
    let report = run("fields-clean", &clean, true, None, None);
    assert!(
        report.findings.is_empty(),
        "the clean article's question headings pass: {:?}",
        report.findings
    );
    assert!(report.ok);

    // Negative: a closed h2 that is the beat label is refused by blog.check with the homepage
    // rule id, error severity and exact message.
    let labelled = clean.replace("<h2>What is the evidence?</h2>", "<h2>The evidence</h2>");
    let report = run("fields-clean", &labelled, true, None, None);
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
    let report = run("fields-clean", &asked, true, None, None);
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
    let report = run("rendering-prose", &rendered, true, None, None);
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
    let report = run("fields-clean", &clean, true, None, None);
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
    let report = run("fields-clean", &body_only, true, None, None);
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
    let report = run("fields-clean", &no_lede, true, None, None);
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
    let report = run("fields-clean", &spaced, true, None, None);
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
    let report = run("fields-clean", &changed, true, None, None);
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
        let report = run("fields-clean", &source, true, None, None);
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
        let report = run("fields-clean", &source, true, None, None);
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
                .all(|finding| finding.rule != "sources.cited_not_declared"),
            "an unresolvable prefix cites no source: {:?}",
            report.findings
        );
        assert!(!report.ok);

        let article = check_article(
            ArticleInput {
                slug: "fields-clean",
                source: &source,
                og_card_png: None,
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
