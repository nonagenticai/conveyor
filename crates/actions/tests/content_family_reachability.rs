//! #2112 P5.1 — every registered storyboard, annotation and review action is reachable.
//!
//! The sweep is a binding between the compiled registry and the committed surface manifest
//! `apps/web/e2e/content-families.json`, in both directions:
//!
//! * every registered `storyboards.*`, `annotations.*` and `review.*` action must appear in the
//!   manifest; a registered action the manifest omits fails the sweep, naming the action;
//! * every manifest entry must name a registered action; a stale entry fails it too;
//! * each action carries **exactly one** disposition: a live `screen` (the absolute route it
//!   serves and the source file that exercises it), or a `planned` state that names the action
//!   and the unit that owns it.
//!
//! The manifest is checked data, not scraped prose, in the same way `studio-families.json` is:
//! adding an action or a screen updates the file in the same PR, and this sweep then proves no
//! registered action is left without a surface.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use conveyor_actions::registry::registry;
use serde_json::Value;

/// The three families the sweep covers, by action-name prefix.
const FAMILIES: [&str; 3] = ["storyboards", "annotations", "review"];

/// The committed surface manifest, relative to this crate (`crates/actions`) — the same
/// workspace-relative convention `registry.rs`'s `docs/design/data/actions.json` check uses.
const MANIFEST: &str = "../../apps/web/e2e/content-families.json";

/// The family an action name belongs to, if it is one the sweep covers.
fn family_of(name: &str) -> Option<&'static str> {
    for family in FAMILIES {
        if name
            .strip_prefix(family)
            .is_some_and(|rest| rest.starts_with('.'))
        {
            return Some(family);
        }
    }
    None
}

/// A unit token the register uses: a GitHub issue (`#N`), an unowned unit (`U#`) or `main`.
fn is_owner(token: &str) -> bool {
    if token == "main" {
        return true;
    }
    let digits = token
        .strip_prefix('#')
        .or_else(|| token.strip_prefix('U'))
        .unwrap_or("");
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

// @verify=M5A-ST-5.1
#[test]
fn every_storyboard_annotation_and_review_action_is_reachable() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(MANIFEST);
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let document: Value =
        serde_json::from_str(&raw).expect("content-families.json is a JSON document");
    let entries = document["actions"]
        .as_array()
        .expect("content-families.json has an `actions` array");

    // The registry's side: every action in the three families, compiled in this build.
    let registered: BTreeSet<String> = registry()
        .names()
        .into_iter()
        .filter(|name| family_of(name).is_some())
        .map(str::to_owned)
        .collect();

    // The manifest's side, with the disposition rule applied per entry.
    let mut manifest: BTreeMap<String, &Value> = BTreeMap::new();
    let mut problems: Vec<String> = Vec::new();

    for entry in entries {
        let action = entry["action"]
            .as_str()
            .map(str::trim)
            .filter(|action| !action.is_empty());
        let Some(action) = action else {
            problems.push("a manifest entry carries no action name".to_owned());
            continue;
        };
        if manifest.insert(action.to_owned(), entry).is_some() {
            problems.push(format!(
                "{action}: listed more than once in the surface manifest"
            ));
            continue;
        }
        let Some(family) = family_of(action) else {
            problems.push(format!(
                "{action}: is not one of the swept families ({})",
                FAMILIES.join(", ")
            ));
            continue;
        };
        let declared = entry["family"].as_str().unwrap_or("").trim();
        if declared != family {
            problems.push(format!(
                "{action}: declares family {declared:?}; the name belongs to {family:?}"
            ));
        }

        match (entry.get("screen"), entry.get("planned")) {
            (Some(screen), None) => {
                let route = screen["route"].as_str().unwrap_or("").trim();
                if !route.starts_with('/') {
                    problems.push(format!(
                        "{action}: screen route {route:?} is not an absolute route"
                    ));
                }
                let source = screen["source"].as_str().unwrap_or("").trim();
                if source.is_empty() {
                    problems.push(format!("{action}: the screen names no source file"));
                } else if !workspace.join(source).exists() {
                    problems.push(format!(
                        "{action}: the screen source {source:?} does not exist — a live surface must name the file that exercises it"
                    ));
                }
            }
            (None, Some(planned)) => {
                let owner = planned["owner"].as_str().unwrap_or("").trim();
                if !is_owner(owner) {
                    problems.push(format!(
                        "{action}: planned owner {owner:?} is not an issue (#N), a unit (U#) or main"
                    ));
                }
                let state = planned["state"].as_str().unwrap_or("").trim();
                if state.is_empty() {
                    problems.push(format!("{action}: the planned state is empty"));
                } else if !state.contains(action) {
                    problems.push(format!(
                        "{action}: the planned state must name the action it will exercise"
                    ));
                }
            }
            (None, None) => problems.push(format!(
                "{action}: neither a live screen nor a planned state — a registered action with no surface fails the sweep"
            )),
            (Some(_), Some(_)) => problems.push(format!(
                "{action}: carries both a screen and a planned state — exactly one disposition is required"
            )),
        }
    }

    for action in &registered {
        if !manifest.contains_key(action) {
            problems.push(format!(
                "{action}: registered but absent from the surface manifest — name a live screen or a planned state that names it"
            ));
        }
    }
    for action in manifest.keys() {
        if !registered.contains(action) {
            problems.push(format!(
                "{action}: in the surface manifest but not registered — remove the stale entry"
            ));
        }
    }

    for family in FAMILIES {
        let count = registered
            .iter()
            .filter(|name| family_of(name.as_str()) == Some(family))
            .count();
        assert!(
            count > 0,
            "the {family} family registers no action — the prefix filter has drifted from the registry"
        );
    }

    assert!(
        problems.is_empty(),
        "P5.1 (@verify=M5A-ST-5.1): every registered storyboard, annotation and review action \
         must be reachable through a live screen/form or a planned state naming it:\n{}",
        problems.join("\n")
    );
}
