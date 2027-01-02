//! The super-admin Platform surface: tenant list, the New-tenant wizard, and the
//! tenant-admin recovery.
//!
//! These are **routes**, not registry actions, and the reason is mechanical: the action
//! engine's external kind cannot send a service credential, and provisioning is a
//! multi-step authenticated orchestration (Keycloak user → provision → local rows → one
//! email). The andon cord is the precedent.
//!
//! Authorisation is `platform_admin` (`Session.is_super_admin`), read from the database on
//! every request, OR the portal-admin service door (the portal console's conveyor-tenants
//! page): the allowlisted secure-apps service token in `Authorization` plus the human
//! operator's portal-realm JWT in `X-Forwarded-User-Authorization`, verified by the same
//! [`TenantServicesRuntime`](crate::routes::tenant_services::TenantServicesRuntime) the
//! tenant-services admin API uses. [`PlatformOperator`] owns both paths: the forwarded-user
//! header selects the portal door (which fails closed while unconfigured), and a request
//! without it is the super-admin session path, unchanged. The session extractor is
//! [`CallerIdentity`] — NOT `Caller` — because a super-admin is not required to be a member
//! of any tenant, and `Caller` refuses a caller who names no tenant.
//!
//! ## The create sequence, and why a retry is safe
//!
//! 1. find-or-create the Keycloak user in realm `conveyor` (idempotent by email);
//! 2. `POST /api/provision` with a DETERMINISTIC idempotency key (email + slug) — a retry is
//!    the same operation, which is why there is no attempt ledger;
//! 3. converge the local rows: tenant(id = provisioning's), invited person, `admin`
//!    membership — one scoped transaction, idempotent by tenant id;
//! 4. install the tenant's built-in catalogue (vocabulary, prompts, default process catalogue)
//!    through the same store helper `conveyor admin install` calls (#2692), then verify the
//!    tenant readiness read reports no gap — idempotent, so a retry converges a gap instead of
//!    duplicating it;
//! 5. send ONE `UPDATE_PASSWORD` email. A failure here is a warning: the identity and the
//!    tenant exist, and the super-admin can retry the email by retrying the create.
//!
//! A failure before step 3 leaves no local row. A failure after it leaves a valid tenant
//! whose licence the periodic `licence.sync` will confirm.

use axum::Json;
use axum::extract::{FromRequestParts, Path, State};
use axum::http::StatusCode;
use axum::http::request::Parts;
use chrono::{DateTime, Utc};
use conveyor_auth::portal_admin::USER_HEADER;
use conveyor_domain::TenantId;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ApiError;
use crate::extract::CallerIdentity;
use crate::memory::{Bounded, Holder, attribute};
use crate::provisioning::{ProvisionInput, platform_error, provision_tenant, service_error};
use crate::request_id::RequestId;
use crate::state::AppState;

/// The operator admitted to the Platform surface: a conveyor super-admin session (the
/// `/platform` web screen) or the portal-admin service door (the portal console).
pub enum PlatformOperator {
    /// A conveyor super-admin session; the acting `app_user.id` for the audit row.
    Session {
        /// The super-admin's `app_user.id`.
        actor: Uuid,
    },
    /// The portal-admin service door; the forwarded human is identified only by the hashed
    /// `actor_ref`, which is not a conveyor `app_user.id`, so audit rows record the service
    /// actor (the same rule the signup approval path uses).
    Portal {
        /// `sha256("iss|sub")` of the forwarded portal administrator.
        actor_ref: String,
    },
}

impl PlatformOperator {
    /// The acting `app_user.id`, or `None` when the portal door admitted the request.
    pub fn actor(&self) -> Option<Uuid> {
        match self {
            Self::Session { actor } => Some(*actor),
            Self::Portal { .. } => None,
        }
    }

    /// The hashed portal operator reference, when the portal door admitted the request.
    pub fn portal_actor_ref(&self) -> Option<&str> {
        match self {
            Self::Session { .. } => None,
            Self::Portal { actor_ref } => Some(actor_ref.as_str()),
        }
    }
}

