//! `@verify=B023CIT.1` — the live B-023 review citation pair: a manifest listing the book source
//! `imai-gemba-kaizen` with a dossier claim captured from a secondary document (`§2 The stream`)
//! fails `sources.declared_not_cited` while the body carries only `{{claim:…}}` markers, and
//! passes when the article renders `{{cite:imai-gemba-kaizen, §2 The stream}}` or the recorded
//! capture URL to a `<span class="cite">` span.

mod common;

use conveyor_blog::{
    Beat, CheckInput, CheckReport, Draft, Question, RenderContract, check, render,
};

const LIVE_SOURCE: &str = "imai-gemba-kaizen";
const LIVE_URL: &str = "https://github.com/nonagenticai/conveyor/blob/b9ee2213ef9939abe435d34547a056d0290d1b14/docs/design/GEMBA-WALK-PRESENCE.md";
const LIVE_DOSSIER: &str = r#"
[meta]
slug = "fields-clean"
title = "Fields clean"
rqs = ["RQ-2:complicates"]

[[source]]
id = "imai-gemba-kaizen"

[[source.claim]]
text = "The stream publishes presence events on every run transition."
kind = "secondary"
sections = "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"
url = "https://github.com/nonagenticai/conveyor/blob/b9ee2213ef9939abe435d34547a056d0290d1b14/docs/design/GEMBA-WALK-PRESENCE.md"
"#;

const CLEAN_CITATION: &str = r#"<span class="cite">(msp-5, ch. 4, pp. 61–74)</span>"#;

