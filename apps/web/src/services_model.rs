//! The tenant services screen's pure model (conveyor#3209 P3).
//!
//! The screen reads the frozen tenant-services catalogue (`docs/contracts/tenant-services/v1/`)
//! and builds the conveyor `service_endpoint.*` action inputs from it. This module carries no
//! DOM and no client, so the catalogue grouping, the flat action bodies, the token-preservation
//! rules and the probe formatting compile on the host target and are exercised by
//! `apps/web/tests/services_ui.rs` without a browser or a running API.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Value};

/// The frozen contract catalogue, compiled into the bundle. `contract.md` pins these exact bytes
/// with SHA-256; the screen reads labels, groups, formats, required fields and the closed
/// settings schema from here rather than keeping a second copy of the vocabulary.
pub const CATALOGUE_JSON: &str =
    include_str!("../../../docs/contracts/tenant-services/v1/catalogue.json");

/// The six probe states the contract defines (`probe_state_definitions`).
pub const PROBE_STATES: [&str; 6] = [
    "reachable",
    "unauthorized",
    "unexpected_status",
    "unreachable",
    "destination_not_allowed",
    "unconfigured",
];

#[derive(Clone, Debug, Deserialize)]
pub struct Catalogue {
    pub services: Vec<ServiceSpec>,
    #[serde(default)]
    pub probe_state_definitions: BTreeMap<String, String>,
}

impl Catalogue {
    /// Parse the compiled-in contract catalogue.
    pub fn load() -> Catalogue {
        serde_json::from_str(CATALOGUE_JSON)
            .expect("docs/contracts/tenant-services/v1/catalogue.json must be valid JSON")
    }

    pub fn spec(&self, key: &str) -> Option<&ServiceSpec> {
        self.services.iter().find(|spec| spec.key == key)
    }