impl FromRequestParts<AppState> for PlatformOperator {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // The forwarded-user header is the portal door's half of the two-token pair: its
        // presence selects the door, which verifies BOTH tokens and fails closed (503) while
        // unconfigured. A conveyor session never sends it.
        if parts.headers.contains_key(USER_HEADER) {
            let principal = state.tenant_services.authenticate(&parts.headers).await?;
            attribute(&parts.extensions, Holder::Platform);
            return Ok(Self::Portal {
                actor_ref: principal.actor_ref,
            });
        }
        let CallerIdentity(identity, _active) =
            CallerIdentity::from_request_parts(parts, state).await?;
        require_super_admin(&identity)?;
        attribute(&parts.extensions, Holder::Platform);
        Ok(Self::Session {
            actor: identity.principal.user_id.as_uuid(),
        })
    }
}

/// One tenant in the Platform list.
#[derive(Debug, Serialize, ToSchema)]
pub struct TenantView {
    /// `tenant.id` (the same id provisioning minted).
    pub id: String,
    pub slug: String,
    pub name: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub members: i64,
    pub admins: i64,
    /// The conveyor entitlement, when one has been synced.
    pub licence: Option<LicenceView>,
}

/// The synced entitlement badge.
#[derive(Debug, Serialize, ToSchema)]
pub struct LicenceView {
    pub status: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub checked_at: DateTime<Utc>,
}

/// One admin of a tenant.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminView {
    pub user_id: String,
    pub email: Option<String>,
    pub display_name: String,
    pub role: String,
    pub user_status: String,
}

/// A tenant and its admins.
#[derive(Debug, Serialize, ToSchema)]
pub struct TenantDetailView {
    pub tenant: TenantView,
    pub admins: Vec<AdminView>,
}

/// The body of the New-tenant wizard.
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTenantBody {
    /// Display name.
    pub name: String,
    /// Canonical slug (`^[a-z0-9][a-z0-9-]*$`).
    pub slug: String,
    /// The first admin's email — the identity key.
    pub admin_email: String,
    /// The first admin's display name (optional; the email local part is used when absent).
    #[serde(default)]
    pub admin_name: Option<String>,
}

/// What provisioning did, as the wizard reports it.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProvisioningView {
    pub status: String,
    pub replayed: bool,
    pub tenant_id: String,
    pub license_id: Option<String>,
    pub warnings: Vec<String>,
    pub partial_failures: Vec<String>,
}

/// The answer to a successful create or retry.
#[derive(Debug, Serialize, ToSchema)]
pub struct CreatedTenantView {
    pub tenant: TenantView,
    pub admins: Vec<AdminView>,
    pub provisioning: ProvisioningView,
    /// True when the one set-password email was sent.
    pub email_sent: bool,
}

/// The body of the recovery invite.
#[derive(Debug, Deserialize, ToSchema)]
pub struct InviteAdminBody {
    pub email: String,
    #[serde(default)]
    pub name: Option<String>,
}

/// The answer to a recovery invite.
#[derive(Debug, Serialize, ToSchema)]
pub struct InviteAdminView {
    pub invite_id: String,
    pub email: String,
    pub email_sent: bool,
}

/// `GET /api/platform/tenants` — every tenant, newest first.
#[utoipa::path(
    get,
    path = "/api/platform/tenants",
    tag = "platform",
    responses((status = 200, description = "Every tenant", body = Vec<TenantView>))
)]
pub async fn list(
    State(state): State<AppState>,
    _operator: PlatformOperator,
) -> Result<Json<Vec<TenantView>>, ApiError> {
    let rows = conveyor_store::platform::list(&state.pool, &state.config.app_key)
        .await
        .map_err(platform_error)?;
    Ok(Json(rows.into_iter().map(tenant_view).collect()))
}

/// `GET /api/platform/tenants/{id}` — one tenant and its admins.
#[utoipa::path(
    get,
    path = "/api/platform/tenants/{id}",
    tag = "platform",
    params(("id" = String, Path, description = "Tenant id")),
    responses(
        (status = 200, description = "The tenant", body = TenantDetailView),
        (status = 404, description = "No such tenant")
    )
)]
pub async fn detail(
    State(state): State<AppState>,
    _operator: PlatformOperator,
    Path(id): Path<Uuid>,
) -> Result<Json<TenantDetailView>, ApiError> {
    let tenant = tenant_id(id)?;
    let Some(found) = conveyor_store::platform::detail(&state.pool, tenant, &state.config.app_key)
        .await
        .map_err(platform_error)?
    else {
        return Err(ApiError::not_found("tenant"));
    };
    Ok(Json(TenantDetailView {
        tenant: tenant_view(found.summary),
        admins: found.admins.into_iter().map(admin_view).collect(),
    }))
}

