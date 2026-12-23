//! B-023 review contract helpers: dossier locator classification, repository-document URL
//! refusal and dossier process-leak detection.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_blog::ledger::{
    LedgerInput, check_dossier, dossier_source_ids, dossier_source_locators,
};
use conveyor_blog::{dossier_process_leak, is_repository_document_reference};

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
