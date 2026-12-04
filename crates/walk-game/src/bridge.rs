//! The browser bridge: the read-only status surface the e2e world spec drives the game through.
//!
//! `state_json()` returns the latest frame's snapshot; `room_screen(id)` returns the room's
//! viewport position in logical pixels (`null` when the room is not on the active floor or is
//! behind the camera). Both are written by `world::state::publish`; nothing here reads input or
//! changes game state, so the spec observes the real app without a test-only backdoor into it.

use std::cell::RefCell;
use std::collections::HashMap;

use wasm_bindgen::prelude::*;

thread_local! {
    static STATE: RefCell<String> = const { RefCell::new(String::new()) };
    static SCREENS: RefCell<String> = const { RefCell::new(String::new()) };
    static COLLISION: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Stores the latest snapshot JSON (called by the publish system).
pub fn publish_state(json: String) {
    STATE.with(|state| *state.borrow_mut() = json);
}

/// Stores the latest room-to-viewport map JSON (called by the publish system).
pub fn publish_screens(json: String) {
    SCREENS.with(|screens| *screens.borrow_mut() = json);
}

/// Stores the active floor's collision boxes, `[[min_x, min_z, max_x, max_z], …]` (#1379).
pub fn publish_collision(json: String) {
    COLLISION.with(|collision| *collision.borrow_mut() = json);
}

/// The active floor's collision boxes, as JSON (`[]` before the first floor).
#[wasm_bindgen]
pub fn collision_json() -> String {
    COLLISION.with(|collision| {
        let value = collision.borrow();
        if value.is_empty() {
            "[]".to_string()
        } else {
            value.clone()
        }
    })
}

/// The latest snapshot, as JSON (`{}` before the app's first published frame).
#[wasm_bindgen]
pub fn state_json() -> String {
    STATE.with(|state| {
        let value = state.borrow();
        if value.is_empty() {
            "{}".to_string()
        } else {
            value.clone()
        }
    })
}

/// The viewport position of a room's desk in logical pixels, as JSON, or `null`.
#[wasm_bindgen]
pub fn room_screen(id: &str) -> String {
    let screens = SCREENS.with(|screens| screens.borrow().clone());
    let map: HashMap<String, [f32; 2]> = serde_json::from_str(&screens).unwrap_or_default();
    match map.get(id) {
        Some([x, y]) => format!("{{\"x\":{x},\"y\":{y}}}"),
        None => "null".to_string(),
    }
}
