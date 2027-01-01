//! The native model: plain data shared by the wasm app and the headless tests.

pub mod activity;
pub mod architecture_wall;
pub mod art;
pub mod board_flow;
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) mod boulevard;
pub mod building;
pub mod camera;
pub mod chain;
pub mod character_motion;
pub mod collision;
pub mod contract_art;
pub mod contract_board;
pub mod council;
pub mod handoff;
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) mod inbox;
pub mod journal;
mod journey;
pub mod layout;
pub mod lift;
pub mod locomotion;
pub mod messages;
pub mod mission;
pub mod navigation;
pub mod observations;
pub mod picking;
pub mod pilot;
pub mod population;
pub mod portfolio_tree;
pub mod prefs;
pub mod programme_dashboard;
pub mod project_wall;
pub mod rack_chain;
pub mod requests;
pub mod role;
pub mod round;
pub mod routine;
pub mod search;
pub mod seat_collab;
pub mod seat_queue;
pub mod seating;
pub mod simulation;
pub mod single_flight;
pub mod sky;
pub mod skycube;
#[cfg(any(test, target_arch = "wasm32"))]
pub mod soundscape;
pub mod staffing;
pub mod targeting;
pub mod tenant_floor;
pub mod traversal;
pub mod walls;
pub mod work_package;

/// The id of the canvas element the host page provides for the game.
pub const CANVAS_ID: &str = "walk-game-canvas";

/// The game's display title.
pub const TITLE: &str = "Gemba Walk";
