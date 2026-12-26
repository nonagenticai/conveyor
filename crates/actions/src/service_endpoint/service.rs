#![forbid(unsafe_code)]
//! The tenant services catalogue (conveyor#3209 P1; contract `docs/contracts/tenant-services/v1`).
//!
//! The machine-readable authority is `catalogue.json`; this module embeds it at compile time and
//! exposes one typed [`Service`] per canonical key, in catalogue order. Every canonical service is
//! BYO: the tenant row is the only destination for all of them except `strata_rag` /
//! `strata_ingest`, whose absent row resolves to the deployment's `standard_dependency` and whose
//! deployment environment variable is retained. There is no platform model fallback and no
//! environment default for a model service.
//!
//! The legacy keys `llm` and `inference` normalise internally to `llm_medium`; `laya` normalises
//! to `decision_model` for the engine's legacy service-name routing. The tenant-services API
//! boundary accepts only the canonical catalogue keys (`lookup_canonical`) and refuses the legacy
//! aliases as `unknown_service`. A row is never written under an alias.

use std::sync::LazyLock;

use serde_json::Value;

/// The frozen catalogue JSON (SHA-256 pinned by the contract test in the repo suite).
const CATALOGUE_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/contracts/tenant-services/v1/catalogue.json"
));

/// The canonical service the legacy `llm` / `inference` aliases resolve to.
pub const INFERENCE: &str = "llm_medium";
/// The canonical decision-model service key.
pub const DECISION_MODEL: &str = "decision_model";

/// The legacy alias the pre-registry settings page used.
const LEGACY_INFERENCE_ALIAS: &str = "llm";
/// The pre-v2 inference key.
const LEGACY_INFERENCE: &str = "inference";
/// The pre-v2 decision service key.
const LEGACY_LAYA: &str = "laya";

/// The type and bounds of one closed `settings` member.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingKind {
    /// A non-empty string with explicit length bounds (characters, not bytes).
    String {
        /// Minimum characters.
        min_length: usize,
        /// Maximum characters.
        max_length: usize,
    },
    /// An integer with explicit bounds.
    Integer {
        /// Inclusive lower bound.
        minimum: i64,
        /// Inclusive upper bound, when the schema names one.
        maximum: Option<i64>,
    },
}

/// One member of a service's closed `settings` schema.
#[derive(Clone, Debug)]
pub struct SettingSpec {
    /// The setting key inside `settings`.
    pub key: &'static str,
    /// Its value schema.
    pub kind: SettingKind,
    /// Its closed value set, when the schema names one.
    pub closed: &'static [&'static str],
}

/// A strata slot-sync target, when the service mirrors into a deployment dependency slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotSync {
    /// The owner service whose slots are written.
    pub owner: &'static str,
    /// The slot name.
    pub slot: &'static str,
}

/// The probe metadata from the catalogue's `probe` block.
#[derive(Clone, Debug)]
pub struct ProbeSpec {
    /// `(format, probe path)` rows, in catalogue order.
    pub paths: &'static [(&'static str, &'static str)],
    /// Path when a service has no format-specific path or no format is known.
    pub default_path: &'static str,
    /// `format_auth_header_when_token_present` and friends.
    pub auth: &'static str,
    /// Probe HTTP method (`GET`).
    pub method: &'static str,
    /// Redirect policy (`refuse`).
    pub redirects: &'static str,
    /// Behaviour on an absent row (`unconfigured` or `standard_dependency`).
    pub on_absent: &'static str,
    /// The typed states a probe may return.
    pub states: &'static [&'static str],
}

