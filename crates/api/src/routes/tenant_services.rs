//! Portal-admin tenant services API (the `tenant_service_endpoint` registry).
//!
//! The portal console is an operator surface, not a tenant credential: it forwards a service
//! token from the secure-apps realm (`portal-bff-provisioner`, allowed by `azp` and realm role)
//! plus the human operator's portal-realm JWT in `X-Forwarded-User-Authorization`. Both must
//! verify and the forwarded human must hold an accepted administrator role. The door fails
//! closed (503) while any setting is missing.
//!
//! The routes are thin wrappers over [`conveyor_actions::service_endpoint`]'s shared validation,
//! sealing and registry code, so the admin console and `service_endpoint.*` actions cannot
//! disagree. Secrets stay write-only: no response carries a token, only `token_present`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequestParts, Path, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use conveyor_actions::ActionError;
use conveyor_actions::service_endpoint::{
    self, ServiceDefinition, ServiceListOut, ServiceProbeOut, ServiceTestBody, ServiceView,
    ServiceWriteBody,
};
use conveyor_auth::jwks::TrustedIssuer;
use conveyor_auth::{JwksSource, PortalAdminError, PortalAdminPrincipal, PortalAdminVerifier};
use conveyor_domain::TenantId;
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::config::Config;
use crate::error::{ApiError, FieldError};
use crate::memory::{Bounded, BoundedRejection, Holder, attribute};
use crate::state::AppState;

/// Builds the portal-admin service door verifier from process configuration.
#[derive(Clone)]
pub struct TenantServicesRuntime {
    verifier: Option<Arc<PortalAdminVerifier>>,
    missing: Vec<&'static str>,
}

impl TenantServicesRuntime {
    /// Build the verifier once per process. A missing setting leaves the door closed (503).
    pub fn from_config(config: &Config) -> Self {
        let mut missing: Vec<&'static str> = Vec::new();
        if config.admin_door_issuers.is_empty() {
            missing.push("CONVEYOR_ADMIN_DOOR_ISSUER");
        }
        if config.admin_door_azp.is_empty() {
            missing.push("CONVEYOR_ADMIN_DOOR_AZP");
        }
        if config.admin_door_role.is_empty() {
            missing.push("CONVEYOR_ADMIN_DOOR_ROLE");
        }
        if config.admin_user_issuers.is_empty() {
            missing.push("CONVEYOR_ADMIN_USER_ISSUER");
        }
        if !missing.is_empty() {
            return Self {
                verifier: None,
                missing,
            };
        }
        let source: Arc<dyn JwksSource> = match conveyor_auth::jwks::HttpJwks::new() {
            Ok(http) => Arc::new(http),
            Err(error) => {
                tracing::error!(%error, "tenant services: the JWKS HTTP client could not be built");
                return Self {
                    verifier: None,
                    missing: vec!["JWKS client"],
                };
            }
        };
        let sa_issuers = trusted_issuers(&config.admin_door_issuers);
        let user_issuers = trusted_issuers(&config.admin_user_issuers);
        let verifier = PortalAdminVerifier::new(
            sa_issuers,
            user_issuers,
            config.admin_door_azp.clone(),
            config.admin_door_role.clone(),
            config.admin_user_roles.clone(),
            source,
        );
        Self {
            verifier: Some(Arc::new(verifier)),
            missing: Vec::new(),
        }
    }

    /// Authenticate the service token and the forwarded portal administrator JWT.
    ///
    /// Used by the Platform portal-admin door, whose pin keeps the `admin_*` refusal slugs.
    pub async fn authenticate(
        &self,
        headers: &HeaderMap,
    ) -> Result<PortalAdminPrincipal, ApiError> {
        self.authenticate_with(headers, "admin_forbidden", "admin_surface_unconfigured")
            .await
    }

