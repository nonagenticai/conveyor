//! B-023 review contract helpers: dossier locator classification, repository-document URL
//! refusal and dossier process-leak detection.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_blog::ledger::{
    LedgerInput, check_dossier, dossier_source_ids, dossier_source_locators, split_locator,
};
use conveyor_blog::model::has_chapter;
use conveyor_blog::{
    EditorVerdict, Verdict, VerdictError, claim_map::process_leak_reason, dossier_process_leak,
    is_repository_document_reference, validate_verdict,
};

const WAYBACK_URL: &str = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/";
const BARE_WORD_COUNT_QUESTION: &str = "What does visual management mean beyond the lean.org definition, given the captured page returned only 44 words?";

const LIVE_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Visual management visible without asking"

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"

[[source.claim]]
text = "The conveyor's presence system is a computed read derived from run and lease state."
kind = "secondary"
sections = "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"
url = "https://www.lean.org/lexicon-terms/visual-management/"
stable_id = "c11d8be919a96"

[[source.claim]]
text = "Presence is published on a tenant-wide SSE topic on every run transition."
kind = "secondary"
sections = "https://www.lean.org/lexicon-terms/visual-management/"
url = "https://www.lean.org/lexicon-terms/visual-management/"
stable_id = "c084f1164bd56"

[[open_question]]
text = "The SPEC_V2.md §4.7 computed queues section was truncated in the document read and could not be fully verified."
"#;

fn citation_findings(article: &str, dossier_toml: &str) -> Vec<String> {
    let declared: BTreeSet<String> = ["imai-gemba-kaizen".to_owned()].into_iter().collect();
    let sources_toml = "[imai-gemba-kaizen]\nkind = \"secondary\"\nform = \"book\"\n";
    let vocabulary_sources = BTreeSet::new();
    let vocabulary_metadata = BTreeMap::new();
    check_dossier(&LedgerInput {
        slug: "visual-management-visible-without-asking",
        research_path: "research/visual-management-visible-without-asking.toml",
        article_source: article,
        dossier_toml,
        declared_sources: &declared,
        sources_toml: Some(sources_toml),
        vocabulary_sources: &vocabulary_sources,
        vocabulary_metadata: &vocabulary_metadata,
    })
    .into_iter()
    .filter(|finding| finding.rule.starts_with("sources."))
    .map(|finding| format!("{}: {}", finding.rule, finding.message))
    .collect()
}

/// Dossier source locators separate repository-artefact locators from captured external
/// sections/URLs, and a repository-document URL cannot back an external citation while a captured
/// external URL can.
#[test]
fn dossier_locators_and_repository_document_url_citation() {
    assert_eq!(
        dossier_source_ids(LIVE_DOSSIER),
        vec!["imai-gemba-kaizen".to_owned()]
    );
    let locators = dossier_source_locators(LIVE_DOSSIER, "imai-gemba-kaizen")
        .expect("the live source is present");
    assert_eq!(
        locators.repository_paths,
        vec!["docs/design/GEMBA-WALK-PRESENCE.md §1 Presence".to_owned()]
    );
    assert!(
        locators
            .external_urls
            .contains(&"https://www.lean.org/lexicon-terms/visual-management/".to_owned())
    );
    assert!(locators.external_sections.is_empty());

    let external_article = r#"<main><p>The source <span class="cite">(imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/)</span>.</p></main>"#;
    assert!(
        citation_findings(external_article, LIVE_DOSSIER).is_empty(),
        "the captured external URL is accepted"
    );
    let repo_section_article = r#"<main><p>The source <span class="cite">(imai-gemba-kaizen, §1 Presence)</span>.</p></main>"#;
    assert!(
        citation_findings(repo_section_article, LIVE_DOSSIER)
            .iter()
            .any(|finding| finding.contains("not covered by a dossier section")),
        "the repository-path section is refused"
    );

    let blob =
        "https://github.com/nonagenticai/conveyor/blob/main/docs/design/GEMBA-WALK-PRESENCE.md";
    assert!(is_repository_document_reference(blob));
    let blob_dossier = LIVE_DOSSIER.replace(
        "url = \"https://www.lean.org/lexicon-terms/visual-management/\"",
        &format!("url = \"{blob}\""),
    );
    let blob_article = format!(
        r#"<main><p>The source <span class="cite">(imai-gemba-kaizen, {blob})</span>.</p></main>"#
    );
    assert!(
        citation_findings(&blob_article, &blob_dossier)
            .iter()
            .any(|finding| finding.contains("names a url no dossier claim")),
        "a repository-document URL cannot back an external source citation"
    );
}

/// A dossier open question carrying process commentary is detected deterministically, and a clean
/// dossier returns none.
#[test]
fn dossier_process_leak_detects_live_open_question() {
    let leak = dossier_process_leak(LIVE_DOSSIER).expect("the live open question leaks");
    assert_eq!(leak.row, "open_question 1");
    assert_eq!(leak.leak, "document truncation");
    assert!(leak.text.contains("SPEC_V2.md"));
    assert!(dossier_process_leak("[meta]\nslug = \"clean\"\ntitle = \"Clean\"\n").is_none());
}

