#![forbid(unsafe_code)]
//! The model gateway: format adapters over the tenant service registry (conveyor#3209 P1).
//!
//! One registration (service key, destination, provider, format, model, token) is turned into
//! the provider's request document by [`prepare`], and the provider's answer is normalized back
//! into the engine's shape by [`finalize`] — including an OpenAI-shaped `usage` block the
//! inference ledger captures, and for `decision_model` chat formats a strict-JSON verdict wrapped
//! in the `answers` document the judge and ladder parsers read.
//!
//! The adapters are pure: a parse failure is [`GatewayError::InvalidResponse`], which the engine
//! maps to an upstream outage. It is never turned into a reject verdict. The transport that
//! sends a prepared request lives in `probe.rs` (the single declared transport module) and
//! applies the destination policy and connect pinning.

use conveyor_domain::TenantId;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx, tenant_level_project_id};
use crate::service_endpoint::service::{self, FormatDefinition};
use crate::spec::FieldError;

/// Join a provider base URL with a format path without repeating a version/API prefix the
/// tenant already included (`https://provider/v1` + `/v1/chat/completions` -> one `/v1`),
/// preserving any query string on the base and/or the path (the same semantics as care-bus's
/// `services::join_url`).
///
/// An unparseable base or a `#fragment` on either side falls back to the historical textual join
/// so the caller still hands the string to the destination policy (which refuses it) rather than
/// panicking.
pub fn join_endpoint(base: &str, path: &str) -> String {
    join_endpoint_url(base, path).unwrap_or_else(|| legacy_join_endpoint(base, path))
}

fn join_endpoint_url(base: &str, path_and_query: &str) -> Option<String> {
    let mut url = url::Url::parse(base.trim()).ok()?;
    if url.fragment().is_some() || path_and_query.contains('#') {
        return None;
    }
    let (raw_path, incoming_query) = path_and_query
        .split_once('?')
        .map_or((path_and_query, None), |(path, query)| (path, Some(query)));
    let base_query = url
        .query()
        .filter(|query| !query.is_empty())
        .map(str::to_owned);
    let base_path = url.path().trim_end_matches('/').to_owned();
    let normalized = if raw_path.starts_with('/') {
        raw_path.to_owned()
    } else {
        format!("/{raw_path}")
    };
    let first = normalized
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or("");
    let path = if !first.is_empty() && base_path.ends_with(&format!("/{first}")) {
        let prefix = format!("/{first}");
        format!(
            "{base_path}{}",
            normalized.strip_prefix(&prefix).unwrap_or("")
        )
    } else {
        format!("{base_path}{normalized}")
    };
    let query = match (
        base_query,
        incoming_query
            .filter(|query| !query.is_empty())
            .map(str::to_owned),
    ) {
        (Some(base), Some(incoming)) => Some(format!("{base}&{incoming}")),
        (Some(base), None) => Some(base),
        (None, Some(incoming)) => Some(incoming),
        (None, None) => None,
    };
    url.set_path(&path);
    url.set_query(query.as_deref());
    url.set_fragment(None);
    Some(url.to_string())
}

fn legacy_join_endpoint(base: &str, path: &str) -> String {
    let base = base.trim_end_matches('/');
    let normalized = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };
    let first = normalized
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or("");
    if !first.is_empty() && base.ends_with(&format!("/{first}")) {
        let prefix = format!("/{first}");
        format!("{base}{}", normalized.strip_prefix(&prefix).unwrap_or(""))
    } else {
        format!("{base}{normalized}")
    }
}

/// How the provider expects its credential.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthHeader {
    /// `Authorization: Bearer <token>`.
    Bearer,
    /// `x-api-key: <token>` (Anthropic Messages).
    XApiKey,
    /// `x-goog-api-key: <token>` (Google Generative Language).
    XGoogApiKey,
}

impl AuthHeader {
    /// The header style of a catalogue format.
    pub fn for_format(format: &str) -> Self {
        match service::format_definition(format).map(|definition| definition.auth_header) {
            Some("x-api-key") => AuthHeader::XApiKey,
            Some("x-goog-api-key") => AuthHeader::XGoogApiKey,
            _ => AuthHeader::Bearer,
        }
    }
}

/// One tenant service registration, without its credential.
#[derive(Clone, Debug)]
pub struct ModelRegistration {
    /// The canonical service key (`llm_small`, `llm_medium`, `llm_large`, `decision_model`).
    pub service: String,
    /// The registered base destination URL.
    pub destination_url: String,
    /// The registered provider label, when any.
    pub provider: Option<String>,
    /// The registered API format.
    pub api_format: String,
    /// The registered model.
    pub model: Option<String>,
    /// The closed provider settings object.
    pub settings: Value,
}

/// The caller identity a direct model-gateway call carries on the wire.
///
/// The engine's external path (`invoke.rs`) stamps `X-Tenant-Id` on every tenant call and, for a
/// billable (`captures_usage`) model call, also `X-Actor-Id` and the tenant-level `X-Project-Id`
/// (billing's owner ruling for a project-less app). A direct transport that bypasses the engine
/// (`produce::compose::ask`, `integrations::convert::convert`) builds one of these so the same
/// attribution reaches inference-router instead of booking the cost event with no project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelAttribution {
    /// The caller's tenant.
    pub tenant: TenantId,
    /// The acting principal, when the transport knows one; `None` omits `X-Actor-Id`.
    pub actor: Option<Uuid>,
}

impl ModelAttribution {
    /// The attribution of a handler call: the caller's tenant and actor, with the tenant-level
    /// project id derived from the tenant.
    pub fn for_handler(ctx: &HandlerCtx) -> Self {
        Self {
            tenant: ctx.tenant,
            actor: Some(ctx.actor_id),
        }
    }

    /// Attribution for a call with a known tenant and no acting principal in hand.
    pub fn for_tenant(tenant: TenantId) -> Self {
        Self {
            tenant,
            actor: None,
        }
    }

    /// The tenant-level project id sent as `X-Project-Id`.
    pub fn project_id(&self) -> Uuid {
        tenant_level_project_id(self.tenant)
    }
}

