#![forbid(unsafe_code)]
//! `analyse.ocr` — text and block extraction over a stored image or PDF document (#2484).
//!
//! **Engine-dispatched, provider-shaped.** The engine's `invoke_external` owns the destination
//! resolution (the tenant's canonical v2 `ocr` row, else a typed `unconfigured` 503, never a
//! deployment default host), the bearer (the run's `credential_alias`, then the tenant's sealed
//! `ocr.token`), the timeout, the breaker, the audit row and the usage ledger. A direct `reqwest` call here would bypass all of them and fails
//! `crates/api/tests/externals_declared.rs`.
//!
//! **The destination is the tenant's own provider.** No platform host is verified for `ocr`,
//! so a tenant registers its endpoint through `service_endpoint.set` and seals `ocr.token`.
//!
//! **The path is the Mistral document-OCR contract.** `POST {base}/v1/ocr` expects `{model,
//! document}` where `document` carries a data URI: `document_url` for a PDF and `image_url` for
//! an image. The engine reads the stored document under the caller's tenant, encodes its
//! verified bytes, and returns the provider's answer unchanged. The model is the registration's
//! top-level `model` (folded into settings by the engine); a registration without one is refused
//! before any call — there is no platform default.
//!
//! **The existing `media.ocr` executor kind is unchanged.** That internal action dispatches a
//! runner job for the legacy pipeline; this named action consumes the tenant's registered
//! `ocr` service on the declared external path.

use std::borrow::Cow;

use serde_json::{Value, json};

use crate::invoke::ActionError;
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Confirm, Effect, FieldError, HandlerRef, Schema,
    SchemaRef, Scope, Tenancy,
};

/// The service key: the tenant's `ocr` row and the sealed `ocr.token`.
pub const SERVICE: &str = "ocr";

/// The canonical sealed credential the tenant registers for `ocr`.
pub const TOKEN_SECRET: &str = "ocr.token";

/// The document media types the OCR contract accepts.
pub const ACCEPTED_MEDIA_TYPES: [&str; 5] = [
    "application/pdf",
    "image/png",
    "image/jpeg",
    "image/webp",
    "image/tiff",
];

/// Translate a stored image or PDF document into the provider's document-OCR request.
pub fn request_body(
    content_type: &str,
    bytes: &[u8],
    settings: Option<&Value>,
) -> Result<Value, ActionError> {
    if !ACCEPTED_MEDIA_TYPES.contains(&content_type) {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "document_id".to_owned(),
            code: "unsupported_content_type".to_owned(),
            detail: format!(
                "the OCR document is {content_type}; accepted types are [{}]",
                ACCEPTED_MEDIA_TYPES.join(", ")
            ),
        }]));
    }
    let model = crate::analysis::provider_model(SERVICE, settings)?;
    let data = crate::analysis::document_data_uri(content_type, bytes);
    let document = if content_type == "application/pdf" {
        json!({"type": "document_url", "document_url": data})
    } else {
        json!({"type": "image_url", "image_url": data})
    };
    Ok(json!({"model": model, "document": document}))
}

/// The OCR provider's document, passed through unchanged (text and blocks).
fn passthrough_output() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The OCR provider's answer document, passed through unchanged.",
        "additionalProperties": true
    })
}

/// The request: a stored image or PDF document to extract text from.
fn ocr_input() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "additionalProperties": false,
        "required": ["document_id"],
        "properties": {
            "document_id": {
                "type": "string",
                "format": "uuid",
                "description": "The stored image or PDF document to extract text from."
            }
        }
    })
}

/// `analyse.ocr` — a named OCR action over the tenant's `ocr` registration.
fn ocr() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("analyse.ocr"),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(ocr_input),
        output: SchemaRef::Compiled(passthrough_output),
        scopes: Cow::Borrowed(&[Scope::DocumentsRead, Scope::ModelWrite]),
        idempotent: false,
        timeout_ms: 1_200_000,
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
            path: Cow::Borrowed("/v1/ocr"),
            auth: Some(Cow::Borrowed(TOKEN_SECRET)),
            auth_optional: false,
            upload: None,
        },
    }
}

inventory::submit! { ActionRegistration::new(ocr) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ocr_is_an_external_spend_on_the_tenant_ocr() {
        let spec = ocr();
        assert_eq!(spec.name, "analyse.ocr");
        assert_eq!(spec.version, 1);
        assert_eq!(spec.kind, ActionKind::External);
        assert_eq!(spec.effect, Effect::Spend);
        assert_eq!(spec.tenancy, Tenancy::Tenant);
        assert_eq!(spec.timeout_ms, 1_200_000);
        match &spec.handler {
            HandlerRef::External {
                service,
                method,
                path,
                auth,
                auth_optional,
                upload,
            } => {
                assert_eq!(service.as_ref(), "ocr");
                assert_eq!(method.as_ref(), "POST");
                assert_eq!(path.as_ref(), "/v1/ocr");
                assert_eq!(auth.as_deref(), Some(TOKEN_SECRET));
                assert!(!auth_optional);
                assert!(upload.is_none());
            }
            _ => panic!("analyse.ocr must dispatch to the tenant's ocr service"),
        }
    }

    #[test]
    fn ocr_requires_a_document() {
        let input = ocr().input.json();
        assert_eq!(input["additionalProperties"], serde_json::json!(false));
        assert_eq!(input["required"], serde_json::json!(["document_id"]));
        assert!(
            crate::spec::validate_input(
                &input,
                &serde_json::json!({"document_id": "0192f5b0-0000-7000-8000-000000000000"})
            )
            .is_empty()
        );
        assert!(
            !crate::spec::validate_input(&input, &serde_json::json!({})).is_empty(),
            "a document is required"
        );
    }

    #[test]
    fn request_body_refuses_a_missing_or_malformed_model() {
        let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        for (settings, field) in [
            (serde_json::json!({}), "settings.model"),
            (serde_json::json!({"model": null}), "settings.model"),
            (serde_json::json!({"model": "   "}), "settings.model"),
            (serde_json::json!("not-an-object"), "settings"),
        ] {
            let error = request_body("image/png", &png, Some(&settings))
                .expect_err("a malformed settings value must refuse");
            assert_eq!(error.status, 422, "{}", error.detail);
            assert_eq!(error.errors.len(), 1, "{:?}", error.errors);
            assert_eq!(error.errors[0].field, field);
            assert_eq!(error.errors[0].code, "invalid_setting");
        }
        let missing = request_body("image/png", &png, None)
            .expect_err("a registration without settings must refuse");
        assert_eq!(missing.status, 422, "{}", missing.detail);
        assert_eq!(missing.errors.len(), 1, "{:?}", missing.errors);
        assert_eq!(missing.errors[0].field, "settings.model");
        assert_eq!(missing.errors[0].code, "invalid_setting");
    }
}
