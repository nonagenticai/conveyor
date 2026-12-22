//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "job_spec.rs"]
mod job_spec;
#[path = "session.rs"]
mod session;
