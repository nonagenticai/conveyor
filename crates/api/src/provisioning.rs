//! The ONE tenant-provisioning sequence, shared by the super-admin Platform routes and the
//! signup approval path (conveyor#2441 P4).
//!
//! The sequence is the one `routes/platform.rs` documented:
//!
//! 1. find-or-create the Keycloak user in realm `conveyor` (idempotent by email);
//! 2. `POST /api/provision` with a DETERMINISTIC idempotency key (email + slug);
//! 3. converge the local rows through [`conveyor_store::platform::create`];
//! 4. seal any licence bearer returned ONCE by the provisioning mint as the tenant's
//!    `licence.token` secret (an idempotent replay returns no token and is a no-op — the
//!    bearer is NOT consume-on-first-use);
//! 5. send ONE `UPDATE_PASSWORD` email when the caller asks for it;
//! 6. sync the conveyor entitlement when the caller asks for it;
//! 7. install the tenant's built-in catalogue and verify its schedulability.
//!
//! A failure before step 3 leaves no local row. A failure after it leaves a valid tenant
//! whose retry converges.

use axum::http::StatusCode;
use conveyor_auth::{ProvisionRequest, ProvisionResult, ServiceError};
use conveyor_domain::TenantId;
use uuid::Uuid;

use crate::error::ApiError;
use crate::state::AppState;

/// What happened to the one-time licence bearer returned by provisioning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LicenceTokenState {
    /// The mint returned a raw bearer and this run sealed it as `licence.token`.
    Sealed,
    /// The mint returned a bearer but the tenant already had a `licence.token` secret.
    AlreadyPresent,
    /// The mint returned no bearer (an idempotent replay): nothing to store.
    NotReturned,
}

/// One provisioning run's outcome.
pub(crate) struct Provisioned {
    pub tenant: TenantId,
    pub kc_user_id: Uuid,
    pub result: ProvisionResult,
    pub email_sent: bool,
    pub licence_token: LicenceTokenState,
}

/// The inputs of one provisioning run.
pub(crate) struct ProvisionInput<'a> {
    pub name: &'a str,
    pub slug: &'a str,
    pub email: &'a str,
    pub admin_name: &'a str,
    /// The acting `app_user.id`, or `None` for the service (signup approval).
    pub actor: Option<Uuid>,
    pub request_id: Option<&'a str>,
    /// Adopt an existing tenant id (the Platform retry route) instead of provisioning's id.
    pub adopt_tenant: Option<TenantId>,
    /// Send the one `UPDATE_PASSWORD` email.
    pub send_email: bool,
    /// Fetch `/licenses/active` and upsert the local entitlement.
    pub sync_licence: bool,
}

/// Provision (or converge) a tenant through the shared sequence.
pub(crate) async fn provision_tenant(
    state: &AppState,
    input: ProvisionInput<'_>,
) -> Result<Provisioned, ApiError> {
    let provisioning = state
        .services
        .provisioning
        .as_ref()
        .ok_or_else(|| ApiError::service_unavailable("provisioning is not configured"))?;
    let keycloak = state
        .services
        .keycloak
        .as_ref()
        .ok_or_else(|| ApiError::service_unavailable("keycloak admin is not configured"))?;

    let user = keycloak
        .ensure_user(input.email, input.admin_name)
        .await
        .map_err(service_error)?;
    let request = ProvisionRequest::new(input.email, input.admin_name, input.slug, user.id)
        .map_err(service_error)?;
    let result = provisioning
        .provision(&request)
        .await
        .map_err(service_error)?;
    let tenant = match input.adopt_tenant {
        Some(tenant) => tenant,
        None => result.tenant().map_err(|error| {
            ApiError::internal(format!(
                "provisioning returned an unusable tenant id: {error}"
            ))
        })?,
    };

    conveyor_store::platform::create(
        &state.pool,
        conveyor_store::platform::NewTenant {
            tenant,
            slug: input.slug,
            name: input.name,
            email: input.email,
            display_name: input.admin_name,
            actor: input.actor,
            request_id: input.request_id,
        },
    )
    .await
    .map_err(platform_error)?;

    let licence_token = seal_licence_token(state, tenant, &result).await?;

    let email_sent = if input.send_email {
        match keycloak.send_update_password_email(user.id).await {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(%error, "the set-password email failed; the tenant is still usable");
                false
            }
        }
    } else {
        false
    };

    // The licence row is the synced, authoritative value — never hand-written here. A failure is
    // not fatal: the tenant exists and the periodic `licence.sync` retries.
    if input.sync_licence {
        if let Some(sync) = &state.services.licence_sync {
            match sync.fetch(tenant, &state.config.app_key).await {
                Ok(outcome) => {
                    let update = conveyor_store::licence::LicenceUpsert {
                        status: outcome.status,
                        expires_at: outcome.expires_at,
                        raw: outcome.raw,
                    };
                    if let Err(error) = conveyor_store::licence::upsert(
                        &state.pool,
                        tenant,
                        &state.config.app_key,
                        &update,
                    )
                    .await
                    {
                        tracing::warn!(
                            %error,
                            "licence upsert after provisioning failed; the job will retry"
                        );
                    }
                }
                Err(error) => {
                    tracing::warn!(
                        %error,
                        "licence sync after provisioning failed; the job will retry"
                    );
                }
            }
        }
    }

    install_tenant_catalogue(state, tenant).await?;

    Ok(Provisioned {
        tenant,
        kc_user_id: user.id,
        result,
        email_sent,
        licence_token,
    })
}

