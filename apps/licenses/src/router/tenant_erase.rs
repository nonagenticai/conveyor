//! `GET`/`POST /internal/tenants/{tenant_id}/erase` — guarded, irreversible tenant erasure.
//!
//! Owner decision 2026-12-01 (conveyor#1209): the agent platform's tenant-erasure run calls this
//! route so an erased tenant leaves no licence record behind in this service. The route is
//! destructive across every table that carries a `tenant_id`, so it is gated by a DEDICATED realm
//! role (`tenant-erasure` — one capability, one role; never `service-internal`, which is granted
//! fleet-wide, and never `license-admin`, which fr-backend holds), and by four guards evaluated in
//! this order:
//!
//! 1. the tenant exists (a missing tenant is an idempotent success, `already_erased: true`);
//! 2. it is ARCHIVED (`409 tenant_not_archived`) — erasure is the step after offboarding;
//! 3. it holds no live licence (`409 tenant_not_quiescent`) — active, unrevoked, not soft-deleted;
//! 4. the caller echoes the exact name and the dry run's `plan_hash` (`409 confirm_name_mismatch`
//!    / `409 plan_changed`), so the radius the caller approved is the radius that is destroyed.
//!
//! The GET is the dry run and never writes. `plan_hash` is a sha256 over the tenant and every
//! count; any change between the dry run and the execute changes it, and the execute refuses.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::auth::{TENANT_ERASURE_ROLE, User, require_any_realm_role};
use crate::db::tenant_erase::{self, EraseCounts, ErasePlan};
use crate::error::Refusal;
use crate::router::health::ErrorResponse;
use crate::router::schemas::HTTPValidationError;
use crate::state::AppState;

fn internal_error() -> Refusal {
    Refusal::detail(StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error")
}

fn database_error(error: sqlx::Error) -> Refusal {
    tracing::error!(%error, "tenant erase database error");
    internal_error()
}

/// `409` with a machine-readable code and the plan the caller was refused against.
fn conflict(code: &str, message: &str, plan: &ErasePlan) -> Refusal {
    Refusal::detail(
        StatusCode::CONFLICT,
        json!({
            "error": code,
            "message": message,
            "tenant_id": plan.tenant_id.to_string(),
            "licences": plan.licences,
            "active_licences": plan.active_licences,
            "plan_hash": plan.plan_hash,
        }),
    )
}

/// The dry run's answer. `exists: false` (with `already_erased: true`) is a normal answer for a
/// retry after a partial run: the tenant is gone and there is nothing to do.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TenantErasePlanResponse {
    pub exists: bool,
    pub already_erased: bool,
    pub tenant_id: String,
    pub name: Option<String>,
    pub archived: bool,
    pub licences: i64,
    pub active_licences: i64,
    pub tokens: i64,
    pub subjects: i64,
    pub grants: i64,
    pub bundles: i64,
    pub dependency_grants: i64,
    pub byo_modes: i64,
    pub plan_hash: Option<String>,
}

impl TenantErasePlanResponse {
    fn gone(tenant_id: Uuid) -> Self {
        Self {
            exists: false,
            already_erased: true,
            tenant_id: tenant_id.to_string(),
            name: None,
            archived: false,
            licences: 0,
            active_licences: 0,
            tokens: 0,
            subjects: 0,
            grants: 0,
            bundles: 0,
            dependency_grants: 0,
            byo_modes: 0,
            plan_hash: None,
        }
    }

    fn from_plan(plan: ErasePlan) -> Self {
        Self {
            exists: true,
            already_erased: plan.licences == 0
                && plan.tokens == 0
                && plan.grants == 0
                && plan.bundles == 0
                && plan.dependency_grants == 0
                && plan.byo_modes == 0,
            tenant_id: plan.tenant_id.to_string(),
            name: Some(plan.name.clone()),
            archived: plan.archived,
            licences: plan.licences,
            active_licences: plan.active_licences,
            tokens: plan.tokens,
            subjects: plan.subjects,
            grants: plan.grants,
            bundles: plan.bundles,
            dependency_grants: plan.dependency_grants,
            byo_modes: plan.byo_modes,
            plan_hash: Some(plan.plan_hash.clone()),
        }
    }
}

/// The execute's body: the exact tenant name and the dry run's plan hash.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct TenantEraseRequest {
    pub confirm_name: String,
    pub plan_hash: String,
}

/// What the execute destroyed.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TenantEraseResultResponse {
    pub tenant_id: String,
    pub already_erased: bool,
    pub erased: Option<ErasedCounts>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ErasedCounts {
    pub licences: i64,
    pub tokens: i64,
    pub subjects: i64,
    pub grants: i64,
    pub bundles: i64,
    pub dependency_grants: i64,
    pub byo_modes: i64,
}

impl From<EraseCounts> for ErasedCounts {
    fn from(counts: EraseCounts) -> Self {
        Self {
            licences: counts.licences,
            tokens: counts.tokens,
            subjects: counts.subjects,
            grants: counts.grants,
            bundles: counts.bundles,
            dependency_grants: counts.dependency_grants,
            byo_modes: counts.byo_modes,
        }
    }
}

