//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "fixed_traversal.rs"]
mod fixed_traversal;
#[path = "floor_fixtures.rs"]
mod floor_fixtures;
#[path = "jobs_actions.rs"]
mod jobs_actions;
#[path = "look_assets.rs"]
mod look_assets;
#[path = "native_floor_decisions.rs"]
mod native_floor_decisions;
#[path = "native_sync_decisions.rs"]
mod native_sync_decisions;
#[path = "research_catalog.rs"]
mod research_catalog;
#[path = "studio_catalog.rs"]
mod studio_catalog;
#[path = "studio_pass.rs"]
mod studio_pass;
#[path = "test_surface_parity.rs"]
mod test_surface_parity;
#[path = "wave1_catalog.rs"]
mod wave1_catalog;
#[path = "wave2_catalog.rs"]
mod wave2_catalog;
#[path = "wave3_catalog.rs"]
mod wave3_catalog;
#[path = "wave4_catalog.rs"]
mod wave4_catalog;
#[path = "wave5_catalog.rs"]
mod wave5_catalog;
#[path = "wave6_catalog.rs"]
mod wave6_catalog;
#[path = "wave7_catalog.rs"]
mod wave7_catalog;
#[path = "wave8_catalog.rs"]
mod wave8_catalog;
