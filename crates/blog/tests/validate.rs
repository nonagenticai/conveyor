//! B04.3 / B04.4 — validate refuses an unresolvable citation and proves coverage.
//!
//! Verify: B04.3 `verify_refuses_unresolvable_citation`, B04.4 `verify_citation_coverage`
//! (`cargo nextest run -p conveyor-blog --test validate`).

mod common;

use conveyor_blog::{
    Artefact, Citation, Dossier, DossierArticleInput, Meta, Source, SourceClaim, SourceRegistry,
    validate,
};

fn registry(ids: &[&str]) -> SourceRegistry {
    SourceRegistry::from_ids(ids.iter().map(|id| (*id).to_owned()))
}

fn header(slug: &str) -> Option<Meta> {
    Some(Meta {
        slug: slug.to_owned(),
        ..Meta::default()
    })
}

/// @verify=B04.3
#[test]
fn verify_refuses_unresolvable_citation() {
    let sixteen_words = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen";
    let dossier = Dossier {
        meta: header("b04-refuse"),
        source: vec![Source {
            id: "goldratt-goal".to_owned(),
            claim: vec![SourceClaim {
                text: "A claim missing its chapter, with an over-long quote.".to_owned(),
                chapters: String::new(),
                pages: "pp. 66–67".to_owned(),
                quote: Some(sixteen_words.to_owned()),
                page: Some(66),
            }],
        }],
        artefact: vec![Artefact {
            claim: "Every conveyor metric figure is a read-time aggregate.".to_owned(),
            kind: None,
            ref_: "nonagenticai/conveyor crates/store/src/metrics.rs".to_owned(),
            date: String::new(),
            note: None,
        }],
        ..Dossier::default()
    };

    let report = validate(&dossier, Some(&registry(&["goldratt-goal"])), None);

    assert!(!report.ok, "the dossier is refused");
    // One error per violation: missing chapter, sixteen-word quote, undated artefact.
    assert_eq!(
        report.errors.len(),
        3,
        "one error per violation: {:?}",
        report.errors
    );
    let codes: Vec<&str> = report
        .errors
        .iter()
        .map(|issue| issue.code.as_str())
        .collect();
    assert!(
        codes.contains(&"claim.chapters"),
        "missing chapter is refused: {codes:?}"
    );
    assert!(
        codes.contains(&"claim.quote_words"),
        "the quote cap is enforced: {codes:?}"
    );
    assert!(
        codes.contains(&"artefact.date"),
        "the undated artefact is refused: {codes:?}"
    );

    // Validation is pure: the same input yields the same verdict; nothing was written.
    assert_eq!(
        report,
        validate(&dossier, Some(&registry(&["goldratt-goal"])), None),
        "validation is deterministic and side-effect free"
    );
}

/// @verify=B04.4
#[test]
fn verify_citation_coverage() {
    let dossier = Dossier {
        meta: header("b04-coverage"),
        source: vec![Source {
            id: "goldratt-goal".to_owned(),
            claim: vec![SourceClaim {
                text: "Goldratt defines throughput as money generated through sales.".to_owned(),
                chapters: "ch. 8".to_owned(),
                pages: "pp. 66–67".to_owned(),
                quote: None,
                page: None,
            }],
        }],
        ..Dossier::default()
    };
    let registry = registry(&["goldratt-goal", "goldratt-haystack"]);

    // The article lists a source it never cites, and cites one the dossier does not claim.
    let article = DossierArticleInput {
        citations: vec![
            Citation {
                source_id: "goldratt-goal".to_owned(),
                chapter: Some("8".to_owned()),
                pages: "pp. 66–67".to_owned(),
            },
            Citation {
                source_id: "ghost-source".to_owned(),
                chapter: Some("1".to_owned()),
                pages: "p. 5".to_owned(),
            },
        ],
        declared_sources: vec!["goldratt-goal".to_owned(), "goldratt-haystack".to_owned()],
        source: None,
    };
    let report = validate(&dossier, Some(&registry), Some(&article));
    assert!(
        !report.ok,
        "an uncovered citation and an uncited declaration fail"
    );
    assert_eq!(
        report.coverage.claimed_not_cited,
        vec!["goldratt-haystack".to_owned()],
        "declared-not-cited is reported"
    );
    assert_eq!(
        report.coverage.citation_not_in_claims,
        vec!["ghost-source".to_owned()],
        "citation-not-in-claims is reported"
    );
    assert_eq!(
        report.coverage.cited_then_claimed,
        vec!["goldratt-goal".to_owned()],
        "the covered citation is recorded"
    );

    // A fully covered article passes.
    let complete = DossierArticleInput {
        citations: vec![Citation {
            source_id: "goldratt-goal".to_owned(),
            chapter: Some("8".to_owned()),
            pages: "p. 66".to_owned(),
        }],
        declared_sources: vec!["goldratt-goal".to_owned()],
        source: None,
    };
    let report = validate(&dossier, Some(&registry), Some(&complete));
    assert!(
        report.ok,
        "a fully covered article returns ok=true: {:?}",
        report.errors
    );
    assert_eq!(report.coverage.claimed_not_cited, Vec::<String>::new());
    assert_eq!(report.coverage.citation_not_in_claims, Vec::<String>::new());
}