/// One canonical service key and the facts every boundary needs.
#[derive(Clone, Debug)]
pub struct Service {
    /// The canonical vocabulary key.
    pub key: &'static str,
    /// The human label.
    pub label: &'static str,
    /// The catalogue group (`llm`, `decision`, `retrieval`, ...).
    pub group: &'static str,
    /// Absent-row behaviour: `unconfigured` or `standard_dependency`.
    pub absent_behavior: &'static str,
    /// API formats the service accepts.
    pub formats: &'static [&'static str],
    /// Required top-level write fields.
    pub required_fields: &'static [&'static str],
    /// Optional top-level write fields (including `settings.<key>` entries).
    pub optional_fields: &'static [&'static str],
    /// For strata: at least one of these must be supplied on a PUT.
    pub required_any_of: &'static [&'static str],
    /// Default model (decision_model + systemone_jev → `jev-latest`).
    pub default_model: Option<&'static str>,
    /// Default format (decision_model → `systemone_jev`).
    pub default_model_format: Option<&'static str>,
    /// Closed value sets for top-level fields (e.g. video_gen `provider`).
    pub closed_field_values: &'static [(&'static str, &'static [&'static str])],
    /// The closed `settings` key set.
    pub settings: &'static [&'static str],
    /// The typed schema of each `settings` member.
    pub setting_specs: &'static [SettingSpec],
    /// Legacy closed setting value sets (empty for every v2 service).
    pub setting_values: &'static [(&'static str, &'static [&'static str])],
    /// Provider field label, when the service has one.
    pub provider_label: Option<&'static str>,
    /// Probe metadata.
    pub probe: ProbeSpec,
    /// Slot sync target, if any.
    pub slot_sync: Option<SlotSync>,
    /// Whether an absent row uses the deployment's standard dependency (strata only).
    pub strata_standard_dependency: bool,
    /// The deployment environment variable, retained for strata only.
    pub env_var: Option<&'static str>,
    /// Whether a tenant may register the service (every canonical key).
    pub tenant_registrable: bool,
}

impl Service {
    /// Whether `field` is a declared top-level field for this service.
    pub fn allows_field(&self, field: &str) -> bool {
        self.required_fields.contains(&field) || self.optional_fields.contains(&field)
    }

    /// The closed value set for a top-level field, when one is declared.
    pub fn closed_values(&self, field: &str) -> Option<&'static [&'static str]> {
        self.closed_field_values
            .iter()
            .find(|(name, _)| *name == field)
            .map(|(_, values)| *values)
    }

    /// The schema for one settings key, when the service declares it.
    pub fn setting(&self, key: &str) -> Option<&SettingSpec> {
        self.setting_specs.iter().find(|spec| spec.key == key)
    }

    /// The probe path for `format`, falling back to the service default.
    pub fn probe_path(&self, format: &str) -> &'static str {
        self.probe
            .paths
            .iter()
            .find(|(name, _)| *name == format)
            .map(|(_, path)| *path)
            .unwrap_or(self.probe.default_path)
    }

    /// The effective default format when the write omits `api_format`.
    pub fn default_format(&self) -> Option<&'static str> {
        self.default_model_format.or_else(|| {
            if self.formats.len() == 1 {
                self.formats.first().copied()
            } else {
                None
            }
        })
    }
}

/// One `format_definitions` entry from the catalogue.
#[derive(Clone, Debug)]
pub struct FormatDefinition {
    /// The format key.
    pub name: &'static str,
    /// The token header spelling (`Authorization: Bearer`, `x-api-key`, ...).
    pub auth_header: &'static str,
    /// Request method, when the format declares one.
    pub method: Option<&'static str>,
    /// Request path, when the format declares one.
    pub path: Option<&'static str>,
    /// Probe method.
    pub probe_method: &'static str,
    /// Probe path.
    pub probe_path: &'static str,
    /// Default model for the format (systemone_jev → `jev-latest`).
    pub default_model: Option<&'static str>,
}

fn leak(value: &str) -> &'static str {
    Box::leak(value.to_owned().into_boxed_str())
}

fn leak_option(value: Option<&Value>) -> Option<&'static str> {
    value.and_then(Value::as_str).map(leak)
}