/// `POST /api/platform/tenants` — provision a tenant.
#[utoipa::path(
    post,
    path = "/api/platform/tenants",
    tag = "platform",
    request_body = CreateTenantBody,
    responses(
        (status = 201, description = "Provisioned", body = CreatedTenantView),
        (status = 409, description = "The slug is taken"),
        (status = 503, description = "Provisioning is not configured")
    )
)]
pub async fn create(
    State(state): State<AppState>,
    operator: PlatformOperator,
    request_id: axum::Extension<RequestId>,
    Bounded(body): Bounded<CreateTenantBody>,
) -> Result<(StatusCode, Json<CreatedTenantView>), ApiError> {
    let name = required(&body.name, "name")?;
    let slug = validate_slug(&body.slug)?;
    let email = validate_email(&body.admin_email)?;
    let admin_name = body
        .admin_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| email.split('@').next().unwrap_or(email));

    // A local slug collision is a clear 409 before any external call.
    if conveyor_store::tenants::id_by_slug(&state.pool, slug)
        .await
        .map_err(|error| ApiError::internal(error.to_string()))?
        .is_some()
    {
        return Err(ApiError::conflict(format!(
            "a tenant with slug {slug:?} already exists"
        )));
    }

    let provisioned = provision_tenant(
        &state,
        ProvisionInput {
            name,
            slug,
            email,
            admin_name,
            actor: operator.actor(),
            request_id: Some(request_id.0.0.as_str()),
            adopt_tenant: None,
            send_email: true,
            sync_licence: true,
        },
    )
    .await?;

    let view = created_view(
        &state,
        provisioned.tenant,
        &provisioned.result,
        provisioned.email_sent,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(view)))
}

/// `POST /api/platform/tenants/{id}/invite-admin` — the lost-all-admins recovery.
#[utoipa::path(
    post,
    path = "/api/platform/tenants/{id}/invite-admin",
    tag = "platform",
    params(("id" = String, Path, description = "Tenant id")),
    request_body = InviteAdminBody,
    responses(
        (status = 201, description = "Invited", body = InviteAdminView),
        (status = 404, description = "No such tenant")
    )
)]
pub async fn invite_admin(
    State(state): State<AppState>,
    operator: PlatformOperator,
    request_id: axum::Extension<RequestId>,
    Path(id): Path<Uuid>,
    Bounded(body): Bounded<InviteAdminBody>,
) -> Result<(StatusCode, Json<InviteAdminView>), ApiError> {
    let tenant = tenant_id(id)?;
    let email = validate_email(&body.email)?;
    let name = body
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| email.split('@').next().unwrap_or(email));

    let keycloak = state
        .services
        .keycloak
        .as_ref()
        .ok_or_else(|| ApiError::service_unavailable("keycloak admin is not configured"))?;
    let user = keycloak
        .ensure_user(email, name)
        .await
        .map_err(service_error)?;

    let invite_id = conveyor_store::platform::invite_admin(
        &state.pool,
        tenant,
        email,
        operator.actor(),
        Some(request_id.0.0.as_str()),
        operator.portal_actor_ref(),
    )
    .await
    .map_err(platform_error)?;

    let email_sent = match keycloak.send_update_password_email(user.id).await {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(%error, "the set-password email failed; the invite still binds at sign-in");
            false
        }
    };
    Ok((
        StatusCode::CREATED,
        Json(InviteAdminView {
            invite_id: invite_id.to_string(),
            email: email.to_owned(),
            email_sent,
        }),
    ))
}

