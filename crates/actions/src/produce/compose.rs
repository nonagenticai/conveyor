//! The one model transport behind the compose actions — `produce.script`, `produce.brief` and
//! `produce.storyboard` (and, later, `produce.redesign`).
//!
//! Each of those actions is a composition: the conveyor decides the structure locally (shot ids,
//! a brief's required fields, a storyboard's shot order) and the model writes only the prose. The
//! model leg is therefore one leg of many, which no `HandlerRef::External` passthrough can express
//! — so this file is a **transport**, exactly like `youtube.rs` and `ingest.rs`, and it is named in
//! `crates/api/tests/externals_declared.rs` because speaking HTTP from a handler bypasses the
//! engine's timeout, breaker, idempotency claim and audit row.
//!
//! ## What is shared, and what is not
//!
//! Shared: the canonical `llm_medium` registration row (destination, provider, api_format, model),
//! the credential (the tenant's sealed `llm_medium.token`, opened here and never logged), the
//! gateway format adapters and destination guard, the timeout, the error mapping and the
//! truncation check. There is no deployment environment fallback. Not shared: the request (each
//! action writes its own system/user prompt) and the answer's shape (each action parses its own
//! typed document). The transport returns the model's **content string**, not a generic document,
//! so no action inherits a schema it did not ask for.

use std::time::Duration;

use serde::de::DeserializeOwned;
use sqlx::PgConnection;

use conveyor_store as store;

use crate::invoke::{ActionError, HandlerCtx, bearer_from_secret};
use crate::service_endpoint::service as catalogue;
use crate::service_endpoint::{gateway, registry};

/// The canonical model tier the compose actions resolve through (the legacy `inference` alias).
pub(crate) const SERVICE: &str = catalogue::INFERENCE;
/// Low temperature: these calls produce structure, not creative variation.
const TEMPERATURE: f64 = 0.2;

/// One model question.
pub(crate) struct Ask<'a> {
    /// The action asking, for the timeout/truncation messages.
    pub action: &'static str,
    /// The system prompt: the role, the exact JSON shape, the rules.
    pub system: &'a str,
    /// The user turn. The compose actions send JSON here, so a test stub can read the ids or the
    /// topic out of it without guessing at prose.
    pub user: &'a str,
    /// The model or schema id to route to; the router applies its own policy when absent.
    pub model: Option<&'a str>,
    /// The caller's output-token cap, when it declared one (`studio.propose`'s
    /// `budget_tokens`). Absent leaves the router's own cap.
    pub max_tokens: Option<u32>,
    pub timeout_ms: u32,
}

/// Ask the canonical `llm_medium` model tier and return the model's content string.
///
/// The destination, api_format and model resolve from the tenant's canonical v2 row; there is no
/// deployment environment fallback. The tenant's sealed `llm_medium.token` is the bearer when
/// present. The call goes through the model gateway format adapter and destination guard; a
/// non-2xx is an upstream failure and a transport failure is 502.
/// The router request body for one question.
///
/// `model` is written **only when the caller named one**. The router's `ChatCompletionRequest`
/// types `model` as a `String` with a serde default, so a JSON `null` is a schema violation (422)
/// rather than a missing field; omitting the member is what lets the router apply its own policy,
/// which is what an absent `model` means here.
fn request_body(ask: &Ask<'_>) -> serde_json::Value {
    let mut body = serde_json::json!({
        "messages": [
            {"role": "system", "content": ask.system},
            {"role": "user", "content": ask.user}
        ],
        "temperature": TEMPERATURE,
        "response_format": {"type": "json_object"}
    });
    if let Some(model) = ask.model {
        body["model"] = serde_json::json!(model);
    }
    if let Some(max_tokens) = ask.max_tokens {
        body["max_tokens"] = serde_json::json!(max_tokens);
    }
    body
}

