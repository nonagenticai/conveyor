//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "html_contract.rs"]
mod html_contract;
#[path = "motion.rs"]
mod motion;
