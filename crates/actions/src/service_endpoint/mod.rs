#![forbid(unsafe_code)]
//! `service_endpoint.*` — the tenant's BYO service registry (conveyor#3209 P1;
//! `docs/contracts/tenant-services/v1/` is authority).
//!
//! Every canonical service is BYO: the tenant's `tenant_service_endpoint` row names its
//! destination, provider, API format, model and closed settings, and its sealed
//! `<canonical>.token` secret is write-only. A missing model row resolves to the typed
//! `unconfigured` state; a missing `strata_rag` / `strata_ingest` row resolves to the
//! deployment's `standard_dependency` (and keeps its deployment environment variable).
//!
//! The legacy `llm` / `inference` aliases normalise to `llm_medium`; `laya` normalises to
//! `decision_model`. Nothing is stored under an alias and no response ever carries a token.

pub mod destination;
pub mod gateway;
pub mod probe;
pub mod registry;
pub mod service;

use conveyor_domain::Version;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};
use service::{Service, SettingKind};

pub use probe::ServiceProbeOut;

/// A 422 error with one field error and the contract code at both levels.
pub(crate) fn field_error(
    code: &'static str,
    field: &str,
    detail: impl Into<String>,
) -> ActionError {
    let detail = detail.into();
    ActionError::new(422, code, detail.clone()).with_errors(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail,
    }])
}

/// The sealed credential name for a canonical service key.
pub fn credential_name(service: &str) -> String {
    service::credential_name(service)
}

/// The stored shape of one service: what `get` returns and `list` repeats.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ServiceView {
    /// The canonical vocabulary key.
    pub service: String,
    /// `tenant`, `standard_dependency` (strata only) or `unconfigured`.
    pub source: String,
    /// The registered destination URL, when one exists.
    pub destination_url: Option<String>,
    /// The registered provider label.
    pub provider: Option<String>,
    /// The registered API format.
    pub api_format: Option<String>,
    /// The registered model.
    pub model: Option<String>,
    /// Whether the sealed `<canonical>.token` credential exists.
    pub token_present: bool,
    /// The closed provider settings object (`{}` when none).
    pub settings: Value,
}

/// One row per canonical service, in catalogue order.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ServiceListOut {
    /// The canonical services, in catalogue order.
    pub services: Vec<ServiceView>,
}

/// Name one service.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ServiceKeyIn {
    /// The service key (`llm_medium`, `decision_model`, ...); legacy aliases normalise.
    pub service: String,
}

/// Register or replace one service (conveyor `set` body + service key).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ServiceWrite {
    /// The service key.
    pub service: String,
    /// The base URL the engine appends the format path to. Required per service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_url: Option<String>,
    /// The provider label. Required per service (`llm_*`, `decision_model`, `video_gen`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// The API format. Required for the LLM tiers; defaults per service otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_format: Option<String>,
    /// The model. `decision_model` + `systemone_jev` defaults to `jev-latest`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The write-only credential. Omitted/null/blank preserves the stored token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-secret" = true))]
    pub token: Option<String>,
    /// Delete the stored token; cannot combine with a non-blank token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_token: Option<bool>,
    /// The closed per-service settings object; omitted preserves the stored settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<Value>,
}

/// The test body (conveyor `service_endpoint.test` input): service key plus optional drafts.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ServiceTestIn {
    /// The service key.
    pub service: String,
    /// Optional draft override; omitted uses the stored registration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_url: Option<String>,
    /// Optional draft provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Optional draft API format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_format: Option<String>,
    /// Optional draft model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Optional draft token; never persisted or echoed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-secret" = true))]
    pub token: Option<String>,
    /// Optional draft settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<Value>,
}

/// Compatibility aliases for the pre-v2 Rust names.
pub type ServiceIn = ServiceKeyIn;
/// Compatibility alias for the pre-v2 write input name.
pub type SetServiceEndpointIn = ServiceWrite;

/// Resolve a caller-named key to a canonical service row.
pub(crate) fn registrable(raw: &str) -> Result<&'static Service, ActionError> {
    let key = service::normalise(raw);
    let Some(found) = service::lookup(key) else {
        return Err(field_error(
            "unknown_service",
            "service",
            format!("{raw:?} is not a canonical service key"),
        ));
    };
    if !found.tenant_registrable {
        return Err(field_error(
            "unknown_service",
            "service",
            format!("{key:?} cannot be registered by a tenant"),
        ));
    }
    Ok(found)
}