fn leak_list(value: Option<&Value>) -> &'static [&'static str] {
    let items: Vec<&'static str> = value
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).map(leak).collect())
        .unwrap_or_default();
    &*Box::leak(items.into_boxed_slice())
}

fn leak_pair_list(value: Option<&Value>) -> &'static [(&'static str, &'static str)] {
    let mut pairs: Vec<(&'static str, &'static str)> = Vec::new();
    if let Some(object) = value.and_then(Value::as_object) {
        for (key, member) in object {
            let Some(text) = member.as_str() else {
                continue;
            };
            pairs.push((leak(key), leak(text)));
        }
    }
    &*Box::leak(pairs.into_boxed_slice())
}

fn parse_setting_specs(service: &Value) -> &'static [SettingSpec] {
    let mut specs: Vec<SettingSpec> = Vec::new();
    if let Some(properties) = service
        .pointer("/settings_schema/properties")
        .and_then(Value::as_object)
    {
        for (name, schema) in properties {
            let kind = match schema.get("type").and_then(Value::as_str) {
                Some("integer") => {
                    let minimum = schema
                        .get("minimum")
                        .and_then(Value::as_i64)
                        .unwrap_or(i64::MIN);
                    let maximum = schema.get("maximum").and_then(Value::as_i64);
                    SettingKind::Integer { minimum, maximum }
                }
                _ => {
                    let min_length = schema
                        .get("minLength")
                        .and_then(Value::as_u64)
                        .map_or(1, |value| value as usize);
                    let max_length = schema
                        .get("maxLength")
                        .and_then(Value::as_u64)
                        .map_or(200, |value| value as usize);
                    SettingKind::String {
                        min_length,
                        max_length,
                    }
                }
            };
            let closed = leak_list(schema.get("enum"));
            specs.push(SettingSpec {
                key: leak(name),
                kind,
                closed,
            });
        }
    }
    &*Box::leak(specs.into_boxed_slice())
}

