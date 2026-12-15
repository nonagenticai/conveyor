//! The Chromium image: page capture and recording, HTML→PDF/PNG, and the native Gherkin runner.
//!
//! These are the group's browser capabilities after the drop table: `html_render_service`,
//! `video_production_service`'s recording paths and `frontend_test_runner_service`. Each is a job
//! kind, not a route — the executor takes one `kind`, its `params`, and writes named outputs
//! (ADR 0007 §3–4). Chromium is driven over CDP; Playwright-runner-specific behaviour is refused
//! by name rather than imitated.
//!
//! `slide_service` is **not** here: ADR 0007 §7 moves deck authoring to `crates/deck`, which emits
//! OOXML and renders PDF/PNG through `crates/render`.

pub mod cdp;
pub mod gherkin;
pub mod inspect;
pub mod poll;
pub mod produce;
pub mod record;
pub mod render;
pub mod selector_probe;
pub mod steps;

use futures_util::future::BoxFuture;
use serde_json::Value;

use crate::common::{CapabilityError, Config};
use crate::contract::Capture;

/// The image name reported by `--list` and in logs.
pub const SERVICE: &str = "conveyor-media-browser";

/// The capability kinds this image implements. Must equal the union of [`CAPTURES`]' kinds and
/// [`NATIVE_KINDS`].
pub const KINDS: &[&str] = &[
    gherkin::KIND,
    inspect::KIND,
    produce::KIND,
    record::KIND,
    render::KIND,
    selector_probe::KIND,
];

/// The conveyor-native kinds this image implements.
///
/// A conveyor-native kind is not coverage of a captured service, so it is declared here and
/// checked separately, never added to a `capabilities.txt`.
pub const NATIVE_KINDS: &[&str] = &[inspect::KIND, selector_probe::KIND];

/// The captured contracts whose kinds this image owns.
pub const CAPTURES: &[Capture] = &[
    Capture {
        service: "html_render_service",
        lock_json: include_str!("../../contract/html_render_service/openapi.lock.json"),
        capabilities: include_str!("../../contract/html_render_service/capabilities.txt"),
    },
    Capture {
        service: "video_production_service",
        lock_json: include_str!("../../contract/video_production_service/openapi.lock.json"),
        capabilities: include_str!("../../contract/video_production_service/capabilities.txt"),
    },
    Capture {
        service: "frontend_test_runner_service",
        lock_json: include_str!("../../contract/frontend_test_runner_service/openapi.lock.json"),
        capabilities: include_str!("../../contract/frontend_test_runner_service/capabilities.txt"),
    },
];

/// Execute one capability.
pub fn dispatch(
    kind: String,
    params: Value,
    config: Config,
) -> BoxFuture<'static, Result<Value, CapabilityError>> {
    Box::pin(async move {
        match kind.as_str() {
            gherkin::KIND => gherkin::run(&params, &config).await,
            inspect::KIND => inspect::inspect(&params, &config).await,
            produce::KIND => produce::produce(&params, &config).await,
            record::KIND => record::record(&params, &config).await,
            render::KIND => render::render(&params, &config).await,
            selector_probe::KIND => selector_probe::probe(&params, &config).await,
            other => Err(CapabilityError::UnknownKind(other.to_string())),
        }
    })
}