/// The clean fixture rewritten for the live B-023 dossier: manifest `sources: imai-gemba-kaizen`
/// and a named research dossier. `cited` selects the proper citation span; otherwise the body
/// keeps no cite span (the rendered article after `{{claim:…}}` markers are stripped).
fn live_article(cited: bool) -> String {
    let clean = common::source("contract/fields-clean.html");
    assert!(
        clean.contains(CLEAN_CITATION),
        "the fixture carries the baseline citation span"
    );
    let body = if cited {
        format!(r#"<span class="cite">({LIVE_SOURCE}, §2 The stream)</span>"#)
    } else {
        String::new()
    };
    clean
        .replacen("sources: msp-5\n", "sources: imai-gemba-kaizen\n", 1)
        .replacen(
            "sources: imai-gemba-kaizen\n",
            "sources: imai-gemba-kaizen\nresearch: research/fields-clean.toml\n",
            1,
        )
        .replacen(CLEAN_CITATION, &body, 1)
}

fn run_live(source: &str) -> CheckReport {
    check(
        &CheckInput {
            slug: "fields-clean".to_string(),
            source: source.to_string(),
            og_cards: vec!["blog-fields-clean".to_string()],
            dossier_toml: Some(LIVE_DOSSIER.to_string()),
            dossier_present: true,
            sources_toml: None,
        },
        &common::vocabulary(),
    )
}

fn render_live(evidence: &str) -> String {
    let contract = RenderContract {
        title: "A WIP limit raises completed throughput".to_string(),
        description: "A development note on how a WIP limit raised completed throughput over eight weeks of ledger data, naming the method and the population.".to_string(),
        claim: "A WIP limit raises completed throughput because finishing fewer things at once shortens the feedback loop.".to_string(),
        series: "development".to_string(),
        audience: "leader".to_string(),
        roles: "job-programme-manager:primary, gov-sro:secondary".to_string(),
        topics: "throughput, gates-and-approvals".to_string(),
        rqs: "RQ-2:complicates".to_string(),
        evidence: "demonstrated".to_string(),
        sources: LIVE_SOURCE.to_string(),
        research: "research/fields-clean.toml".to_string(),
        published: "2026-12-01".to_string(),
        updated: "2026-12-02".to_string(),
        og_slug: "blog-fields-clean".to_string(),
        share_text: "A WIP limit raises completed throughput by finishing fewer things at once. Eight weeks of the programme ledger show the method, the population and what still fails. #kanban #throughput".to_string(),
        ..RenderContract::default()
    };
    let beat = |id: &str, prose: &str| Beat {
        id: id.to_string(),
        prose: prose.to_string(),
    };
    let draft = Draft {
        beats: vec![
            beat(
                "claim",
                "A WIP limit raises completed throughput because finishing fewer things at once shortens the feedback loop. It states the claim.",
            ),
            beat("classical", "The classical account names the named source."),
            beat(
                "transfer",
                "What does not transfer is the assumption that local efficiency is the goal.",
            ),
            beat(
                "mechanism",
                "The stream publishes presence events on every run transition. {{claim:c55c7c48a7a5c}}",
            ),
            beat("evidence", evidence),
            beat(
                "frontier",
                "A controlled measurement that shows no feedback-loop gain would prove the claim wrong.",
            ),
            beat(
                "action",
                "Define and measure the response time between a badge appearing and an intervention.",
            ),
        ],
        questions: vec![
            Question {
                question: "Why a WIP limit?".to_string(),
                answer: "It shortens the feedback loop.".to_string(),
            },
            Question {
                question: "What is measured?".to_string(),
                answer: "Throughput over eight weeks.".to_string(),
            },
            Question {
                question: "What is unproven?".to_string(),
                answer: "Whether visibility alone changes behaviour.".to_string(),
            },
        ],
    };
    render(&contract, &draft).expect("the live citation fixture renders")
}

/// `@verify=B023CIT.1`
#[test]
fn listed_book_source_citation_parity() {
    // The live rendered article with no cite span (only the internal claim marker) fails parity
    // with the exact message the B-023 review child hit.
    let uncited = live_article(false);
    let report = run_live(&uncited);
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "sources.declared_not_cited")
        .unwrap_or_else(|| {
            panic!(
                "the uncited live article must fail sources.declared_not_cited: {:?}",
                report.findings
            )
        });
    assert_eq!(
        finding.message,
        "lists 'imai-gemba-kaizen' in sources: but never cites it (a book list is not a citation)"
    );
    assert!(
        !uncited.contains("class=\"cite\""),
        "the claim-only article carries no citation span"
    );

    // The section heading locator renders to the exact span the checker counts, and the ledger
    // accepts it against the captured secondary claim's `sections`.
    let cited = live_article(true);
    let report = run_live(&cited);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| !finding.rule.starts_with("sources.")),
        "the §2 The stream citation satisfies the sources rules: {:?}",
        report.findings
    );

    // The recorded capture URL is the other accepted secondary locator.
    let url_cited = uncited.replacen(
        "<p>The source states the rule and its boundary: .</p>",
        &format!(
            r#"<p>The source states the rule and its boundary: <span class="cite">({LIVE_SOURCE}, {LIVE_URL})</span>.</p>"#
        ),
        1,
    );
    let report = run_live(&url_cited);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| !finding.rule.starts_with("sources.")),
        "the recorded capture URL satisfies the sources rules: {:?}",
        report.findings
    );

    // `{{cite:…}}` is the only rendered citation marker; `{{claim:…}}` is internal metadata and
    // never becomes a span.
    let html = render_live(
        "The stream publishes presence events. {{cite:imai-gemba-kaizen, §2 The stream}}",
    );
    assert!(
        html.contains(r#"<span class="cite">(imai-gemba-kaizen, §2 The stream)</span>"#),
        "the marker renders to the exact citation span: {html}"
    );
    assert!(!html.contains("{{cite:"), "the marker does not survive");
    assert!(
        !html.contains("c55c7c48a7a5c"),
        "the internal claim marker id is not published: {html}"
    );
    let url_html = render_live(&format!(
        "The stream publishes presence events. {{{{cite:imai-gemba-kaizen, {LIVE_URL}}}}}"
    ));
    assert!(
        url_html.contains(&format!(
            r#"<span class="cite">(imai-gemba-kaizen, {LIVE_URL})</span>"#
        )),
        "the capture URL marker renders to the exact citation span: {url_html}"
    );
}