fn parse_closed_field_values(
    service: &Value,
) -> &'static [(&'static str, &'static [&'static str])] {
    let mut pairs: Vec<(&'static str, &'static [&'static str])> = Vec::new();
    if let Some(object) = service
        .get("closed_field_values")
        .and_then(Value::as_object)
    {
        for (field, values) in object {
            pairs.push((leak(field), leak_list(Some(values))));
        }
    }
    &*Box::leak(pairs.into_boxed_slice())
}

fn parse_service(value: &Value) -> Service {
    let key = value
        .get("key")
        .and_then(Value::as_str)
        .expect("every catalogue service has a key");
    let probe = value.get("probe");
    let paths = leak_pair_list(probe.and_then(|probe| probe.get("path_by_format")));
    let states = leak_list(probe.and_then(|probe| probe.get("states")));
    let default_path = if key == "unlimited_svg" {
        "/health/ready"
    } else {
        "/health"
    };
    let slot_sync = value
        .get("slot_sync")
        .and_then(Value::as_object)
        .and_then(|object| {
            let owner = object.get("owner")?.as_str()?;
            let slot = object.get("slot")?.as_str()?;
            Some(SlotSync {
                owner: leak(owner),
                slot: leak(slot),
            })
        });
    let strata_standard_dependency = value
        .get("strata_standard_dependency")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let env_var = match key {
        "strata_rag" => Some("CONVEYOR_EXTERNAL_STRATA_RAG_URL"),
        "strata_ingest" => Some("CONVEYOR_EXTERNAL_STRATA_INGEST_URL"),
        _ => None,
    };
    let setting_specs = parse_setting_specs(value);
    let settings: &'static [&'static str] = &*Box::leak(
        setting_specs
            .iter()
            .map(|spec| spec.key)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    Service {
        key: leak(key),
        label: leak(value.get("label").and_then(Value::as_str).unwrap_or(key)),
        group: leak(value.get("group").and_then(Value::as_str).unwrap_or("")),
        absent_behavior: leak(
            value
                .get("absent_behavior")
                .and_then(Value::as_str)
                .unwrap_or("unconfigured"),
        ),
        formats: leak_list(value.get("formats")),
        required_fields: leak_list(value.get("required_fields")),
        optional_fields: leak_list(value.get("optional_fields")),
        required_any_of: leak_list(value.get("required_any_of")),
        default_model: leak_option(value.get("default_model")),
        default_model_format: leak_option(value.get("default_model_format")),
        closed_field_values: parse_closed_field_values(value),
        settings,
        setting_specs,
        setting_values: &[],
        provider_label: leak_option(value.get("provider_label")),
        probe: ProbeSpec {
            paths,
            default_path,
            auth: leak(
                probe
                    .and_then(|probe| probe.get("auth"))
                    .and_then(Value::as_str)
                    .unwrap_or("format_auth_header_when_token_present"),
            ),
            method: leak(
                probe
                    .and_then(|probe| probe.get("method"))
                    .and_then(Value::as_str)
                    .unwrap_or("GET"),
            ),
            redirects: leak(
                probe
                    .and_then(|probe| probe.get("redirects"))
                    .and_then(Value::as_str)
                    .unwrap_or("refuse"),
            ),
            on_absent: leak(
                probe
                    .and_then(|probe| probe.get("on_absent"))
                    .and_then(Value::as_str)
                    .unwrap_or("unconfigured"),
            ),
            states,
        },
        slot_sync,
        strata_standard_dependency,
        env_var,
        tenant_registrable: true,
    }
}

fn load_services() -> Vec<Service> {
    let document: Value =
        serde_json::from_str(CATALOGUE_JSON).expect("the frozen tenant services catalogue parses");
    document
        .get("services")
        .and_then(Value::as_array)
        .expect("the catalogue carries services")
        .iter()
        .map(parse_service)
        .collect()
}

fn load_format_definitions() -> Vec<FormatDefinition> {
    let document: Value =
        serde_json::from_str(CATALOGUE_JSON).expect("the frozen tenant services catalogue parses");
    document
        .get("format_definitions")
        .and_then(Value::as_object)
        .expect("the catalogue carries format_definitions")
        .iter()
        .map(|(name, value)| FormatDefinition {
            name: leak(name),
            auth_header: leak(
                value
                    .get("auth_header")
                    .and_then(Value::as_str)
                    .unwrap_or("Authorization: Bearer"),
            ),
            method: leak_option(value.get("method")),
            path: leak_option(value.get("path")),
            probe_method: leak(
                value
                    .get("probe_method")
                    .and_then(Value::as_str)
                    .unwrap_or("GET"),
            ),
            probe_path: leak(
                value
                    .get("probe_path")
                    .and_then(Value::as_str)
                    .unwrap_or("/health"),
            ),
            default_model: leak_option(value.get("default_model")),
        })
        .collect()
}

/// Every canonical service, in catalogue order.
pub static SERVICES: LazyLock<Vec<Service>> = LazyLock::new(load_services);

/// Every format definition, keyed by format name.
pub static FORMAT_DEFINITIONS: LazyLock<Vec<FormatDefinition>> =
    LazyLock::new(load_format_definitions);

/// The format definition for `format`, when the catalogue declares one.
pub fn format_definition(format: &str) -> Option<&'static FormatDefinition> {
    FORMAT_DEFINITIONS.iter().find(|item| item.name == format)
}

/// Normalise an input key for internal engine routing: surrounding whitespace goes, and the
/// legacy `llm` / `inference` aliases become [`INFERENCE`] (`llm_medium`) and `laya` becomes
/// [`DECISION_MODEL`]. The tenant-services API boundary does not use this — it calls
/// [`lookup_canonical`] and refuses aliases as `unknown_service`.
pub fn normalise(key: &str) -> &str {
    let trimmed = key.trim();
    if trimmed.eq_ignore_ascii_case(LEGACY_INFERENCE_ALIAS)
        || trimmed.eq_ignore_ascii_case(LEGACY_INFERENCE)
    {
        INFERENCE
    } else if trimmed.eq_ignore_ascii_case(LEGACY_LAYA) {
        DECISION_MODEL
    } else {
        trimmed
    }
}

/// The service row for `key`, after internal legacy-alias normalisation.
pub fn lookup(key: &str) -> Option<&'static Service> {
    let key = normalise(key);
    SERVICES.iter().find(|service| service.key == key)
}

