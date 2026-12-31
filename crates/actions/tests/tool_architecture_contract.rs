//! T13 WP0 (conveyor#4073) — the tool platform's architecture contracts describe the registry.
//!
//! AS-25 and AS-27 carry an effect table. This reads it and compares it with the compiled action
//! registry, the one the server dispatches from, so an added action or a changed effect is red
//! until the contract says so.

use std::collections::BTreeMap;

/// The document and the action families it owns.
const CONTRACTS: [(&str, &[&str]); 2] = [
    (
        "AS-25-tool-estate-and-broker.md",
        &["tools", "toolkits", "tool_bindings", "tool_calls"],
    ),
    (
        "AS-27-credentials-and-endpoints.md",
        &["secrets", "service_endpoint"],
    ),
];

type Family = BTreeMap<String, String>;

fn declared(text: &str) -> Family {
    let mut family = Family::new();
    let (_, table) = text
        .split_once("| Effect | Actions |\n|---|---|\n")
        .expect("the contract carries an effect table");
    for row in table.lines().take_while(|line| line.starts_with('|')) {
        let names: Vec<&str> = row.split('`').skip(1).step_by(2).collect();
        let (effect, actions) = names.split_first().expect("a row names its effect");
        for action in actions {
            let earlier = family.insert((*action).to_owned(), (*effect).to_owned());
            assert!(earlier.is_none(), "{action} is listed twice");
        }
    }
    family
}

fn registered(families: &[&str]) -> Family {
    conveyor_actions::registry()
        .iter()
        .filter(|spec| {
            spec.name
                .split_once('.')
                .is_some_and(|(family, _)| families.contains(&family))
        })
        .map(|spec| (spec.name.to_string(), spec.effect.as_str().to_owned()))
        .collect()
}

// @verify=T13.WP0.1
#[test]
fn the_tool_platform_contracts_declare_every_registered_action_and_effect() {
    let services = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/plans/architecture/services/"
    );
    for (document, families) in CONTRACTS {
        let text = std::fs::read_to_string(format!("{services}{document}"))
            .unwrap_or_else(|error| panic!("read {document}: {error}"));
        assert_eq!(
            declared(&text),
            registered(families),
            "{document} and the action registry disagree"
        );
    }
}
