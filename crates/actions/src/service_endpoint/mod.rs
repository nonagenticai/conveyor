#![forbid(unsafe_code)]
//! `service_endpoint.*` — the tenant's per-service destinations and sealed credentials
//! (conveyor#1725 P6, M5T tool-estate spec §2 and §5).
//!
//! One row per (tenant, registrable service) in `tenant_service_endpoint`, plus the sealed
//! `<service>.token` secret the engine sends as the bearer. The destination is ordinary
//! configuration — a console may show it — while the credential is write-only: it is never
//! returned, logged or placed on the outbox event.
//!
//! Resolution is **tenant row → `CONVEYOR_EXTERNAL_<SERVICE>_URL` → `unconfigured`**, the same
//! order the engine applies (`invoke::tenant_service_url`), except for a service with no
//! environment variable (`image_gen`): its tenant row is the only destination. `get` and `list`
//! report which leg won (`tenant`, `env`, `platform` for a verified hint applied as the default,
//! or `unconfigured`) and advertise a platform URL only where one is verified.
//!
//! The legacy `llm` alias normalises to `inference` at this boundary, so it is never stored.

pub mod probe;
pub mod service;

use conveyor_domain::Version;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::integrations::inference::INFERENCE_TOKEN_SECRET;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};
use service::{PlatformHint, Service};

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// The sealed credential's name for a service: `<service>.token` (`inference.token` for
/// inference, the same name every inference caller already used).
fn credential_name(service: &str) -> String {
    if service == service::INFERENCE {
        INFERENCE_TOKEN_SECRET.to_owned()
    } else {
        format!("{service}.token")
    }
}

/// The stored shape of one service: what `get` returns and `list` repeats.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ServiceEndpointView {
    /// The vocabulary key.
    pub service: String,
    /// Which leg won: `tenant | env | platform | unconfigured`.
    pub source: String,
    /// The destination the engine will call, from the tenant row or the environment only.
    pub resolved_url: Option<String>,
    /// Whether the sealed `<service>.token` exists.
    pub credential_present: bool,
    /// The verified platform URL a tenant may adopt, where one exists.
    pub platform_default_url: Option<String>,
    /// The closed provider settings registered with the destination, where any
    /// (conveyor#2030).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<Value>,
}

/// One row per tenant-registrable service.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ServiceEndpointListOut {
    /// The registrable services, in vocabulary order.
    pub services: Vec<ServiceEndpointView>,
}

/// Name one service.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ServiceIn {
    /// The service key (`inference`, `tts`, ...); `llm` normalises to `inference`.
    pub service: String,
}

/// Register or replace one service destination, and optionally its credential and settings.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetServiceEndpointIn {
    /// The service key (`inference`, `tts`, ...); `llm` normalises to `inference`.
    pub service: String,
    /// The base URL the engine appends the service path to. `https` only, no userinfo.
    pub destination_url: String,
    /// A bearer to seal under `<service>.token`; omitted leaves the existing credential alone.
    /// The value is never returned, logged or outboxed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-secret" = true))]
    pub credential: Option<String>,
    /// The closed per-service provider settings (`model`, `voice`, ...) to store with the
    /// destination; omitted leaves the stored settings alone. An unknown key is a 422.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<Value>,
    /// Remove the sealed `<service>.token` and keep the destination. Refused together with a
    /// new `credential` (conveyor#2030).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_credential: Option<bool>,
}

/// The write acknowledgement: the service, the source it now resolves from, and whether a
/// credential is sealed. It has no field that could carry the credential's value.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SetServiceEndpointOut {
    /// The vocabulary key the write normalised to.
    pub service: String,
    /// Which leg now wins: `tenant` after a set.
    pub source: String,
    /// Whether the sealed `<service>.token` exists.
    pub credential_present: bool,
}