fn provider_allowed(found: &Service) -> bool {
    found.provider_label.is_some()
        || found.required_fields.contains(&"provider")
        || found.optional_fields.contains(&"provider")
}

fn model_allowed(found: &Service) -> bool {
    found.required_fields.contains(&"model") || found.optional_fields.contains(&"model")
}

/// Validate an `api_format` against the service's formats, applying the catalogue default.
pub(crate) fn validate_api_format(
    found: &Service,
    raw: Option<&str>,
) -> Result<Option<String>, ActionError> {
    let trimmed = raw.map(str::trim).filter(|value| !value.is_empty());
    match trimmed {
        Some(format) => {
            if found.formats.contains(&format) {
                Ok(Some(format.to_owned()))
            } else {
                Err(field_error(
                    "invalid_format",
                    "api_format",
                    format!(
                        "{format:?} is not a format of {}; the formats are [{}]",
                        found.key,
                        found.formats.join(", ")
                    ),
                ))
            }
        }
        None => Ok(found
            .default_model_format
            .or_else(|| {
                if found.formats.len() == 1 {
                    found.formats.first().copied()
                } else {
                    None
                }
            })
            .map(str::to_owned)),
    }
}

/// Validate a provider label against the service's field allowance and closed value set.
pub(crate) fn validate_provider(
    found: &Service,
    raw: Option<&str>,
) -> Result<Option<String>, ActionError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(field_error(
            "invalid_field",
            "provider",
            "provider must be a non-empty string when supplied",
        ));
    }
    if !provider_allowed(found) {
        return Err(field_error(
            "invalid_field",
            "provider",
            format!("provider is not a field of service {:?}", found.key),
        ));
    }
    if let Some(values) = found.closed_values("provider")
        && !values.contains(&trimmed)
    {
        return Err(field_error(
            "invalid_setting",
            "provider",
            format!(
                "provider must be one of [{}] for service {:?}",
                values.join(", "),
                found.key
            ),
        ));
    }
    Ok(Some(trimmed.to_owned()))
}

/// Validate the closed provider settings against the service's `settings_schema`.
///
/// `None` leaves the stored settings untouched; an empty object stores `{}`.
pub(crate) fn validate_settings(
    found: &Service,
    raw: Option<Value>,
) -> Result<Option<Value>, ActionError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let Value::Object(map) = value else {
        return Err(field_error(
            "invalid_field",
            "settings",
            "settings must be a closed JSON object",
        ));
    };
    let mut errors = Vec::new();
    let mut primary = "invalid_setting";
    for (key, value) in &map {
        let Some(spec) = found.setting(key) else {
            primary = "unknown_setting";
            errors.push(FieldError {
                field: format!("settings.{key}"),
                code: "unknown_setting".to_owned(),
                detail: format!(
                    "{key:?} is not a setting {} defines; the closed set is [{}]",
                    found.key,
                    found.settings.join(", ")
                ),
            });
            continue;
        };
        let valid = match spec.kind {
            SettingKind::String {
                min_length,
                max_length,
            } => match value.as_str() {
                Some(text) => {
                    let length = text.chars().count();
                    length >= min_length
                        && length <= max_length
                        && (spec.closed.is_empty() || spec.closed.contains(&text))
                }
                None => false,
            },
            SettingKind::Integer { minimum, maximum } => match value.as_i64() {
                Some(number) => number >= minimum && maximum.is_none_or(|upper| number <= upper),
                None => false,
            },
        };
        if !valid {
            errors.push(FieldError {
                field: format!("settings.{key}"),
                code: "invalid_setting".to_owned(),
                detail: match spec.kind {
                    SettingKind::String {
                        min_length,
                        max_length,
                    } => format!(
                        "must be a string of {min_length}..={max_length} characters{}",
                        if spec.closed.is_empty() {
                            String::new()
                        } else {
                            format!(" drawn from [{}]", spec.closed.join(", "))
                        }
                    ),
                    SettingKind::Integer { minimum, maximum } => match maximum {
                        Some(maximum) => format!("must be an integer in {minimum}..={maximum}"),
                        None => format!("must be an integer at least {minimum}"),
                    },
                },
            });
        }
    }
    if !errors.is_empty() {
        return Err(
            ActionError::new(422, primary, "the settings do not match the service schema")
                .with_errors(errors),
        );
    }
    Ok(Some(Value::Object(map)))
}