    /// Authenticate a `/api/admin/...` tenant-services request with the tenant-services
    /// contract refusal codes (`forbidden`, `unconfigured`) where the portal consumer permits.
    pub async fn authenticate_service_admin(
        &self,
        headers: &HeaderMap,
    ) -> Result<PortalAdminPrincipal, ApiError> {
        self.authenticate_with(headers, "forbidden", "unconfigured")
            .await
    }

    async fn authenticate_with(
        &self,
        headers: &HeaderMap,
        forbidden_code: &'static str,
        unconfigured_code: &'static str,
    ) -> Result<PortalAdminPrincipal, ApiError> {
        let Some(verifier) = &self.verifier else {
            return Err(ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                unconfigured_code,
                format!(
                    "tenant services admin API disabled: {} not set",
                    self.missing.join(" / ")
                ),
            ));
        };
        verifier
            .authenticate(headers)
            .await
            .map_err(|error| match error {
                PortalAdminError::Unauthorized => ApiError::unauthorized(
                    "valid service and portal administrator tokens are required",
                ),
                PortalAdminError::Forbidden => ApiError::new(
                    StatusCode::FORBIDDEN,
                    forbidden_code,
                    "the caller is not allowed to use the tenant services admin API",
                ),
                PortalAdminError::Unconfigured => ApiError::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    unconfigured_code,
                    "tenant services admin API disabled",
                ),
            })
    }
}

fn trusted_issuers(raw: &[String]) -> Vec<TrustedIssuer> {
    raw.iter()
        .filter_map(|issuer| {
            let issuer = issuer.trim().trim_end_matches('/');
            if issuer.is_empty() {
                return None;
            }
            Some(TrustedIssuer {
                issuer: issuer.to_owned(),
                jwks_url: format!("{issuer}/protocol/openid-connect/certs"),
            })
        })
        .collect()
}

/// The authenticated portal administrator for one request.
pub struct PortalAdmin(pub PortalAdminPrincipal);

impl FromRequestParts<AppState> for PortalAdmin {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let principal = state
            .tenant_services
            .authenticate_service_admin(&parts.headers)
            .await?;
        attribute(&parts.extensions, Holder::Platform);
        Ok(Self(principal))
    }
}

/// Map a refused body to its problem.
fn body_rejection(rejection: BoundedRejection) -> ApiError {
    match rejection {
        BoundedRejection::Json(rejection) => json_rejection(rejection),
        BoundedRejection::Unparsed(unparsed) => unparsed.into(),
    }
}

/// Map an axum `Json` rejection to the contract RFC 9457 problem (`invalid_body` /
/// `invalid_field`), never a plain-text framework 415/422.
fn json_rejection(rejection: JsonRejection) -> ApiError {
    let status = rejection.status();
    let detail = rejection.body_text();
    match rejection {
        JsonRejection::MissingJsonContentType(_) => ApiError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "invalid_body",
            "content-type must be application/json",
        ),
        _ => ApiError::new(status, "invalid_body", detail),
    }
}

fn invalid_field(field: &str, detail: impl Into<String>) -> ApiError {
    let detail = detail.into();
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid_field",
        detail.clone(),
    )
    .with_errors(vec![FieldError {
        field: field.to_owned(),
        code: "invalid_field".to_owned(),
        detail,
    }])
}

/// Validate an admin request object against the closed member set and field types, returning
/// `invalid_field` naming the offending member (or `invalid_body` for a non-object body).
fn validate_admin_object(
    value: &Value,
    allowed: &[&str],
    string_fields: &[&str],
    bool_fields: &[&str],
    object_fields: &[&str],
) -> Result<(), ApiError> {
    let Some(object) = value.as_object() else {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_body",
            "the request body must be a JSON object",
        ));
    };
    for (key, member) in object {
        if !allowed.contains(&key.as_str()) {
            return Err(invalid_field(
                key,
                format!("{key:?} is not a member of this request body"),
            ));
        }
        if member.is_null() {
            continue;
        }
        if string_fields.contains(&key.as_str()) && !member.is_string() {
            return Err(invalid_field(key, format!("{key:?} must be a string")));
        }
        if bool_fields.contains(&key.as_str()) && !member.is_boolean() {
            return Err(invalid_field(key, format!("{key:?} must be a boolean")));
        }
        if object_fields.contains(&key.as_str()) && !member.is_object() {
            return Err(invalid_field(key, format!("{key:?} must be an object")));
        }
    }
    Ok(())
}

