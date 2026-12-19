//! `/api/admin/*` — tenant inference policy administration.
//!
//! The shapes are a mix of named schemas and free-form objects, exactly as the capture has them:
//! policy documents are validated against the policy model, so the HTTP body is `dict[str, Any]`.
//!
//! Every handler authenticates FIRST, through the reference's two-token verifier: a public ingress
//! host is 404, an unconfigured pod is 503, a missing or invalid token is 401, an `azp` outside the
//! allowlist or a human without an admin role is 403. The handler body runs only for a proven
//! principal.

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::admin_auth::AdminPrincipal;
use crate::admin_policy::{self, Actor, CredentialMap, RegisteredCredential};
use crate::config::PolicyMode;
use crate::contract::schemas::{
    AnyObject,
    Body_activate_inference_policy_api_admin_tenants__tenant_id__inference_policy_activate_post,
    HTTPValidationError,
};
use crate::policy::PLATFORM_MODEL;
use crate::routing::Refusal;
use crate::state::AppState;
use crate::tenant_provider::{self, ProviderError};
use std::time::Instant;

/// The reference's `Depends(require_admin)`: 404 / 503 / 401 / 403, or the principal.
async fn require_admin(state: &AppState, headers: &HeaderMap) -> Result<AdminPrincipal, Refusal> {
    state
        .admin()
        .authenticate(headers, &state.config().public_host_suffixes)
        .await
}

/// The reference's `_tenant`: a canonical non-nil uuid, never a platform tenant, then the role.
fn tenant(
    state: &AppState,
    principal: &AdminPrincipal,
    raw: &str,
    write: bool,
) -> Result<Uuid, Refusal> {
    let parsed = Uuid::parse_str(raw.trim()).ok().filter(|id| !id.is_nil());
    let Some(parsed) = parsed else {
        return Err(Refusal::detail(
            StatusCode::UNPROCESSABLE_ENTITY,
            "tenant_id must be a non-nil uuid",
            "tenant_invalid",
        ));
    };
    let canonical = parsed.to_string();
    if state
        .config()
        .commercial_platform_tenant_ids
        .iter()
        .any(|listed| listed.trim().to_ascii_lowercase() == canonical)
    {
        return Err(Refusal::detail(
            StatusCode::FORBIDDEN,
            "platform_tenant",
            "platform_tenant",
        ));
    }
    principal.authorize(&canonical, write)?;
    Ok(parsed)
}

/// The reference's `_store`: the policy API is disabled in `off` mode, and a pod without a pool
/// serves nothing rather than pretending.
fn pool(state: &AppState) -> Result<&sqlx::PgPool, Refusal> {
    if state.config().policy_mode == PolicyMode::Off {
        return Err(store_disabled());
    }
    state.deps().ledger.as_ref().ok_or_else(store_disabled)
}

fn store_disabled() -> Refusal {
    Refusal::detail(
        StatusCode::SERVICE_UNAVAILABLE,
        "policy store disabled: INFERENCE_ROUTER_POLICY_MODE=off",
        "policy_store_disabled",
    )
}

/// FastAPI's 422 for a query parameter.
fn query_error(field: &str, message: &str) -> Refusal {
    Refusal {
        status: StatusCode::UNPROCESSABLE_ENTITY,
        body: json!({
            "detail": [{"type": "value_error", "loc": ["query", field], "msg": message}]
        }),
        headers: Vec::new(),
    }
}

/// FastAPI's 422 for a body field.
fn body_error(field: &str, kind: &str, message: &str, context: Value) -> Refusal {
    let mut detail = json!({
        "type": kind,
        "loc": ["body", field],
        "msg": message,
    });
    if !context.is_null() {
        detail["ctx"] = context;
    }
    Refusal {
        status: StatusCode::UNPROCESSABLE_ENTITY,
        body: json!({"detail": [detail]}),
        headers: Vec::new(),
    }
}

