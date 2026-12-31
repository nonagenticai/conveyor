#![forbid(unsafe_code)]
//! The one decision about a credential a tool binding names (RQ-07, AS-25 svc-25.4).
//!
//! `tool_binding.credential_alias` names one sealed tenant secret. A call made for that binding
//! either carries exactly that secret, or is refused by name before anything is sent. It never
//! falls through to `<service>.token` or to the action's declared `auth`: those are credentials the
//! binding did not grant, and a call that used one would look healthy.
//!
//! The external-call engine asks here at the moment it selects the bearer, and the broker
//! recognises the same refusal with [`is_refusal`]. There is no second check elsewhere that could
//! reach a different answer.
//!
//! Only a handler that puts the secret on a request can keep that promise. A compiled in-process
//! handler (the internal toolkits: `ops`, `media_production`, `erp`, `youtube`, `research`) never
//! sees the alias and opens whatever service credential it needs itself. An alias there would name
//! one secret while the work used another, so [`carries_alias`] says no, the engine refuses the
//! call ([`not_carried`]) and `tool_bindings.create|update` refuse the grant.

use conveyor_domain::TenantId;
use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::strata_dependency::{
    StrataDependency, StrataService, TokenOrigin, resolve_actor, resolve_strata_destination,
};
use crate::invoke::{ActionError, bearer_and_source_from_secret, strata_dependency_action_error};
use crate::spec::{FieldError, HandlerRef};

/// The `errors[].field` every refusal here carries.
const FIELD: &str = "credential_alias";
/// The binding names a secret that cannot serve this call: the operator repairs the binding.
const NOT_READY: &str = "tool_not_ready";
/// The secret exists and cannot be opened: an outage of the credential.
const UNAVAILABLE: &str = "credential_unavailable";
/// The `errors[].code` for an alias on a handler that never sends one.
pub(crate) const NOT_CARRIED: &str = "not_used_by_tool";

/// The credential an alias resolved to.
pub(crate) struct BoundCredential {
    /// The bearer to send.
    pub(crate) token: String,
    /// The sealed envelope's `source`, when it records one (`licences` for a minted token).
    pub(crate) source: Option<String>,
}

/// Open exactly the secret `alias` names, or refuse by name.
///
/// `accepts_minted` says whether the resolved destination may receive a minted `licences`
/// envelope; only the deployment's own standard URL for the service may.
pub(crate) async fn open(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
    alias: &str,
    accepts_minted: bool,
) -> Result<BoundCredential, ActionError> {
    let bytes = match store::secret::open_named_tx(&mut *conn, tenant, alias).await {
        Ok(bytes) => bytes,
        Err(store::secret::SecretError::NotFound) => {
            return Err(refusal(
                action,
                alias,
                "not_found",
                "this tenant has no sealed secret with that name",
            ));
        }
        Err(error) => {
            tracing::error!(%error, action, alias, "open the binding's credential");
            return Err(ActionError::new(
                503,
                UNAVAILABLE,
                format!("{action}: the sealed secret {alias:?} the binding names cannot be opened"),
            )
            .with_errors(vec![field(
                "unavailable",
                format!("{alias:?} cannot be opened"),
            )]));
        }
    };
    let Some((token, source)) = bearer_and_source_from_secret(bytes) else {
        return Err(refusal(
            action,
            alias,
            "not_a_bearer_token",
            "it does not hold a bearer token (a GitHub App credential, a key or an incomplete \
             envelope is never sent)",
        ));
    };
    if source.as_deref() == Some("licences") && !accepts_minted {
        return Err(refusal(
            action,
            alias,
            "minted_token_not_allowed",
            "it holds a minted licence token, which is valid only for the deployment's standard \
             HTTPS destination of this service, and this call goes elsewhere",
        ));
    }
    Ok(BoundCredential { token, source })
}

/// Resolve a strata destination with exactly the secret `alias` names.
///
/// For an alias other than the service's own `<service>.token`: that name follows the uniform
/// strata rule (the sealed secret, or the deployment's minted token for the deployment URL), which
/// is what the credential of that name means.
pub(crate) async fn strata(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: StrataService,
    subject: Option<Uuid>,
    action: &str,
    alias: &str,
) -> Result<(StrataDependency, Option<String>), ActionError> {
    let destination = resolve_strata_destination(&mut *conn, tenant, service)
        .await
        .map_err(|error| strata_dependency_action_error(error, action))?;
    let credential = open(
        &mut *conn,
        tenant,
        action,
        alias,
        destination.accepts_minted_envelope,
    )
    .await?;
    Ok((
        StrataDependency {
            service,
            base_url: destination.base_url,
            token: credential.token,
            url_origin: destination.url_origin,
            token_origin: TokenOrigin::BoundAlias,
            actor: resolve_actor(subject),
        },
        credential.source,
    ))
}

/// Whether `error` is a refusal made here: no call was made and no credential was sent.
pub(crate) fn is_refusal(error: &ActionError) -> bool {
    matches!(error.code, NOT_READY | UNAVAILABLE)
        && error.errors.iter().any(|error| error.field == FIELD)
}

/// Whether a call dispatched to `handler` sends the credential its binding names.
///
/// The match is exhaustive on purpose: a new kind of handler has to state its answer here.
pub(crate) fn carries_alias(handler: &HandlerRef) -> bool {
    match handler {
        // `invoke_external` and `invoke_destination` send exactly the named secret or refuse.
        HandlerRef::External { .. } | HandlerRef::ToolDestination => true,
        HandlerRef::Internal(_)
        | HandlerRef::Detached(_)
        | HandlerRef::Workflow
        | HandlerRef::Broker => false,
    }
}

/// Whether a toolkit with this `auth_adapter` can only be called through a binding that names a
/// credential. The broker refuses the call otherwise.
pub(crate) fn requires_alias(auth_adapter: &str) -> bool {
    auth_adapter != "none"
}

/// The refusal for a binding whose alias `action` would ignore.
pub(crate) fn not_carried(action: &str, alias: &str) -> ActionError {
    let reason = not_carried_reason(action);
    ActionError::new(
        409,
        NOT_READY,
        format!(
            "{action}: the binding names credential_alias {alias:?} and {reason}. Nothing was \
             run: clear tool_binding.credential_alias (tool_bindings.update with \
             clear_credential_alias)"
        ),
    )
    .with_errors(vec![field(NOT_CARRIED, format!("{alias:?}: {reason}"))])
}

/// Why an alias on `action` is refused, for the call and for the grant alike.
pub(crate) fn not_carried_reason(action: &str) -> String {
    format!(
        "{action} runs inside this service, where it uses the service's own credentials and \
         never the one a binding names"
    )
}

fn refusal(action: &str, alias: &str, code: &str, reason: &str) -> ActionError {
    ActionError::new(
        409,
        NOT_READY,
        format!(
            "{action}: the binding names credential_alias {alias:?} and {reason}. No other \
             credential was tried: seal a usable secret under that name, or point \
             tool_binding.credential_alias at one"
        ),
    )
    .with_errors(vec![field(code, format!("{alias:?}: {reason}"))])
}

fn field(code: &str, detail: String) -> FieldError {
    FieldError {
        field: FIELD.to_owned(),
        code: code.to_owned(),
        detail,
    }
}
