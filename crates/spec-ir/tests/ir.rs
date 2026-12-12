//! The spec IR's contracts: a committed golden document, byte determinism, a tamper-refusing
//! `--check`, and the domain parser's `@verify` requirement.

use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::work_package_spec::parse_feature;
use conveyor_spec_ir::{build, check_committed, render};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("the repository root")
        .to_path_buf()
}

fn fresh() -> Vec<u8> {
    let root = repo_root();
    let ir = build(&root.join("proof/features"), &root).expect("build the IR");
    render(&ir).expect("render the IR")
}

#[test]
fn the_committed_ir_equals_a_fresh_build() {
    let committed = fs::read(repo_root().join("proof/generated/spec.ir.json"))
        .expect("the committed IR must exist");
    assert_eq!(
        fresh(),
        committed,
        "proof/generated/spec.ir.json is stale; run `spec-ir build`"
    );
}

#[test]
fn building_twice_is_byte_identical() {
    assert_eq!(fresh(), fresh());
}

#[test]
fn check_refuses_a_tampered_output() {
    let root = repo_root();
    let ir = build(&root.join("proof/features"), &root).expect("build the IR");
    assert!(check_committed(&ir, b"{\"tampered\":true}\n").is_err());
    assert!(check_committed(&ir, &render(&ir).expect("render the IR")).is_ok());
}

#[test]
fn parse_feature_rejects_a_feature_with_no_verify_tag() {
    let feature =
        "Feature: unverified\n\n  Scenario: no tag\n    Given a\n    When b\n    Then c\n";
    assert!(parse_feature(feature).is_err());
}
