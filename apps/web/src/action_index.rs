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
