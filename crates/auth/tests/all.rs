//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "job_token.rs"]
mod job_token;
#[path = "licence.rs"]
mod licence;
#[path = "oauth.rs"]
mod oauth;
#[path = "portal_admin.rs"]
mod portal_admin;
