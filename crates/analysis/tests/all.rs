//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "app.rs"]
mod app;
#[path = "brand.rs"]
mod brand;
#[path = "content.rs"]
mod content;
#[path = "design_tokens.rs"]
mod design_tokens;
#[path = "parity.rs"]
mod parity;
#[path = "providers.rs"]
mod providers;
#[path = "report.rs"]
mod report;
#[path = "report_artefacts.rs"]
mod report_artefacts;
#[path = "site.rs"]
mod site;
#[path = "video.rs"]
mod video;