/// Resolve a caller-named key to a tenant-registrable service row.
fn registrable(raw: &str) -> Result<&'static Service, ActionError> {
    let key = service::normalise(raw);
    let Some(found) = service::lookup(key) else {
        return Err(invalid(
            "service",
            "unknown_service",
            format!("{raw:?} is not a service key"),
        ));
    };
    if !found.tenant_registrable {
        return Err(invalid(
            "service",
            "not_registrable",
            format!("{key:?} is deployment-only and cannot be registered by a tenant"),
        ));
    }
    Ok(found)
}

/// Validate the destination the engine will append a path to.
///
/// `http::Uri` rather than a request client: this is shape validation, and a parser that builds a
/// request would be exactly the second transport the externals rule forbids.
fn destination_input(raw: &str) -> Result<String, ActionError> {
    let text = raw.trim();
    if text.is_empty() || text.chars().any(char::is_whitespace) {
        return Err(invalid(
            "destination_url",
            "invalid_url",
            "must be an absolute https URL with no whitespace",
        ));
    }
    let uri: http::Uri = text.parse().map_err(|_| {
        invalid(
            "destination_url",
            "invalid_url",
            "must be an absolute https URL",
        )
    })?;
    if uri.scheme_str() != Some("https") {
        return Err(invalid(
            "destination_url",
            "invalid_url",
            "must use https; a tenant destination is never plaintext",
        ));
    }
    let Some(authority) = uri.authority() else {
        return Err(invalid(
            "destination_url",
            "invalid_url",
            "must name a host",
        ));
    };
    if authority.as_str().contains('@') {
        return Err(invalid(
            "destination_url",
            "credential_in_url",
            "must not embed a credential; use the credential field",
        ));
    }
    if uri.path_and_query().and_then(|part| part.query()).is_some() {
        return Err(invalid(
            "destination_url",
            "invalid_url",
            "must not carry a query",
        ));
    }
    Ok(text.to_owned())
}

/// Which leg wins for this service, and the URL it resolves to.
fn resolved(found: &Service, tenant_url: Option<String>) -> (String, Option<String>) {
    match tenant_url {
        Some(url) => ("tenant".to_owned(), Some(url)),
        None => {
            let env_url = found
                .env_var
                .and_then(|_| crate::invoke::service_url(found.key));
            match env_url {
                Some(url) => ("env".to_owned(), Some(url)),
                None => match found.platform_hint {
                    Some(PlatformHint::Url(_)) => ("platform".to_owned(), None),
                    Some(PlatformHint::DeploymentDefault) | None => {
                        ("unconfigured".to_owned(), None)
                    }
                },
            }
        }
    }
}

/// The platform URL a `get` may advertise: only a verified hint, never the deployment default.
fn platform_url(found: &Service) -> Option<String> {
    match found.platform_hint {
        Some(PlatformHint::Url(url)) => Some(url.to_owned()),
        Some(PlatformHint::DeploymentDefault) | None => None,
    }
}

/// Validate the closed provider settings against the service's declared key set.
///
/// `None` means "leave the stored settings untouched". Every unknown or malformed key is
/// refused by name with a 422, so a typo is a visible refusal rather than a silent no-op
/// (conveyor#2030, CR-M5T-008). A key that declares a closed value set (the video provider
/// dialect, conveyor#2106) accepts only its listed values and refuses anything else by name.
fn settings_input(found: &Service, raw: Option<Value>) -> Result<Option<Value>, ActionError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let Value::Object(map) = value else {
        return Err(invalid(
            "settings",
            "invalid_settings",
            "must be an object of the service's closed setting keys",
        ));
    };
    let mut errors = Vec::new();
    for (key, value) in &map {
        if !found.settings.contains(&key.as_str()) {
            errors.push(FieldError {
                field: format!("settings.{key}"),
                code: "unknown_setting".to_owned(),
                detail: format!(
                    "{key:?} is not a setting {service} defines; the closed set is [{}]",
                    found.settings.join(", "),
                    service = found.key
                ),
            });
            continue;
        }
        let closed_values = found
            .setting_values
            .iter()
            .find(|(setting, _)| *setting == key.as_str())
            .map(|(_, values)| *values);
        match value {
            Value::String(text) if !text.trim().is_empty() && text.chars().count() <= 200 => {
                if let Some(values) = closed_values
                    && !values.contains(&text.as_str())
                {
                    errors.push(FieldError {
                        field: format!("settings.{key}"),
                        code: "invalid_setting".to_owned(),
                        detail: format!("{key:?} must be one of [{}]", values.join(", ")),
                    });
                }
            }
            _ => errors.push(FieldError {
                field: format!("settings.{key}"),
                code: "invalid_setting".to_owned(),
                detail: "must be a non-empty string of at most 200 characters".to_owned(),
            }),
        }
    }
    if !errors.is_empty() {
        return Err(ActionError::invalid_input(errors));
    }
    Ok(Some(Value::Object(map)))
}

