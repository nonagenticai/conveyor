//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "decks_client.rs"]
mod decks_client;
#[path = "jobs_start.rs"]
mod jobs_start;
#[path = "record_picker.rs"]
mod record_picker;
#[path = "services_ui.rs"]
mod services_ui;

#[path = "surface_action_caps.rs"]
mod surface_action_caps;
#[path = "web_schema.rs"]
mod web_schema;
#[path = "wire_models.rs"]
mod wire_models;