/// The service row whose canonical catalogue key exactly matches `key` after trimming
/// surrounding whitespace. Case-sensitive; legacy aliases are not canonical and return `None`.
pub fn lookup_canonical(key: &str) -> Option<&'static Service> {
    let key = key.trim();
    SERVICES.iter().find(|service| service.key == key)
}

/// Whether a tenant may register `key` in `tenant_service_endpoint` (every canonical key).
pub fn is_registrable(key: &str) -> bool {
    lookup_canonical(key).is_some_and(|service| service.tenant_registrable)
}

/// Whether `key` may read its deployment environment variable when no tenant row exists.
///
/// Only the two strata services have a deployment default; every other canonical service is BYO
/// and a missing row is `unconfigured`. Deployment-only keys outside the catalogue (coding,
/// media_discovery, ...) keep their pre-existing environment configuration.
pub fn reads_env(key: &str) -> bool {
    match lookup(key) {
        Some(service) => service.env_var.is_some(),
        None => true,
    }
}

/// Every canonical service, in catalogue order.
pub fn registrable() -> impl Iterator<Item = &'static Service> {
    SERVICES.iter().filter(|service| service.tenant_registrable)
}

/// The sealed credential name for a service key: `<canonical service>.token`.
pub fn credential_name(service: &str) -> String {
    format!("{}.token", normalise(service))
}

/// Map a legacy declared-secret name to its canonical service credential name.
pub fn canonical_secret_name(name: &str) -> String {
    match name {
        "inference.token" | "llm.token" => format!("{INFERENCE}.token"),
        "laya.token" => format!("{DECISION_MODEL}.token"),
        other => other.to_owned(),
    }
}

/// The environment variable naming a non-strata deployment-only service's destination.
pub fn deployment_env_var(service: &str) -> String {
    format!("CONVEYOR_EXTERNAL_{}_URL", service.to_ascii_uppercase())
}

/// Every deployment environment variable accepted for a strata standard dependency: the
/// catalogue's canonical name first, then the legacy aliases the uniform dependency rule accepts.
pub fn strata_env_vars(service: &str) -> &'static [&'static str] {
    match normalise(service) {
        "strata_rag" => &[
            "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
            "CONVEYOR_STRATA_RAG_URL",
            "STRATA_RAG_URL",
        ],
        "strata_ingest" => &[
            "CONVEYOR_EXTERNAL_STRATA_INGEST_URL",
            "CONVEYOR_STRATA_INGEST_URL",
            "STRATA_INGEST_URL",
        ],
        _ => &[],
    }
}

/// The deployment's fallback URL for a strata standard dependency, reading the same canonical
/// variable and legacy aliases as the uniform strata dependency rule.
pub fn env_fallback_url(service: &str) -> Option<String> {
    strata_env_vars(service).iter().find_map(|name| {
        std::env::var(*name)
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    })
}