fn invalid_json() -> Refusal {
    Refusal {
        status: StatusCode::UNPROCESSABLE_ENTITY,
        body: json!({
            "detail": [{
                "type": "json_invalid",
                "loc": ["body", 0],
                "msg": "JSON decode error",
            }]
        }),
        headers: Vec::new(),
    }
}

fn internal(error: sqlx::Error) -> Response {
    tracing::error!(%error, "admin policy store failed");
    Refusal::detail(
        StatusCode::INTERNAL_SERVER_ERROR,
        "internal server error",
        "admin_store_error",
    )
    .into_response()
}

#[utoipa::path(
    get,
    path = "/api/admin/catalog",
    tag = "admin-tenants",
    summary = "The policy catalogue",
    responses((status = 200, body = inline(AnyObject)))
)]
pub async fn get_catalog(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let catalog = state.router().catalog();
    let mut names: Vec<&str> = catalog
        .providers
        .iter()
        .filter(|provider| provider.customer_eligible)
        .map(|provider| provider.name.as_str())
        .collect();
    names.sort_unstable();
    // A tenant_admin may only see its own tenant's registrations; a super_admin sees all.
    let scope_tenant = match principal.kind {
        crate::admin_auth::AdminKind::SuperAdmin => None,
        crate::admin_auth::AdminKind::TenantAdmin => match principal
            .tenant_id
            .as_deref()
            .and_then(|raw| Uuid::parse_str(raw.trim()).ok())
        {
            Some(tenant) => Some(tenant),
            None => {
                return Json(json!({
                    "platform": names
                        .into_iter()
                        .map(|name| json!({"provider": name, "models": [PLATFORM_MODEL]}))
                        .collect::<Vec<_>>(),
                    "owner": [],
                    "byo_providers": [],
                    "byo": [],
                    "routing": state.router().status_json(),
                }))
                .into_response();
            }
        },
    };
    // BYO providers/models come from the database registrations, never a hardcoded list.
    let byo = match state.deps().ledger.as_ref() {
        Some(pool) => match tenant_provider::catalog_summary_for(pool, scope_tenant).await {
            Ok(rows) => rows,
            Err(error) => {
                tracing::warn!(%error, "byo catalog summary failed");
                Vec::new()
            }
        },
        None => Vec::new(),
    };
    let byo_providers: Vec<&str> = byo.iter().map(|(provider, _)| provider.as_str()).collect();
    let byo_models: Vec<Value> = byo
        .iter()
        .map(|(provider, models)| json!({"provider": provider, "models": models}))
        .collect();
    Json(json!({
        "platform": names
            .into_iter()
            .map(|name| json!({"provider": name, "models": [PLATFORM_MODEL]}))
            .collect::<Vec<_>>(),
        "owner": [],
        "byo_providers": byo_providers,
        "byo": byo_models,
        "routing": state.router().status_json(),
    }))
    .into_response()
}

async fn tenant_credentials(pool: &sqlx::PgPool, tenant: Uuid) -> Result<CredentialMap, Response> {
    match tenant_provider::list_rows(pool, tenant).await {
        Ok(rows) => Ok(rows
            .into_iter()
            .map(|row| {
                let has_key = row.has_key();
                (
                    row.id,
                    RegisteredCredential {
                        id: row.id,
                        provider: row.provider,
                        protocol: row.protocol,
                        default_model: row.default_model,
                        models: row.models,
                        enabled: row.enabled,
                        has_key,
                    },
                )
            })
            .collect()),
        Err(error) => Err(internal(error)),
    }
}

