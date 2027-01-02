//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "build_memory.rs"]
mod build_memory;
#[path = "issue_registry.rs"]
mod issue_registry;
#[path = "outputs_agreement.rs"]
mod outputs_agreement;
#[path = "proofs_family.rs"]
mod proofs_family;

#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;
