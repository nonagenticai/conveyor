//! Parity for the Rust port of `readiness_detail()`: the committed fixtures are the oracle.
//!
//! Each case reads the synthetic Markdown body and the JSON the Python parser produced for it
//! (`scripts/ci/tests/fixtures/unit_readiness/`) and asserts the Rust [`detail`] is equal. The
//! corpus is generated from the source of truth (`scripts/ci/issue_contract.py`), so a
//! divergence fails here before it can reach the served unit page.
//!
//! [`detail`]: conveyor_api::unit_readiness::detail

use serde_json::Value;

/// The fixture corpus, resolved from the crate root (`crates/api/../..` is the repo root).
const FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../scripts/ci/tests/fixtures/unit_readiness"
);

fn read(name: &str, extension: &str) -> String {
    let path = format!("{FIXTURES}/{name}.{extension}");
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"))
}

/// @verify=URD.2 — the Rust detail equals the Python-produced fixture for all three cases.
#[test]
fn detail_matches_the_python_parser_for_every_fixture() {
    for name in ["01-full", "02-partial", "03-non-unit"] {
        let body = read(name, "md");
        let expected: Value = serde_json::from_str(&read(name, "json"))
            .unwrap_or_else(|error| panic!("parse {name}.json: {error}"));
        assert_eq!(
            conveyor_api::unit_readiness::detail(&body),
            expected,
            "the Rust port diverged from the Python parser on {name}"
        );
    }
}
