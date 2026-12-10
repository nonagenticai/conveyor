//! The read-only destinations surface the e2e specs drive (`window.__walkGame.destinations()`).
//!
//! It publishes the open screen, its title and floor, every read's status (with the row count
//! or the verbatim error), the write's describe state and outcome, the console's selected
//! action and the number of writes. Nothing here reads input or changes state.

use wasm_bindgen::prelude::*;

use crate::destinations::state;

/// The latest snapshot, as JSON (`{}` when no screen is open).
#[wasm_bindgen]
pub fn destinations_json() -> String {
    serde_json::to_string(&state::snapshot()).unwrap_or_default()
}