/// Build one service's view from the row, the environment, the hint and the sealed name.
async fn view(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    found: &Service,
) -> Result<ServiceEndpointView, ActionError> {
    let tenant_url = store::tenant_service_endpoint::destination(&mut *conn, ctx.tenant, found.key)
        .await
        .map_err(|error| {
            tracing::error!(%error, service = found.key, action = ctx.action, "read the service endpoint");
            ActionError::internal()
        })?;
    let settings = store::tenant_service_endpoint::settings(&mut *conn, ctx.tenant, found.key)
        .await
        .map_err(|error| {
            tracing::error!(%error, service = found.key, action = ctx.action, "read the service settings");
            ActionError::internal()
        })?;
    let (source, resolved_url) = resolved(found, tenant_url);
    let credential_present =
        store::secret::exists_named_tx(&mut *conn, ctx.tenant, &credential_name(found.key))
            .await
            .map_err(|error| {
                tracing::error!(%error, service = found.key, action = ctx.action, "check the service credential");
                ActionError::internal()
            })?;
    Ok(ServiceEndpointView {
        service: found.key.to_owned(),
        source,
        resolved_url,
        credential_present,
        platform_default_url: platform_url(found),
        settings,
    })
}

/// Register the destination, and optionally the credential, for the caller's tenant.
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
    input: SetServiceEndpointIn,
) -> Result<HandlerOutput<SetServiceEndpointOut>, ActionError> {
    let found = registrable(&input.service)?;
    let destination = destination_input(&input.destination_url)?;
    let settings = settings_input(found, input.settings)?;
    let clear_credential = input.clear_credential.unwrap_or(false);
    if clear_credential && input.credential.is_some() {
        return Err(invalid(
            "clear_credential",
            "conflict",
            "clear_credential cannot be combined with a new credential",
        ));
    }
    let name = credential_name(found.key);

    let mut credential_present =
        store::secret::exists_named_tx(&mut *tx, ctx.tenant, &name)
            .await
            .map_err(|error| {
                tracing::error!(%error, service = found.key, action = ctx.action, "check the service credential");
                ActionError::internal()
            })?;

    let mut credential_updated = false;
    if let Some(credential) = input.credential.as_deref() {
        if credential.trim().is_empty() {
            return Err(invalid(
                "credential",
                "required",
                "must not be empty when present",
            ));
        }
        let existing = store::secret::list_secrets_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, service = found.key, action = ctx.action, "list the tenant's secrets");
                ActionError::internal()
            })?
            .into_iter()
            .find(|record| record.name == name);
        match existing {
            Some(record) => {
                let version =
                    Version::new(record.version.max(1) as u64).unwrap_or(Version::INITIAL);
                store::secret::rotate_secret_tx(
                    &mut *tx,
                    ctx.tenant,
                    record.id,
                    version,
                    credential.as_bytes(),
                )
                .await
                .map_err(|error| seal_failure(error, found.key, &ctx))?;
            }
            None => {
                store::secret::create_secret_tx(
                    &mut *tx,
                    ctx.tenant,
                    &name,
                    credential.as_bytes(),
                    "tenant",
                )
                .await
                .map_err(|error| seal_failure(error, found.key, &ctx))?;
            }
        }
        credential_present = true;
        credential_updated = true;
    } else if clear_credential {
        // Clear the sealed token and keep the destination (conveyor#2030): the endpoint is
        // configuration the tenant still owns; only the credential goes.
        let existing = store::secret::list_secrets_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, service = found.key, action = ctx.action, "list the tenant's secrets");
                ActionError::internal()
            })?
            .into_iter()
            .find(|record| record.name == name);
        if let Some(record) = existing {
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
        credential_present = false;
        credential_updated = true;
    }

    store::tenant_service_endpoint::set_destination(
        &mut *tx,
        ctx.tenant,
        found.key,
        &destination,
        settings.as_ref(),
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
        &destination,
        credential_updated,
        settings.is_some(),
        clear_credential,
    )
    .await?;

    Ok(HandlerOutput::ok(SetServiceEndpointOut {
        service: found.key.to_owned(),
        source: "tenant".to_owned(),
        credential_present,
    }))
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
    input: ServiceIn,
) -> Result<ServiceEndpointView, ActionError> {
    let found = registrable(&input.service)?;
    view(&mut *tx, &ctx, found).await
}