/// Every deployment standard-dependency base URL for `service`, normalised for comparison.
///
/// The contract names `https://api.nonagentic.ai/<service>`; the deployed routes that predate
/// the canonical keys (`inference-router`, `laya`, `image-gen`) are accepted beside the
/// canonical segment, and the strata standard dependency also accepts its configured
/// environment fallback URL.
pub fn deployment_standard_urls(service: &str) -> Vec<String> {
    let canonical = normalise(service);
    let mut segments: Vec<String> = vec![canonical.to_owned()];
    let hyphenated = canonical.replace('_', "-");
    if hyphenated != canonical {
        segments.push(hyphenated);
    }
    match canonical {
        "llm_small" | "llm_medium" | "llm_large" => segments.push("inference-router".to_owned()),
        "decision_model" => segments.push("laya".to_owned()),
        "image_gen" => segments.push("image-gen".to_owned()),
        _ => {}
    }
    let mut urls: Vec<String> = segments
        .into_iter()
        .map(|segment| format!("https://api.nonagentic.ai/{segment}"))
        .collect();
    if let Some(fallback) = env_fallback_url(canonical) {
        urls.push(fallback);
    }
    // conveyor#3769 P5: the operator-configured internal router is an estate standard
    // destination for the model services, so a licence-sourced envelope may reach it.
    if matches!(canonical, "llm_small" | "llm_medium" | "llm_large")
        && let Ok(Some(internal)) =
            crate::service_endpoint::attribution::internal_inference_router_url()
    {
        urls.push(internal);
    }
    urls
}

/// A destination normalised for comparison: scheme, lower-case host, effective port, and the
/// base path with trailing `/` characters trimmed exactly as the runtime URL builder does.
#[derive(Clone, Debug, PartialEq, Eq)]
struct NormalisedDestination {
    scheme: String,
    host: String,
    port: u16,
    path: String,
}

fn normalise_destination_for_compare(raw: &str) -> Option<NormalisedDestination> {
    let parsed = url::Url::parse(raw.trim()).ok()?;
    if !matches!(parsed.scheme(), "http" | "https")
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return None;
    }
    let host = parsed
        .host_str()?
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let port = parsed.port_or_known_default()?;
    let path = parsed.path().trim_end_matches('/').to_owned();
    Some(NormalisedDestination {
        scheme: parsed.scheme().to_owned(),
        host,
        port,
        path,
    })
}