/// Seal the raw licence bearer provisioning returns once at mint as `licence.token`.
///
/// A replay returns `token: null` and changes nothing; an existing secret is kept (never
/// overwritten), so a repeat provisioning/mint is an idempotent no-op rather than a consume.
async fn seal_licence_token(
    state: &AppState,
    tenant: TenantId,
    result: &ProvisionResult,
) -> Result<LicenceTokenState, ApiError> {
    let Some(raw) = result
        .app_license()
        .and_then(|grant| grant.token.as_deref())
        .map(str::trim)
        .filter(|token| !token.is_empty())
    else {
        return Ok(LicenceTokenState::NotReturned);
    };
    let mut tx = conveyor_store::begin_scoped(&state.pool, tenant).await?;
    let outcome =
        if conveyor_store::secret::exists_named_tx(&mut tx, tenant, "licence.token").await? {
            LicenceTokenState::AlreadyPresent
        } else {
            conveyor_store::secret::create_secret_tx(
                &mut tx,
                tenant,
                "licence.token",
                raw.as_bytes(),
                "tenant",
            )
            .await
            .map_err(secret_error)?;
            LicenceTokenState::Sealed
        };
    tx.commit().await?;
    Ok(outcome)
}

/// Install the tenant's built-in catalogue (vocabulary, prompts, default process catalogue)
/// through the one store helper the admin installer calls too (#2692), then verify the tenant
/// readiness read reports it schedulable: no missing default schedule, published process
/// catalogue or active prompt catalogue.
pub(crate) async fn install_tenant_catalogue(
    state: &AppState,
    tenant: TenantId,
) -> Result<(), ApiError> {
    conveyor_store::seed::install_tenant_catalogue(&state.pool, tenant)
        .await
        .map_err(|error| {
            ApiError::internal(format!(
                "the tenant's catalogue did not install; retry converges the gap: {error}"
            ))
        })?;
    let readiness = conveyor_store::tenant_readiness::read(&state.pool, tenant)
        .await
        .map_err(|error| ApiError::internal(error.to_string()))?
        .ok_or_else(|| ApiError::internal("the tenant row vanished after provisioning"))?;
    if !readiness.schedulable {
        return Err(ApiError::internal(format!(
            "the tenant is not schedulable after provisioning; missing gaps: {:?}; retry converges the gap",
            readiness.gaps
        )));
    }
    Ok(())
}

/// Map a Platform store refusal to the API problem.
pub(crate) fn platform_error(error: conveyor_store::platform::PlatformError) -> ApiError {
    use conveyor_store::platform::PlatformError as E;
    match error {
        E::SlugTaken(slug) => {
            ApiError::conflict(format!("a tenant with slug {slug:?} already exists"))
        }
        E::EmailNotHuman => {
            ApiError::unprocessable("that email belongs to an agent or service principal")
        }
        E::NotFound => ApiError::not_found("tenant"),
        E::Database(error) => ApiError::internal(error.to_string()),
    }
}

/// Map an upstream service refusal to the API problem.
pub(crate) fn service_error(error: ServiceError) -> ApiError {
    let detail = error.to_string();
    match error {
        ServiceError::Unconfigured(_) => ApiError::service_unavailable(detail),
        ServiceError::Token(conveyor_auth::TokenError::Unconfigured(_)) => {
            ApiError::service_unavailable(detail)
        }
        ServiceError::Refused { status: 404, .. } => ApiError::not_found(detail),
        ServiceError::Refused { status: 409, .. } => ApiError::conflict(detail),
        _ => ApiError::new(StatusCode::BAD_GATEWAY, "upstream_failed", detail),
    }
}

fn secret_error(error: conveyor_store::secret::SecretError) -> ApiError {
    match error {
        conveyor_store::secret::SecretError::KeyUnavailable => ApiError::service_unavailable(
            "CONVEYOR_SECRET_KEK is not configured; the licence bearer cannot be sealed",
        ),
        conveyor_store::secret::SecretError::Database(error) => ApiError::from(error),
        other => ApiError::internal(format!("the licence bearer could not be sealed: {other}")),
    }
}
