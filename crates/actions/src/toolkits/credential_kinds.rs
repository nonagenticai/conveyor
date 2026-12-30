#![forbid(unsafe_code)]
//! What kind of secret each enabled tool binding names — never the secret (RQ-07, AS-25 svc-25.4).
//!
//! A call sends exactly the secret its binding names or is refused, so an operator needs to know
//! before a rollout which bindings name something that is not a bearer token. This answers that
//! from the same decision the engine makes, so nobody has to open a secret or query the database
//! by hand. A row carries names and kinds only: no value, length, prefix or hash.
//!
//! It says what the binding and the secret allow. It calls nothing, so it does not say whether the
//! destination accepts the token, whether a minted token has expired, or whether an alias is
//! quarantined after refusals.

use std::collections::BTreeMap;

use conveyor_domain::TenantId;
use conveyor_store as store;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::bound_credential;
use crate::integrations::strata_dependency::StrataService;
use crate::invoke::{bearer_and_source_from_secret, uncatalogued_base};
use crate::service_endpoint::service as catalogue;
use crate::spec::HandlerRef;

/// How many bindings one read returns; the report reads every page.
const PAGE: i64 = 200;

/// What a sealed secret holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialKind {
    /// A plain token.
    RawBearer,
    /// A `{"token": …, "source": "licences"}` envelope this deployment minted.
    MintedEnvelope,
    /// A `{"token": …}` envelope from another source.
    TokenEnvelope,
    /// A GitHub App credential.
    AppJson,
    /// Anything else that holds no bearer token: a key, another document, an empty value.
    NoBearer,
    /// The tenant has no secret with that name.
    Missing,
    /// The secret exists and cannot be opened.
    Unreadable,
}

impl CredentialKind {
    /// The kind of an opened secret. The bytes are consumed here.
    fn of(bytes: Vec<u8>) -> Self {
        let document = serde_json::from_slice::<Value>(&bytes)
            .ok()
            .filter(Value::is_object);
        match bearer_and_source_from_secret(bytes) {
            Some((_, Some(source))) if source == "licences" => Self::MintedEnvelope,
            Some(_) if document.is_some() => Self::TokenEnvelope,
            Some(_) => Self::RawBearer,
            None if document.is_some_and(|value| value.get("app_id").is_some()) => Self::AppJson,
            None => Self::NoBearer,
        }
    }
}

/// What a call through the binding does with that secret.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CallVerdict {
    /// The binding names no credential and the toolkit does not need one; the tool's own rule
    /// applies.
    NoAlias,
    /// The named secret is sent.
    Sent,
    /// Sent only at the deployment's standard HTTPS destination of the service, else refused. A
    /// service whose configured address is known not to be that destination is `Refused` instead:
    /// the coding service, which conveyor calls at an in-cluster address, is the usual case.
    StandardDestinationOnly,
    /// The call is refused: the secret cannot be used, or the toolkit requires a credential and
    /// the binding names none.
    Refused,
}

/// One enabled binding.
#[derive(Clone, Debug, Serialize)]
pub struct BindingCredential {
    /// The binding.
    pub binding_id: Uuid,
    /// The toolkit's callable prefix.
    pub toolkit_key: String,
    /// The pinned toolkit version.
    pub toolkit_version: i64,
    /// The name of the sealed secret.
    pub credential_alias: Option<String>,
    /// What that secret holds; absent when the binding names none.
    pub kind: Option<CredentialKind>,
    /// What a call does with it.
    pub call: CallVerdict,
}

/// Every enabled binding of `tenant`, newest first, with the kind of secret it names.
///
/// The transaction is read-only and nothing is called.
pub async fn report(
    pool: &sqlx::PgPool,
    tenant: TenantId,
) -> Result<Vec<BindingCredential>, String> {
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| format!("begin the read: {error}"))?;
    let mut rows = Vec::new();
    let mut cursor = None;
    let mut elsewhere = BTreeMap::new();
    loop {
        let page =
            store::tool::bindings_list(&mut tx, tenant, None, None, None, Some(true), cursor, PAGE)
                .await
                .map_err(|error| format!("read the bindings: {error}"))?;
        cursor = page.last().map(|row| (row.created_at, row.id));
        for binding in page {
            let (kind, call) = match binding.credential_alias.as_deref() {
                None => {
                    let toolkit = store::tool::toolkit_by_id(&mut tx, tenant, binding.toolkit_id)
                        .await
                        .map_err(|error| format!("read the toolkit: {error}"))?;
                    // A toolkit that is gone cannot be called either.
                    let refused = toolkit
                        .is_none_or(|row| bound_credential::requires_alias(&row.auth_adapter));
                    let call = if refused {
                        CallVerdict::Refused
                    } else {
                        CallVerdict::NoAlias
                    };
                    (None, call)
                }
                Some(alias) => {
                    let kind = kind_of(&mut tx, tenant, alias).await?;
                    let tools = store::tool::tools_of(&mut tx, tenant, binding.toolkit_id)
                        .await
                        .map_err(|error| format!("read the toolkit's tools: {error}"))?;
                    let handlers: Vec<Option<&HandlerRef>> = tools
                        .iter()
                        .map(|tool| crate::registry().get(&tool.handler_action))
                        .map(|spec| spec.map(|spec| &spec.handler))
                        .collect();
                    let mut call = verdict(handlers.iter().copied(), alias, kind);
                    if call == CallVerdict::StandardDestinationOnly
                        && any_elsewhere(pool, tenant, &handlers, &mut elsewhere).await
                    {
                        call = CallVerdict::Refused;
                    }
                    (Some(kind), call)
                }
            };
            rows.push(BindingCredential {
                binding_id: binding.id,
                toolkit_key: binding.toolkit_key,
                toolkit_version: binding.toolkit_version,
                credential_alias: binding.credential_alias,
                kind,
                call,
            });
        }
        if cursor.is_none() {
            break;
        }
    }
    let _ = tx.rollback().await;
    Ok(rows)
}

