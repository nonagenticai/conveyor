#![forbid(unsafe_code)]
//! `analyse.*` — the workspace analysis library, exposed as invocable actions.
//!
//! The arithmetic and the checks live in `crates/analysis`, which is a pure library: it opens no
//! connection, mints no id and reads no clock. This module is the persistence adapter and nothing
//! more — it loads a document's verified bytes through the existing `documents` path, hands them
//! to the library with the page's URL, and returns the report.
//!
//! `analyse.site` is `effect = read` and `idempotent = true`: it writes no row and emits no event,
//! so a replay returns the same report and the engine's idempotency claim is not needed to make
//! that true. Its optional crawl inputs (`sitemap_crawl`, `sitemap`, `competitor_urls`) expand the
//! sitemap and named pages through the `webscraper` service inside the allow-list; with no new
//! input the action still reads only the stored document. `analyse.assess` can spend via its
//! optional `include_llm` model leg, so it declares `effect = spend` and the `model:write` scope.

pub mod actions;
pub mod app;
pub mod assess;
pub mod brand;
pub mod brand_extract;
pub mod content;
pub mod critique;
pub mod design_tokens;
pub mod environment;
pub mod frames;
pub mod icp;
pub mod inspect;
pub mod ocr;
pub mod report;
pub mod video;
pub mod vision;

use base64::Engine as _;

use crate::control::invalid;
use crate::invoke::ActionError;

/// Refuse the deferred external app-inspection variant with the DR-02 reason and name the
/// API-only path as the supported one. The API-only path is the only variant this build runs;
/// any other non-empty value asks for the dormant app-inspection service and must not be called
/// silently.
pub(crate) fn ensure_supported_variant(variant: Option<&str>) -> Result<(), ActionError> {
    let Some(variant) = variant.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(());
    };
    if matches!(
        variant,
        "api" | "api_only" | "api-only" | "app_review_api" | "app_review_api_only"
    ) {
        return Ok(());
    }
    Err(invalid(
        "inspection_variant",
        "app_inspection_deferred",
        format!(
            "the external app-inspection service is deferred by DR-02 (owner ruling 2026-11-15); \
             variant {variant:?} is not carried — the supported path is API-only capture through \
             analyse.app, analyse.inspect and analyse.assess"
        ),
    ))
}

/// Validate the optional competitor URLs an app brief carries and return the trimmed list.
///
/// An absent or empty list is the legitimate empty list; a blank or malformed entry is a typed
/// validation refusal naming the field.
pub(crate) fn validate_competitor_urls(urls: &[String]) -> Result<Vec<String>, ActionError> {
    let mut validated = Vec::with_capacity(urls.len());
    for candidate in urls {
        let candidate = candidate.trim();
        let parsed = url::Url::parse(candidate).ok();
        let valid = parsed.as_ref().is_some_and(|url| {
            matches!(url.scheme(), "http" | "https") && url.host_str().is_some()
        });
        if !valid {
            return Err(invalid(
                "competitor_urls",
                "not_a_url",
                format!("competitor URL {candidate:?} is not an http(s) URL"),
            ));
        }
        validated.push(candidate.to_owned());
    }
    Ok(validated)
}

/// The provider model a registered external analysis service uses.
///
/// The registration's `settings.model` (the catalogue's required top-level `model`, folded into
/// settings by the engine) is required. There is no platform default: a missing or malformed
/// model is a typed refusal by name before a call is spent, matching the image-generation
/// registration's contract.
pub(crate) fn provider_model(
    service: &str,
    settings: Option<&serde_json::Value>,
) -> Result<String, ActionError> {
    let Some(settings) = settings else {
        return Err(invalid(
            "settings.model",
            "invalid_setting",
            format!(
                "the {service} registration has no model; the catalogue requires settings.model"
            ),
        ));
    };
    let Some(object) = settings.as_object() else {
        return Err(invalid(
            "settings",
            "invalid_setting",
            format!("the {service} registration's settings must be an object"),
        ));
    };
    let raw = object.get("model").ok_or_else(|| {
        invalid(
            "settings.model",
            "invalid_setting",
            format!("the {service} registration's model is required"),
        )
    })?;
    raw.as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| {
            invalid(
                "settings.model",
                "invalid_setting",
                format!("the {service} registration's model must be a non-empty string"),
            )
        })
}

/// One stored document encoded as the base64 `data:` URI the provider contracts accept.
pub(crate) fn document_data_uri(content_type: &str, bytes: &[u8]) -> String {
    format!(
        "data:{content_type};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

/// Record a review lens on every finding in a report (and as the report's intent when no intent
/// was set), preserving any existing evidence.
pub(crate) fn apply_review_lens(report: &mut conveyor_analysis::model::Report, lens: Option<&str>) {
    let Some(lens) = lens.map(str::trim).filter(|value| !value.is_empty()) else {
        return;
    };
    if report.intent.is_none() {
        report.intent = Some(lens.to_owned());
    }
    for finding in &mut report.findings {
        finding.record_review_lens(lens);
    }
}