/// `POST /api/platform/tenants/{id}/retry` — re-run provisioning for a tenant whose
/// licence is pending.
#[utoipa::path(
    post,
    path = "/api/platform/tenants/{id}/retry",
    tag = "platform",
    params(("id" = String, Path, description = "Tenant id")),
    responses(
        (status = 200, description = "Re-run", body = CreatedTenantView),
        (status = 404, description = "No such tenant")
    )
)]
pub async fn retry(
    State(state): State<AppState>,
    operator: PlatformOperator,
    request_id: axum::Extension<RequestId>,
    Path(id): Path<Uuid>,
) -> Result<Json<CreatedTenantView>, ApiError> {
    let tenant = tenant_id(id)?;
    let Some(found) = conveyor_store::platform::detail(&state.pool, tenant, &state.config.app_key)
        .await
        .map_err(platform_error)?
    else {
        return Err(ApiError::not_found("tenant"));
    };
    let Some((_user_id, email, display_name)) =
        conveyor_store::platform::first_admin_email(&state.pool, tenant)
            .await
            .map_err(platform_error)?
    else {
        return Err(ApiError::conflict(
            "this tenant has no admin email to provision with; invite an admin first",
        ));
    };

    let provisioned = provision_tenant(
        &state,
        ProvisionInput {
            name: &found.summary.name,
            slug: &found.summary.slug,
            email: &email,
            admin_name: &display_name,
            actor: operator.actor(),
            request_id: Some(request_id.0.0.as_str()),
            adopt_tenant: Some(tenant),
            send_email: false,
            sync_licence: false,
        },
    )
    .await?;

    let view = created_view(
        &state,
        provisioned.tenant,
        &provisioned.result,
        provisioned.email_sent,
    )
    .await?;
    Ok(Json(view))
}

/// The tenant's schedulability read: provisioned rows and any gap, separate from process health.
#[derive(Debug, Serialize, ToSchema)]
pub struct TenantReadinessView {
    pub tenant_id: String,
    pub slug: String,
    /// True when the tenant owns its default schedules, published process catalogue and active
    /// prompt catalogue.
    pub schedulable: bool,
    /// The named gaps (`default_schedules`, `process_catalogue`, `prompt_catalogue`).
    pub gaps: Vec<String>,
}

/// `GET /api/platform/tenants/{id}/readiness` — whether one tenant can schedule its first job.
///
/// Separate from `/health/ready`: one tenant's missing catalogue is reported here and never
/// pulls the API pods out of service.
#[utoipa::path(
    get,
    path = "/api/platform/tenants/{id}/readiness",
    tag = "platform",
    params(("id" = String, Path, description = "Tenant id")),
    responses(
        (status = 200, description = "The tenant's schedulability", body = TenantReadinessView),
        (status = 404, description = "No such tenant")
    )
)]
pub async fn readiness(
    State(state): State<AppState>,
    _operator: PlatformOperator,
    Path(id): Path<Uuid>,
) -> Result<Json<TenantReadinessView>, ApiError> {
    let tenant = tenant_id(id)?;
    let Some(read) = conveyor_store::tenant_readiness::read(&state.pool, tenant)
        .await
        .map_err(|error| ApiError::internal(error.to_string()))?
    else {
        return Err(ApiError::not_found("tenant"));
    };
    Ok(Json(TenantReadinessView {
        tenant_id: read.tenant_id.to_string(),
        slug: read.slug,
        schedulable: read.schedulable,
        gaps: read.gaps.into_iter().map(str::to_owned).collect(),
    }))
}

/// One member of a tenant in the Platform member list.
#[derive(Debug, Serialize, ToSchema)]
pub struct MemberView {
    /// The member's `app_user.id`.
    pub user_id: String,
    pub email: Option<String>,
    pub display_name: String,
    pub role: String,
    pub user_status: String,
    /// The membership version the role-change guard checks.
    pub version: i64,
    pub created_at: DateTime<Utc>,
}

/// One invite of a tenant in the Platform invite list.
#[derive(Debug, Serialize, ToSchema)]
pub struct InviteView {
    pub id: String,
    pub email: String,
    pub role: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
}

/// The body of a member role change.
#[derive(Debug, Deserialize, ToSchema)]
pub struct SetMemberRoleBody {
    /// `admin | member | viewer`.
    pub role: String,
    /// Optional optimistic-concurrency guard: the membership version the caller saw.
    #[serde(default)]
    pub version: Option<i64>,
}

/// The body of an invite create.
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateInviteBody {
    /// The invited email address.
    pub email: String,
    /// `admin | member | viewer`.
    pub role: String,
}