/// What the provider answer means to the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResponsePlan {
    /// A systemone document passes through unchanged.
    Passthrough,
    /// An OpenAI-compatible chat completion response.
    Chat {
        /// The wire format the provider used.
        format: String,
        /// The requested model.
        requested_model: Option<String>,
    },
    /// A decision answer assembled from a strict-JSON chat verdict.
    Decision {
        /// The wire format the provider used.
        format: String,
        /// The question key (`accept` or `decision`).
        question_key: String,
        /// `score` or `choice`.
        question_type: String,
        /// The authored option keys for a choice question.
        criteria_keys: Vec<String>,
    },
}

/// One provider request, ready for the transport half.
#[derive(Clone, Debug)]
pub struct PreparedRequest {
    /// HTTP method (`POST`).
    pub method: &'static str,
    /// Path appended to the registered destination URL after trimming a trailing `/`.
    pub path: String,
    /// JSON request body.
    pub body: Value,
    /// Credential header style.
    pub auth: AuthHeader,
    /// Extra format headers (e.g. `anthropic-version`).
    pub headers: Vec<(&'static str, &'static str)>,
    /// The model identity to record on the ledger.
    pub requested_model: Option<String>,
    /// Whether the provider can answer this request as a folded SSE stream.
    pub stream: bool,
    /// How to read the provider's answer.
    pub plan: ResponsePlan,
}

/// Why a model gateway call could not be prepared or read.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GatewayError {
    /// The service or format has no adapter.
    #[error("no model gateway adapter for {0}")]
    UnsupportedFormat(String),
    /// The registration names no model and the input names none either.
    #[error("the service registration names no model")]
    MissingModel,
    /// The action input is not the shape the adapter reads.
    #[error("the model input is invalid: {0}")]
    InvalidInput(String),
    /// The destination policy refused the URL or an address.
    #[error("the destination was refused by policy: {0}")]
    Destination(String),
    /// The transport failed before an HTTP answer.
    #[error("the provider could not be reached: {0}")]
    Transport(String),
    /// The provider answered a non-2xx status.
    #[error("the provider answered HTTP {0}")]
    UpstreamStatus(u16),
    /// The provider answered 2xx with a body the adapter cannot read.
    #[error("the provider returned an unreadable answer: {0}")]
    InvalidResponse(String),
}

