//! Checker parity (issue #2811, part P1) — the research dossier rules match the homepage
//! authority `nonagentic_homepage/scripts/blog_check.py` at homepage commit `22b1cc1a` (blob
//! `fe454bde268f557f30c2a918c873a3d0e10fe294`).
//!
//! * `@verify=CP.1` — `research-exempt` is a reviewed exemption, not an author field.
//! * `@verify=CP.2` — every article names an existing dossier that passes the ledger, with no
//!   publication-date gate.
//! * `@verify=CP.3` — the dossier's artefacts and research questions cover the article.

mod common;

use conveyor_blog::{
    ArticleInput, CheckInput, CheckReport, Severity, check, check_article, manifest_parse,
};

const FIELDS_CLEAN: &str = "contract/fields-clean.html";
const SOURCES: &str = "homepage/sources.toml";

fn clean() -> String {
    common::source(FIELDS_CLEAN)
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