/// Build one service's view from its row (or its absent state).
pub(crate) fn build_view(
    found: &Service,
    record: Option<&registry::EndpointRecord>,
    token_present: bool,
) -> ServiceView {
    match record {
        Some(row) => ServiceView {
            service: found.key.to_owned(),
            source: "tenant".to_owned(),
            destination_url: row.destination_url.clone(),
            provider: row.provider.clone(),
            api_format: row.api_format.clone(),
            model: row.model.clone(),
            token_present,
            settings: row.settings.clone().unwrap_or_else(|| json!({})),
        },
        None => {
            let standard = found.strata_standard_dependency;
            let destination_url = if standard {
                found
                    .env_var
                    .and_then(|name| std::env::var(name).ok())
                    .filter(|value| !value.trim().is_empty())
            } else {
                None
            };
            ServiceView {
                service: found.key.to_owned(),
                source: if standard {
                    "standard_dependency".to_owned()
                } else {
                    "unconfigured".to_owned()
                },
                destination_url,
                provider: None,
                api_format: None,
                model: None,
                token_present,
                settings: json!({}),
            }
        }
    }
}

async fn secret_record(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    name: &str,
    action: &'static str,
) -> Result<Option<store::secret::SecretRecord>, ActionError> {
    let records = store::secret::list_secrets_tx(&mut *conn, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "list the tenant's secrets");
            ActionError::internal()
        })?;
    Ok(records.into_iter().find(|record| record.name == name))
}

/// Build one service's view by reading the row and the sealed token existence.
async fn view(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    found: &Service,
) -> Result<ServiceView, ActionError> {
    let record = registry::read_row(&mut *conn, ctx.tenant, found.key)
        .await
        .map_err(|error| {
            tracing::error!(%error, service = found.key, action = ctx.action, "read the service endpoint");
            ActionError::internal()
        })?;
    let token_present =
        store::secret::exists_named_tx(&mut *conn, ctx.tenant, &credential_name(found.key))
            .await
            .map_err(|error| {
                tracing::error!(%error, service = found.key, action = ctx.action, "check the service credential");
                ActionError::internal()
            })?;
    Ok(build_view(found, record.as_ref(), token_present))
}

/// A sealing failure is a refusal only when the credential raced another writer; everything else
/// is ours and must not leak the value or the database message.
fn seal_failure(error: store::secret::SecretError, service: &str, ctx: &HandlerCtx) -> ActionError {
    match error {
        store::secret::SecretError::VersionMismatch { current } => {
            ActionError::precondition(format!("the credential moved to version {current}"))
        }
        other => {
            tracing::error!(%other, service, action = ctx.action, "seal the service credential");
            ActionError::internal()
        }
    }
}