fn parse_tenant(raw: &str) -> Result<Uuid, Refusal> {
    Uuid::parse_str(raw)
        .map_err(|_| Refusal::detail(StatusCode::UNPROCESSABLE_ENTITY, "tenant_id must be a UUID"))
}

/// `GET /internal/tenants/{tenant_id}/erase` — the dry run: the erase radius and its plan hash.
#[utoipa::path(
    get,
    path = "/internal/tenants/{tenant_id}/erase",
    tag = "internal",
    operation_id = "internal_tenant_erase_plan",
    summary = "Internal Tenant Erase Plan",
    description = "The dry run of the guarded tenant erasure: counts of licences, tokens, subjects, grants, bundles, dependency grants and BYO-mode rows, plus the sha256 plan hash the execute must echo. A tenant that does not exist answers `exists: false, already_erased: true`. Requires the `tenant-erasure` realm role.",
    params(
        ("tenant_id" = String, Path, description = "Tenant identifier"),
        ("X-Tenant-Id" = Option<String>, Header, description = "Tenant identifier. Omit to accept the service-side default; when sent, it must be the caller's own tenant id.")
    ),
    responses(
        (status = 200, body = TenantErasePlanResponse),
        (status = 403, body = ErrorResponse),
        (status = 422, body = HTTPValidationError),
        (status = 500, body = ErrorResponse)
    )
)]
pub async fn internal_tenant_erase_plan(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(tenant_id): Path<String>,
) -> Result<Json<TenantErasePlanResponse>, Refusal> {
    require_any_realm_role(&user, &[TENANT_ERASURE_ROLE])?;
    let tenant_id = parse_tenant(&tenant_id)?;
    let Some(pool) = state.pool.as_ref() else {
        return Err(internal_error());
    };
    match tenant_erase::plan(pool, tenant_id)
        .await
        .map_err(database_error)?
    {
        Some(plan) => Ok(Json(TenantErasePlanResponse::from_plan(plan))),
        None => Ok(Json(TenantErasePlanResponse::gone(tenant_id))),
    }
}

/// `POST /internal/tenants/{tenant_id}/erase` — the guarded execute.
#[utoipa::path(
    post,
    path = "/internal/tenants/{tenant_id}/erase",
    tag = "internal",
    operation_id = "internal_tenant_erase_execute",
    summary = "Internal Tenant Erase Execute",
    description = "Destroy an archived, quiescent tenant's licence records: tokens, licences, dependency grants, bundles, app grants, BYO-mode rows, its now-orphaned subjects and the tenant row, in one transaction. Refuses 409 `tenant_not_archived`, `tenant_not_quiescent`, `confirm_name_mismatch` or `plan_changed`; a tenant already gone answers `already_erased: true`. Requires the `tenant-erasure` realm role.",
    params(
        ("tenant_id" = String, Path, description = "Tenant identifier"),
        ("X-Tenant-Id" = Option<String>, Header, description = "Tenant identifier. Omit to accept the service-side default; when sent, it must be the caller's own tenant id.")
    ),
    request_body = TenantEraseRequest,
    responses(
        (status = 200, body = TenantEraseResultResponse),
        (status = 403, body = ErrorResponse),
        (status = 409, body = ErrorResponse),
        (status = 422, body = HTTPValidationError),
        (status = 500, body = ErrorResponse)
    )
)]
pub async fn internal_tenant_erase_execute(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(tenant_id): Path<String>,
    Json(body): Json<TenantEraseRequest>,
) -> Result<Json<TenantEraseResultResponse>, Refusal> {
    require_any_realm_role(&user, &[TENANT_ERASURE_ROLE])?;
    let tenant_id = parse_tenant(&tenant_id)?;
    let Some(pool) = state.pool.as_ref() else {
        return Err(internal_error());
    };
    let Some(plan) = tenant_erase::plan(pool, tenant_id)
        .await
        .map_err(database_error)?
    else {
        return Ok(Json(TenantEraseResultResponse {
            tenant_id: tenant_id.to_string(),
            already_erased: true,
            erased: None,
        }));
    };
    if !plan.archived {
        return Err(conflict(
            "tenant_not_archived",
            "offboard the tenant first; only an archived tenant can be erased",
            &plan,
        ));
    }
    if plan.active_licences > 0 {
        return Err(conflict(
            "tenant_not_quiescent",
            "the tenant still holds an active licence; revoke it before erasing",
            &plan,
        ));
    }
    if body.confirm_name != plan.name {
        return Err(conflict(
            "confirm_name_mismatch",
            "confirm_name must be the tenant's exact name",
            &plan,
        ));
    }
    if body.plan_hash != plan.plan_hash {
        return Err(conflict(
            "plan_changed",
            "the radius changed since the dry run; read the plan again",
            &plan,
        ));
    }
    let counts = tenant_erase::erase(pool, tenant_id)
        .await
        .map_err(database_error)?;
    tracing::warn!(
        tenant = %tenant_id,
        name = %plan.name,
        licences = counts.licences,
        tokens = counts.tokens,
        subjects = counts.subjects,
        "tenant_erased"
    );
    Ok(Json(TenantEraseResultResponse {
        tenant_id: tenant_id.to_string(),
        already_erased: false,
        erased: Some(counts.into()),
    }))
}
