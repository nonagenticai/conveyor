//! `analyse.inspect` — a page inspection through the webscraper service (#1725 P8/S11).
//!
//! `analyse.site` reads the bytes the conveyor already stores; a blueprint's inspect phase starts
//! from a live URL instead. Rather than grow a second fetch stack inside this service, the action
//! is a passthrough: it dispatches `POST /api/scrape/url` on the `webscraper` service and returns
//! that service's document unchanged. The engine owns the timeout, the breaker and the audit row
//! (`crate::invoke`'s external path), so the declaration adds no HTTP client of its own.
//!
//! The input is the scraper's own request body — [`crate::integrations::research::scrape_input`],
//! the schema `webscraper.scrape_url` already declares — and the output is the same passthrough
//! document that operation declares. Reusing both means this action cannot drift from the service
//! it calls: an evolution of the scraper's request body reaches both declarations at once.

use std::borrow::Cow;

use crate::ActionRegistration;
use crate::integrations::research::scrape_input;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Confirm, Effect, HandlerRef, Schema, SchemaRef,
    Scope, Tenancy,
};

/// The integrations read scope — copied from `webscraper.scrape_url`, the operation this action
/// dispatches, so a caller that may scrape may inspect and nothing more.
const READ: &[Scope] = &[Scope::IntegrationsRead];

/// The service alias; its base URL is `CONVEYOR_EXTERNAL_WEBSCRAPER_URL`.
const SERVICE: &str = "webscraper";

/// The upstream document, passed through unchanged (the same output `webscraper.scrape_url`
/// declares).
fn passthrough_output() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The webscraper's document, passed through unchanged.",
        "additionalProperties": true
    })
}

/// `analyse.inspect` — fetch, render and capture one page for the blueprint's inspect phase.
fn inspect() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("analyse.inspect"),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(scrape_input),
        output: SchemaRef::Compiled(passthrough_output),
        scopes: Cow::Borrowed(READ),
        idempotent: true,
        timeout_ms: 120_000,
        effect: Effect::Read,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(SERVICE),
            method: Cow::Borrowed("POST"),
            path: Cow::Borrowed("/api/scrape/url"),
            auth: None,
            auth_optional: false,
            upload: None,
        },
    }
}
inventory::submit! { ActionRegistration::new(inspect) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspect_is_an_external_read() {
        let spec = inspect();
        assert!(matches!(spec.kind, ActionKind::External));
        assert!(matches!(spec.effect, Effect::Read));
        assert_eq!(spec.name, "analyse.inspect");
        assert_eq!(spec.version, 1);
        assert_eq!(spec.timeout_ms, 120_000);
    }

    #[test]
    fn inspect_dispatches_to_the_scraper_url_endpoint() {
        let spec = inspect();
        match &spec.handler {
            HandlerRef::External {
                service,
                method,
                path,
                auth,
                auth_optional,
                upload,
            } => {
                assert_eq!(service, "webscraper");
                assert_eq!(method, "POST");
                assert_eq!(path, "/api/scrape/url");
                assert!(auth.is_none());
                assert!(!auth_optional);
                assert!(upload.is_none());
            }
            _ => panic!("analyse.inspect must dispatch to the webscraper service"),
        }
    }

    #[test]
    fn the_input_is_the_scrapers_closed_request_body() {
        let input = inspect().input.json();
        assert_eq!(input["additionalProperties"], serde_json::json!(false));
        assert_eq!(input["required"], serde_json::json!(["url"]));
    }
}