/// Decode the admin PUT body: rejection/unknown-field/wrong-type refusals are contract problems.
fn parse_write_body(
    payload: Result<Bounded<Value>, BoundedRejection>,
) -> Result<ServiceWriteBody, ApiError> {
    let Bounded(value) = payload.map_err(body_rejection)?;
    validate_admin_object(
        &value,
        &[
            "destination_url",
            "provider",
            "api_format",
            "model",
            "token",
            "clear_token",
            "settings",
        ],
        &[
            "destination_url",
            "provider",
            "api_format",
            "model",
            "token",
        ],
        &["clear_token"],
        &["settings"],
    )?;
    serde_json::from_value(value).map_err(|error| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_body",
            error.to_string(),
        )
    })
}

/// Decode the admin test body: rejection/unknown-field/wrong-type refusals are contract problems.
fn parse_test_body(
    payload: Result<Bounded<Value>, BoundedRejection>,
) -> Result<ServiceTestBody, ApiError> {
    let Bounded(value) = payload.map_err(body_rejection)?;
    validate_admin_object(
        &value,
        &[
            "destination_url",
            "provider",
            "api_format",
            "model",
            "token",
            "settings",
        ],
        &[
            "destination_url",
            "provider",
            "api_format",
            "model",
            "token",
        ],
        &[],
        &["settings"],
    )?;
    serde_json::from_value(value).map_err(|error| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_body",
            error.to_string(),
        )
    })
}

fn parse_tenant(raw: Uuid) -> Result<TenantId, ApiError> {
    TenantId::from_uuid(raw).map_err(|_| ApiError::bad_request("a tenant id must not be nil"))
}

async fn ensure_tenant(state: &AppState, tenant: TenantId) -> Result<(), ApiError> {
    match conveyor_store::tenants::slug_by_id(&state.pool, tenant.as_uuid()).await {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(ApiError::not_found("tenant")),
        Err(error) => {
            tracing::error!(%error, "tenant services: check tenant existence");
            Err(ApiError::internal("the request could not be completed"))
        }
    }
}

fn action_error(error: ActionError) -> ApiError {
    let errors: Vec<FieldError> = error
        .errors
        .iter()
        .map(|field| FieldError {
            field: field.field.clone(),
            code: field.code.clone(),
            detail: field.detail.clone(),
        })
        .collect();
    let mut mapped = ApiError::from_action(error);
    if !errors.is_empty() {
        mapped = mapped.with_errors(errors);
    }
    mapped
}

fn map_action<T>(result: Result<T, ActionError>) -> Result<T, ApiError> {
    result.map_err(action_error)
}

/// The canonical tenant-services catalogue for the admin console.
#[derive(Debug, Serialize, ToSchema)]
pub struct TenantServicesCatalog {
    /// Every canonical service in catalogue order.
    pub services: Vec<ServiceDefinition>,
}

/// `GET /api/admin/tenant-services/catalog` — canonical service definitions.
#[utoipa::path(
    get,
    path = "/api/admin/tenant-services/catalog",
    tag = "tenant-services",
    responses(
        (status = 200, description = "Canonical service definitions", body = TenantServicesCatalog),
        (status = 401, description = "Missing or invalid service/administrator token"),
        (status = 403, description = "Caller not allowed on the admin door"),
        (status = 503, description = "The admin door is not configured")
    )
)]
pub async fn catalog(
    State(_state): State<AppState>,
    _admin: PortalAdmin,
) -> Json<TenantServicesCatalog> {
    Json(TenantServicesCatalog {
        services: service_endpoint::catalogue(),
    })
}