/// The answer to an invite create.
#[derive(Debug, Serialize, ToSchema)]
pub struct InviteCreatedView {
    pub invite_id: String,
    pub email: String,
    pub role: String,
    /// True when the one set-password email was sent.
    pub email_sent: bool,
}

/// The human roles the Platform member and invite routes accept.
fn member_role(raw: &str) -> Result<&'static str, ApiError> {
    match raw.trim() {
        "admin" => Ok("admin"),
        "member" => Ok("member"),
        "viewer" => Ok("viewer"),
        _ => Err(ApiError::unprocessable(
            "role must be one of admin, member, viewer",
        )),
    }
}

/// Map the membership guard's refusal to the Platform problem document.
fn member_store_error(error: conveyor_store::rbac::MemberStoreError) -> ApiError {
    use conveyor_store::rbac::MemberStoreError;
    match error {
        MemberStoreError::NotFound => ApiError::not_found("member"),
        MemberStoreError::VersionMismatch { current } => ApiError::new(
            StatusCode::PRECONDITION_FAILED,
            "precondition-failed",
            format!("the membership moved to version {current}"),
        ),
        MemberStoreError::LastAdmin => ApiError::new(
            StatusCode::CONFLICT,
            "last_admin",
            "this is the tenant's last admin; designate another admin first",
        ),
        MemberStoreError::Database(error) => {
            platform_error(conveyor_store::platform::PlatformError::Database(error))
        }
    }
}

fn member_view(row: conveyor_store::platform::MemberSummary) -> MemberView {
    MemberView {
        user_id: row.user_id.to_string(),
        email: row.email,
        display_name: row.display_name,
        role: row.role,
        user_status: row.user_status,
        version: row.version,
        created_at: row.created_at,
    }
}

fn invite_view(row: conveyor_store::platform::InviteSummary) -> InviteView {
    InviteView {
        id: row.id.to_string(),
        email: row.email,
        role: row.role,
        status: row.status,
        created_at: row.created_at,
        accepted_at: row.accepted_at,
    }
}

/// Refuse a member/invite route for a tenant that does not exist.
async fn ensure_tenant_exists(state: &AppState, tenant: TenantId) -> Result<(), ApiError> {
    let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM tenant WHERE id = $1")
        .bind(tenant.as_uuid())
        .fetch_optional(&state.pool)
        .await
        .map_err(|error| ApiError::internal(error.to_string()))?;
    if exists.is_none() {
        return Err(ApiError::not_found("tenant"));
    }
    Ok(())
}

/// `GET /api/platform/tenants/{id}/members` — every member of one tenant.
#[utoipa::path(
    get,
    path = "/api/platform/tenants/{id}/members",
    tag = "platform",
    params(("id" = String, Path, description = "Tenant id")),
    responses(
        (status = 200, description = "Every member", body = Vec<MemberView>),
        (status = 404, description = "No such tenant")
    )
)]
pub async fn list_members(
    State(state): State<AppState>,
    _operator: PlatformOperator,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<MemberView>>, ApiError> {
    let tenant = tenant_id(id)?;
    ensure_tenant_exists(&state, tenant).await?;
    let rows = conveyor_store::platform::members(&state.pool, tenant)
        .await
        .map_err(platform_error)?;
    Ok(Json(rows.into_iter().map(member_view).collect()))
}

/// `PATCH /api/platform/tenants/{id}/members/{user_id}` — change one member's role.
#[utoipa::path(
    patch,
    path = "/api/platform/tenants/{id}/members/{user_id}",
    tag = "platform",
    params(
        ("id" = String, Path, description = "Tenant id"),
        ("user_id" = String, Path, description = "Member app_user id")
    ),
    request_body = SetMemberRoleBody,
    responses(
        (status = 200, description = "The changed member", body = MemberView),
        (status = 404, description = "No such member"),
        (status = 409, description = "The last human admin cannot be demoted"),
        (status = 412, description = "The membership moved past the expected version")
    )
)]
pub async fn set_member_role(
    State(state): State<AppState>,
    operator: PlatformOperator,
    request_id: axum::Extension<RequestId>,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
    Bounded(body): Bounded<SetMemberRoleBody>,
) -> Result<Json<MemberView>, ApiError> {
    let tenant = tenant_id(id)?;
    let role = member_role(&body.role)?;
    if body.version.is_some_and(|version| version < 1) {
        return Err(ApiError::unprocessable(
            "version must be a positive integer",
        ));
    }
    let row = conveyor_store::platform::set_member_role(
        &state.pool,
        tenant,
        user_id,
        role,
        body.version,
        operator.actor(),
        operator.portal_actor_ref(),
        Some(request_id.0.0.as_str()),
    )
    .await
    .map_err(member_store_error)?;
    Ok(Json(member_view(row)))
}

