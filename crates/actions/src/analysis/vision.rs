#![forbid(unsafe_code)]
//! `analyse.vision` — a vision/language model answer over a stored image document (#2484).
//!
//! **Engine-dispatched, provider-shaped.** The engine's `invoke_external` owns the destination
//! resolution (the tenant's canonical v2 `vlm` row, else a typed `unconfigured` 503, never a
//! deployment default host), the bearer (the run's `credential_alias`, then the tenant's sealed
//! `vlm.token`), the timeout, the breaker, the audit row and the usage ledger. A direct `reqwest` call here would bypass all of them and fails
//! `crates/api/tests/externals_declared.rs`.
//!
//! **The destination is the tenant's own provider.** No platform host is verified for `vlm`,
//! so a tenant registers its endpoint through `service_endpoint.set` and seals `vlm.token`.
//!
//! **The path is the OpenAI-compatible chat route.** `POST {base}/v1/chat/completions` expects
//! `{model, messages}` with the image as an `image_url` data URI. The engine reads the stored
//! document under the caller's tenant, encodes its verified bytes, and sends the prompt and
//! image in one user turn; the provider's answer is returned unchanged. The model is the row's
//! top-level `model` (folded into settings by the engine); a registration without one is refused
//! before any call — there is no platform default.

use std::borrow::Cow;

use serde_json::{Value, json};

use crate::invoke::ActionError;
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Confirm, Effect, FieldError, HandlerRef, Schema,
    SchemaRef, Scope, Tenancy,
};

/// The service key: the tenant's `vlm` row and the sealed `vlm.token`.
pub const SERVICE: &str = "vlm";

/// The canonical sealed credential the tenant registers for `vlm`.
pub const TOKEN_SECRET: &str = "vlm.token";

/// The image media types the provider's chat contract accepts.
pub const ACCEPTED_MEDIA_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/webp", "image/gif"];

/// Translate a stored image document and prompt into the provider's chat-completions request.
pub fn request_body(
    prompt: &str,
    content_type: &str,
    bytes: &[u8],
    settings: Option<&Value>,
) -> Result<Value, ActionError> {
    if !ACCEPTED_MEDIA_TYPES.contains(&content_type) {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "document_id".to_owned(),
            code: "unsupported_content_type".to_owned(),
            detail: format!(
                "the vision document is {content_type}; accepted types are [{}]",
                ACCEPTED_MEDIA_TYPES.join(", ")
            ),
        }]));
    }
    let model = crate::analysis::provider_model(SERVICE, settings)?;
    let image = crate::analysis::document_data_uri(content_type, bytes);
    Ok(json!({
        "model": model,
        "messages": [{
            "role": "user",
            "content": [
                {"type": "text", "text": prompt},
                {"type": "image_url", "image_url": {"url": image}},
            ],
        }],
    }))
}

/// The vision provider's answer document, returned unchanged.
fn passthrough_output() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The vision provider's answer document, passed through unchanged.",
        "additionalProperties": true
    })
}

/// The request: a stored image document and the prompt to ask about it.
fn vision_input() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "additionalProperties": false,
        "required": ["document_id", "prompt"],
        "properties": {
            "document_id": {
                "type": "string",
                "format": "uuid",
                "description": "The stored image document the model should examine."
            },
            "prompt": {
                "type": "string",
                "description": "The question or instruction for the vision model."
            }
        }
    })
}

/// `analyse.vision` — a named vision action over the tenant's `vlm` registration.
fn vision() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("analyse.vision"),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(vision_input),
        output: SchemaRef::Compiled(passthrough_output),
        scopes: Cow::Borrowed(&[Scope::DocumentsRead, Scope::ModelWrite]),
        idempotent: false,
        timeout_ms: 600_000,
        effect: Effect::Spend,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: true,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(SERVICE),
            method: Cow::Borrowed("POST"),
            path: Cow::Borrowed("/v1/chat/completions"),
            auth: Some(Cow::Borrowed(TOKEN_SECRET)),
            auth_optional: false,
            upload: None,
        },
    }
}

inventory::submit! { ActionRegistration::new(vision) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vision_is_an_external_spend_on_the_tenant_vlm() {
        let spec = vision();
        assert_eq!(spec.name, "analyse.vision");
        assert_eq!(spec.version, 1);
        assert_eq!(spec.kind, ActionKind::External);
        assert_eq!(spec.effect, Effect::Spend);
        assert_eq!(spec.tenancy, Tenancy::Tenant);
        assert_eq!(spec.timeout_ms, 600_000);
        match &spec.handler {
            HandlerRef::External {
                service,
                method,
                path,
                auth,
                auth_optional,
                upload,
            } => {
                assert_eq!(service.as_ref(), "vlm");
                assert_eq!(method.as_ref(), "POST");
                assert_eq!(path.as_ref(), "/v1/chat/completions");
                assert_eq!(auth.as_deref(), Some(TOKEN_SECRET));
                assert!(!auth_optional);
                assert!(upload.is_none());
            }
            _ => panic!("analyse.vision must dispatch to the tenant's vlm service"),
        }
    }

    #[test]
    fn vision_requires_a_document_and_a_prompt() {
        let input = vision().input.json();
        assert_eq!(input["additionalProperties"], serde_json::json!(false));
        assert_eq!(
            input["required"],
            serde_json::json!(["document_id", "prompt"])
        );
        assert!(
            crate::spec::validate_input(
                &input,
                &serde_json::json!({"document_id": "0192f5b0-0000-7000-8000-000000000000", "prompt": "what is this?"})
            )
            .is_empty()
        );
        assert!(
            !crate::spec::validate_input(
                &input,
                &serde_json::json!({"document_id": "0192f5b0-0000-7000-8000-000000000000"})
            )
            .is_empty(),
            "a prompt is required"
        );
    }

    #[test]
    fn request_body_refuses_malformed_settings() {
        let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        for (settings, field) in [
            (serde_json::json!({}), "settings.model"),
            (serde_json::json!({"model": null}), "settings.model"),
            (serde_json::json!({"model": "   "}), "settings.model"),
            (serde_json::json!("not-an-object"), "settings"),
        ] {
            let error = request_body("hi", "image/png", &png, Some(&settings))
                .expect_err("a malformed settings value must refuse");
            assert_eq!(error.status, 422, "{}", error.detail);
            assert_eq!(error.errors.len(), 1, "{:?}", error.errors);
            assert_eq!(error.errors[0].field, field);
            assert_eq!(error.errors[0].code, "invalid_setting");
        }
        let missing = request_body("hi", "image/png", &png, None)
            .expect_err("a registration without settings must refuse");
        assert_eq!(missing.status, 422, "{}", missing.detail);
        assert_eq!(missing.errors.len(), 1, "{:?}", missing.errors);
        assert_eq!(missing.errors[0].field, "settings.model");
        assert_eq!(missing.errors[0].code, "invalid_setting");
    }
}