/// Whether `actual` is the deployment base path or a path beneath it (`/tts` accepts `/tts/v1`
/// and `/tts/api`; a root deployment base accepts any path on that deployment host).
fn path_is_under(actual: &str, base: &str) -> bool {
    base.is_empty()
        || actual == base
        || actual
            .strip_prefix(base)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether `destination` is the deployment standard-dependency URL for `service`.
///
/// The comparison is exact on scheme, host and effective port, and allows the base path or a
/// sub-path beneath it (contract base URLs may carry `/v1` or `/api`, and the strata deployment
/// fallback may be an internal HTTP URL). A tenant-chosen host is never accepted.
pub fn is_deployment_standard_destination(service: &str, destination: &str) -> bool {
    let Some(actual) = normalise_destination_for_compare(destination) else {
        return false;
    };
    deployment_standard_urls(service).iter().any(|candidate| {
        normalise_destination_for_compare(candidate).is_some_and(|expected| {
            actual.scheme == expected.scheme
                && actual.host == expected.host
                && actual.port == expected.port
                && path_is_under(&actual.path, &expected.path)
        })
    })
}

/// Resolve a sealed `<service>.token` value into the bearer to send to `destination`.
///
/// A raw bearer is always returned. A JSON envelope carrying `source: "licences"` is a
/// platform-minted credential and is accepted only when `destination` is the deployment's
/// standard-dependency URL for `service`; any other destination requires a raw tenant bearer,
/// so the minted envelope is refused (the returned error never carries the token).
pub fn bearer_for_destination(
    service: &str,
    destination: &str,
    bytes: Vec<u8>,
) -> Result<Option<String>, String> {
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(None);
    };
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.starts_with('{') {
        let Ok(value) = serde_json::from_str::<Value>(trimmed) else {
            return Ok(None);
        };
        let Some(token) = value
            .get("token")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .filter(|token| !token.trim().is_empty())
        else {
            return Ok(None);
        };
        let source = value.get("source").and_then(Value::as_str);
        if source == Some("licences") && !is_deployment_standard_destination(service, destination) {
            return Err(format!(
                "the sealed {} credential is a minted licence envelope; it is valid only for the \
                 deployment standard-dependency URL for {service}; a raw tenant bearer is required \
                 for this destination",
                credential_name(service)
            ));
        }
        return Ok(Some(token));
    }
    Ok(Some(trimmed.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogue_json() -> Value {
        serde_json::from_str(CATALOGUE_JSON).expect("the catalogue JSON parses")
    }

    #[test]
    fn the_catalogue_bytes_are_pinned() {
        assert_eq!(
            crate::spec::sha256_hex(CATALOGUE_JSON.as_bytes()),
            "55917435d05f837bea30ecc2d882777dba11350bf2733b7aaddc6b71e1575d61"
        );
    }

    #[test]
    fn the_catalogue_is_the_frozen_seventeen_keys_in_order() {
        let document = catalogue_json();
        let expected: Vec<&str> = document["services"]
            .as_array()
            .expect("services array")
            .iter()
            .map(|service| service["key"].as_str().expect("key"))
            .collect();
        assert_eq!(
            expected,
            vec![
                "llm_small",
                "llm_medium",
                "llm_large",
                "decision_model",
                "embedding",
                "reranker",
                "vlm",
                "ocr",
                "asr",
                "tts",
                "image_gen",
                "video_gen",
                "unlimited_svg",
                "jeveration",
                "docling",
                "strata_rag",
                "strata_ingest",
            ]
        );
        let actual: Vec<&str> = SERVICES.iter().map(|service| service.key).collect();
        assert_eq!(actual, expected);

        // Every typed field mirrors the contract JSON.
        for service_json in document["services"].as_array().expect("services").iter() {
            let key = service_json["key"].as_str().expect("key");
            let service = lookup(key).expect("canonical key resolves");
            let list = |field: &str| -> Vec<&'static str> {
                service_json[field]
                    .as_array()
                    .map(|items| items.iter().filter_map(Value::as_str).map(leak).collect())
                    .unwrap_or_default()
            };
            assert_eq!(service.formats, list("formats").as_slice());
            assert_eq!(service.required_fields, list("required_fields").as_slice());
            assert_eq!(service.optional_fields, list("optional_fields").as_slice());
            assert_eq!(service.required_any_of, list("required_any_of").as_slice());
            assert_eq!(
                service.default_model,
                service_json["default_model"].as_str()
            );
            assert_eq!(
                service.default_model_format,
                service_json["default_model_format"].as_str()
            );
            assert_eq!(
                service.strata_standard_dependency,
                service_json["strata_standard_dependency"]
                    .as_bool()
                    .unwrap_or(false)
            );
            let expected_paths: Vec<(String, String)> = service_json["probe"]["path_by_format"]
                .as_object()
                .map(|object| {
                    object
                        .iter()
                        .map(|(format, path)| {
                            (format.clone(), path.as_str().unwrap_or_default().to_owned())
                        })
                        .collect()
                })
                .unwrap_or_default();
            let actual_paths: Vec<(String, String)> = service
                .probe
                .paths
                .iter()
                .map(|(format, path)| ((*format).to_owned(), (*path).to_owned()))
                .collect();
            assert_eq!(actual_paths.len(), expected_paths.len());
            for (format, path) in expected_paths {
                assert_eq!(
                    service.probe_path(&format),
                    path.as_str(),
                    "{key} probe path for {format}"
                );
            }
            let expected_settings: Vec<String> = service_json["settings_schema"]["properties"]
                .as_object()
                .map(|object| object.keys().cloned().collect())
                .unwrap_or_default();
            let mut actual_settings: Vec<String> = service
                .settings
                .iter()
                .map(|key| (*key).to_owned())
                .collect();
            let mut expected_settings = expected_settings;
            actual_settings.sort();
            expected_settings.sort();
            assert_eq!(actual_settings, expected_settings, "{key} settings");
        }
    }

    #[test]
    fn canonical_keys_are_the_only_registrable_keys() {
        for key in ["llm_medium", "decision_model", "vlm", "ocr"] {
            assert_eq!(
                lookup_canonical(key).map(|service| service.key),
                Some(key),
                "{key} is canonical"
            );
            assert!(is_registrable(key), "{key} is registrable");
        }
        assert_eq!(
            lookup_canonical(" decision_model ").map(|service| service.key),
            Some("decision_model"),
            "surrounding whitespace is trimmed"
        );
        for alias in ["llm", "inference", "laya", "LLM", "Inference", " gpt "] {
            assert!(
                lookup_canonical(alias).is_none(),
                "{alias:?} is not a canonical catalogue key"
            );
            assert!(!is_registrable(alias), "{alias:?} is not registrable");
        }
    }

    #[test]
    fn every_canonical_service_is_registrable_and_only_strata_read_env() {
        let keys: Vec<&str> = registrable().map(|service| service.key).collect();
        assert_eq!(keys.len(), 17);
        for service in &*SERVICES {
            assert!(
                is_registrable(service.key),
                "{} is registrable",
                service.key
            );
            if service.key == "strata_rag" || service.key == "strata_ingest" {
                assert!(
                    reads_env(service.key),
                    "{} keeps its deployment env",
                    service.key
                );
                assert_eq!(
                    service.env_var.map(|_| service.strata_standard_dependency),
                    Some(true)
                );
            } else {
                assert!(
                    !reads_env(service.key),
                    "{} is BYO only and must not read an environment default",
                    service.key
                );
                assert_eq!(service.env_var, None);
            }
        }
        assert_eq!(
            lookup("strata_rag").and_then(|service| service.env_var),
            Some("CONVEYOR_EXTERNAL_STRATA_RAG_URL")
        );
        assert_eq!(
            lookup("strata_ingest").and_then(|service| service.env_var),
            Some("CONVEYOR_EXTERNAL_STRATA_INGEST_URL")
        );
        assert!(
            reads_env("webscraper"),
            "deployment-only legacy services outside the catalogue keep their env"
        );
    }

    #[test]
    fn the_closed_settings_and_field_value_sets_are_typed() {
        let embedding = lookup("embedding").expect("embedding");
        let dimensions = embedding.setting("dimensions").expect("dimensions schema");
        assert_eq!(
            dimensions.kind,
            SettingKind::Integer {
                minimum: 1,
                maximum: None
            }
        );
        let tts = lookup("tts").expect("tts");
        let voice = tts.setting("voice").expect("voice schema");
        assert_eq!(
            voice.kind,
            SettingKind::String {
                min_length: 1,
                max_length: 200
            }
        );
        let video = lookup("video_gen").expect("video_gen");
        assert_eq!(
            video.closed_values("provider"),
            Some(&["kling", "runway", "veo", "sora", "seedance"][..])
        );
        let decision = lookup("decision_model").expect("decision_model");
        assert_eq!(decision.default_format(), Some("systemone_jev"));
        assert_eq!(decision.default_model, Some("jev-latest"));
        assert!(decision.formats.contains(&"systemone_jev"));
    }

    #[test]
    fn format_definitions_carry_paths_auth_and_default_models() {
        assert_eq!(
            format_definition("openai_chat").and_then(|format| format.path),
            Some("/v1/chat/completions")
        );
        assert_eq!(
            format_definition("anthropic_messages").map(|format| format.auth_header),
            Some("x-api-key")
        );
        assert_eq!(
            format_definition("google_generate_content").map(|format| format.auth_header),
            Some("x-goog-api-key")
        );
        assert_eq!(
            format_definition("systemone_jev").and_then(|format| format.default_model),
            Some("jev-latest")
        );
        assert!(
            format_definition("unlimited_svg").is_none(),
            "native path formats are not named format definitions"
        );
    }
}
