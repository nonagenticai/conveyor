//! The destinations part (plan §7.1 `bevy/destinations`, F-UI5): every census route as a game
//! screen.
//!
//! The route set is the frozen census (`docs/evidence/walk-census.json`, 60 routes across eight
//! rooms). [`registry`] and [`screens`] are the native, tested halves — the census rows and the
//! screen catalog parsed from `data/screens.json`. The wasm-only half is [`state`] (the open
//! screen, its reads and writes), [`screen`] (the generic panel), [`plugin`] (the route↔screen
//! binding) and [`bridge`] (`window.__walkGame.destinations()`). The parity instrument
//! (`scripts/build-walk-coverage.py --check --game`) proves the registry and the catalog still
//! equal the census.

pub mod demo;
pub mod meetings;
pub mod registry;
pub mod screens;

#[cfg(target_arch = "wasm32")]
pub mod architecture;
#[cfg(target_arch = "wasm32")]
pub mod board;
#[cfg(target_arch = "wasm32")]
pub mod board_flow;
#[cfg(target_arch = "wasm32")]
pub mod bridge;
#[cfg(target_arch = "wasm32")]
pub mod council;
#[cfg(target_arch = "wasm32")]
pub mod handoff;
#[cfg(target_arch = "wasm32")]
pub mod improve;
#[cfg(target_arch = "wasm32")]
pub mod plugin;
#[cfg(target_arch = "wasm32")]
pub mod population;
#[cfg(target_arch = "wasm32")]
pub mod portfolio_tree;
#[cfg(target_arch = "wasm32")]
pub mod programme;
#[cfg(target_arch = "wasm32")]
pub mod project_wall;
#[cfg(target_arch = "wasm32")]
pub mod rack_chain;
#[cfg(target_arch = "wasm32")]
pub mod screen;
#[cfg(target_arch = "wasm32")]
pub mod search;
#[cfg(target_arch = "wasm32")]
pub mod staffing;
#[cfg(target_arch = "wasm32")]
pub mod state;
#[cfg(target_arch = "wasm32")]
pub mod work_package;
