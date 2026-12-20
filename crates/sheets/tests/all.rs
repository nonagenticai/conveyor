//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "determinism.rs"]
mod determinism;
#[path = "limits.rs"]
mod limits;
#[path = "real_world_import.rs"]
mod real_world_import;
#[path = "roundtrip.rs"]
mod roundtrip;
