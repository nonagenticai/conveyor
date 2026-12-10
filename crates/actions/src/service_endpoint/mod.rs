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
//! order the engine applies (`invoke::tenant_service_url`). `get` and `list` report which leg
//! won (`tenant`, `env`, `platform` for a verified hint applied as the default, or
//! `unconfigured`) and advertise a platform URL only where one is verified.
//!
//! The legacy `llm` alias normalises to `inference` at this boundary, so it is never stored.

pub mod service;

use conveyor_domain::Version;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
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

/// Register or replace one service destination, and optionally its credential.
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
        None => match crate::invoke::service_url(found.key) {
            Some(url) => ("env".to_owned(), Some(url)),
            None => match found.platform_hint {
                Some(PlatformHint::Url(_)) => ("platform".to_owned(), None),
                Some(PlatformHint::DeploymentDefault) | None => ("unconfigured".to_owned(), None),
            },
        },
    }
}

/// The platform URL a `get` may advertise: only a verified hint, never the deployment default.
fn platform_url(found: &Service) -> Option<String> {
    match found.platform_hint {
        Some(PlatformHint::Url(url)) => Some(url.to_owned()),
        Some(PlatformHint::DeploymentDefault) | None => None,
    }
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
    }

    store::tenant_service_endpoint::set_destination(
        &mut *tx,
        ctx.tenant,
        found.key,
        &destination,
        ctx.actor_id,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, service = found.key, action = ctx.action, "write the service endpoint");
        ActionError::internal()
    })?;

    emit_endpoint_event(&mut *tx, &ctx, found.key, &destination, credential_updated).await?;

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
        let tenant_url = rows
            .iter()
            .find(|row| row.service == found.key)
            .map(|row| row.destination_url.clone());
        let (source, resolved_url) = resolved(found, tenant_url);
        let name = credential_name(found.key);
        services.push(ServiceEndpointView {
            service: found.key.to_owned(),
            source,
            resolved_url,
            credential_present: sealed.iter().any(|record| record.name == name),
            platform_default_url: platform_url(found),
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

/// The audit event: the service, the destination and whether the credential moved — never the
/// credential's value.
async fn emit_endpoint_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    service: &str,
    destination_url: &str,
    credential_updated: bool,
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
}