/// Every tenant-registrable service, one row each.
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
) -> Result<ServiceEndpointListOut, ActionError> {
    let rows = store::tenant_service_endpoint::list(&mut *tx, ctx.tenant)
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
        let row = rows.iter().find(|row| row.service == found.key);
        let tenant_url = row.map(|row| row.destination_url.clone());
        let (source, resolved_url) = resolved(found, tenant_url);
        let name = credential_name(found.key);
        services.push(ServiceEndpointView {
            service: found.key.to_owned(),
            source,
            resolved_url,
            credential_present: sealed.iter().any(|record| record.name == name),
            platform_default_url: platform_url(found),
            settings: row.and_then(|row| row.settings.clone()),
        });
    }
    Ok(ServiceEndpointListOut { services })
}

/// Remove one registration: the row and the sealed `<service>.token`.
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
    input: ServiceIn,
) -> Result<ServiceEndpointView, ActionError> {
    let found = registrable(&input.service)?;

    store::tenant_service_endpoint::delete_destination(&mut *tx, ctx.tenant, found.key)
        .await
        .map_err(|error| {
            tracing::error!(%error, service = found.key, action = ctx.action, "delete the service endpoint");
            ActionError::internal()
        })?;

    let name = credential_name(found.key);
    let existing = store::secret::list_secrets_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, service = found.key, action = ctx.action, "list the tenant's secrets");
            ActionError::internal()
        })?
        .into_iter()
        .find(|record| record.name == name);
    if let Some(record) = existing {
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

    let mut out = view(&mut *tx, &ctx, found).await?;
    out.credential_present = false;
    Ok(out)
}