/// `DELETE /api/platform/tenants/{id}/members/{user_id}` — remove one member.
#[utoipa::path(
    delete,
    path = "/api/platform/tenants/{id}/members/{user_id}",
    tag = "platform",
    params(
        ("id" = String, Path, description = "Tenant id"),
        ("user_id" = String, Path, description = "Member app_user id")
    ),
    responses(
        (status = 204, description = "Removed"),
        (status = 404, description = "No such member"),
        (status = 409, description = "The last human admin cannot be removed")
    )
)]
pub async fn remove_member(
    State(state): State<AppState>,
    operator: PlatformOperator,
    request_id: axum::Extension<RequestId>,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    let tenant = tenant_id(id)?;
    conveyor_store::platform::remove_member(
        &state.pool,
        tenant,
        user_id,
        operator.actor(),
        operator.portal_actor_ref(),
        Some(request_id.0.0.as_str()),
    )
    .await
    .map_err(member_store_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/platform/tenants/{id}/invites` — every invite of one tenant (pending first).
#[utoipa::path(
    get,
    path = "/api/platform/tenants/{id}/invites",
    tag = "platform",
    params(("id" = String, Path, description = "Tenant id")),
    responses(
        (status = 200, description = "Every invite", body = Vec<InviteView>),
        (status = 404, description = "No such tenant")
    )
)]
pub async fn list_invites(
    State(state): State<AppState>,
    _operator: PlatformOperator,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<InviteView>>, ApiError> {
    let tenant = tenant_id(id)?;
    ensure_tenant_exists(&state, tenant).await?;
    let rows = conveyor_store::platform::invites(&state.pool, tenant)
        .await
        .map_err(platform_error)?;
    Ok(Json(rows.into_iter().map(invite_view).collect()))
}

/// `POST /api/platform/tenants/{id}/invites` — invite an email for any role.
#[utoipa::path(
    post,
    path = "/api/platform/tenants/{id}/invites",
    tag = "platform",
    params(("id" = String, Path, description = "Tenant id")),
    request_body = CreateInviteBody,
    responses(
        (status = 201, description = "Invited", body = InviteCreatedView),
        (status = 404, description = "No such tenant")
    )
)]
pub async fn create_invite(
    State(state): State<AppState>,
    operator: PlatformOperator,
    request_id: axum::Extension<RequestId>,
    Path(id): Path<Uuid>,
    Bounded(body): Bounded<CreateInviteBody>,
) -> Result<(StatusCode, Json<InviteCreatedView>), ApiError> {
    let tenant = tenant_id(id)?;
    let email = validate_email(&body.email)?;
    let role = member_role(&body.role)?;
    let name = email.split('@').next().unwrap_or(email);

    let keycloak = state
        .services
        .keycloak
        .as_ref()
        .ok_or_else(|| ApiError::service_unavailable("keycloak admin is not configured"))?;
    let user = keycloak
        .ensure_user(email, name)
        .await
        .map_err(service_error)?;

    let invite_id = conveyor_store::platform::create_invite(
        &state.pool,
        tenant,
        email,
        role,
        operator.actor(),
        Some(request_id.0.0.as_str()),
        operator.portal_actor_ref(),
        "platform.invite_created",
    )
    .await
    .map_err(platform_error)?;

    let email_sent = match keycloak.send_update_password_email(user.id).await {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(%error, "the set-password email failed; the invite still binds at sign-in");
            false
        }
    };
    Ok((
        StatusCode::CREATED,
        Json(InviteCreatedView {
            invite_id: invite_id.to_string(),
            email: email.to_owned(),
            role: role.to_owned(),
            email_sent,
        }),
    ))
}

/// `DELETE /api/platform/tenants/{id}/invites/{invite_id}` — revoke a pending invite.
#[utoipa::path(
    delete,
    path = "/api/platform/tenants/{id}/invites/{invite_id}",
    tag = "platform",
    params(
        ("id" = String, Path, description = "Tenant id"),
        ("invite_id" = String, Path, description = "Invite id")
    ),
    responses(
        (status = 204, description = "Revoked"),
        (status = 404, description = "No pending invite with that id")
    )
)]
pub async fn revoke_invite(
    State(state): State<AppState>,
    operator: PlatformOperator,
    request_id: axum::Extension<RequestId>,
    Path((id, invite_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    let tenant = tenant_id(id)?;
    let revoked = conveyor_store::platform::revoke_invite(
        &state.pool,
        tenant,
        invite_id,
        operator.actor(),
        operator.portal_actor_ref(),
        Some(request_id.0.0.as_str()),
    )
    .await
    .map_err(platform_error)?;
    if !revoked {
        return Err(ApiError::not_found("pending invite"));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Re-read the tenant after a create and build its response.
async fn created_view(
    state: &AppState,
    tenant: TenantId,
    result: &conveyor_auth::ProvisionResult,
    email_sent: bool,
) -> Result<CreatedTenantView, ApiError> {
    let found = conveyor_store::platform::detail(&state.pool, tenant, &state.config.app_key)
        .await
        .map_err(platform_error)?
        .ok_or_else(|| ApiError::internal("the tenant row vanished after create"))?;
    Ok(CreatedTenantView {
        tenant: tenant_view(found.summary),
        admins: found.admins.into_iter().map(admin_view).collect(),
        provisioning: ProvisioningView {
            status: result.status.clone(),
            replayed: result.replayed,
            tenant_id: result.tenant_id.to_string(),
            license_id: result
                .app_license()
                .map(|licence| licence.license_id.clone()),
            warnings: result.warnings.clone(),
            partial_failures: result.partial_failures.clone(),
        },
        email_sent,
    })
}

fn tenant_view(row: conveyor_store::platform::TenantSummary) -> TenantView {
    TenantView {
        id: row.id.to_string(),
        slug: row.slug,
        name: row.name,
        status: row.status,
        created_at: row.created_at,
        members: row.members,
        admins: row.admins,
        licence: row.licence.map(|licence| LicenceView {
            status: licence.status,
            expires_at: licence.expires_at,
            checked_at: licence.checked_at,
        }),
    }
}

fn admin_view(row: conveyor_store::platform::AdminRow) -> AdminView {
    AdminView {
        user_id: row.user_id.to_string(),
        email: row.email,
        display_name: row.display_name,
        role: row.role,
        user_status: row.user_status,
    }
}

pub(crate) fn require_super_admin(
    identity: &conveyor_auth::IdentitySession,
) -> Result<(), ApiError> {
    if identity.is_super_admin {
        Ok(())
    } else {
        Err(ApiError::forbidden(
            "the platform surface is super-admin only",
        ))
    }
}

fn tenant_id(id: Uuid) -> Result<TenantId, ApiError> {
    TenantId::from_uuid(id).map_err(|_| ApiError::bad_request("a tenant id must not be nil"))
}

fn required<'a>(value: &'a str, field: &str) -> Result<&'a str, ApiError> {
    let value = value.trim();
    if value.is_empty() {
        Err(ApiError::bad_request(format!("{field} must not be empty")))
    } else {
        Ok(value)
    }
}

/// `^[a-z0-9][a-z0-9-]*$` — the same grammar provisioning and licences enforce.
pub fn validate_slug(raw: &str) -> Result<&str, ApiError> {
    let slug = raw.trim();
    let mut chars = slug.chars();
    let first_ok = matches!(chars.next(), Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit());
    if !first_ok || !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        return Err(ApiError::bad_request(
            "slug must be lowercase letters, digits and hyphens, starting with a letter or digit",
        ));
    }
    Ok(slug)
}

/// The same single-`@`, dotted-domain grammar provisioning accepts.
pub fn validate_email(raw: &str) -> Result<&str, ApiError> {
    let email = raw.trim();
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(ApiError::bad_request(
            "admin_email must be a single email address",
        ));
    };
    if local.is_empty()
        || domain.is_empty()
        || !domain.contains('.')
        || email.contains(char::is_whitespace)
    {
        return Err(ApiError::bad_request(
            "admin_email must be a single email address",
        ));
    }
    Ok(email)
}