pub(crate) async fn ask(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    ask: Ask<'_>,
) -> Result<String, ActionError> {
    let unconfigured = || {
        ActionError::new(
            503,
            "unconfigured",
            format!("no tenant service registration exists for {SERVICE:?}"),
        )
    };
    let record = registry::read_row(&mut *conn, ctx.tenant, SERVICE)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ask.action, "read the tenant llm_medium registration");
            ActionError::internal()
        })?
        .ok_or_else(unconfigured)?;
    let destination_url = record
        .destination_url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(unconfigured)?
        .to_owned();
    let api_format = record
        .api_format
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            catalogue::lookup(SERVICE)
                .and_then(|found| found.default_format())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "inference_router".to_owned());
    let registration = gateway::ModelRegistration {
        service: SERVICE.to_owned(),
        destination_url,
        provider: record.provider.clone(),
        api_format,
        model: record.model.clone(),
        settings: record
            .settings
            .clone()
            .unwrap_or_else(|| serde_json::json!({})),
    };

    let secret = catalogue::credential_name(SERVICE);
    let bearer = match store::secret::open_named_tx(&mut *conn, ctx.tenant, &secret).await {
        Ok(bytes) => bearer_from_secret(bytes),
        Err(store::secret::SecretError::NotFound) => None,
        Err(error) => {
            tracing::warn!(%error, action = ask.action, "open the llm_medium credential");
            None
        }
    };

    let body = request_body(&ask);
    let timeout = Duration::from_millis(u64::from(ask.timeout_ms));
    // The gateway owns the format adapter, the destination policy and the response normalization;
    // the outer timer keeps the action's own deadline.
    let output = match tokio::time::timeout(
        timeout,
        gateway::complete(
            &registration,
            bearer.as_deref(),
            &body,
            Some(&gateway::ModelAttribution::for_handler(ctx)),
        ),
    )
    .await
    {
        Err(_) => return Err(ActionError::timeout(ask.action, ask.timeout_ms)),
        Ok(Err(error)) => return Err(error.into_action_error(SERVICE)),
        Ok(Ok(output)) => output,
    };
    content_from_document(ask.action, &output)
}

/// The model's content string from the router's OpenAI-shaped document.
///
/// A `length` finish is refused **before** the content is read: its visible tail can look like a
/// complete JSON document. 422, not 5xx — the workflow tick maps 5xx to `Deferred` and would
/// re-buy the same capped call.
fn content_from_document(
    action: &str,
    document: &serde_json::Value,
) -> Result<String, ActionError> {
    let choice = &document["choices"][0];
    if choice["finish_reason"].as_str() == Some("length") {
        return Err(ActionError::new(
            422,
            "inference-truncated",
            format!(
                "{action}: the router's answer was truncated at its token cap (finish_reason \
                 \"length\"); refusing the partial document"
            ),
        ));
    }
    choice["message"]["content"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| ActionError::upstream_failed(SERVICE, 502))
}

/// Parse an action's typed answer from the content string.
///
/// A model that returns malformed JSON is an upstream fault (502), not a caller error: the caller
/// sent a valid request, and a retry is the router's business.
pub(crate) fn parse<T: DeserializeOwned>(action: &str, content: &str) -> Result<T, ActionError> {
    serde_json::from_str::<T>(content).map_err(|error| {
        tracing::warn!(%error, action, "the model's content is not the asked-for JSON document");
        ActionError::upstream_failed(SERVICE, 502)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_truncated_answer_is_refused_before_it_is_parsed() {
        // The content is a complete-looking JSON document; only `finish_reason` says it was cut.
        let document = serde_json::json!({
            "choices": [{
                "finish_reason": "length",
                "message": {"content": "{\"frames\": []}"}
            }]
        });
        let error = content_from_document("produce.storyboard", &document).unwrap_err();
        assert_eq!(error.status, 422);
        assert_eq!(error.code, "inference-truncated");
    }

    #[test]
    fn a_complete_answer_returns_its_content() {
        let document = serde_json::json!({
            "choices": [{
                "finish_reason": "stop",
                "message": {"content": "{\"title\": \"a brief\"}"}
            }]
        });
        let content =
            content_from_document("produce.brief", &document).expect("content is present");
        assert_eq!(content, "{\"title\": \"a brief\"}");
    }

    #[test]
    fn an_envelope_without_content_is_an_upstream_fault() {
        let document = serde_json::json!({"choices": [{"finish_reason": "stop"}]});
        let error = content_from_document("produce.brief", &document).unwrap_err();
        assert_eq!(error.status, 502);
    }

    /// @verify=WDN.1 — an absent model is omitted, never written as `null` (the router's
    /// `ChatCompletionRequest.model` is a `String`, so null is a 422, measured live 2026-12-12).
    #[test]
    fn an_absent_model_sends_no_model_member() {
        let ask = Ask {
            action: "webdesign.redesign",
            system: "role",
            user: "brief",
            model: None,
            max_tokens: None,
            timeout_ms: 1_000,
        };
        let body = request_body(&ask);
        assert!(
            body.get("model").is_none(),
            "an absent model must not be sent at all, got: {body}"
        );
    }

    /// @verify=WDN.2 — a named model is forwarded unchanged.
    #[test]
    fn a_named_model_is_forwarded() {
        let ask = Ask {
            action: "webdesign.redesign",
            system: "role",
            user: "brief",
            model: Some("local-llm"),
            max_tokens: Some(512),
            timeout_ms: 1_000,
        };
        let body = request_body(&ask);
        assert_eq!(body["model"], serde_json::json!("local-llm"));
        assert_eq!(body["max_tokens"], serde_json::json!(512));
    }
}
