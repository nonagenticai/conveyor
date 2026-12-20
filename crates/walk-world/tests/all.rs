//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "ambiguity.rs"]
mod ambiguity;
#[path = "clock.rs"]
mod clock;
#[path = "command.rs"]
mod command;
#[path = "nine_floor.rs"]
mod nine_floor;
#[path = "projection.rs"]
mod projection;
#[path = "replay.rs"]
mod replay;
#[path = "scenarios.rs"]
mod scenarios;
#[path = "stairs.rs"]
mod stairs;
#[path = "wasm_boundary.rs"]
mod wasm_boundary;

#[path = "common/mod.rs"]
mod common;