fn provider_error(error: ProviderError) -> Response {
    match error {
        ProviderError::KeyUnavailable => Refusal::detail(
            StatusCode::SERVICE_UNAVAILABLE,
            "provider secret key is not configured (INFERENCE_ROUTER_SECRET_KEK)",
            "provider_store_disabled",
        )
        .into_response(),
        ProviderError::Invalid(message) => Refusal::detail(
            StatusCode::UNPROCESSABLE_ENTITY,
            message,
            "provider_invalid",
        )
        .into_response(),
        ProviderError::NotFound(name) => Refusal::detail(
            StatusCode::NOT_FOUND,
            format!("provider not found: {name}"),
            "provider_not_found",
        )
        .into_response(),
        ProviderError::Undecryptable
        | ProviderError::UnknownKeyId(_)
        | ProviderError::Database(_) => {
            tracing::error!(%error, "tenant provider store failed");
            Refusal::detail(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal server error",
                "provider_store_error",
            )
            .into_response()
        }
    }
}

fn provider_store(state: &AppState) -> Result<&sqlx::PgPool, Refusal> {
    pool(state)
}

fn provider_sealer(state: &AppState) -> Option<tenant_provider::Sealer> {
    state
        .config()
        .secret_kek
        .as_ref()
        .and_then(|kek| tenant_provider::Sealer::from_base64(kek.expose()).ok())
}

fn provider_actor(principal: &AdminPrincipal) -> tenant_provider::Actor {
    tenant_provider::Actor {
        kind: principal.kind.as_str().to_owned(),
        ref_hash: principal.ref_hash.clone(),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/tenants/{tenant_id}/providers",
    tag = "admin-tenants",
    summary = "List a tenant's BYO providers",
    params(("tenant_id" = String, Path)),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn list_tenant_providers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, false) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match provider_store(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match tenant_provider::list_rows(pool, tenant).await {
        Ok(rows) => Json(json!({
            "items": rows.iter().map(|row| row.metadata_json()).collect::<Vec<_>>()
        }))
        .into_response(),
        Err(error) => internal(error),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/tenants/{tenant_id}/providers/{name}",
    tag = "admin-tenants",
    summary = "Read one tenant BYO provider (masked)",
    params(("tenant_id" = String, Path), ("name" = String, Path)),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 404, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn get_tenant_provider(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, name)): Path<(String, String)>,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, false) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match provider_store(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match tenant_provider::load_by_name(pool, tenant, &name).await {
        Ok(Some(row)) => Json(row.metadata_json()).into_response(),
        Ok(None) => provider_error(ProviderError::NotFound(name)),
        Err(error) => internal(error),
    }
}

#[utoipa::path(
    put,
    path = "/api/admin/tenants/{tenant_id}/providers/{name}",
    tag = "admin-tenants",
    summary = "Create or update a tenant BYO provider",
    params(("tenant_id" = String, Path), ("name" = String, Path)),
    request_body = serde_json::Value,
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = inline(AnyObject))
    )
)]
pub async fn put_tenant_provider(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, name)): Path<(String, String)>,
    body: Bytes,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, true) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match provider_store(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let document: Value = match axum::Json::<Value>::from_bytes(&body) {
        Ok(axum::Json(document)) => document,
        Err(_) => return invalid_json().into_response(),
    };
    let input = match tenant_provider::parse_body(&document) {
        Ok(input) => input,
        Err(message) => {
            return Refusal::detail(
                StatusCode::UNPROCESSABLE_ENTITY,
                message,
                "provider_invalid",
            )
            .into_response();
        }
    };
    let sealer = provider_sealer(&state);
    let actor = provider_actor(&principal);
    match tenant_provider::upsert(
        pool,
        sealer.as_ref(),
        tenant,
        &name,
        &input,
        &actor,
        &state.config().byo_base_url_allowlist,
    )
    .await
    {
        Ok(row) => Json(row.metadata_json()).into_response(),
        Err(error) => provider_error(error),
    }
}

#[utoipa::path(
    delete,
    path = "/api/admin/tenants/{tenant_id}/providers/{name}",
    tag = "admin-tenants",
    summary = "Delete a tenant BYO provider",
    params(("tenant_id" = String, Path), ("name" = String, Path)),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 404, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn delete_tenant_provider(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, name)): Path<(String, String)>,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, true) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match provider_store(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let actor = provider_actor(&principal);
    match tenant_provider::delete(pool, tenant, &name, &actor).await {
        Ok(Some(deleted)) => Json(json!({"deleted": deleted})).into_response(),
        Ok(None) => provider_error(ProviderError::NotFound(name)),
        Err(error) => provider_error(error),
    }
}