/// Register or replace one service and its write-only credential.
#[crate::action(
    name = "service_endpoint.set",
    version = 1,
    kind = "internal",
    scopes = ["tenants:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn set_endpoint(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ServiceWrite,
) -> Result<HandlerOutput<ServiceView>, ActionError> {
    let found = registrable(&input.service)?;
    let name = credential_name(found.key);
    let existing_row = registry::read_row(&mut *tx, ctx.tenant, found.key)
        .await
        .map_err(|error| {
            tracing::error!(%error, service = found.key, action = ctx.action, "read the service endpoint");
            ActionError::internal()
        })?;
    let existing_secret = secret_record(&mut *tx, ctx.tenant, &name, ctx.action).await?;
    let token_present_before = existing_secret.is_some();

    let token_supplied = input
        .token
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let clear_token = input.clear_token.unwrap_or(false);
    if clear_token && token_supplied.is_some() {
        return Err(field_error(
            "clear_token_conflict",
            "clear_token",
            "clear_token cannot be combined with a non-blank token",
        ));
    }

    let api_format = validate_api_format(found, input.api_format.as_deref())?;
    if found.required_fields.contains(&"api_format") && api_format.is_none() {
        return Err(field_error(
            "missing_required_field",
            "api_format",
            format!("api_format is required for service {:?}", found.key),
        ));
    }

    let provider = validate_provider(found, input.provider.as_deref())?;
    if found.required_fields.contains(&"provider") && provider.is_none() {
        return Err(field_error(
            "missing_required_field",
            "provider",
            format!("provider is required for service {:?}", found.key),
        ));
    }

    let destination = match input.destination_url.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match destination::check_url(raw) {
            Ok(_) => Some(raw.to_owned()),
            Err(refusal) if refusal.reason_code == "invalid_url" => {
                return Err(field_error(
                    "invalid_field",
                    "destination_url",
                    refusal.detail,
                ));
            }
            Err(refusal) => {
                return Err(field_error(
                    "destination_not_allowed",
                    "destination_url",
                    format!("{}: {}", refusal.reason_code, refusal.detail),
                ));
            }
        },
        _ => {
            if found.required_fields.contains(&"destination_url") {
                return Err(field_error(
                    "missing_required_field",
                    "destination_url",
                    format!("destination_url is required for service {:?}", found.key),
                ));
            }
            None
        }
    };

    if !found.required_any_of.is_empty() {
        let satisfies = found.required_any_of.iter().any(|field| match *field {
            "destination_url" => destination.is_some(),
            "token" => token_supplied.is_some(),
            other => match other {
                "provider" => provider.is_some(),
                "api_format" => api_format.is_some(),
                "model" => input.model.as_deref().is_some_and(|v| !v.trim().is_empty()),
                _ => false,
            },
        });
        if !satisfies {
            return Err(field_error(
                "missing_required_field",
                found
                    .required_any_of
                    .first()
                    .copied()
                    .unwrap_or("destination_url"),
                format!(
                    "at least one of [{}] is required for service {:?}",
                    found.required_any_of.join(", "),
                    found.key
                ),
            ));
        }
    }

    let mut model = input
        .model
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let effective_format = api_format
        .as_deref()
        .or(found.default_model_format)
        .unwrap_or("");
    if found.key == "decision_model" && effective_format == "systemone_jev" && model.is_none() {
        model = Some(found.default_model.unwrap_or("jev-latest").to_owned());
    }
    if model.is_some() && !model_allowed(found) {
        return Err(field_error(
            "invalid_field",
            "model",
            format!("model is not a field of service {:?}", found.key),
        ));
    }
    if found.required_fields.contains(&"model") && model.is_none() {
        return Err(field_error(
            "missing_required_field",
            "model",
            format!("model is required for service {:?}", found.key),
        ));
    }
    let settings = validate_settings(found, input.settings)?;

    if found.required_fields.contains(&"token")
        && existing_row.is_none()
        && token_supplied.is_none()
    {
        return Err(field_error(
            "token_required",
            "token",
            format!(
                "service {:?} requires a token; supply a non-blank token on the first save",
                found.key
            ),
        ));
    }

    let mut token_updated = false;
    let mut token_cleared = false;
    if let Some(token) = token_supplied.as_deref() {
        match existing_secret {
            Some(record) => {
                let version =
                    Version::new(record.version.max(1) as u64).unwrap_or(Version::INITIAL);
                store::secret::rotate_secret_tx(
                    &mut *tx,
                    ctx.tenant,
                    record.id,
                    version,
                    token.as_bytes(),
                )
                .await
                .map_err(|error| seal_failure(error, found.key, &ctx))?;
            }
            None => {
                store::secret::create_secret_tx(
                    &mut *tx,
                    ctx.tenant,
                    &name,
                    token.as_bytes(),
                    "tenant",
                )
                .await
                .map_err(|error| seal_failure(error, found.key, &ctx))?;
            }
        }
        token_updated = true;
    } else if clear_token {
        if let Some(record) = existing_secret {
            let version = Version::new(record.version.max(1) as u64).unwrap_or(Version::INITIAL);
            store::secret::delete_secret_tx(&mut *tx, ctx.tenant, record.id, version)
                .await
                .map_err(|error| match error {
                    store::secret::SecretError::VersionMismatch { current } => {
                        ActionError::precondition(format!(
                            "the credential moved to version {current}"
                        ))
                    }
                    other => {
                        tracing::error!(%other, service = found.key, action = ctx.action, "clear the service credential");
                        ActionError::internal()
                    }
                })?;
        }
        token_cleared = true;
    }
    let token_present = if token_updated {
        true
    } else if token_cleared {
        false
    } else {
        token_present_before
    };

    let write = registry::EndpointWrite {
        destination_url: destination.as_deref(),
        provider: provider.as_deref(),
        api_format: api_format.as_deref(),
        model: model.as_deref(),
        settings: settings.as_ref(),
    };
    let record = registry::upsert_row(
        &mut *tx,
        ctx.tenant,
        found.key,
        write,
        ctx.actor_id,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, service = found.key, action = ctx.action, "write the service endpoint");
        ActionError::internal()
    })?;
    emit_endpoint_event(
        &mut *tx,
        &ctx,
        found.key,
        record.destination_url.as_deref(),
        record.provider.as_deref(),
        record.api_format.as_deref(),
        record.model.as_deref(),
        token_updated,
        token_cleared,
        settings.is_some(),
    )
    .await?;

    Ok(HandlerOutput::ok(build_view(
        found,
        Some(&record),
        token_present,
    )))
}

