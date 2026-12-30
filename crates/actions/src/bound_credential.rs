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

use conveyor_domain::TenantId;
use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::strata_dependency::{
    StrataDependency, StrataService, TokenOrigin, resolve_actor, resolve_strata_destination,
};
use crate::invoke::{ActionError, bearer_and_source_from_secret, strata_dependency_action_error};
use crate::spec::FieldError;

/// The `errors[].field` every refusal here carries.
const FIELD: &str = "credential_alias";
/// The binding names a secret that cannot serve this call: the operator repairs the binding.
const NOT_READY: &str = "tool_not_ready";
/// The secret exists and cannot be opened: an outage of the credential.
const UNAVAILABLE: &str = "credential_unavailable";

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