    pub fn probe_definition(&self, state: &str) -> Option<&str> {
        self.probe_state_definitions.get(state).map(String::as_str)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ServiceSpec {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub formats: Vec<String>,
    #[serde(default)]
    pub required_fields: Vec<String>,
    #[serde(default)]
    pub optional_fields: Vec<String>,
    #[serde(default)]
    pub required_any_of: Vec<String>,
    #[serde(default)]
    pub provider_label: Option<String>,
    #[serde(default)]
    pub closed_field_values: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub default_model: Option<String>,
    #[serde(default)]
    pub default_model_format: Option<String>,
    #[serde(default)]
    pub settings_schema: SettingsSchema,
    #[serde(default)]
    pub strata_standard_dependency: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SettingsSchema {
    #[serde(default)]
    pub properties: BTreeMap<String, SettingProperty>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SettingProperty {
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub minimum: Option<i64>,
}

impl ServiceSpec {
    pub fn requires(&self, field: &str) -> bool {
        self.required_fields.iter().any(|name| name == field)
    }

    pub fn optional(&self, field: &str) -> bool {
        self.optional_fields.iter().any(|name| name == field)
    }

    pub fn provider_is_closed(&self) -> bool {
        self.closed_field_values
            .get("provider")
            .is_some_and(|values| !values.is_empty())
    }

    pub fn provider_choices(&self) -> &[String] {
        self.closed_field_values
            .get("provider")
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Whether this service registers a provider (its `provider_label` is set or the catalogue
    /// requires the field). The provider is a closed select where `closed_field_values` lists it
    /// and a free-text input otherwise.
    pub fn has_provider(&self) -> bool {
        self.provider_label.is_some()
            || self.requires("provider")
            || self.closed_field_values.contains_key("provider")
    }

    /// Whether this service carries the `model` field.
    pub fn has_model(&self) -> bool {
        self.requires("model") || self.optional("model") || self.default_model.is_some()
    }

    pub fn token_required(&self) -> bool {
        self.requires("token")
    }

    pub fn token_optional(&self) -> bool {
        self.optional("token") || self.required_any_of.iter().any(|field| field == "token")
    }

    pub fn is_strata(&self) -> bool {
        self.strata_standard_dependency || self.group == "strata"
    }

    pub fn needs_destination(&self) -> bool {
        self.requires("destination_url")
            || self.optional("destination_url")
            || self
                .required_any_of
                .iter()
                .any(|field| field == "destination_url")
    }
}

/// One screen section: LLM tiers, Decision model, Models and Data plane, in that order.
#[derive(Clone, Debug)]
pub struct UiGroup {
    pub id: &'static str,
    pub title: &'static str,
    pub services: Vec<ServiceSpec>,
}

/// Partition the catalogue's canonical order into the four contract groups.
pub fn ui_groups(catalogue: &Catalogue) -> Vec<UiGroup> {
    let mut llm = Vec::new();
    let mut decision = Vec::new();
    let mut models = Vec::new();
    let mut strata = Vec::new();
    for spec in &catalogue.services {
        match spec.group.as_str() {
            "llm" => llm.push(spec.clone()),
            "decision" => decision.push(spec.clone()),
            "strata" => strata.push(spec.clone()),
            _ => models.push(spec.clone()),
        }
    }
    vec![
        UiGroup {
            id: "llm-tiers",
            title: "LLM tiers",
            services: llm,
        },
        UiGroup {
            id: "decision-model",
            title: "Decision model",
            services: decision,
        },
        UiGroup {
            id: "models",
            title: "Models",
            services: models,
        },
        UiGroup {
            id: "data-plane",
            title: "Data plane",
            services: strata,
        },
    ]
}

/// One `ServiceView` from `service_endpoint.list`/`get`/`set`/`delete`. No response carries a
/// token; only `token_present` is exposed.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ServiceView {
    #[serde(default)]
    pub service: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub destination_url: Option<String>,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub api_format: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub token_present: bool,
    #[serde(default)]
    pub settings: Option<Value>,
}

impl ServiceView {
    /// Parse `service_endpoint.list`'s `{"services": [...]}` in catalogue order.
    pub fn from_list_output(output: &Value) -> Result<Vec<ServiceView>, String> {
        let items = output
            .get("services")
            .and_then(Value::as_array)
            .cloned()
            .or_else(|| output.as_array().cloned())
            .ok_or_else(|| "service_endpoint.list returned no services array".to_owned())?;
        serde_json::from_value(Value::Array(items))
            .map_err(|error| format!("service endpoints: {error}"))
    }

    /// The typed row shown when the server omits a catalogue key: `unconfigured` for a model
    /// service and `standard_dependency` for a strata row.
    pub fn default_for(spec: &ServiceSpec) -> ServiceView {
        ServiceView {
            service: spec.key.clone(),
            source: if spec.is_strata() {
                "standard_dependency".to_owned()
            } else {
                "unconfigured".to_owned()
            },
            ..ServiceView::default()
        }
    }

    /// The row's contract source: `tenant`, `standard_dependency` or `unconfigured`.
    pub fn source_value(&self, spec: &ServiceSpec) -> String {
        let source = self.source.trim();
        if !source.is_empty() {
            source.to_owned()
        } else if spec.is_strata() {
            "standard_dependency".to_owned()
        } else {
            "unconfigured".to_owned()
        }
    }
}

/// The editable fields of one row's form before it is shaped into an action input.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServiceDraft {
    pub destination_url: String,
    pub provider: String,
    pub api_format: String,
    pub model: String,
    /// Write-only: starts blank and is cleared after a successful save. Never initialised from
    /// the server, which only ever exposes `token_present`.
    pub token: String,
    pub settings: BTreeMap<String, String>,
}

fn setting_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// The initial form values from the server's `ServiceView` and the catalogue defaults.
pub fn initial_draft(spec: &ServiceSpec, view: &ServiceView) -> ServiceDraft {
    let api_format = view
        .api_format
        .clone()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| spec.default_model_format.clone())
        .or_else(|| spec.formats.first().cloned())
        .unwrap_or_default();
    let model = view
        .model
        .clone()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| spec.default_model.clone())
        .unwrap_or_default();
    let stored = view.settings.as_ref().and_then(Value::as_object);
    let settings = spec
        .settings_schema
        .properties
        .keys()
        .map(|key| {
            let text = stored
                .and_then(|map| map.get(key))
                .map(setting_text)
                .unwrap_or_default();
            (key.clone(), text)
        })
        .collect();
    ServiceDraft {
        destination_url: view.destination_url.clone().unwrap_or_default(),
        provider: view.provider.clone().unwrap_or_default(),
        api_format,
        model,
        token: String::new(),
        settings,
    }
}

fn setting_value(property: &SettingProperty, raw: &str) -> Value {
    let trimmed = raw.trim();
    if property.kind == "integer"
        && let Ok(number) = trimmed.parse::<i64>()
    {
        return Value::from(number);
    }
    Value::String(trimmed.to_owned())
}

/// The closed `settings` object for a service, or `None` when the catalogue defines no settings.
/// Only `settings_schema.properties` keys are ever emitted; blanks are omitted.
fn settings_payload(spec: &ServiceSpec, draft: &ServiceDraft) -> Option<Value> {
    if spec.settings_schema.properties.is_empty() {
        return None;
    }
    let mut object = Map::new();
    for (key, property) in &spec.settings_schema.properties {
        let raw = draft.settings.get(key).map(String::as_str).unwrap_or("");
        if raw.trim().is_empty() {
            continue;
        }
        object.insert(key.clone(), setting_value(property, raw));
    }
    Some(Value::Object(object))
}

/// The conveyor `service_endpoint.set` write body fields (without `service`).
///
/// Blank/omitted `token` is preserved by omission; `clear_token: true` deletes the stored token
/// and is never combined with a non-blank `token` (contract token semantics).
pub fn write_body(
    spec: &ServiceSpec,
    draft: &ServiceDraft,
    clear_token: bool,
) -> Map<String, Value> {
    let mut body = Map::new();
    let destination = draft.destination_url.trim();
    if !destination.is_empty() {
        body.insert(
            "destination_url".to_owned(),
            Value::String(destination.to_owned()),
        );
    }
    if spec.has_provider() {
        let provider = draft.provider.trim();
        if !provider.is_empty() {
            body.insert("provider".to_owned(), Value::String(provider.to_owned()));
        }
    }
    if !spec.formats.is_empty() {
        let format = draft.api_format.trim();
        if !format.is_empty() {
            body.insert("api_format".to_owned(), Value::String(format.to_owned()));
        }
    }
    if spec.has_model() {
        let model = draft.model.trim();
        if !model.is_empty() {
            body.insert("model".to_owned(), Value::String(model.to_owned()));
        }
    }
    if clear_token {
        body.insert("clear_token".to_owned(), Value::Bool(true));
    } else if !draft.token.trim().is_empty() {
        body.insert("token".to_owned(), Value::String(draft.token.clone()));
    }
    if let Some(settings) = settings_payload(spec, draft) {
        body.insert("settings".to_owned(), settings);
    }
    body
}

/// The flat conveyor `service_endpoint.set` action input: `{service}` plus the write body.
pub fn write_input(spec: &ServiceSpec, draft: &ServiceDraft, clear_token: bool) -> Value {
    let mut input = write_body(spec, draft, clear_token);
    input.insert("service".to_owned(), Value::String(spec.key.clone()));
    Value::Object(input)
}

/// The conveyor `service_endpoint.test` action input: `service` plus non-blank draft overrides.
/// Omitted fields use the stored registration; a draft token is sent only when typed and is
/// never persisted or echoed.
pub fn test_input(spec: &ServiceSpec, draft: &ServiceDraft) -> Value {
    let mut input = Map::new();
    input.insert("service".to_owned(), Value::String(spec.key.clone()));
    let destination = draft.destination_url.trim();
    if !destination.is_empty() {
        input.insert(
            "destination_url".to_owned(),
            Value::String(destination.to_owned()),
        );
    }
    if spec.has_provider() {
        let provider = draft.provider.trim();
        if !provider.is_empty() {
            input.insert("provider".to_owned(), Value::String(provider.to_owned()));
        }
    }
    if !spec.formats.is_empty() {
        let format = draft.api_format.trim();
        if !format.is_empty() {
            input.insert("api_format".to_owned(), Value::String(format.to_owned()));
        }
    }
    if spec.has_model() {
        let model = draft.model.trim();
        if !model.is_empty() {
            input.insert("model".to_owned(), Value::String(model.to_owned()));
        }
    }
    if !draft.token.trim().is_empty() {
        input.insert("token".to_owned(), Value::String(draft.token.clone()));
    }
    if let Some(settings) = settings_payload(spec, draft) {
        input.insert("settings".to_owned(), settings);
    }
    Value::Object(input)
}

/// Whether the row can be saved from the current draft.
///
/// A strata override needs at least one of `destination_url` or `token` (`required_any_of`);
/// every model service requires `destination_url`.
pub fn can_save(spec: &ServiceSpec, draft: &ServiceDraft) -> bool {
    if !spec.required_any_of.is_empty() {
        return spec
            .required_any_of
            .iter()
            .any(|field| match field.as_str() {
                "destination_url" => !draft.destination_url.trim().is_empty(),
                "token" => !draft.token.trim().is_empty(),
                _ => false,
            });
    }
    if spec.requires("destination_url") {
        return !draft.destination_url.trim().is_empty();
    }
    true
}

/// Whether a stored token can be cleared from the current form. A strata override that carries
/// no destination URL cannot be cleared token-only (the PUT would carry neither override half).
pub fn can_clear_token(spec: &ServiceSpec, view: &ServiceView, draft: &ServiceDraft) -> bool {
    view.token_present && (!spec.is_strata() || !draft.destination_url.trim().is_empty())
}

/// `service_endpoint.test`'s typed probe answer, plus the transport `error` state when the
/// invocation itself failed. Contract states never carry a token.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ProbeResult {
    #[serde(default)]
    pub service: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub destination_url: Option<String>,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub http_status: Option<u64>,
    #[serde(default)]
    pub status_class: Option<String>,
    #[serde(default)]
    pub latency_ms: Option<i64>,
    #[serde(default)]
    pub detail: Option<String>,
}

impl ProbeResult {
    pub fn parse(output: &Value) -> ProbeResult {
        serde_json::from_value(output.clone()).unwrap_or_default()
    }