#[utoipa::path(
    post,
    path = "/api/admin/tenants/{tenant_id}/providers/{name}/test",
    tag = "admin-tenants",
    summary = "Test a tenant BYO provider",
    params(("tenant_id" = String, Path), ("name" = String, Path)),
    request_body = serde_json::Value,
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 404, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn test_tenant_provider(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, name)): Path<(String, String)>,
    body: Bytes,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, true) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match provider_store(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let requested_model: Option<String> = if body.is_empty() {
        None
    } else {
        match axum::Json::<Value>::from_bytes(&body) {
            Ok(axum::Json(value)) => match value.get("model") {
                None | Some(Value::Null) => None,
                Some(Value::String(model)) => Some(model.clone()),
                Some(_) => {
                    return Refusal::detail(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "model must be a string",
                        "provider_invalid",
                    )
                    .into_response();
                }
            },
            Err(_) => return invalid_json().into_response(),
        }
    };
    let row = match tenant_provider::load_by_name(pool, tenant, &name).await {
        Ok(Some(row)) => row,
        Ok(None) => return provider_error(ProviderError::NotFound(name)),
        Err(error) => return internal(error),
    };
    let model = requested_model
        .filter(|model| !model.trim().is_empty())
        .unwrap_or_else(|| row.default_model.clone());
    let sealer = provider_sealer(&state);
    let started = Instant::now();
    let (ok, status, error) = match tenant_provider::open_row_key(&row, sealer.as_ref()) {
        Ok(Some(api_key)) => {
            let built =
                tenant_provider::build_for_row(&row, Some(api_key), state.router().slot_wait());
            match built {
                Ok(provider) => {
                    let request = serde_json::from_value::<
                        crate::contract::schemas::ChatCompletionRequest,
                    >(json!({
                        "model": model,
                        "messages": [{"role": "user", "content": "ping"}],
                        "max_tokens": 1,
                    }))
                    .expect("a minimal completion request");
                    match provider.complete(&request, Some(model.as_str())).await {
                        Ok(_) => (true, 200u16, None),
                        Err(upstream) => {
                            let status = match &upstream {
                                crate::provider::UpstreamError::Status { status, .. } => *status,
                                crate::provider::UpstreamError::BadRequest { .. } => 400,
                                crate::provider::UpstreamError::Timeout { .. } => 504,
                                crate::provider::UpstreamError::Transport { .. } => 502,
                                crate::provider::UpstreamError::QueueRejected { .. } => 503,
                                _ => 502,
                            };
                            (false, status, Some(upstream.describe()))
                        }
                    }
                }
                Err(build_error) => (false, 0, Some(build_error.to_string())),
            }
        }
        Ok(None) => (false, 0, Some("no API key configured".to_owned())),
        Err(key_error) => (false, 0, Some(key_error.to_string())),
    };
    let latency_ms = started.elapsed().as_millis() as i64;
    let actor = provider_actor(&principal);
    let _ = tenant_provider::audit_test(
        pool,
        tenant,
        row.id,
        &name,
        &actor,
        json!({"ok": ok, "status": status, "model": model, "error": error}),
    )
    .await;
    Json(json!({
        "ok": ok,
        "status": status,
        "latency_ms": latency_ms,
        "error": error,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct CallsQuery {
    correlation_id: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/admin/tenants/{tenant_id}/calls",
    tag = "admin-tenants",
    summary = "One tenant's calls for a correlation id",
    params(
        ("tenant_id" = String, Path),
        ("correlation_id" = String, Query, min_length = 1, max_length = 512)
    ),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn list_tenant_calls(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
    Query(query): Query<CallsQuery>,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, false) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let correlation_id = match query.correlation_id {
        None => return query_error("correlation_id", "Field required").into_response(),
        Some(id) if id.chars().count() < 1 => {
            return query_error("correlation_id", "String should have at least 1 character")
                .into_response();
        }
        Some(id) if id.chars().count() > 512 => {
            return query_error(
                "correlation_id",
                "String should have at most 512 characters",
            )
            .into_response();
        }
        Some(id) => id,
    };
    match admin_policy::tenant_calls(pool, tenant, &correlation_id).await {
        Ok(items) => Json(json!({"items": items})).into_response(),
        Err(error) => internal(error),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/tenants/{tenant_id}/inference-policy",
    tag = "admin-tenants",
    summary = "Read a tenant's inference policy",
    params(("tenant_id" = String, Path)),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn get_inference_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, false) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match admin_policy::describe(pool, tenant).await {
        Ok(body) => Json(body).into_response(),
        Err(error) => internal(error),
    }
}

#[utoipa::path(
    put,
    path = "/api/admin/tenants/{tenant_id}/inference-policy",
    tag = "admin-tenants",
    summary = "Write a tenant's inference policy",
    params(("tenant_id" = String, Path)),
    request_body = serde_json::Value,
    responses(
        (status = 200, body = serde_json::Value),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn put_inference_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
    body: Bytes,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, true) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let document: Value = match axum::Json::<Value>::from_bytes(&body) {
        Ok(axum::Json(document)) => document,
        Err(_) => return invalid_json().into_response(),
    };
    let platform_providers: Vec<String> = state
        .router()
        .catalog()
        .providers
        .iter()
        .filter(|provider| provider.customer_eligible)
        .map(|provider| provider.name.clone())
        .collect();
    let credentials = match tenant_credentials(pool, tenant).await {
        Ok(credentials) => credentials,
        Err(response) => return response,
    };
    let (parsed, violations) =
        admin_policy::validate_with(&document, &platform_providers, &credentials);
    let Some(parsed) = parsed else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error": "policy_invalid", "violations": violations})),
        )
            .into_response();
    };
    if !violations.is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error": "policy_invalid", "violations": violations})),
        )
            .into_response();
    }
    let actor = Actor {
        kind: principal.kind.as_str().to_owned(),
        ref_hash: principal.ref_hash.clone(),
    };
    match admin_policy::put(pool, tenant, &parsed, &actor).await {
        Ok(result) => Json(result.to_json()).into_response(),
        Err(error) => internal(error),
    }
}