impl GatewayError {
    /// The engine's typed refusal for this adapter failure.
    pub fn into_action_error(self, service: &str) -> ActionError {
        match self {
            GatewayError::InvalidInput(detail) => {
                ActionError::new(422, "invalid_field", detail.clone()).with_errors(vec![
                    FieldError {
                        field: "input".to_owned(),
                        code: "invalid_field".to_owned(),
                        detail,
                    },
                ])
            }
            GatewayError::UnsupportedFormat(detail) => {
                ActionError::new(422, "invalid_format", detail)
            }
            GatewayError::MissingModel => ActionError::new(
                503,
                "unconfigured",
                format!("no model is configured for service {service:?}"),
            ),
            GatewayError::Destination(detail) => {
                ActionError::new(422, "destination_not_allowed", detail)
            }
            GatewayError::Transport(detail) => ActionError::new(
                502,
                "action-upstream-unreachable",
                format!("{service} could not be reached: {detail}"),
            ),
            GatewayError::UpstreamStatus(status) => ActionError::new(
                502,
                "action-upstream-failed",
                format!("{service} answered {status}"),
            ),
            GatewayError::InvalidResponse(detail) => ActionError::new(
                502,
                "action-upstream-failed",
                format!("{service} returned an unreadable answer: {detail}"),
            ),
        }
    }
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// Build the provider request for one model registration and action input.
pub fn prepare(
    registration: &ModelRegistration,
    input: &Value,
) -> Result<PreparedRequest, GatewayError> {
    let canonical = service::normalise(&registration.service).to_owned();
    let format = registration.api_format.trim();
    if format.is_empty() {
        return Err(GatewayError::UnsupportedFormat(format!(
            "{canonical} has no api_format"
        )));
    }
    let definition = service::format_definition(format).ok_or_else(|| {
        GatewayError::UnsupportedFormat(format!("{canonical} has unknown format {format:?}"))
    })?;
    let registered_model = non_empty(registration.model.as_deref());
    match canonical.as_str() {
        "llm_small" | "llm_medium" | "llm_large" => {
            prepare_chat_completion(format, definition, registered_model, input)
        }
        "decision_model" => prepare_decision(format, definition, registered_model, input),
        other => Err(GatewayError::UnsupportedFormat(format!(
            "{other} is not a model service"
        ))),
    }
}

fn prepare_chat_completion(
    format: &str,
    definition: &FormatDefinition,
    registered_model: Option<&str>,
    input: &Value,
) -> Result<PreparedRequest, GatewayError> {
    let object = input
        .as_object()
        .ok_or_else(|| GatewayError::InvalidInput("a chat request must be a JSON object".into()))?;
    let model = registered_model
        .map(str::to_owned)
        .or_else(|| non_empty(object.get("model").and_then(Value::as_str)).map(str::to_owned));
    match format {
        "openai_chat" | "inference_router" => {
            let path = definition
                .path
                .unwrap_or(if format == "openai_chat" {
                    "/v1/chat/completions"
                } else {
                    "/api/chat/completions"
                })
                .to_owned();
            let mut body = input.clone();
            if let Some(model) = &model
                && let Some(body_object) = body.as_object_mut()
            {
                body_object.insert("model".to_owned(), json!(model));
            }
            let requested_model = model.or_else(|| {
                non_empty(object.get("model").and_then(Value::as_str)).map(str::to_owned)
            });
            Ok(PreparedRequest {
                method: "POST",
                path,
                body,
                auth: AuthHeader::Bearer,
                headers: Vec::new(),
                requested_model: requested_model.clone(),
                stream: true,
                plan: ResponsePlan::Chat {
                    format: format.to_owned(),
                    requested_model,
                },
            })
        }
        "anthropic_messages" => {
            let model = model.ok_or(GatewayError::MissingModel)?;
            let path = definition.path.unwrap_or("/v1/messages").to_owned();
            Ok(PreparedRequest {
                method: "POST",
                path,
                body: translate_anthropic_request(&model, input, false),
                auth: AuthHeader::XApiKey,
                headers: vec![("anthropic-version", "2023-06-01")],
                requested_model: Some(model.clone()),
                stream: false,
                plan: ResponsePlan::Chat {
                    format: "anthropic_messages".to_owned(),
                    requested_model: Some(model),
                },
            })
        }
        "google_generate_content" => {
            let model = model.ok_or(GatewayError::MissingModel)?;
            let template = definition
                .path
                .unwrap_or("/v1beta/models/{model}:generateContent");
            let path = template.replace("{model}", &model);
            Ok(PreparedRequest {
                method: "POST",
                path,
                body: translate_google_request(input),
                auth: AuthHeader::XGoogApiKey,
                headers: Vec::new(),
                requested_model: Some(model.clone()),
                stream: false,
                plan: ResponsePlan::Chat {
                    format: "google_generate_content".to_owned(),
                    requested_model: Some(model),
                },
            })
        }
        other => Err(GatewayError::UnsupportedFormat(format!(
            "chat completion has no adapter for format {other:?}"
        ))),
    }
}

fn prepare_decision(
    format: &str,
    definition: &FormatDefinition,
    registered_model: Option<&str>,
    input: &Value,
) -> Result<PreparedRequest, GatewayError> {
    let object = input.as_object().ok_or_else(|| {
        GatewayError::InvalidInput("a decision request must be a JSON object".into())
    })?;
    if format == "systemone_jev" {
        let model = registered_model
            .map(str::to_owned)
            .or_else(|| non_empty(object.get("model").and_then(Value::as_str)).map(str::to_owned))
            .unwrap_or_else(|| "jev-latest".to_owned());
        let mut body = input.clone();
        if let Some(body_object) = body.as_object_mut() {
            body_object.insert("model".to_owned(), json!(model));
        }
        return Ok(PreparedRequest {
            method: "POST",
            path: definition.path.unwrap_or("/v1/systemone").to_owned(),
            body,
            auth: AuthHeader::Bearer,
            headers: Vec::new(),
            requested_model: Some(model),
            stream: false,
            plan: ResponsePlan::Passthrough,
        });
    }
    let state = object
        .get("state")
        .cloned()
        .ok_or_else(|| GatewayError::InvalidInput("a decision request needs state".into()))?;
    let questions = object
        .get("questions")
        .and_then(Value::as_object)
        .ok_or_else(|| GatewayError::InvalidInput("a decision request needs questions".into()))?;
    if questions.is_empty() {
        return Err(GatewayError::InvalidInput(
            "a decision request needs at least one question".into(),
        ));
    }
    let question_key = if questions.contains_key("accept") {
        "accept".to_owned()
    } else if questions.contains_key("decision") {
        "decision".to_owned()
    } else {
        questions.keys().next().cloned().expect("checked non-empty")
    };
    let question = questions
        .get(&question_key)
        .and_then(Value::as_object)
        .ok_or_else(|| {
            GatewayError::InvalidInput("the decision question is not an object".into())
        })?;
    let question_type = question
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| GatewayError::InvalidInput("the decision question has no type".into()))?
        .to_owned();
    if question_type != "score" && question_type != "choice" {
        return Err(GatewayError::InvalidInput(format!(
            "unsupported decision question type {question_type:?}"
        )));
    }
    let criteria = question.get("criteria").cloned().unwrap_or(Value::Null);
    let instructions = question
        .get("instructions")
        .and_then(Value::as_str)
        .unwrap_or("");
    let criteria_keys: Vec<String> = if question_type == "choice" {
        criteria
            .as_object()
            .map(|object| object.keys().cloned().collect())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let system = "You are a decision judge. Reply with exactly one strict JSON object and nothing \
                  else: no markdown fences and no prose outside the JSON. For a score question \
                  return {\"score\": <number in [0,1]>, \"reason\": \"<text>\"}. For a choice \
                  question return {\"choice\": \"<one of the criteria keys>\", \"confidence\": \
                  <number in [0,1]>, \"reason\": \"<text>\"}.";
    let rendered = json!({
        "state": state,
        "question": question_key.clone(),
        "type": question_type.clone(),
        "instructions": instructions,
        "criteria": criteria,
    });
    let user = serde_json::to_string(&rendered)
        .map_err(|error| GatewayError::InvalidInput(error.to_string()))?;
    let model = registered_model
        .map(str::to_owned)
        .or_else(|| non_empty(object.get("model").and_then(Value::as_str)).map(str::to_owned))
        .ok_or(GatewayError::MissingModel)?;
    let chat_input = json!({
        "model": model.clone(),
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user},
        ],
        "temperature": 0,
        "response_format": {"type": "json_object"},
    });
    let (path, body, auth, headers) = match format {
        "openai_chat" | "inference_router" => {
            let path = definition
                .path
                .unwrap_or(if format == "openai_chat" {
                    "/v1/chat/completions"
                } else {
                    "/api/chat/completions"
                })
                .to_owned();
            (path, chat_input, AuthHeader::Bearer, Vec::new())
        }
        "anthropic_messages" => (
            definition.path.unwrap_or("/v1/messages").to_owned(),
            translate_anthropic_request(&model, &chat_input, false),
            AuthHeader::XApiKey,
            vec![("anthropic-version", "2023-06-01")],
        ),
        "google_generate_content" => {
            let template = definition
                .path
                .unwrap_or("/v1beta/models/{model}:generateContent");
            (
                template.replace("{model}", &model),
                translate_google_request(&chat_input),
                AuthHeader::XGoogApiKey,
                Vec::new(),
            )
        }
        other => {
            return Err(GatewayError::UnsupportedFormat(format!(
                "decision_model has no adapter for format {other:?}"
            )));
        }
    };
    Ok(PreparedRequest {
        method: "POST",
        path,
        body,
        auth,
        headers,
        requested_model: Some(model.clone()),
        stream: false,
        plan: ResponsePlan::Decision {
            format: format.to_owned(),
            question_key,
            question_type,
            criteria_keys,
        },
    })
}

fn content_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| {
                part.get("text")
                    .and_then(Value::as_str)
                    .or_else(|| part.as_str())
                    .map(str::to_owned)
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Null => String::new(),
        other => other.as_str().unwrap_or("").to_owned(),
    }
}