/// `GET /api/admin/tenants/{tenant_id}/services` — every canonical service for one tenant.
#[utoipa::path(
    get,
    path = "/api/admin/tenants/{tenant_id}/services",
    tag = "tenant-services",
    params(("tenant_id" = Uuid, Path, description = "Tenant id")),
    responses(
        (status = 200, description = "The tenant's services in catalogue order", body = ServiceListOut),
        (status = 401, description = "Missing or invalid service/administrator token"),
        (status = 403, description = "Caller not allowed on the admin door"),
        (status = 404, description = "No such tenant"),
        (status = 503, description = "The admin door is not configured")
    )
)]
pub async fn list_services(
    State(state): State<AppState>,
    _admin: PortalAdmin,
    Path(raw_tenant): Path<Uuid>,
) -> Result<Json<ServiceListOut>, ApiError> {
    let tenant = parse_tenant(raw_tenant)?;
    ensure_tenant(&state, tenant).await?;
    let out = map_action(service_endpoint::admin_list(&state.pool, tenant).await)?;
    Ok(Json(out))
}

/// `GET /api/admin/tenants/{tenant_id}/services/{service}` — one service's registration.
#[utoipa::path(
    get,
    path = "/api/admin/tenants/{tenant_id}/services/{service}",
    tag = "tenant-services",
    params(
        ("tenant_id" = Uuid, Path, description = "Tenant id"),
        ("service" = String, Path, description = "Canonical service key")
    ),
    responses(
        (status = 200, description = "The service registration (never a token)", body = ServiceView),
        (status = 401, description = "Missing or invalid service/administrator token"),
        (status = 403, description = "Caller not allowed on the admin door"),
        (status = 404, description = "No such tenant"),
        (status = 422, description = "Unknown service key"),
        (status = 503, description = "The admin door is not configured")
    )
)]
pub async fn get_service(
    State(state): State<AppState>,
    _admin: PortalAdmin,
    Path((raw_tenant, service)): Path<(Uuid, String)>,
) -> Result<Json<ServiceView>, ApiError> {
    let tenant = parse_tenant(raw_tenant)?;
    ensure_tenant(&state, tenant).await?;
    let out = map_action(service_endpoint::admin_get(&state.pool, tenant, &service).await)?;
    Ok(Json(out))
}

/// `PUT /api/admin/tenants/{tenant_id}/services/{service}` — register or replace one service.
#[utoipa::path(
    put,
    path = "/api/admin/tenants/{tenant_id}/services/{service}",
    tag = "tenant-services",
    params(
        ("tenant_id" = Uuid, Path, description = "Tenant id"),
        ("service" = String, Path, description = "Canonical service key")
    ),
    request_body = ServiceWriteBody,
    responses(
        (status = 200, description = "The stored service registration (never a token)", body = ServiceView),
        (status = 401, description = "Missing or invalid service/administrator token"),
        (status = 403, description = "Caller not allowed on the admin door"),
        (status = 404, description = "No such tenant"),
        (status = 422, description = "Validation refusal"),
        (status = 503, description = "The admin door is not configured")
    )
)]
pub async fn put_service(
    State(state): State<AppState>,
    admin: PortalAdmin,
    Path((raw_tenant, service)): Path<(Uuid, String)>,
    payload: Result<Bounded<Value>, BoundedRejection>,
) -> Result<Json<ServiceView>, ApiError> {
    let body = parse_write_body(payload)?;
    let tenant = parse_tenant(raw_tenant)?;
    ensure_tenant(&state, tenant).await?;
    let input = body.into_write(&service);
    let out = map_action(
        service_endpoint::admin_set(&state.pool, tenant, &admin.0.actor_ref, input).await,
    )?;
    Ok(Json(out))
}

