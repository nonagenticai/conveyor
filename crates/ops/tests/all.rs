//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "client.rs"]
mod client;
#[path = "client_live.rs"]
mod client_live;