async fn kind_of(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    alias: &str,
) -> Result<CredentialKind, String> {
    use store::secret::SecretError;
    match store::secret::open_named_tx(conn, tenant, alias).await {
        Ok(bytes) => Ok(CredentialKind::of(bytes)),
        Err(SecretError::NotFound) => Ok(CredentialKind::Missing),
        Err(SecretError::Undecryptable | SecretError::UnknownKeyId(_)) => {
            Ok(CredentialKind::Unreadable)
        }
        // Without the sealing key, or without the database, every row would read as a bad secret.
        Err(error) => Err(format!("open the secret {alias:?}: {error}")),
    }
}

/// Whether a tool's service has a configured address that is not its standard HTTPS destination.
///
/// Catalogued services resolve their address by their own rules and stay undecided here, as does a
/// service with no address. `known` keeps the answer per service across the bindings.
async fn any_elsewhere(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    handlers: &[Option<&HandlerRef>],
    known: &mut BTreeMap<String, bool>,
) -> bool {
    for handler in handlers.iter().flatten() {
        let HandlerRef::External { service, .. } = handler else {
            continue;
        };
        if catalogue::lookup(service).is_some() {
            continue;
        }
        let elsewhere = match known.get(&**service) {
            Some(elsewhere) => *elsewhere,
            None => {
                let elsewhere =
                    uncatalogued_base(pool, tenant, service)
                        .await
                        .is_some_and(|base| {
                            !catalogue::is_deployment_standard_destination(service, &base)
                        });
                known.insert(service.to_string(), elsewhere);
                elsewhere
            }
        };
        if elsewhere {
            return true;
        }
    }
    false
}

/// The strictest answer over the toolkit's tools.
fn verdict<'a>(
    handlers: impl Iterator<Item = Option<&'a HandlerRef>>,
    alias: &str,
    kind: CredentialKind,
) -> CallVerdict {
    let mut verdict = CallVerdict::Sent;
    for handler in handlers {
        // A tool whose action this build does not have is refused by the broker.
        let Some(handler) = handler else {
            return CallVerdict::Refused;
        };
        match one(handler, alias, kind) {
            CallVerdict::Refused => return CallVerdict::Refused,
            CallVerdict::StandardDestinationOnly => {
                verdict = CallVerdict::StandardDestinationOnly;
            }
            CallVerdict::Sent | CallVerdict::NoAlias => {}
        }
    }
    verdict
}

fn one(handler: &HandlerRef, alias: &str, kind: CredentialKind) -> CallVerdict {
    if !bound_credential::carries_alias(handler) {
        return CallVerdict::Refused;
    }
    // A destination the tenant registered takes a plain token only.
    let registered = matches!(handler, HandlerRef::ToolDestination);
    // The retrieval services mint the credential of their own name when it is not sealed.
    let mints = |service: StrataService| {
        matches!(handler, HandlerRef::External { service: named, .. } if **named == *service.key())
            && alias == service.secret_name()
    };
    match kind {
        CredentialKind::RawBearer => CallVerdict::Sent,
        CredentialKind::TokenEnvelope if !registered => CallVerdict::Sent,
        CredentialKind::MintedEnvelope if !registered => CallVerdict::StandardDestinationOnly,
        CredentialKind::Missing if mints(StrataService::Rag) || mints(StrataService::Ingest) => {
            CallVerdict::StandardDestinationOnly
        }
        _ => CallVerdict::Refused,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // @verify=T13.RQ07.14
    #[test]
    fn a_secret_is_classified_by_what_the_engine_would_send() {
        for (value, kind) in [
            ("plain-token", CredentialKind::RawBearer),
            (
                r#"{"token":"t","source":"licences"}"#,
                CredentialKind::MintedEnvelope,
            ),
            (r#"{"token":"t"}"#, CredentialKind::TokenEnvelope),
            (
                r#"{"app_id":1,"installation_id":2}"#,
                CredentialKind::AppJson,
            ),
            (r#"{"token":""}"#, CredentialKind::NoBearer),
            (r#"["t"]"#, CredentialKind::NoBearer),
            ("  ", CredentialKind::NoBearer),
        ] {
            assert_eq!(
                CredentialKind::of(value.as_bytes().to_vec()),
                kind,
                "{value}"
            );
        }
    }
}
