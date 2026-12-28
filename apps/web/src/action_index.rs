//! The manifest's action-name index.
//!
//! `AppCtx::has_action` is called from every screen on every render (712 call sites at
//! `main@42b90472ee`); scanning `manifest.actions` linearly for each call was the O(n) cost
//! this index removes. Pure and host-compiled, so the lookup is unit-tested without a browser.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::collections::HashSet;

/// Build the action-name set from a manifest's action list.
pub fn action_index(names: impl IntoIterator<Item = String>) -> HashSet<String> {
    names.into_iter().collect()
}

/// Whether the index carries one action name.
pub fn has_action(index: &HashSet<String>, name: &str) -> bool {
    index.contains(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn web_state_action_index_matches_manifest_names() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/action_inputs.json");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let document: Value =
            serde_json::from_str(&text).expect("the action schema fixture is JSON");
        let names: Vec<String> = document["actions"]
            .as_object()
            .expect("actions map")
            .keys()
            .cloned()
            .collect();
        let index = action_index(names.clone());
        assert_eq!(index.len(), names.len());
        assert_eq!(index.len(), 1537);
        for name in &names {
            assert!(has_action(&index, name), "{name} is in the index");
        }
        assert!(!has_action(&index, "not.an_action"));
    }
}
