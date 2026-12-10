//! LIFE.7 — the factory's `meta.closure_outputs` declares every output the close requires.
//!
//! The S20 closure review measured the gap (v1-p83-5 / S20 retrospective): `meta.closure_outputs`
//! listed only `closure-review` while `project-brief` and `evidence` were the project's
//! `meta.expected_outputs`. The declaration now carries all three, so the output standard's two
//! arrays agree and the close gate's requirement is legible from either.
//!
//! `cargo test -p conveyor-api --test programme_outputs`.

use serde_json::Value;

/// @verify=LIFE.7 — the factory declares the brief, the evidence page and the closure review.
#[test]
fn closure_outputs_declares_brief_and_evidence() {
    let seed: Value = serde_json::from_str(include_str!("../../../seed/programme.json"))
        .expect("the checked-in programme seed is JSON");
    let projects = seed["projects"]
        .as_array()
        .expect("the seed carries its projects");
    let factory = projects
        .iter()
        .find(|project| project["key"] == "S20")
        .expect("the S20 factory project is in the seed");
    let declared: Vec<&str> = factory["meta"]["closure_outputs"]
        .as_array()
        .expect("the factory declares closure outputs")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for wanted in ["closure-review", "project-brief", "evidence"] {
        assert!(
            declared.contains(&wanted),
            "S20 meta.closure_outputs declares {wanted}: {declared:?}"
        );
    }
}