#[derive(Debug, Deserialize)]
pub struct ActivateBody {
    version: Option<i64>,
}

#[utoipa::path(
    post,
    path = "/api/admin/tenants/{tenant_id}/inference-policy/activate",
    tag = "admin-tenants",
    summary = "Activate a policy version",
    params(("tenant_id" = String, Path)),
    request_body = Body_activate_inference_policy_api_admin_tenants__tenant_id__inference_policy_activate_post,
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn activate_inference_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
    body: Bytes,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, true) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let requested: ActivateBody = match axum::Json::<ActivateBody>::from_bytes(&body) {
        Ok(axum::Json(requested)) => requested,
        Err(_) => return invalid_json().into_response(),
    };
    let version = match requested.version {
        None => {
            return body_error("version", "missing", "Field required", Value::Null).into_response();
        }
        Some(version) if version < 1 => {
            return body_error(
                "version",
                "greater_than_equal",
                "Input should be greater than or equal to 1",
                json!({"ge": 1}),
            )
            .into_response();
        }
        Some(version) => version as i32,
    };
    let actor = Actor {
        kind: principal.kind.as_str().to_owned(),
        ref_hash: principal.ref_hash.clone(),
    };
    match admin_policy::activate(pool, tenant, version, &actor).await {
        Ok(Some(active)) => Json(json!({"active_version": active})).into_response(),
        Ok(None) => Refusal::detail(
            StatusCode::NOT_FOUND,
            "version not found",
            "version_not_found",
        )
        .into_response(),
        Err(error) => internal(error),
    }
}
