#![forbid(unsafe_code)]
//! `media.generate_svg` — an image document to an editable SVG on the estate's own SVG host.
//!
//! **Declared, not implemented.** `invoke_external` owns the timeout, the breaker, the idempotency
//! claim, the audit row, the ledger row and — because this spec declares an [`Artefact`] — the
//! document the response carries. An HTTP client written here would bypass all of them.
//!
//! **The service.** The unlimited-svg host: a Rust front in front of the MLX engine that runs
//! Unlimited-SVG (a DeepSeek-VL2-family model emitting SVG tokens), binding loopback on a
//! Apple-Silicon host and published inside the cluster as `POST /api/svg`. The address is
//! configuration only — `CONVEYOR_EXTERNAL_UNLIMITED_SVG_URL`, no default: unset is a visible
//! `unconfigured` refusal, never a guessable host.
//!
//! **No credential.** The host mounts no licence gate and is reachable only from inside the
//! cluster; the `/unlimited-svg/` edge binding is the licence gate, and it is not on this path.
//!
//! **One render at a time.** The engine holds the whole quantised weight set under one lock, so a
//! second render queues behind the first. The budget below sits above a full 30k-token render
//! (~85 s measured) plus the queue, and matches the host's own ceiling.
//!
//! **The image arrives as a tenant document, and `documents.create` caps at 10 MiB** — below the
//! host's own 32 MiB intake. That 10 MiB is therefore this action's effective ceiling: a larger
//! image is refused at `documents.create` and never reaches a render, so a caller downscales first
//! rather than discovering it through a 413.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Artefact, ArtefactEncoding, Confirm, Effect,
    HandlerRef, Schema, SchemaRef, Scope, Tenancy, Upload,
};

/// The service key: `CONVEYOR_EXTERNAL_UNLIMITED_SVG_URL`. Underscores, not hyphens: the engine's
/// env lookup only uppercases the key.
pub const SERVICE: &str = "unlimited_svg";

/// The JSON member of the host's response that carries the SVG document.
const ARTEFACT_FIELD: &str = "svg";

/// `media.generate_svg`: one stored image document in, one stored SVG document out.
///
/// Nothing else is sent: the engine's own defaults (30000 tokens, temperature 0) are the contract,
/// because a compiled action has no query-binding surface to pass a knob through.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GenerateSvgIn {
    /// The image document to vectorise, by id.
    pub document: uuid::Uuid,
}

/// The request schema.
fn generate_svg_input() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "additionalProperties": false,
        "required": ["document"],
        "properties": {
            "document": {
                "type": "string",
                "format": "uuid",
                "description": "The image document to vectorise, by id."
            }
        }
    })
}

/// What a caller receives: the host's own body, plus the stored document.
fn generate_svg_output() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The SVG host's response, passed through, plus the stored document.",
        "additionalProperties": true,
        "properties": {
            "svg": {
                "type": "string",
                "description": "The SVG document text, also stored as a tenant document."
            },
            "bytes": {
                "type": "integer",
                "description": "The SVG's size in UTF-8 bytes."
            },
            "seconds": {
                "type": "number",
                "description": "What the engine measured for the render."
            },
            "document": {
                "type": ["object", "null"],
                "description": "The tenant document the SVG was stored as.",
                "additionalProperties": true
            }
        }
    })
}

/// `media.generate_svg`.
fn generate_svg() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("media.generate_svg"),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(generate_svg_input),
        output: SchemaRef::Compiled(generate_svg_output),
        // The media family's write scope, as every other producing action takes it.
        scopes: Cow::Borrowed(&[Scope::CapabilitiesWrite]),
        // The same image and the same key produce the same SVG; a replay returns the first render.
        idempotent: true,
        // A full render is ~85 s and the host serves one at a time for the whole estate. The
        // budget covers a render plus the queue ahead of it, and stays above the host's ceiling.
        timeout_ms: 1_200_000,
        // Generation costs the tenant money and deletes nothing.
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
            encoding: ArtefactEncoding::Utf8,
            content_type: "image/svg+xml",
            title: "Vector drawing",
        }),
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(SERVICE),
            method: Cow::Borrowed("POST"),
            path: Cow::Borrowed("/api/svg"),
            auth: None,
            auth_optional: false,
            upload: Some(Upload {
                input: "document",
                field: "file",
            }),
        },
    }
}

inventory::submit! { ActionRegistration::new(generate_svg) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::registry;

    #[test]
    fn the_input_is_one_document_id() {
        let parsed: GenerateSvgIn =
            serde_json::from_str(r#"{"document":"0192f5b0-0000-7000-8000-000000000000"}"#)
                .expect("the declared input parses");
        assert_eq!(
            parsed.document.to_string(),
            "0192f5b0-0000-7000-8000-000000000000"
        );
        assert!(
            serde_json::from_str::<GenerateSvgIn>(r#"{"document":"not-a-uuid"}"#).is_err(),
            "a non-uuid document is refused"
        );
    }

    #[test]
    fn the_action_is_registered_with_its_upload_handler() {
        let spec = registry()
            .iter()
            .find(|spec| spec.name == "media.generate_svg")
            .expect("media.generate_svg is registered");
        let HandlerRef::External {
            service,
            method,
            path,
            upload,
            ..
        } = &spec.handler
        else {
            panic!("the SVG action is external");
        };
        assert_eq!(service.as_ref(), "unlimited_svg");
        assert_eq!((method.as_ref(), path.as_ref()), ("POST", "/api/svg"));
        let upload = upload.expect("the image is uploaded as a part");
        assert_eq!((upload.input, upload.field), ("document", "file"));
    }

    #[test]
    fn the_render_is_metered_and_archived_as_svg_text() {
        let spec = registry()
            .iter()
            .find(|spec| spec.name == "media.generate_svg")
            .expect("registered");
        assert!(spec.captures_usage, "a render is a priced unit");
        assert_eq!(spec.effect, Effect::Spend);
        let artefact = spec.artefact.expect("the SVG is an artefact");
        assert_eq!(artefact.encoding, ArtefactEncoding::Utf8);
        assert_eq!(artefact.content_type, "image/svg+xml");
        assert_eq!(artefact.field, "svg");
    }
}
