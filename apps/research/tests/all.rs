//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "capabilities.rs"]
mod capabilities;
#[path = "contract.rs"]
mod contract;
#[path = "discovery.rs"]
mod discovery;
#[path = "discovery_graph.rs"]
mod discovery_graph;
#[path = "media_byid.rs"]
mod media_byid;
#[path = "media_commons.rs"]
mod media_commons;
#[path = "media_contract.rs"]
mod media_contract;
#[path = "media_license.rs"]
mod media_license;
#[path = "media_openverse.rs"]
mod media_openverse;
#[path = "media_parity.rs"]
mod media_parity;
#[path = "media_youtube.rs"]
mod media_youtube;
#[path = "parity.rs"]
mod parity;
#[path = "search.rs"]
mod search;
#[path = "tenant.rs"]
mod tenant;

#[path = "common/mod.rs"]
mod common;
#[path = "keybind_gap_search.rs"]
mod keybind_gap_search;
