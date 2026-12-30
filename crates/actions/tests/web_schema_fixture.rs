//! The committed web schema fixture is the compiled registry's own input schemas.
//!
//! `apps/web/tests/fixtures/action_inputs.json` carries every action's `actions.describe` input
//! schema (schemars 1.2.3) so the host-side `conveyor-web` unit tests can exercise the schema
//! normaliser and the Records inspector selector derivation over all 1,548 registered actions
//! without a server. This test keeps the fixture honest: an action added, removed or with a
//! changed input schema fails here until the fixture is regenerated (`conveyor --print-openapi`,
//! see the fixture's `source` block).

use std::collections::BTreeSet;
use std::path::PathBuf;

use conveyor_actions::registry::registry;
use serde_json::Value;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../apps/web/tests/fixtures/action_inputs.json")
}

/// @verify=WEBSCHEMA.4
#[test]
fn web_schema_fixture_matches_compiled_registry() {
    let path = fixture_path();
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let document: Value = serde_json::from_str(&text).expect("the fixture is JSON");
    let actions = document["actions"]
        .as_object()
        .expect("the fixture carries an `actions` object");

    let registry = registry();
    let mut mismatches: Vec<String> = Vec::new();
    let mut registered: BTreeSet<String> = BTreeSet::new();
    for spec in registry.iter() {
        let name = spec.name.to_string();
        registered.insert(name.clone());
        match actions.get(&name) {
            Some(expected) => {
                let actual = spec.input_schema();
                if *expected != actual {
                    mismatches.push(format!("{name}: input schema differs from the fixture"));
                }
            }
            None => mismatches.push(format!("{name}: missing from the fixture")),
        }
    }
    let fixture_names: BTreeSet<String> = actions.keys().cloned().collect();
    for name in fixture_names.difference(&registered) {
        mismatches.push(format!("{name}: in the fixture but not in the registry"));
    }
    assert!(
        mismatches.is_empty(),
        "{} fixture mismatch(es):\n  {}\nRegenerate apps/web/tests/fixtures/action_inputs.json from `conveyor --print-openapi`.",
        mismatches.len(),
        mismatches.join("\n  ")
    );
    assert_eq!(registered.len(), 1548, "the compiled registry action count");
}
