//! T13 TOOL.1 — the design's twelve catalogue actions are exported or carry a recorded home.
//!
//! @verify=TOOL.1
//!
//! The design catalogue is the twelve `tools.*` actions named by the T15 retrospective record
//! (output `01a1ee21-e064-702f-998d-c3d52a1732b4`, "Actions (tools.*)"): `tools.list`,
//! `tools.get`, `tools.probe`, `tools.call`, `toolkits.publish`, `toolkits.retire`,
//! `tool_bindings.create|update|list|retire`, `tool_calls.list|get`. Each design action is an
//! `ActionSpec`, so an exported verb serves HTTP, MCP and OpenAPI from one declaration; this
//! test reads the compile-time registry (`crates/actions/src/registry.rs`) instead of a
//! hand-built list, so a verb that is removed or renamed fails here.
//!
//! Two design verbs are carried by a recorded home rather than their own name:
//!
//! * `toolkits.retire` — publication owns the toolkit lifecycle (`draft → published →
//!   retired`, `crates/actions/src/toolkits/publish.rs`), and the zero-use retirement path is
//!   `tools.retire` (`crates/actions/src/toolkits/usage.rs`).
//! * `tool_calls.get` — `SPEC_V2` §11.8 declares `tool_calls.list` as the call-ledger read; one
//!   call is a filtered page, not a second read surface.
//!
//! A verb that is neither exported nor homed fails the test naming itself, and a recorded home
//! that is not itself exported fails the same way.

use conveyor_actions::registry;

/// `(design verb, recorded home)`; `None` = the verb is its own home and must be exported.
const DESIGN_CATALOGUE: [(&str, Option<&str>); 12] = [
    ("tools.list", None),
    ("tools.get", None),
    ("tools.probe", None),
    ("tools.call", None),
    ("toolkits.publish", None),
    ("toolkits.retire", Some("toolkits.publish")),
    ("tool_bindings.create", None),
    ("tool_bindings.update", None),
    ("tool_bindings.list", None),
    ("tool_bindings.retire", None),
    ("tool_calls.list", None),
    ("tool_calls.get", Some("tool_calls.list")),
];

/// Whether the registry exports `verb`, or — when it does not — exports its recorded home.
fn exported_or_homed(names: &[&'static str], verb: &str, home: Option<&str>) -> bool {
    let exported = |name: &str| names.iter().any(|candidate| *candidate == name);
    exported(verb) || home.is_some_and(exported)
}

#[test]
fn every_design_catalogue_action_is_exported() {
    let names = registry().names();
    assert_eq!(
        DESIGN_CATALOGUE.len(),
        12,
        "the design catalogue is twelve actions"
    );

    let unbuilt: Vec<String> = DESIGN_CATALOGUE
        .iter()
        .filter_map(|(verb, home)| {
            if exported_or_homed(&names, verb, *home) {
                return None;
            }
            match home {
                Some(home) => Some(format!(
                    "{verb} is unbuilt and its home {home} is not exported"
                )),
                None => Some(format!("{verb} is neither exported nor homed")),
            }
        })
        .collect();

    assert!(
        unbuilt.is_empty(),
        "unbuilt or unmapped design catalogue verbs: {unbuilt:?}"
    );
}

#[test]
fn an_unbuilt_unmapped_verb_fails_the_check() {
    let names = registry().names();
    assert!(
        !exported_or_homed(&names, "tools.unbuilt_probe", None),
        "a synthetic unbuilt verb must not resolve"
    );
    assert!(
        !exported_or_homed(&names, "tools.unbuilt_probe", Some("tools.unbuilt_home")),
        "a synthetic unbuilt verb with an unexported home must not resolve"
    );
}