fn translate_anthropic_request(model: &str, input: &Value, stream: bool) -> Value {
    let mut system = Vec::new();
    let mut messages = Vec::new();
    if let Some(items) = input.get("messages").and_then(Value::as_array) {
        for message in items {
            let role = message
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or("user");
            let text = content_text(message.get("content").unwrap_or(&Value::Null));
            match role {
                "system" => {
                    if !text.is_empty() {
                        system.push(text);
                    }
                }
                "tool" => {
                    let tool_use_id = message
                        .get("tool_call_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    messages.push(json!({
                        "role": "user",
                        "content": [{
                            "type": "tool_result",
                            "tool_use_id": tool_use_id,
                            "content": text,
                        }],
                    }));
                }
                _ => {
                    let role = if role == "assistant" {
                        "assistant"
                    } else {
                        "user"
                    };
                    let mut blocks = Vec::new();
                    if !text.is_empty() {
                        blocks.push(json!({"type": "text", "text": text}));
                    }
                    if let Some(tool_calls) = message.get("tool_calls").and_then(Value::as_array) {
                        for call in tool_calls {
                            let id = call.get("id").and_then(Value::as_str).unwrap_or("");
                            let name = call
                                .pointer("/function/name")
                                .and_then(Value::as_str)
                                .unwrap_or("");
                            let arguments = call
                                .pointer("/function/arguments")
                                .and_then(Value::as_str)
                                .unwrap_or("{}");
                            let input: Value =
                                serde_json::from_str(arguments).unwrap_or_else(|_| json!({}));
                            blocks.push(json!({
                                "type": "tool_use",
                                "id": id,
                                "name": name,
                                "input": input,
                            }));
                        }
                    }
                    if blocks.is_empty() {
                        blocks.push(json!({"type": "text", "text": ""}));
                    }
                    messages.push(json!({"role": role, "content": blocks}));
                }
            }
        }
    }
    if messages.is_empty() {
        messages.push(json!({"role": "user", "content": [{"type": "text", "text": ""}]}));
    }
    let mut body = Map::new();
    body.insert("model".to_owned(), json!(model));
    body.insert(
        "max_tokens".to_owned(),
        json!(
            input
                .get("max_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(1024)
        ),
    );
    body.insert("messages".to_owned(), Value::Array(messages));
    if !system.is_empty() {
        body.insert("system".to_owned(), json!(system.join("\n\n")));
    }
    if let Some(temperature) = input.get("temperature").and_then(Value::as_f64) {
        body.insert("temperature".to_owned(), json!(temperature.clamp(0.0, 1.0)));
    }
    if let Some(tools) = input.get("tools").and_then(Value::as_array) {
        let declared: Vec<Value> = tools
            .iter()
            .filter_map(|tool| {
                let function = tool.get("function")?;
                let name = function.get("name")?.as_str()?;
                let mut schema = Map::new();
                if let Some(parameters) = function.get("parameters").and_then(Value::as_object) {
                    for (key, value) in parameters {
                        schema.insert(key.clone(), value.clone());
                    }
                }
                Some(json!({
                    "name": name,
                    "description": function.get("description").and_then(Value::as_str),
                    "input_schema": Value::Object(schema),
                }))
            })
            .collect();
        if !declared.is_empty() {
            body.insert("tools".to_owned(), Value::Array(declared));
        }
    }
    if let Some(choice) = input.get("tool_choice") {
        let translated = match choice {
            Value::String(text) if text == "auto" => Some(json!({"type": "auto"})),
            Value::String(text) if text == "required" || text == "any" => {
                Some(json!({"type": "any"}))
            }
            Value::Object(map) if map.get("type").and_then(Value::as_str) == Some("function") => {
                map.get("function")
                    .and_then(|function| function.get("name"))
                    .and_then(Value::as_str)
                    .map(|name| json!({"type": "tool", "name": name}))
            }
            _ => None,
        };
        if let Some(translated) = translated {
            body.insert("tool_choice".to_owned(), translated);
        }
    }
    body.insert("stream".to_owned(), json!(stream));
    Value::Object(body)
}

fn translate_google_request(input: &Value) -> Value {
    let mut system_parts = Vec::new();
    let mut contents = Vec::new();
    if let Some(items) = input.get("messages").and_then(Value::as_array) {
        for message in items {
            let role = message
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or("user");
            let text = content_text(message.get("content").unwrap_or(&Value::Null));
            match role {
                "system" => {
                    if !text.is_empty() {
                        system_parts.push(json!({"text": text}));
                    }
                }
                _ => {
                    let role = if role == "assistant" || role == "tool" {
                        "model"
                    } else {
                        "user"
                    };
                    let mut parts = Vec::new();
                    if !text.is_empty() {
                        parts.push(json!({"text": text}));
                    }
                    if let Some(tool_calls) = message.get("tool_calls").and_then(Value::as_array) {
                        for call in tool_calls {
                            let name = call
                                .pointer("/function/name")
                                .and_then(Value::as_str)
                                .unwrap_or("");
                            let arguments = call
                                .pointer("/function/arguments")
                                .and_then(Value::as_str)
                                .unwrap_or("{}");
                            let args: Value =
                                serde_json::from_str(arguments).unwrap_or_else(|_| json!({}));
                            parts.push(json!({"functionCall": {"name": name, "args": args}}));
                        }
                    }
                    if parts.is_empty() {
                        parts.push(json!({"text": ""}));
                    }
                    contents.push(json!({"role": role, "parts": parts}));
                }
            }
        }
    }
    if contents.is_empty() {
        contents.push(json!({"role": "user", "parts": [{"text": ""}]}));
    }
    let mut body = Map::new();
    body.insert("contents".to_owned(), Value::Array(contents));
    if !system_parts.is_empty() {
        body.insert(
            "systemInstruction".to_owned(),
            json!({"parts": system_parts}),
        );
    }
    if let Some(tools) = input.get("tools").and_then(Value::as_array) {
        let declarations: Vec<Value> = tools
            .iter()
            .filter_map(|tool| {
                let function = tool.get("function")?;
                let name = function.get("name")?.as_str()?;
                Some(json!({
                    "name": name,
                    "description": function.get("description").and_then(Value::as_str),
                    "parameters": function.get("parameters").cloned().unwrap_or_else(|| json!({})),
                }))
            })
            .collect();
        if !declarations.is_empty() {
            body.insert(
                "tools".to_owned(),
                json!([{"functionDeclarations": declarations}]),
            );
        }
    }
    let mut generation = Map::new();
    if let Some(temperature) = input.get("temperature").and_then(Value::as_f64) {
        generation.insert("temperature".to_owned(), json!(temperature));
    }
    if let Some(max_tokens) = input.get("max_tokens").and_then(Value::as_u64) {
        generation.insert("maxOutputTokens".to_owned(), json!(max_tokens));
    }
    if input
        .pointer("/response_format/type")
        .and_then(Value::as_str)
        == Some("json_object")
    {
        generation.insert("responseMimeType".to_owned(), json!("application/json"));
    }
    if !generation.is_empty() {
        body.insert("generationConfig".to_owned(), Value::Object(generation));
    }
    Value::Object(body)
}