    pub fn error(message: String) -> ProbeResult {
        ProbeResult {
            state: "error".to_owned(),
            detail: Some(message),
            ..ProbeResult::default()
        }
    }

    pub fn summary(&self) -> String {
        let mut text = self.state.clone();
        if !self.source.is_empty() {
            text.push_str(&format!(" · source {}", self.source));
        }
        if let Some(class) = &self.status_class {
            text.push_str(&format!(" · {class}"));
        }
        if let Some(status) = self.http_status {
            text.push_str(&format!(" · HTTP {status}"));
        }
        if let Some(latency) = self.latency_ms {
            text.push_str(&format!(" · {latency} ms"));
        }
        if let Some(detail) = &self.detail {
            text.push_str(&format!(" — {detail}"));
        }
        text
    }
}

/// The stored closed settings as a stable `key=value, ...` line, or `none`.
pub fn settings_summary(settings: Option<&Value>) -> String {
    match settings {
        Some(Value::Object(map)) if !map.is_empty() => map
            .iter()
            .map(|(key, value)| match value {
                Value::String(text) => format!("{key}={text}"),
                other => format!("{key}={other}"),
            })
            .collect::<Vec<_>>()
            .join(", "),
        _ => "none".to_owned(),
    }
}

/// A settings field's human label (`dimensions` -> `Dimensions`).
pub fn setting_label(key: &str) -> String {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => String::new(),
    }
}
