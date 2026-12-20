//! B09.1 — the manifest parser is byte-for-behaviour the pinned `blog_check.py:parse_manifest`,
//! and a misspelled or missing key is a rule finding, not a silent pass.
//!
//! `@verify=B09.1` names this test function exactly.

#[path = "common/mod.rs"]
mod common;

use conveyor_blog::{manifest_parse, parse_manifest};

#[test]
fn manifest_parse_matches_blog_check_parse_manifest() {
    let path = common::fixtures().join("contract/manifest-loose.html");
    let text = std::fs::read_to_string(&path).expect("the manifest fixture");

    let rust = parse_manifest(&text).expect("a manifest block");
    let python = common::python_parse(&path);

    let python_fields = python
        .get("fields")
        .and_then(|value| value.as_object())
        .expect("the oracle returns fields");
    assert_eq!(rust.fields.len(), python_fields.len(), "field count");
    for (key, value) in &rust.fields {
        assert_eq!(
            Some(value.as_str()),
            python_fields.get(key).and_then(|value| value.as_str()),
            "field {key} differs from the pinned Python"
        );
    }
    assert_eq!(
        Some(rust.body.as_str()),
        python.get("body").and_then(|value| value.as_str()),
        "the body after the block differs from the pinned Python"
    );

    // The loose manifest is a conforming article: no manifest findings.
    let report = manifest_parse("manifest-loose", &text);
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    assert_eq!(
        rust.fields.get("title").map(String::as_str),
        Some("A WIP limit raises completed throughput"),
        "values are verbatim"
    );
}

#[test]
fn unknown_and_missing_keys_are_rule_findings() {
    let unknown = common::source("contract/manifest-unknown-key.html");
    let report = manifest_parse("manifest-unknown-key", &unknown);
    assert_eq!(
        report
            .findings
            .iter()
            .filter(|finding| finding.rule == "manifest.unknown_key")
            .count(),
        1,
        "one finding per rule: {:?}",
        report.findings
    );

    let missing = common::source("contract/manifest-missing-key.html");
    let report = manifest_parse("manifest-missing-key", &missing);
    assert_eq!(
        report
            .findings
            .iter()
            .filter(|finding| finding.rule == "manifest.missing_key")
            .count(),
        1,
        "one finding per rule: {:?}",
        report.findings
    );
}

#[test]
fn a_file_without_a_manifest_reports_the_missing_block() {
    let report = manifest_parse("no-manifest", "<main>no manifest here</main>\n");
    assert_eq!(
        report
            .findings
            .iter()
            .map(|f| f.rule.as_str())
            .collect::<Vec<_>>(),
        vec!["manifest.missing_block"]
    );
}