fn int_field(object: &Map<String, Value>, key: &str) -> i64 {
    object.get(key).and_then(Value::as_i64).unwrap_or(0).max(0)
}

/// Normalize a provider's usage block into the ledger's OpenAI-shaped `usage` object.
///
/// `None` means the provider carried no usage at all (the ledger's `unknown` class), never all
/// zeros. Anthropic `input_tokens`/`output_tokens` become `prompt_tokens`/`completion_tokens`,
/// Google `usageMetadata` counters become the same fields, and both cache counters are carried.
pub fn normalize_usage(format: &str, response: &Value) -> Option<Value> {
    match format {
        "openai_chat" | "inference_router" => {
            let usage = response.get("usage")?.as_object()?;
            let prompt = int_field(usage, "prompt_tokens");
            let completion = int_field(usage, "completion_tokens");
            let total = usage
                .get("total_tokens")
                .and_then(Value::as_i64)
                .unwrap_or(prompt + completion);
            let cache_creation = int_field(usage, "cache_creation_input_tokens");
            let cache_read = usage
                .get("cache_read_input_tokens")
                .and_then(Value::as_i64)
                .or_else(|| {
                    usage
                        .get("prompt_tokens_details")
                        .and_then(|details| details.get("cached_tokens"))
                        .and_then(Value::as_i64)
                })
                .unwrap_or(0);
            Some(json!({
                "prompt_tokens": prompt,
                "completion_tokens": completion,
                "total_tokens": total,
                "cache_creation_input_tokens": cache_creation,
                "cache_read_input_tokens": cache_read,
            }))
        }
        "anthropic_messages" => {
            let usage = response.get("usage")?.as_object()?;
            let prompt = int_field(usage, "input_tokens");
            let completion = int_field(usage, "output_tokens");
            Some(json!({
                "prompt_tokens": prompt,
                "completion_tokens": completion,
                "total_tokens": prompt + completion,
                "cache_creation_input_tokens": int_field(usage, "cache_creation_input_tokens"),
                "cache_read_input_tokens": int_field(usage, "cache_read_input_tokens"),
            }))
        }
        "google_generate_content" => {
            let usage = response.get("usageMetadata")?.as_object()?;
            let prompt = int_field(usage, "promptTokenCount");
            let completion = int_field(usage, "candidatesTokenCount");
            let total = usage
                .get("totalTokenCount")
                .and_then(Value::as_i64)
                .unwrap_or(prompt + completion);
            Some(json!({
                "prompt_tokens": prompt,
                "completion_tokens": completion,
                "total_tokens": total,
                "cache_creation_input_tokens": 0,
                "cache_read_input_tokens": int_field(usage, "cachedContentTokenCount"),
            }))
        }
        _ => response
            .get("usage")
            .filter(|value| value.is_object())
            .cloned(),
    }
}

fn map_anthropic_stop_reason(reason: Option<&str>) -> &'static str {
    match reason {
        Some("end_turn") | Some("stop_sequence") => "stop",
        Some("max_tokens") => "length",
        Some("tool_use") => "tool_calls",
        _ => "stop",
    }
}

fn map_google_finish_reason(reason: Option<&str>) -> &'static str {
    match reason {
        Some("STOP") => "stop",
        Some("MAX_TOKENS") => "length",
        Some("SAFETY") | Some("RECITATION") | Some("BLOCKLIST") | Some("PROHIBITED_CONTENT") => {
            "content_filter"
        }
        _ => "stop",
    }
}

fn write_usage(mut output: Value, format: &str, response: &Value) -> Value {
    if let Some(usage) = normalize_usage(format, response)
        && let Some(object) = output.as_object_mut()
    {
        object.insert("usage".to_owned(), usage);
    }
    output
}

