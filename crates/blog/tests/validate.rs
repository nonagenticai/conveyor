//! B04.3 and B04.4 — validation refuses unresolvable evidence and proves citation coverage.

use conveyor_blog::Dossier;
use conveyor_blog::validate::{ArticleCitations, ValidateInput, validate};

const GOOD: &str = r#"
[meta]
slug = "the-goal-is-throughput"
title = "The goal is throughput"

[[source]]
id = "goldratt-goal"

[[source.claim]]
text = "The goal of a plant is throughput, not local efficiency."
chapters = "ch. 12"
pages = "pp. 128-131"
quote = "an hour lost at the bottleneck is an hour lost for the entire system"
page = 130
"#;

const BAD: &str = r#"
[meta]
slug = "the-goal-is-throughput"
title = "The goal is throughput"

[[source]]
id = "goldratt-goal"

[[source.claim]]
text = "A claim with no chapter and a quotation far over the permitted cap."
pages = "pp. 66-67"
quote = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen"
page = 66

[[artefact]]
claim = "A claim with no chapter and a quotation far over the permitted cap."
kind = "migration"
ref = "crates/store/migrations/0001.sql"
"#;

/// @verify=B04.3 — an unresolvable claim, an over-long quote and an undated artefact are named.
#[test]
fn verify_refuses_unresolvable_citation() {
    let dossier = Dossier::parse_toml(BAD).expect("fixture parses");
    let out = validate(&ValidateInput {
        dossier: &dossier,
        sources_registry: None,
        article: None,
    });

    assert!(!out.ok, "a dossier with three violations is not ok");
    let codes: Vec<&str> = out.errors.iter().map(|error| error.code.as_str()).collect();
    assert!(
        codes.contains(&"claim_chapters_missing"),
        "the missing chapter is named: {codes:?}"
    );
    assert!(
        codes.contains(&"quote_too_long"),
        "the sixteen-word quote is named: {codes:?}"
    );
    assert!(
        codes.contains(&"artefact_date_invalid"),
        "the undated artefact is named: {codes:?}"
    );
    assert_eq!(
        out.errors.len(),
        3,
        "one error per violation, no cascade: {codes:?}"
    );
}

/// @verify=B04.4 — citation coverage: declared-not-cited and citation-not-in-claims.
#[test]
fn verify_citation_coverage() {
    let dossier = Dossier::parse_toml(GOOD).expect("fixture parses");

    let mismatched = ArticleCitations {
        citations: vec!["a-source-the-dossier-does-not-claim".to_owned()],
        declared_sources: vec!["goldratt-goal".to_owned()],
    };
    let out = validate(&ValidateInput {
        dossier: &dossier,
        sources_registry: None,
        article: Some(mismatched),
    });
    assert!(!out.ok);
    assert!(
        out.coverage
            .citation_not_in_claims
            .contains(&"a-source-the-dossier-does-not-claim".to_owned()),
        "a citation with no claim is reported: {:?}",
        out.coverage
    );
    assert!(
        out.coverage
            .declared_not_cited
            .contains(&"goldratt-goal".to_owned()),
        "a declared source never cited is reported: {:?}",
        out.coverage
    );

    let covered = ArticleCitations {
        citations: vec!["goldratt-goal".to_owned()],
        declared_sources: vec!["goldratt-goal".to_owned()],
    };
    let out = validate(&ValidateInput {
        dossier: &dossier,
        sources_registry: None,
        article: Some(covered),
    });
    assert!(out.ok, "a fully covered article is ok: {:?}", out.errors);
    assert_eq!(
        out.coverage.cited_then_claimed,
        vec!["goldratt-goal".to_owned()]
    );
}

const SECONDARY_NO_URL: &str = r#"
[meta]
slug = "secondary-no-url"
title = "Secondary without url"

[[source]]
id = "msp-5"

[[source.claim]]
text = "A claim read second-hand."
kind = "secondary"
sections = "§ Results"
"#;

/// B04 validation agrees with the homepage `check_dossier` ledger: a secondary claim must carry
/// its captured `url`, and the url (with a section locator) clears the rule.
#[test]
fn verify_secondary_claim_requires_captured_url() {
    let dossier = Dossier::parse_toml(SECONDARY_NO_URL).expect("fixture parses");
    let out = validate(&ValidateInput {
        dossier: &dossier,
        sources_registry: None,
        article: None,
    });
    assert!(!out.ok, "a secondary claim without a url is not ok");
    let error = out
        .errors
        .iter()
        .find(|error| error.code == "claim_url_missing")
        .unwrap_or_else(|| panic!("claim_url_missing expected: {:?}", out.errors));
    assert_eq!(error.path, "source.msp-5.claim[0]");
    assert!(
        error
            .message
            .contains("a secondary claim needs the captured url")
            && error.message.contains("--slug secondary-no-url"),
        "the homepage secondary-url rule is named: {}",
        error.message
    );
    assert_eq!(
        out.errors.len(),
        1,
        "the url rule is the only violation: {:?}",
        out.errors
    );

    let with_url = SECONDARY_NO_URL.replace(
        "sections = \"§ Results\"",
        "sections = \"§ Results\"\nurl = \"https://example.test/secondary\"",
    );
    let dossier = Dossier::parse_toml(&with_url).expect("with-url fixture parses");
    let out = validate(&ValidateInput {
        dossier: &dossier,
        sources_registry: None,
        article: None,
    });
    assert!(
        out.ok,
        "a secondary claim with its captured url is ok: {:?}",
        out.errors
    );
}
