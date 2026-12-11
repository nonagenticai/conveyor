//! T13/T15 — every action of the design catalogue resolves to an exported action or a
//! recorded T14 import / T15 authoring-publication home (SPEC_V2 §11.8; issue #2092).
//!
//! @verify=TOOL.1
//!
//! The design table in `docs/plans/inception/T15/02-architecture-design.md` names the catalogue
//! surface. `registry()` is the process-wide `inventory` collection of every submitted
//! `ActionSpec`, so this test is the inventory the closure review lacked: an unbuilt verb with
//! no recorded home fails it.

use std::collections::HashSet;

use conveyor_actions::registry::registry;

/// The design catalogue's twelve actions, each paired with the exported action that carries it
/// (`home == verb` when the verb is exported under its own name).
const DESIGN_CATALOGUE: &[(&str, &str)] = &[
    ("tools.probe", "tools.probe"),
    ("tools.call", "tools.call"),
    ("tools.retire", "tools.retire"),
    ("toolkits.publish", "toolkits.publish"),
    ("toolkits.import_openapi", "toolkits.import_openapi"),
    ("tool_authoring.draft", "tool_authoring.draft"),
    ("tool_authoring.validate", "tool_authoring.validate"),
    ("tool_authoring.test", "tool_authoring.test"),
    ("tool_authoring.review", "tool_authoring.review"),
    ("tool_bindings.create", "tool_bindings.create"),
    ("tool_bindings.update", "tool_bindings.update"),
    ("tool_bindings.retire", "tool_bindings.retire"),
];

/// The design's alternate spellings and the T14/T15 action that carries each one.
const RECORDED_HOMES: &[(&str, &str)] = &[
    // Publication/promotion are the T15 authoring actions; #1811 renamed the published gate to
    // the exported `tools.publish`.
    ("tools.publish", "tools.publish"),
    ("toolkits.promote", "tool_authoring.promote"),
    // The design's `toolkits.import_mcp`; the exported registration action is `register_mcp`.
    ("toolkits.import_mcp", "toolkits.register_mcp"),
];

fn exported_names() -> HashSet<&'static str> {
    registry().names().into_iter().collect()
}

/// True only when every design verb in either table resolves to an exported action. A verb
/// whose home is absent is an unbuilt, unmapped catalogue action.
fn every_design_verb_resolves(exported: &HashSet<&'static str>) -> bool {
    DESIGN_CATALOGUE
        .iter()
        .chain(RECORDED_HOMES.iter())
        .all(|entry| exported.contains(entry.1))
}

#[test]
fn every_design_catalogue_action_is_exported() {
    let exported = exported_names();

    assert_eq!(
        DESIGN_CATALOGUE.len(),
        12,
        "the design catalogue is twelve actions"
    );

    for entry in DESIGN_CATALOGUE {
        let (design, home) = *entry;
        assert!(
            exported.contains(home),
            "the design catalogue action {design:?} has no exported home {home:?}; add the \
             action or record its T14 import / T15 authoring home in this test"
        );
    }

    for entry in RECORDED_HOMES {
        let (design, home) = *entry;
        assert!(
            exported.contains(home),
            "the design verb {design:?} records its home as {home:?}, which is not exported"
        );
    }

    assert!(
        every_design_verb_resolves(&exported),
        "the exported registry does not carry every design catalogue verb"
    );

    // The predicate is not vacuous: an empty registry (an unbuilt, unmapped verb) must fail.
    let nothing: HashSet<&'static str> = HashSet::new();
    assert!(
        !every_design_verb_resolves(&nothing),
        "an unbuilt unmapped catalogue verb must fail this test"
    );
}
