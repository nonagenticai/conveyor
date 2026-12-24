//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "contracts.rs"]
mod contracts;
#[path = "ir.rs"]
mod ir;
#[path = "rules.rs"]
mod rules;