fn finalize_chat(
    format: &str,
    requested_model: Option<&str>,
    response: &Value,
) -> Result<Value, GatewayError> {
    match format {
        "openai_chat" | "inference_router" => {
            let object = response
                .as_object()
                .ok_or_else(|| GatewayError::InvalidResponse("not a JSON object".into()))?;
            if !object.contains_key("choices") {
                return Err(GatewayError::InvalidResponse(
                    "the chat answer has no choices".into(),
                ));
            }
            Ok(write_usage(response.clone(), format, response))
        }
        "anthropic_messages" => {
            let object = response.as_object().ok_or_else(|| {
                GatewayError::InvalidResponse("the Anthropic answer is not an object".into())
            })?;
            let blocks = object
                .get("content")
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    GatewayError::InvalidResponse("the Anthropic answer has no content".into())
                })?;
            let mut text = String::new();
            let mut tool_calls = Vec::new();
            for block in blocks {
                match block.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        if let Some(chunk) = block.get("text").and_then(Value::as_str) {
                            text.push_str(chunk);
                        }
                    }
                    Some("tool_use") => {
                        let id = block.get("id").and_then(Value::as_str).unwrap_or("");
                        let name = block.get("name").and_then(Value::as_str).unwrap_or("");
                        let input = block.get("input").cloned().unwrap_or_else(|| json!({}));
                        tool_calls.push(json!({
                            "id": id,
                            "type": "function",
                            "function": {
                                "name": name,
                                "arguments": serde_json::to_string(&input)
                                    .unwrap_or_else(|_| "{}".to_owned()),
                            },
                        }));
                    }
                    _ => {}
                }
            }
            let model = object
                .get("model")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| requested_model.map(str::to_owned))
                .unwrap_or_default();
            let finish_reason =
                map_anthropic_stop_reason(object.get("stop_reason").and_then(Value::as_str));
            let mut message = Map::new();
            message.insert("role".to_owned(), json!("assistant"));
            message.insert(
                "content".to_owned(),
                if text.is_empty() {
                    Value::Null
                } else {
                    Value::String(text)
                },
            );
            if !tool_calls.is_empty() {
                message.insert("tool_calls".to_owned(), Value::Array(tool_calls));
            }
            let output = json!({
                "id": object.get("id").and_then(Value::as_str).unwrap_or(""),
                "object": "chat.completion",
                "created": chrono::Utc::now().timestamp(),
                "model": model,
                "choices": [{
                    "index": 0,
                    "finish_reason": finish_reason,
                    "message": Value::Object(message),
                }],
            });
            Ok(write_usage(output, format, response))
        }
        "google_generate_content" => {
            let object = response.as_object().ok_or_else(|| {
                GatewayError::InvalidResponse("the Google answer is not an object".into())
            })?;
            let candidate = object
                .get("candidates")
                .and_then(Value::as_array)
                .and_then(|candidates| candidates.first())
                .ok_or_else(|| {
                    GatewayError::InvalidResponse("the Google answer has no candidates".into())
                })?;
            let parts = candidate
                .pointer("/content/parts")
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    GatewayError::InvalidResponse("the Google candidate has no parts".into())
                })?;
            let mut text = String::new();
            let mut tool_calls = Vec::new();
            for (index, part) in parts.iter().enumerate() {
                if let Some(chunk) = part.get("text").and_then(Value::as_str) {
                    text.push_str(chunk);
                }
                if let Some(call) = part.get("functionCall") {
                    let name = call.get("name").and_then(Value::as_str).unwrap_or("");
                    let args = call.get("args").cloned().unwrap_or_else(|| json!({}));
                    tool_calls.push(json!({
                        "id": format!("call_{index}"),
                        "type": "function",
                        "function": {
                            "name": name,
                            "arguments": serde_json::to_string(&args)
                                .unwrap_or_else(|_| "{}".to_owned()),
                        },
                    }));
                }
            }
            let finish_reason =
                map_google_finish_reason(candidate.get("finishReason").and_then(Value::as_str));
            let mut message = Map::new();
            message.insert("role".to_owned(), json!("assistant"));
            message.insert(
                "content".to_owned(),
                if text.is_empty() {
                    Value::Null
                } else {
                    Value::String(text)
                },
            );
            if !tool_calls.is_empty() {
                message.insert("tool_calls".to_owned(), Value::Array(tool_calls));
            }
            let output = json!({
                "id": "",
                "object": "chat.completion",
                "created": chrono::Utc::now().timestamp(),
                "model": requested_model.unwrap_or(""),
                "choices": [{
                    "index": 0,
                    "finish_reason": finish_reason,
                    "message": Value::Object(message),
                }],
            });
            Ok(write_usage(output, format, response))
        }
        other => Err(GatewayError::UnsupportedFormat(format!(
            "chat completion has no response adapter for format {other:?}"
        ))),
    }
}

fn decision_text(format: &str, response: &Value) -> Result<String, GatewayError> {
    let text = match format {
        "openai_chat" | "inference_router" => response
            .pointer("/choices/0/message/content")
            .map(content_text)
            .unwrap_or_default(),
        "anthropic_messages" => response
            .get("content")
            .and_then(Value::as_array)
            .map(|blocks| {
                blocks
                    .iter()
                    .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
                    .filter_map(|block| block.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("")
            })
            .unwrap_or_default(),
        "google_generate_content" => response
            .pointer("/candidates/0/content/parts")
            .and_then(Value::as_array)
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|part| part.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("")
            })
            .unwrap_or_default(),
        other => {
            return Err(GatewayError::UnsupportedFormat(format!(
                "decision_model has no response adapter for format {other:?}"
            )));
        }
    };
    if text.trim().is_empty() {
        return Err(GatewayError::InvalidResponse(
            "the decision answer carried no text".into(),
        ));
    }
    Ok(text)
}