/// Read one service's registration.
#[crate::action(
    name = "service_endpoint.get",
    version = 1,
    kind = "internal",
    scopes = ["tenants:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn get_endpoint(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ServiceKeyIn,
) -> Result<ServiceView, ActionError> {
    let found = registrable(&input.service)?;
    view(&mut *tx, &ctx, found).await
}

/// Every canonical service, one row each, in catalogue order.
#[crate::action(
    name = "service_endpoint.list",
    version = 1,
    kind = "internal",
    scopes = ["tenants:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn list_endpoints(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: crate::views::EmptyIn,
) -> Result<ServiceListOut, ActionError> {
    let rows = registry::list_rows(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ctx.action, "list the service endpoints");
            ActionError::internal()
        })?;
    let sealed = store::secret::list_secrets_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ctx.action, "list the tenant's secrets");
            ActionError::internal()
        })?;
    let mut services = Vec::new();
    for found in service::registrable() {
        let record = rows.iter().find(|row| row.service == found.key);
        let name = credential_name(found.key);
        let token_present = sealed.iter().any(|secret| secret.name == name);
        services.push(build_view(found, record, token_present));
    }
    Ok(ServiceListOut { services })
}

/// Remove one registration: the row and the sealed `<canonical>.token`.
#[crate::action(
    name = "service_endpoint.delete",
    version = 1,
    kind = "internal",
    scopes = ["tenants:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn delete_endpoint(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ServiceKeyIn,
) -> Result<ServiceView, ActionError> {
    let found = registrable(&input.service)?;
    registry::delete_row(&mut *tx, ctx.tenant, found.key)
        .await
        .map_err(|error| {
            tracing::error!(%error, service = found.key, action = ctx.action, "delete the service endpoint");
            ActionError::internal()
        })?;
    let name = credential_name(found.key);
    if let Some(record) = secret_record(&mut *tx, ctx.tenant, &name, ctx.action).await? {
        let version = Version::new(record.version.max(1) as u64).unwrap_or(Version::INITIAL);
        store::secret::delete_secret_tx(&mut *tx, ctx.tenant, record.id, version)
            .await
            .map_err(|error| match error {
                store::secret::SecretError::VersionMismatch { current } => {
                    ActionError::precondition(format!(
                        "the credential moved to version {current}"
                    ))
                }
                other => {
                    tracing::error!(%other, service = found.key, action = ctx.action, "delete the service credential");
                    ActionError::internal()
                }
            })?;
    }
    Ok(build_view(found, None, false))
}