/// The audit event: the service, the destination and whether the credential or settings moved
/// — never the credential's value.
#[allow(clippy::too_many_arguments)]
async fn emit_endpoint_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    service: &str,
    destination_url: &str,
    credential_updated: bool,
    settings_updated: bool,
    credential_cleared: bool,
) -> Result<(), ActionError> {
    let row = store::NewEvent {
        topic: format!("tenant_service_endpoint:{}", ctx.tenant),
        event_type: "service_endpoint.set".to_owned(),
        aggregate_type: "tenant_service_endpoint".to_owned(),
        aggregate_id: ctx.tenant.as_uuid(),
        payload: json!({
            "service": service,
            "destination_url": destination_url,
            "credential_updated": credential_updated,
            "credential_cleared": credential_cleared,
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Map;

    #[test]
    fn the_llm_alias_is_registrable_and_stored_as_inference() {
        assert_eq!(
            registrable("llm").expect("llm is registrable").key,
            "inference"
        );
        assert_eq!(
            credential_name(registrable("llm").expect("registrable").key),
            "inference.token"
        );
    }

    #[test]
    fn deployment_only_and_unknown_keys_are_refused() {
        assert_eq!(
            registrable("webscraper").unwrap_err().errors[0].code,
            "not_registrable"
        );
        assert_eq!(
            registrable("gpt").unwrap_err().errors[0].code,
            "unknown_service"
        );
    }

    #[test]
    fn the_destination_must_be_https_without_a_credential() {
        assert_eq!(
            destination_input("http://plain.example/v1")
                .unwrap_err()
                .errors[0]
                .code,
            "invalid_url"
        );
        assert_eq!(
            destination_input("https://user:pass@plain.example/v1")
                .unwrap_err()
                .errors[0]
                .code,
            "credential_in_url"
        );
        assert_eq!(
            destination_input("https://plain.example/v1?x=1")
                .unwrap_err()
                .errors[0]
                .code,
            "invalid_url"
        );
        assert_eq!(
            destination_input("https://plain.example/v1").expect("a valid destination"),
            "https://plain.example/v1"
        );
    }

    #[test]
    fn the_closed_settings_set_refuses_an_unknown_key_by_name() {
        let tts = registrable("tts").expect("tts is registrable");
        let accepted = settings_input(
            tts,
            Some(Value::Object(Map::from_iter([
                ("voice".to_owned(), Value::String("alloy".to_owned())),
                ("model".to_owned(), Value::String("tts-1".to_owned())),
            ]))),
        )
        .expect("voice and model are tts settings");
        assert_eq!(accepted, Some(json!({"voice": "alloy", "model": "tts-1"})));

        let unknown = settings_input(
            tts,
            Some(Value::Object(Map::from_iter([(
                "speed".to_owned(),
                Value::String("1.0".to_owned()),
            )]))),
        )
        .expect_err("speed is not a tts setting");
        assert_eq!(unknown.errors[0].field, "settings.speed");
        assert_eq!(unknown.errors[0].code, "unknown_setting");
        assert!(
            unknown.errors[0].detail.contains("speed"),
            "the refusal names the key"
        );

        let malformed = settings_input(
            tts,
            Some(Value::Object(Map::from_iter([(
                "voice".to_owned(),
                Value::Number(1.into()),
            )]))),
        )
        .expect_err("a non-string setting is refused");
        assert_eq!(malformed.errors[0].code, "invalid_setting");

        let laya = registrable("laya").expect("laya is registrable");
        assert_eq!(
            settings_input(
                laya,
                Some(Value::Object(Map::from_iter([(
                    "model".to_owned(),
                    Value::String("x".to_owned())
                )])))
            )
            .expect_err("laya defines no settings")
            .errors[0]
                .code,
            "unknown_setting"
        );

        // The video provider dialect is a closed value set (conveyor#2106): a listed dialect
        // round-trips and anything else is refused by name.
        let video = registrable("video_gen").expect("video_gen is registrable");
        assert_eq!(
            settings_input(video, Some(json!({"provider": "runway", "model": "gen-3"})))
                .expect("runway is a video provider dialect"),
            Some(json!({"provider": "runway", "model": "gen-3"}))
        );
        let unknown_provider = settings_input(video, Some(json!({"provider": "kling-pro"})))
            .expect_err("kling-pro is not a listed video provider dialect");
        assert_eq!(unknown_provider.errors[0].field, "settings.provider");
        assert_eq!(unknown_provider.errors[0].code, "invalid_setting");
        assert!(
            unknown_provider.errors[0].detail.contains("provider"),
            "the refusal names the key"
        );
        assert!(
            unknown_provider.errors[0].detail.contains("runway"),
            "the refusal lists the closed set"
        );
    }
}
