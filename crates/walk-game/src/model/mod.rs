//! The native model: plain data shared by the wasm app and the headless tests.

pub mod art;
pub mod building;
pub mod collision;
pub mod layout;
pub mod lift;
pub mod locomotion;
pub mod simulation;
pub mod sky;
pub mod skycube;
pub mod traversal;

/// The id of the canvas element the host page provides for the game.
pub const CANVAS_ID: &str = "walk-game-canvas";

/// The game's display title.
pub const TITLE: &str = "Gemba Walk";
