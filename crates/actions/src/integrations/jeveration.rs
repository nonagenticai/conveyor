#![forbid(unsafe_code)]
//! `media.jeveration_text_to_image` — text-to-image on the Jeveration model host.
//!
//! **Declared, not implemented.** The engine's `invoke_external` owns the timeout, the
//! process-local breaker, the idempotency claim, the audit row, the `inference_call` ledger row
//! and — because this spec declares an [`Artefact`] — the document the response carries. An HTTP
//! client written here would bypass all of them and fails `crates/api/tests/externals_declared.rs`.
//!
//! **The service.** Jeveration is a CUDA model runtime behind a bearer-token bridge; the tenant
//! registers its destination through `service_endpoint.set`. **DB-BYO only**, like `image_gen`:
//! there is no deployment environment fallback and no platform URL hint — no tenant row is the
//! typed `unconfigured` refusal. No address belongs in this file.
//!
//! **The credential.** Every `/v1/*` route requires `Authorization: Bearer <token>`. The tenant
//! seals its bearer under [`TOKEN_SECRET`] (`jeveration.token`), which this action declares
//! required, so a missing token refuses before any call. The bearer is never an input value.
//!
//! **The contract.** `POST /v1/text-to-image` takes `{"prompt": "...", "seed": <int>?}` with the
//! prompt capped at 4000 characters, and answers JSON carrying `image_b64` (a 512x512 PNG,
//! base64), `width`, `height`, `seed`, `elapsed_ms` and `cuda`. The response is passed through
//! unchanged and the PNG is stored as a tenant document. `/v1/image-to-image` (JSON base64 input,
//! while the engine's upload path is multipart-only) and `/v1/dense` (three outputs, 300 s
//! cooldown) are out of scope.
//!
//! **Timeout and throttling.** Warm text-to-image takes ~0.15–1.3 s; the bridge and gateway
//! ceiling is 180 s, so 120 s sits inside that ceiling while covering a cold load. The host is
//! single-flight with a 5 s cooldown and answers `429` with `Retry-After`. The engine maps
//! `408 | 425 | 429` to the retryable typed refusal `503 action-upstream-throttled`, makes one
//! request, and carries a valid upstream `Retry-After` as a bounded `retry_after_secs` and a
//! `Retry-After` response header; it never retries inside the engine, so the caller (or the run
//! executor's retry policy) honours the cooldown. This action changes no engine behaviour for
//! any other action.
//!
//! **Billing.** The ledger records one image unit on the `jeveration` surface. Migration 0269
//! prices that surface at $0.04 per image (owner decision 2026-12-22), so the report derives
//! the cost at read time; a call whose unit cannot be measured stays unpriced, never $0.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Artefact, ArtefactEncoding, Confirm, Effect,
    HandlerRef, Schema, SchemaRef, Scope, Tenancy,
};

/// The service key and the registry row key.
pub const SERVICE: &str = "jeveration";

/// The per-tenant sealed credential the host's bridge requires (`jeveration.token`).
pub const TOKEN_SECRET: &str = "jeveration.token";

/// The host's prompt cap, in characters; the schema refuses a longer prompt before any call.
pub const PROMPT_MAX_CHARS: u64 = 4000;

/// The JSON member of the host's response that carries the rendered PNG, base64.
const ARTEFACT_FIELD: &str = "image_b64";

/// The request: a prompt and an optional seed.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JeverationTextToImageIn {
    /// What to draw (1..=4000 characters).
    pub prompt: String,
    /// A fixed seed makes a render reproducible; absent means the host picks one and echoes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

/// The request schema.
///
/// Written by hand so the prompt bounds and the non-negative seed are enforced by
/// `validate_input` before any request leaves the process. The engine passes the input through
/// verbatim, so the schema is the request body's contract.
fn text_to_image_input() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "additionalProperties": false,
        "required": ["prompt"],
        "properties": {
            "prompt": {
                "type": "string",
                "minLength": 1,
                "maxLength": PROMPT_MAX_CHARS,
                "description": "What to draw. The host caps it at 4000 characters."
            },
            "seed": {
                "type": "integer",
                "minimum": 0,
                "description": "A fixed seed makes a render reproducible; absent means the host picks one and echoes it."
            }
        }
    })
}

/// What the caller receives: the host's document, plus the stored document.
///
/// The host's response is passed through unchanged (`width`, `height`, `seed`, `elapsed_ms`, …);
/// `document` is added by the engine because the PNG was stored as a tenant document, so a caller
/// never has to hold the base64 to refer to the image afterwards.
fn text_to_image_output() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The Jeveration host's document, passed through, plus the stored document.",
        "additionalProperties": true,
        "properties": {
            "image_b64": {
                "type": "string",
                "description": "The rendered 512x512 PNG, base64, also stored as a tenant document."
            },
            "width": {
                "type": "integer",
                "description": "The image width in pixels (512)."
            },
            "height": {
                "type": "integer",
                "description": "The image height in pixels (512)."
            },
            "seed": {
                "type": "integer",
                "description": "The seed the host used."
            },
            "elapsed_ms": {
                "type": "number",
                "description": "What the host measured for the render."
            },
            "document": {
                "type": ["object", "null"],
                "description": "The tenant document the rendered PNG was stored as.",
                "additionalProperties": true
            }
        }
    })
}

