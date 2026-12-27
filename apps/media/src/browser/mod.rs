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
pub mod mermaid;
pub mod poll;
pub mod produce;
pub mod qa_page;
pub mod record;
pub mod render;
pub mod selector_probe;
pub mod steps;

use std::time::Duration;

use futures_util::future::BoxFuture;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::common::{CapabilityError, Config};
use crate::contract::Capture;

/// The image name reported by `--list` and in logs.
pub const SERVICE: &str = "conveyor-media-browser";

/// The capability kinds this image implements. Must equal the union of [`CAPTURES`]' kinds and
/// [`NATIVE_KINDS`].
pub const KINDS: &[&str] = &[
    gherkin::KIND,
    inspect::KIND,
    mermaid::KIND,
    produce::KIND,
    qa_page::KIND,
    record::KIND,
    render::KIND,
    selector_probe::KIND,
];

/// The conveyor-native kinds this image implements.
///
/// A conveyor-native kind is not coverage of a captured service, so it is declared here and
/// checked separately, never added to a `capabilities.txt`.
pub const NATIVE_KINDS: &[&str] = &[
    inspect::KIND,
    mermaid::KIND,
    qa_page::KIND,
    selector_probe::KIND,
];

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

/// The macOS keychain switches every Chrome launch must carry so authenticated recordings persist
/// session cookies across browser processes over SSH without an ad-hoc `CHROME_BIN` wrapper.
///
/// Empty on every non-macOS target, where Chrome's keychain flags do not apply.
pub fn chrome_keychain_args() -> Vec<String> {
    if cfg!(target_os = "macos") {
        vec![
            "--use-mock-keychain".to_string(),
            "--password-store=basic".to_string(),
        ]
    } else {
        Vec::new()
    }
}

/// Extend `args` with [`chrome_keychain_args`]. Call before the positional page URL.
pub fn append_chrome_keychain_args(args: &mut Vec<String>) {
    args.extend(chrome_keychain_args());
}

/// The captured encode quality presets: the same names on the animation and recording routes.
/// Only the preset's CRF is applied; output dimensions stay the request's own.
pub(crate) fn preset_crf(name: &str) -> Option<u32> {
    match name {
        "preview" => Some(30),
        "standard" => Some(23),
        "high_quality" => Some(18),
        "2k" => Some(20),
        "4k" => Some(16),
        _ => None,
    }
}

pub(crate) fn quality_preset(
    value: &Value,
    field: &str,
) -> Result<Option<(String, u32)>, CapabilityError> {
    match value {
        Value::Null => Ok(None),
        Value::String(name) => preset_crf(name)
            .map(|crf| Some((name.clone(), crf)))
            .ok_or_else(|| {
                CapabilityError::Invalid(format!(
                    "{field}: {name:?} is not one of preview, standard, high_quality, 2k, 4k"
                ))
            }),
        _ => Err(CapabilityError::Invalid(format!(
            "{field} must be a string"
        ))),
    }
}

/// Read the optional `webhook_url` / `webhook_secret` pair from a request.
pub(crate) fn webhook_params(
    map: &Map<String, Value>,
) -> Result<Option<(String, Option<String>)>, CapabilityError> {
    let url = match map.get("webhook_url").filter(|value| !value.is_null()) {
        None => return Ok(None),
        Some(value) => value
            .as_str()
            .filter(|url| !url.is_empty())
            .ok_or_else(|| {
                CapabilityError::Invalid("webhook_url must be a non-empty string".to_string())
            })?
            .to_string(),
    };
    let parsed = url::Url::parse(&url)
        .map_err(|error| CapabilityError::Invalid(format!("webhook_url is not a URL: {error}")))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(CapabilityError::Invalid(
            "webhook_url must start with http:// or https://".to_string(),
        ));
    }
    let secret = match map.get("webhook_secret").filter(|value| !value.is_null()) {
        None => None,
        Some(value) => Some(
            value
                .as_str()
                .ok_or_else(|| {
                    CapabilityError::Invalid("webhook_secret must be a string".to_string())
                })?
                .to_string(),
        ),
    };
    Ok(Some((url, secret)))
}

/// POST the completed result document to the request's webhook.
pub(crate) async fn fire_webhook(
    url: &str,
    secret: Option<&str>,
    payload: &Value,
) -> Result<(), CapabilityError> {
    let body = payload.to_string();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|error| CapabilityError::Failed(format!("webhook client: {error}")))?;
    let mut request = client
        .post(url)
        .header("content-type", "application/json")
        .body(body.clone());
    if let Some(secret) = secret {
        let mut hasher = Sha256::new();
        hasher.update(secret.as_bytes());
        hasher.update(body.as_bytes());
        let digest = hasher.finalize();
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        request = request.header("x-conveyor-signature", format!("sha256={hex}"));
    }
    let response = request
        .send()
        .await
        .map_err(|error| CapabilityError::Failed(format!("webhook {url:?} failed: {error}")))?;
    if !response.status().is_success() {
        return Err(CapabilityError::Failed(format!(
            "webhook {url:?} returned HTTP {}",
            response.status()
        )));
    }
    Ok(())
}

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
            mermaid::KIND => mermaid::render(&params, &config).await,
            produce::KIND => produce::produce(&params, &config).await,
            qa_page::KIND => qa_page::qa_page(&params, &config).await,
            record::KIND => record::record(&params, &config).await,
            render::KIND => render::render(&params, &config).await,
            selector_probe::KIND => selector_probe::probe(&params, &config).await,
            other => Err(CapabilityError::UnknownKind(other.to_string())),
        }
    })
}