/// `@verify=B023DET.1` — chapter locators require a standalone marker at a word boundary, so the
/// Wayback archive URL yields no bogus `chive.org` chapter while legitimate chapter forms survive.
#[test]
fn chapter_locator_requires_standalone_marker_and_wayback_url_has_no_chapter() {
    assert_eq!(split_locator(WAYBACK_URL), (None, None));
    assert_eq!(
        split_locator("https://example.test/research/archive.html"),
        (None, None),
        "a chapter substring inside a path is not a locator"
    );
    assert_eq!(
        split_locator("ch. 3, pp. 41–50"),
        (Some("ch. 3".to_owned()), Some("pp. 41–50".to_owned()))
    );
    assert_eq!(
        split_locator("ch. 4, pp. 61–74"),
        (Some("ch. 4".to_owned()), Some("pp. 61–74".to_owned()))
    );
    assert_eq!(
        split_locator("chapter 12"),
        (Some("chapter 12".to_owned()), None)
    );
    assert_eq!(
        split_locator("chapters 4"),
        (Some("chapters 4".to_owned()), None)
    );
    assert_eq!(split_locator("ch. "), (None, None));

    assert!(has_chapter("ch. 8"));
    assert!(has_chapter("Chapter 12"));
    assert!(has_chapter("CH 4"));
    assert!(has_chapter("chapters 4"));
    assert!(!has_chapter(WAYBACK_URL));
    assert!(!has_chapter("archive.org"));
    assert!(!has_chapter("ch. "));
}

/// `@verify=B023DET.2` — bare word-count commentary in capture/process context fails as a word
/// count process leak, while ordinary prose containing “words” stays clean.
#[test]
fn bare_word_count_process_commentary_is_a_process_leak() {
    for leak in [
        BARE_WORD_COUNT_QUESTION,
        "The captured page contained 44 words.",
        "The page returned 44 words.",
        "Only 44 words were extracted from the source.",
        "The 44-word capture did not define the term.",
    ] {
        assert_eq!(
            process_leak_reason(leak),
            Some("word count"),
            "{leak:?} must be a word-count process leak"
        );
    }
    for benign in [
        "In other words, the board shows the state of work.",
        "The essay uses 300 words to explain the board.",
        "A checkerboard pattern marks the finished column.",
        "A word about trust matters.",
    ] {
        assert_eq!(
            process_leak_reason(benign),
            None,
            "{benign:?} is ordinary prose, not a process leak"
        );
    }
}

/// `@verify=B023DET.3` — a dossier open question carrying the captured-page word-count phrase is
/// detected deterministically, and a clean content question passes.
#[test]
fn dossier_process_leak_detects_bare_word_count_open_question() {
    let dossier = format!(
        "[meta]\nslug = \"word-count\"\ntitle = \"Word count\"\n\n[[open_question]]\ntext = \"{BARE_WORD_COUNT_QUESTION}\"\n"
    );
    let leak = dossier_process_leak(&dossier).expect("the word-count open question leaks");
    assert_eq!(leak.row, "open_question 1");
    assert_eq!(leak.leak, "word count");
    assert!(leak.text.contains("44 words"));

    let clean = r#"
[meta]
slug = "clean-question"
title = "Clean question"

[[open_question]]
text = "How does a daily management system sustain a visible board when the team is distributed across sites?"
"#;
    assert!(
        dossier_process_leak(clean).is_none(),
        "a clean content open question passes the filter"
    );
}

/// `@verify=B023ED.2` — a listed failure always counts, and always needs its quotation.
#[test]
fn a_pass_that_lists_a_failure_does_not_clear() {
    let read = |value: serde_json::Value| -> EditorVerdict {
        serde_json::from_value(value).expect("an editor verdict")
    };
    let contradictory = read(serde_json::json!({
        "row": "transfer",
        "verdict": "pass",
        "quote": "The boundary is named.",
        "reason": "named",
        "failures": [{
            "row": "status_fidelity",
            "quote": "The design avoids drift.",
            "reason": "asserted as built"
        }]
    }));
    assert_eq!(validate_verdict(&contradictory), Ok(()));
    assert_eq!(contradictory.outcome(), Verdict::Fail);
    assert!(!contradictory.outcome().clears());
    let quotes: Vec<String> = contradictory
        .findings()
        .into_iter()
        .map(|finding| finding.quote)
        .collect();
    assert_eq!(quotes, ["The design avoids drift."]);

    let unquoted = read(serde_json::json!({
        "row": "status_fidelity",
        "verdict": "fail",
        "quote": "The design avoids drift.",
        "reason": "asserted as built",
        "failures": [{"row": "evidence", "quote": "  ", "reason": "no quotation"}]
    }));
    assert_eq!(validate_verdict(&unquoted), Err(VerdictError::MissingQuote));

    // The first finding repeated in the list counts once; a verdict without the list still reads.
    let repeated = read(serde_json::json!({
        "row": "status_fidelity",
        "verdict": "fail",
        "quote": "One.",
        "reason": "first",
        "failures": [
            {"row": "status_fidelity", "quote": "One.", "reason": "first"},
            {"row": "evidence", "quote": "Two.", "reason": "second"}
        ]
    }));
    assert_eq!(repeated.findings().len(), 2);
    let single = read(serde_json::json!({
        "row": "transfer", "verdict": "pass", "quote": "The boundary is named.", "reason": "named"
    }));
    assert!(single.outcome().clears());
    assert_eq!(single.findings(), vec![single.clone()]);
}