fn parse_decision_verdict(
    format: &str,
    question_type: &str,
    response: &Value,
) -> Result<Value, GatewayError> {
    let text = decision_text(format, response)?;
    let parsed: Value = serde_json::from_str(text.trim()).map_err(|error| {
        GatewayError::InvalidResponse(format!("the decision answer is not strict JSON: {error}"))
    })?;
    let object = parsed.as_object().ok_or_else(|| {
        GatewayError::InvalidResponse("the decision answer is not a JSON object".into())
    })?;
    let reason = object
        .get("reason")
        .or_else(|| object.get("explanation"))
        .or_else(|| object.get("rationale"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    match question_type {
        "score" => {
            let score = if let Some(raw) = object.get("score") {
                raw.as_f64().ok_or_else(|| {
                    GatewayError::InvalidResponse("the verdict score is not a number".into())
                })?
            } else if let Some(label) = object
                .get("verdict")
                .or_else(|| object.get("choice"))
                .or_else(|| object.get("answer"))
                .and_then(Value::as_str)
            {
                let confidence = object
                    .get("confidence")
                    .and_then(Value::as_f64)
                    .unwrap_or(1.0);
                match label.trim().to_ascii_lowercase().as_str() {
                    "accept" | "accepted" | "yes" | "true" | "pass" => confidence,
                    "reject" | "rejected" | "no" | "false" | "fail" => 0.0,
                    other => {
                        return Err(GatewayError::InvalidResponse(format!(
                            "the verdict label {other:?} is not a decision"
                        )));
                    }
                }
            } else if let Some(accepted) = object.get("accepted").and_then(Value::as_bool) {
                if accepted { 1.0 } else { 0.0 }
            } else {
                return Err(GatewayError::InvalidResponse(
                    "the strict-JSON decision carries no score or verdict".into(),
                ));
            };
            if !(0.0..=1.0).contains(&score) || !score.is_finite() {
                return Err(GatewayError::InvalidResponse(
                    "the verdict score is outside [0,1]".into(),
                ));
            }
            Ok(json!({"score": score, "reason": reason}))
        }
        "choice" => {
            let choice = object
                .get("choice")
                .or_else(|| object.get("answer"))
                .or_else(|| object.get("verdict"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|choice| !choice.is_empty())
                .ok_or_else(|| {
                    GatewayError::InvalidResponse("the verdict carries no choice".into())
                })?
                .to_owned();
            let confidence = object
                .get("confidence")
                .or_else(|| object.get("score"))
                .and_then(Value::as_f64)
                .unwrap_or(1.0);
            if !(0.0..=1.0).contains(&confidence) || !confidence.is_finite() {
                return Err(GatewayError::InvalidResponse(
                    "the verdict confidence is outside [0,1]".into(),
                ));
            }
            Ok(json!({
                "choice": choice,
                "confidence": confidence,
                "reason": reason,
            }))
        }
        other => Err(GatewayError::InvalidResponse(format!(
            "unsupported decision question type {other:?}"
        ))),
    }
}

fn finalize_decision(
    format: &str,
    question_key: &str,
    question_type: &str,
    response: &Value,
) -> Result<Value, GatewayError> {
    let answer = parse_decision_verdict(format, question_type, response)?;
    let mut answers = Map::new();
    answers.insert(question_key.to_owned(), answer);
    let mut output = json!({"answers": Value::Object(answers)});
    if let Some(model) = response.get("model").and_then(Value::as_str)
        && let Some(object) = output.as_object_mut()
    {
        object.insert("model".to_owned(), json!(model));
    }
    if let Some(usage) = normalize_usage(format, response)
        && let Some(object) = output.as_object_mut()
    {
        object.insert("usage".to_owned(), usage);
    }
    Ok(output)
}

/// Read a provider answer into the engine's normalized output document.
pub fn finalize(prepared: &PreparedRequest, response: &Value) -> Result<Value, GatewayError> {
    match &prepared.plan {
        ResponsePlan::Passthrough => Ok(response.clone()),
        ResponsePlan::Chat {
            format,
            requested_model,
        } => finalize_chat(format, requested_model.as_deref(), response),
        ResponsePlan::Decision {
            format,
            question_key,
            question_type,
            ..
        } => finalize_decision(format, question_key, question_type, response),
    }
}

impl PreparedRequest {
    /// The authored choice keys, when this is a choice decision.
    pub fn plan_criteria_keys(&self) -> &[String] {
        match &self.plan {
            ResponsePlan::Decision { criteria_keys, .. } => criteria_keys,
            _ => &[],
        }
    }
}

/// Prepare, send and normalize one model call through the guarded transport.
///
/// The engine path uses the same adapter functions inside its own invocation machinery so that
/// idempotency, breaker, audit and ledger capture stay in one place; this convenience entry is
/// for callers that only need the normalized provider answer. `attribution` carries the same
/// identity headers the engine's billable model-call path sends (`X-Tenant-Id`, optional
/// `X-Actor-Id`, tenant-level `X-Project-Id`); `None` sends none of them.
pub async fn complete(
    registration: &ModelRegistration,
    token: Option<&str>,
    input: &Value,
    attribution: Option<&ModelAttribution>,
) -> Result<Value, GatewayError> {
    let prepared = prepare(registration, input)?;
    // conveyor#3769 P5: an estate `inference_router` destination is called at the operator's
    // internal router URL when one is configured; a BYO destination keeps its stored URL.
    let destination = crate::service_endpoint::attribution::internal_router_base(
        &registration.destination_url,
        &registration.api_format,
    )
    .unwrap_or_else(|| registration.destination_url.clone());
    let response = crate::service_endpoint::probe::execute_prepared(
        &destination,
        &prepared,
        token,
        attribution,
    )
    .await?;
    finalize(&prepared, &response)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registration(service: &str, format: &str, model: Option<&str>) -> ModelRegistration {
        ModelRegistration {
            service: service.to_owned(),
            destination_url: "https://provider.example".to_owned(),
            provider: Some("acme".to_owned()),
            api_format: format.to_owned(),
            model: model.map(str::to_owned),
            settings: json!({}),
        }
    }

    #[test]
    fn join_endpoint_preserves_a_base_query_string() {
        assert_eq!(
            join_endpoint(
                "https://api.example.com/v1?api-version=2024-02-01",
                "/v1/chat/completions"
            ),
            "https://api.example.com/v1/chat/completions?api-version=2024-02-01"
        );
        assert_eq!(
            join_endpoint(
                "https://api.example.com/v1?api-version=2024-02-01",
                "/v1/models?x=1"
            ),
            "https://api.example.com/v1/models?api-version=2024-02-01&x=1"
        );
        assert_eq!(
            join_endpoint("https://api.example.com?api-version=1", "/v1/models"),
            "https://api.example.com/v1/models?api-version=1"
        );
    }

    #[test]
    fn openai_chat_translates_the_request_and_normalizes_usage() {
        let prepared = prepare(
            &registration("llm_small", "openai_chat", Some("gpt-small")),
            &json!({"model": "ignored", "messages": [{"role": "user", "content": "hi"}]}),
        )
        .expect("openai chat prepared");
        assert_eq!(prepared.path, "/v1/chat/completions");
        assert_eq!(prepared.auth, AuthHeader::Bearer);
        assert_eq!(prepared.body["model"], "gpt-small");
        assert_eq!(prepared.body["messages"][0]["content"], "hi");

        let response = json!({
            "id": "x",
            "model": "gpt-small-real",
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "hello"}}],
            "usage": {"prompt_tokens": 5, "completion_tokens": 3, "total_tokens": 8,
                      "cache_read_input_tokens": 2}
        });
        let output = finalize(&prepared, &response).expect("finalized");
        assert_eq!(output["choices"][0]["message"]["content"], "hello");
        assert_eq!(output["usage"]["prompt_tokens"], 5);
        assert_eq!(output["usage"]["completion_tokens"], 3);
        assert_eq!(output["usage"]["total_tokens"], 8);
        let captured = conveyor_domain::inference::capture(Some("gpt-small"), &output, None);
        assert_eq!(captured.usage.expect("usage").prompt_tokens, 5);
        assert_eq!(captured.cache_status.as_str(), "hit");
    }

    #[test]
    fn inference_router_uses_its_native_path() {
        let prepared = prepare(
            &registration("llm_medium", "inference_router", Some("m")),
            &json!({"messages": [{"role": "user", "content": "hi"}]}),
        )
        .expect("router request");
        assert_eq!(prepared.path, "/api/chat/completions");
        assert_eq!(prepared.body["model"], "m");
    }

    #[test]
    fn anthropic_messages_translates_messages_auth_and_usage() {
        let prepared = prepare(
            &registration("llm_medium", "anthropic_messages", Some("claude-test")),
            &json!({
                "messages": [
                    {"role": "system", "content": "be brief"},
                    {"role": "user", "content": "hi"}
                ],
                "max_tokens": 128
            }),
        )
        .expect("anthropic request");
        assert_eq!(prepared.path, "/v1/messages");
        assert_eq!(prepared.auth, AuthHeader::XApiKey);
        assert!(
            prepared
                .headers
                .contains(&("anthropic-version", "2023-06-01"))
        );
        assert_eq!(prepared.body["model"], "claude-test");
        assert_eq!(prepared.body["system"], "be brief");
        assert_eq!(prepared.body["max_tokens"], 128);
        let response = json!({
            "id": "msg_1",
            "model": "claude-test",
            "content": [{"type": "text", "text": "hello"}],
            "stop_reason": "end_turn",
            "usage": {"input_tokens": 7, "output_tokens": 4,
                      "cache_creation_input_tokens": 1, "cache_read_input_tokens": 2}
        });
        let output = finalize(&prepared, &response).expect("anthropic output");
        assert_eq!(output["choices"][0]["message"]["content"], "hello");
        assert_eq!(output["choices"][0]["finish_reason"], "stop");
        assert_eq!(output["usage"]["prompt_tokens"], 7);
        assert_eq!(output["usage"]["completion_tokens"], 4);
        assert_eq!(output["usage"]["total_tokens"], 11);
        assert_eq!(output["usage"]["cache_creation_input_tokens"], 1);
        assert_eq!(output["usage"]["cache_read_input_tokens"], 2);
    }

    #[test]
    fn google_generate_content_translates_path_body_and_usage() {
        let prepared = prepare(
            &registration("llm_large", "google_generate_content", Some("gemini-test")),
            &json!({
                "messages": [
                    {"role": "system", "content": "be brief"},
                    {"role": "user", "content": "hi"}
                ],
                "max_tokens": 64,
                "response_format": {"type": "json_object"}
            }),
        )
        .expect("google request");
        assert_eq!(prepared.path, "/v1beta/models/gemini-test:generateContent");
        assert_eq!(prepared.auth, AuthHeader::XGoogApiKey);
        assert_eq!(
            prepared.body["systemInstruction"]["parts"][0]["text"],
            "be brief"
        );
        assert_eq!(prepared.body["contents"][0]["parts"][0]["text"], "hi");
        assert_eq!(
            prepared.body["generationConfig"]["responseMimeType"],
            "application/json"
        );
        let response = json!({
            "candidates": [{
                "content": {"parts": [{"text": "hello"}], "role": "model"},
                "finishReason": "STOP"
            }],
            "usageMetadata": {
                "promptTokenCount": 6,
                "candidatesTokenCount": 2,
                "totalTokenCount": 8,
                "cachedContentTokenCount": 1
            }
        });
        let output = finalize(&prepared, &response).expect("google output");
        assert_eq!(output["choices"][0]["message"]["content"], "hello");
        assert_eq!(output["usage"]["prompt_tokens"], 6);
        assert_eq!(output["usage"]["completion_tokens"], 2);
        assert_eq!(output["usage"]["total_tokens"], 8);
        assert_eq!(output["usage"]["cache_read_input_tokens"], 1);
    }

    #[test]
    fn systemone_jev_uses_its_default_model_and_passthrough() {
        let prepared = prepare(
            &registration("decision_model", "systemone_jev", None),
            &json!({
                "state": "step output",
                "questions": {"accept": {"type": "score", "criteria": ["rejected", "accepted"]}}
            }),
        )
        .expect("systemone request");
        assert_eq!(prepared.path, "/v1/systemone");
        assert_eq!(prepared.auth, AuthHeader::Bearer);
        assert_eq!(prepared.body["model"], "jev-latest");
        let answer = json!({"answers": {"accept": {"score": 0.9}}});
        assert_eq!(finalize(&prepared, &answer).expect("passthrough"), answer);
    }

    #[test]
    fn decision_chat_renders_strict_json_and_parses_a_verdict() {
        let prepared = prepare(
            &registration("decision_model", "openai_chat", Some("judge-chat")),
            &json!({
                "state": "the step output",
                "questions": {
                    "accept": {
                        "type": "score",
                        "instructions": "judge this",
                        "criteria": ["rejected", "accepted"]
                    }
                }
            }),
        )
        .expect("decision chat request");
        assert_eq!(prepared.path, "/v1/chat/completions");
        assert_eq!(prepared.body["response_format"]["type"], "json_object");
        let system = prepared.body["messages"][0]["content"].as_str().unwrap();
        assert!(system.contains("strict JSON"));
        let user = prepared.body["messages"][1]["content"].as_str().unwrap();
        let rendered: Value = serde_json::from_str(user).expect("user content is strict JSON");
        assert_eq!(rendered["state"], "the step output");
        assert_eq!(rendered["question"], "accept");
        assert_eq!(rendered["criteria"][1], "accepted");

        let response = json!({
            "choices": [{"message": {"role": "assistant",
                "content": "{\"score\": 0.8, \"reason\": \"looks good\"}"}}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15}
        });
        let output = finalize(&prepared, &response).expect("decision output");
        assert_eq!(output["answers"]["accept"]["score"], 0.8);
        assert_eq!(output["answers"]["accept"]["reason"], "looks good");
        let verdict = crate::process::judge::parse_verdict(&output, Some(0.7))
            .expect("the normalized answer is a verdict");
        assert!(verdict.accepted);
        assert_eq!(output["usage"]["total_tokens"], 15);
    }

    #[test]
    fn a_decision_outage_is_never_a_reject_verdict() {
        let prepared = prepare(
            &registration("decision_model", "openai_chat", Some("judge-chat")),
            &json!({
                "state": "x",
                "questions": {"accept": {"type": "score", "criteria": ["rejected", "accepted"]}}
            }),
        )
        .expect("prepared");
        for bad in [
            json!({"choices": [{"message": {"content": "not json"}}]}),
            json!({"choices": [{"message": {"content": "{\"score\": \"maybe\"}"}}]}),
            json!({"choices": [{"message": {"content": "{\"verdict\": \"unknown\"}"}}]}),
            json!({"choices": []}),
        ] {
            assert!(
                matches!(
                    finalize(&prepared, &bad),
                    Err(GatewayError::InvalidResponse(_))
                ),
                "a malformed judge answer must remain an outage: {bad}"
            );
        }
    }
}