/// `media.jeveration_text_to_image`.
fn jeveration_text_to_image() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("media.jeveration_text_to_image"),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(text_to_image_input),
        output: SchemaRef::Compiled(text_to_image_output),
        // The media family's write scope, as every other producing action takes it.
        scopes: Cow::Borrowed(&[Scope::CapabilitiesWrite]),
        // The same prompt and seed return the same render; a replay returns the first render.
        idempotent: true,
        // The bridge/gateway ceiling is 180 s; warm text-to-image is ~0.15–1.3 s and a cold load
        // can take up to ~120 s, so this budget covers a render inside the host's own ceiling.
        timeout_ms: 120_000,
        // Generation spends the tenant's money and deletes nothing (§11.4).
        effect: Effect::Spend,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: true,
        artefact: Some(Artefact {
            field: ARTEFACT_FIELD,
            encoding: ArtefactEncoding::Base64,
            content_type: "image/png",
            title: "Generated image",
        }),
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(SERVICE),
            method: Cow::Borrowed("POST"),
            path: Cow::Borrowed("/v1/text-to-image"),
            auth: Some(Cow::Borrowed(TOKEN_SECRET)),
            auth_optional: false,
            upload: None,
        },
    }
}

inventory::submit! { ActionRegistration::new(jeveration_text_to_image) }

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> ActionSpec {
        jeveration_text_to_image()
    }

    #[test]
    fn the_spec_is_a_declared_external_spend_that_stores_its_artefact() {
        let spec = spec();
        assert_eq!(spec.name, "media.jeveration_text_to_image");
        assert_eq!(spec.kind, ActionKind::External);
        assert_eq!(spec.effect, Effect::Spend);
        assert_eq!(spec.scope_names(), vec!["capabilities:write"]);
        assert!(spec.idempotent);
        assert!(spec.captures_usage);
        assert_eq!(spec.timeout_ms, 120_000);
        let artefact = spec
            .artefact
            .expect("the image is stored, not returned only");
        assert_eq!(artefact.field, "image_b64");
        assert_eq!(artefact.encoding, ArtefactEncoding::Base64);
        assert_eq!(artefact.content_type, "image/png");
        match spec.handler {
            HandlerRef::External {
                service,
                method,
                path,
                auth,
                auth_optional,
                upload,
            } => {
                assert_eq!(service, "jeveration");
                assert_eq!(method, "POST");
                assert_eq!(path, "/v1/text-to-image");
                assert_eq!(
                    auth.as_deref(),
                    Some("jeveration.token"),
                    "the host's bridge requires the tenant's sealed token"
                );
                assert!(
                    !auth_optional,
                    "a missing token must refuse, never send anonymously"
                );
                assert!(
                    upload.is_none(),
                    "the request is JSON, not a multipart upload"
                );
            }
            other => panic!("expected an external handler, got {other:?}"),
        }
    }

    #[test]
    fn the_prompt_bounds_are_refused_by_the_schema() {
        let schema = spec().input_schema();
        let empty = crate::spec::validate_input(&schema, &serde_json::json!({"prompt": ""}));
        assert!(!empty.is_empty(), "an empty prompt must be refused");
        let too_long = crate::spec::validate_input(
            &schema,
            &serde_json::json!({"prompt": "a".repeat(PROMPT_MAX_CHARS as usize + 1)}),
        );
        assert!(
            !too_long.is_empty(),
            "a prompt past {PROMPT_MAX_CHARS} characters must be refused"
        );
        let at_cap = crate::spec::validate_input(
            &schema,
            &serde_json::json!({"prompt": "a".repeat(PROMPT_MAX_CHARS as usize)}),
        );
        assert!(at_cap.is_empty(), "the cap itself is accepted: {at_cap:?}");
    }

    #[test]
    fn a_negative_seed_and_an_unknown_field_are_refused() {
        let schema = spec().input_schema();
        let negative = crate::spec::validate_input(
            &schema,
            &serde_json::json!({"prompt": "a fox", "seed": -1}),
        );
        assert!(!negative.is_empty(), "a negative seed must be refused");
        let unknown = crate::spec::validate_input(
            &schema,
            &serde_json::json!({"prompt": "a fox", "size": "512x512"}),
        );
        assert!(!unknown.is_empty(), "an unknown field must be refused");
        let accepted = crate::spec::validate_input(
            &schema,
            &serde_json::json!({"prompt": "a fox", "seed": 42}),
        );
        assert!(
            accepted.is_empty(),
            "a prompt with an integer seed is accepted: {accepted:?}"
        );
    }

    #[test]
    fn the_input_struct_omits_an_absent_seed() {
        let parsed: JeverationTextToImageIn =
            serde_json::from_str(r#"{"prompt":"a fox"}"#).expect("the declared input parses");
        assert_eq!(parsed.prompt, "a fox");
        assert_eq!(parsed.seed, None);
        let body = serde_json::to_value(&parsed).expect("serializes");
        assert_eq!(body, serde_json::json!({"prompt": "a fox"}));
        let with_seed: JeverationTextToImageIn =
            serde_json::from_str(r#"{"prompt":"a fox","seed":42}"#).expect("parses with a seed");
        assert_eq!(with_seed.seed, Some(42));
        assert!(
            serde_json::from_str::<JeverationTextToImageIn>(r#"{"prompt":"a fox","steps":12}"#)
                .is_err(),
            "an unknown field is refused by the typed input too"
        );
    }
}