/// `DELETE /api/admin/tenants/{tenant_id}/services/{service}` — remove one registration and its
/// sealed credential.
#[utoipa::path(
    delete,
    path = "/api/admin/tenants/{tenant_id}/services/{service}",
    tag = "tenant-services",
    params(
        ("tenant_id" = Uuid, Path, description = "Tenant id"),
        ("service" = String, Path, description = "Canonical service key")
    ),
    responses(
        (status = 200, description = "The removed service is now absent/unconfigured", body = ServiceView),
        (status = 401, description = "Missing or invalid service/administrator token"),
        (status = 403, description = "Caller not allowed on the admin door"),
        (status = 404, description = "No such tenant"),
        (status = 422, description = "Unknown service key"),
        (status = 503, description = "The admin door is not configured")
    )
)]
pub async fn delete_service(
    State(state): State<AppState>,
    _admin: PortalAdmin,
    Path((raw_tenant, service)): Path<(Uuid, String)>,
) -> Result<Json<ServiceView>, ApiError> {
    let tenant = parse_tenant(raw_tenant)?;
    ensure_tenant(&state, tenant).await?;
    let out = map_action(service_endpoint::admin_delete(&state.pool, tenant, &service).await)?;
    Ok(Json(out))
}

/// `POST /api/admin/tenants/{tenant_id}/services/{service}/test` — probe the stored registration
/// (with optional draft overrides; nothing is persisted or echoed).
#[utoipa::path(
    post,
    path = "/api/admin/tenants/{tenant_id}/services/{service}/test",
    tag = "tenant-services",
    params(
        ("tenant_id" = Uuid, Path, description = "Tenant id"),
        ("service" = String, Path, description = "Canonical service key")
    ),
    request_body = ServiceTestBody,
    responses(
        (status = 200, description = "The probe result (never a token)", body = ServiceProbeOut),
        (status = 401, description = "Missing or invalid service/administrator token"),
        (status = 403, description = "Caller not allowed on the admin door"),
        (status = 404, description = "No such tenant"),
        (status = 422, description = "Unknown service key or invalid draft"),
        (status = 503, description = "The admin door is not configured")
    )
)]
pub async fn test_service(
    State(state): State<AppState>,
    _admin: PortalAdmin,
    Path((raw_tenant, service)): Path<(Uuid, String)>,
    payload: Result<Bounded<Value>, BoundedRejection>,
) -> Result<Json<ServiceProbeOut>, ApiError> {
    let body = parse_test_body(payload)?;
    let tenant = parse_tenant(raw_tenant)?;
    ensure_tenant(&state, tenant).await?;
    let input = body.into_test(&service);
    let out = map_action(service_endpoint::admin_test(&state.pool, tenant, input).await)?;
    Ok(Json(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use axum::response::IntoResponse;
    use conveyor_actions::spec::FieldError as ActionFieldError;

    use crate::memory::Unparsed;

    /// The admin tenant-services REST refusal path maps an action refusal to the same RFC 9457
    /// problem document the action HTTP surface returns: `application/problem+json`, `type` is
    /// the contract code and `errors[]` carries the field-level code.
    #[tokio::test]
    async fn admin_action_refusal_is_an_rfc9457_problem() {
        let error = ActionError::new(422, "unknown_service", "no such canonical service")
            .with_errors(vec![ActionFieldError {
                field: "service".to_owned(),
                code: "unknown_service".to_owned(),
                detail: "not a canonical service key".to_owned(),
            }]);
        let response = action_error(error).into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            response
                .headers()
                .get(axum::http::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("application/problem+json")
        );
        let bytes = to_bytes(response.into_body(), 64 * 1024)
            .await
            .expect("read the problem body");
        let body: serde_json::Value =
            serde_json::from_slice(&bytes).expect("the problem body is JSON");
        assert_eq!(body["type"], "unknown_service", "{body}");
        assert_eq!(body["status"], 422, "{body}");
        assert_eq!(body["errors"][0]["field"], "service", "{body}");
        assert_eq!(body["errors"][0]["code"], "unknown_service", "{body}");
        assert_eq!(
            body["errors"][0]["detail"], "not a canonical service key",
            "{body}"
        );
    }

    /// @verify=TSF3.4.1 — an admin REST unknown field is an RFC 9457 `invalid_field` problem,
    /// a wrong-typed field is `invalid_field` naming the field, and a missing JSON content type
    /// is an `invalid_body` problem — never the framework's plain 422/415.
    #[tokio::test]
    async fn admin_rest_unknown_field_is_invalid_field_problem() {
        use axum::extract::FromRequest;

        // Unknown field on the PUT body.
        let Err(error) = parse_write_body(Ok(Bounded(serde_json::json!({"bogus": true})))) else {
            panic!("an unknown member is refused");
        };
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            response
                .headers()
                .get(axum::http::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("application/problem+json")
        );
        let bytes = to_bytes(response.into_body(), 64 * 1024)
            .await
            .expect("read the problem body");
        let body: serde_json::Value =
            serde_json::from_slice(&bytes).expect("the problem body is JSON");
        assert_eq!(body["type"], "invalid_field", "{body}");
        assert_eq!(body["status"], 422, "{body}");
        assert_eq!(body["errors"][0]["field"], "bogus", "{body}");
        assert_eq!(body["errors"][0]["code"], "invalid_field", "{body}");

        // Wrong field type.
        let Err(error) = parse_write_body(Ok(Bounded(serde_json::json!({"destination_url": 7}))))
        else {
            panic!("a numeric destination_url is refused");
        };
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let bytes = to_bytes(response.into_body(), 64 * 1024)
            .await
            .expect("read the problem body");
        let body: serde_json::Value =
            serde_json::from_slice(&bytes).expect("the problem body is JSON");
        assert_eq!(body["type"], "invalid_field", "{body}");
        assert_eq!(body["errors"][0]["field"], "destination_url", "{body}");
        assert_eq!(body["errors"][0]["code"], "invalid_field", "{body}");

        // A non-object settings value is the same invalid_field problem.
        let Err(error) = parse_write_body(Ok(Bounded(serde_json::json!({"settings": "flat"}))))
        else {
            panic!("a string settings value is refused");
        };
        assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(error.code(), "invalid_field");
        let response = error.into_response();
        let bytes = to_bytes(response.into_body(), 64 * 1024)
            .await
            .expect("read the problem body");
        let body: serde_json::Value =
            serde_json::from_slice(&bytes).expect("the problem body is JSON");
        assert_eq!(body["type"], "invalid_field", "{body}");
        assert_eq!(body["errors"][0]["field"], "settings", "{body}");
        assert_eq!(body["errors"][0]["code"], "invalid_field", "{body}");

        // A body that was not parsed: 422 when it holds too much, 503 when there is no room now.
        for (unparsed, status) in [
            (
                Unparsed::Values("too much"),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (Unparsed::NoRoom, StatusCode::SERVICE_UNAVAILABLE),
        ] {
            let Err(error) = parse_write_body(Err(BoundedRejection::Unparsed(unparsed))) else {
                panic!("the body was not parsed");
            };
            assert_eq!(error.into_response().status(), status);
        }

        // Missing content type through the real axum Json extractor (415 -> invalid_body).
        let request = axum::http::Request::builder()
            .method("PUT")
            .uri("/api/admin/tenants/00000000-0000-0000-0000-000000000001/services/llm_medium")
            .header(axum::http::header::CONTENT_TYPE, "text/plain")
            .body(axum::body::Body::from("{}"))
            .expect("build the request");
        let rejection = Json::<Value>::from_request(request, &())
            .await
            .expect_err("a non-JSON content type is rejected before parsing");
        let Err(error) = parse_write_body(Err(BoundedRejection::Json(rejection))) else {
            panic!("the rejection is a contract problem");
        };
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
        assert_eq!(
            response
                .headers()
                .get(axum::http::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("application/problem+json")
        );
        let bytes = to_bytes(response.into_body(), 64 * 1024)
            .await
            .expect("read the problem body");
        let body: serde_json::Value =
            serde_json::from_slice(&bytes).expect("the problem body is JSON");
        assert_eq!(body["type"], "invalid_body", "{body}");
        assert_eq!(body["status"], 415, "{body}");
    }
}
