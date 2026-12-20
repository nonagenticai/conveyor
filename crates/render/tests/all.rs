//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "bpmn.rs"]
mod bpmn;
#[path = "golden.rs"]
mod golden;
#[path = "xmi_roundtrip.rs"]
mod xmi_roundtrip;

#[path = "fixtures/mod.rs"]
mod fixtures;