/// The audit event: the service, its configuration and whether token/settings moved — never the
/// token value.
#[allow(clippy::too_many_arguments)]
async fn emit_endpoint_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    service: &str,
    destination_url: Option<&str>,
    provider: Option<&str>,
    api_format: Option<&str>,
    model: Option<&str>,
    token_updated: bool,
    token_cleared: bool,
    settings_updated: bool,
) -> Result<(), ActionError> {
    let row = store::NewEvent {
        topic: format!("tenant_service_endpoint:{}", ctx.tenant),
        event_type: "service_endpoint.set".to_owned(),
        aggregate_type: "tenant_service_endpoint".to_owned(),
        aggregate_id: ctx.tenant.as_uuid(),
        payload: json!({
            "service": service,
            "destination_url": destination_url,
            "provider": provider,
            "api_format": api_format,
            "model": model,
            "token_updated": token_updated,
            "token_cleared": token_cleared,
            "settings_updated": settings_updated,
        }),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append(&mut *conn, ctx.tenant, &row)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ctx.action, "append service endpoint event");
            ActionError::internal()
        })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Map;

    #[test]
    fn legacy_keys_are_registrable_and_stored_as_the_canonical_key() {
        assert_eq!(
            registrable("llm").expect("llm is registrable").key,
            "llm_medium"
        );
        assert_eq!(
            registrable("inference")
                .expect("inference is registrable")
                .key,
            "llm_medium"
        );
        assert_eq!(
            credential_name(registrable("laya").expect("laya is registrable").key),
            "decision_model.token"
        );
    }

    #[test]
    fn unknown_and_non_canonical_keys_are_refused_with_unknown_service() {
        for key in ["webscraper", "gpt", "inference-router"] {
            let error = registrable(key).unwrap_err();
            assert_eq!(error.errors[0].code, "unknown_service", "{key}");
            assert_eq!(error.code, "unknown_service", "{key}");
        }
    }

    #[test]
    fn the_closed_settings_schema_refuses_unknown_and_malformed_keys_by_name() {
        let tts = registrable("tts").expect("tts is registrable");
        let accepted = validate_settings(
            tts,
            Some(Value::Object(Map::from_iter([
                ("voice".to_owned(), Value::String("alloy".to_owned())),
                ("language".to_owned(), Value::String("en-US".to_owned())),
            ]))),
        )
        .expect("voice and language are tts settings");
        assert_eq!(
            accepted,
            Some(json!({"voice": "alloy", "language": "en-US"}))
        );

        let unknown = validate_settings(
            tts,
            Some(Value::Object(Map::from_iter([(
                "speed".to_owned(),
                Value::String("1.0".to_owned()),
            )]))),
        )
        .expect_err("speed is not a tts setting");
        assert_eq!(unknown.errors[0].field, "settings.speed");
        assert_eq!(unknown.errors[0].code, "unknown_setting");

        let malformed = validate_settings(
            tts,
            Some(Value::Object(Map::from_iter([(
                "voice".to_owned(),
                Value::Number(1.into()),
            )]))),
        )
        .expect_err("a non-string setting is refused");
        assert_eq!(malformed.errors[0].code, "invalid_setting");

        let embedding = registrable("embedding").expect("embedding is registrable");
        assert_eq!(
            validate_settings(embedding, Some(json!({"dimensions": 1024})))
                .expect("dimensions integer")
                .as_ref()
                .and_then(|value| value.get("dimensions"))
                .and_then(Value::as_i64),
            Some(1024)
        );
        let too_small =
            validate_settings(embedding, Some(json!({"dimensions": 0}))).expect_err("minimum is 1");
        assert_eq!(too_small.errors[0].field, "settings.dimensions");
    }

    #[test]
    fn the_video_provider_dialect_is_a_closed_top_level_field() {
        let video = registrable("video_gen").expect("video_gen is registrable");
        assert_eq!(
            validate_provider(video, Some("runway")).expect("runway is a dialect"),
            Some("runway".to_owned())
        );
        let error = validate_provider(video, Some("kling-pro")).expect_err("not a dialect");
        assert_eq!(error.errors[0].field, "provider");
        assert_eq!(error.errors[0].code, "invalid_setting");
        assert!(error.errors[0].detail.contains("runway"));
    }

    #[test]
    fn formats_validate_against_the_service_set_and_default_where_declared() {
        let decision = registrable("decision_model").expect("decision_model");
        assert_eq!(
            validate_api_format(decision, None).expect("default format"),
            Some("systemone_jev".to_owned())
        );
        assert_eq!(
            validate_api_format(decision, Some("openai_chat")).expect("accepted"),
            Some("openai_chat".to_owned())
        );
        let error = validate_api_format(decision, Some("bogus")).expect_err("invalid format");
        assert_eq!(error.errors[0].code, "invalid_format");
        let tts = registrable("tts").expect("tts");
        assert_eq!(
            validate_api_format(tts, None).expect("single format default"),
            Some("/api/tts/synthesize".to_owned())
        );
    }
}
