//! Smoke proof for the shared video-family fixture (conveyor#2118).
//!
//! The per-type suites build on `family_support`; this test proves the fixture itself compiles
//! and works: `action_reel` loads from its committed blueprint, compiles through the shared
//! helper, and the workflow crate's publish validator accepts the definition.

#[path = "family_support/mod.rs"]
mod family_support;

use family_support::{assert_publishable, compile, inputs_for, load_blueprint};

/// conveyor#2118: action_reel loads, compiles and publishes through the shared fixture.
#[test]
fn action_reel_compiles_and_publishes() {
    let blueprint = load_blueprint("action_reel");
    let inputs = inputs_for(&blueprint);
    let definition = compile("action_reel", &inputs);
    assert_eq!(
        definition.nodes.len(),
        blueprint.phases.len(),
        "one action node per blueprint phase"
    );
    assert_publishable(&definition);
}
