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
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::admin_auth::AdminPrincipal;
use crate::admin_policy::{self, Actor, CredentialMap, RegisteredCredential};
use crate::config::PolicyMode;
use crate::contract::schemas::{
    AnyObject,
    Body_activate_inference_policy_api_admin_tenants__tenant_id__inference_policy_activate_post,
    HTTPValidationError,
};
use crate::platform_model;
use crate::policy::PLATFORM_MODEL;
use crate::routing::Refusal;
use crate::state::AppState;
use crate::tenant_provider::{self, ProviderError};
use crate::tiers::PaidTier;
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
        | ProviderError::MalformedKeyId(_)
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
    tenant_provider::Sealer::from_config(state.config())
        .ok()
        .flatten()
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
    // The provider test may only probe models this credential is configured to serve. Refuse
    // before decrypting the key or dialling upstream, and without writing a provider_test audit.
    if !row.allowed_models().contains(&model) {
        return Refusal::detail(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("model is not allowed for this provider: {model}"),
            "provider_invalid",
        )
        .into_response();
    }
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

// ── Laya policy administration and shadow/quality summaries ──────────────────────────────────

fn laya_pool(state: &AppState) -> Result<&sqlx::PgPool, Refusal> {
    state.deps().ledger.as_ref().ok_or_else(store_disabled)
}

fn forbidden_admin() -> Refusal {
    Refusal::detail(StatusCode::FORBIDDEN, "forbidden", "admin_forbidden")
}

fn laya_class(raw: &str) -> Result<crate::laya::TrafficClass, Refusal> {
    crate::laya::TrafficClass::parse(raw.trim()).ok_or_else(|| {
        Refusal::detail(
            StatusCode::UNPROCESSABLE_ENTITY,
            "traffic_class must be tool_free_short, tool_free_long or tool_bearing",
            "traffic_class_invalid",
        )
    })
}

/// The Laya policy write body: every routing field explicit, unknown fields refused.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayaPolicyBody {
    pub expected_version: i64,
    pub mode: String,
    pub enabled: bool,
    pub small_safe_min_probability: f64,
    pub corroborating_min_probability: f64,
    pub min_margin: f64,
    pub holdout_percent: f64,
    pub quality_floor: f64,
    pub max_routed_share_percent: f64,
    pub min_net_saving_ms: f64,
    pub allow_truncated: bool,
    #[serde(default)]
    pub max_prompt_tokens: Option<i64>,
    #[serde(default)]
    pub max_completion_tokens: Option<i64>,
    #[serde(default)]
    pub max_laya_latency_ms: Option<i64>,
    #[serde(default)]
    pub note: Option<String>,
}

fn validate_laya_policy_body(
    body: LayaPolicyBody,
) -> Result<crate::laya_policy::PolicyUpdate, Refusal> {
    let mode = crate::laya_policy::PolicyMode::parse(body.mode.trim()).ok_or_else(|| {
        body_error(
            "mode",
            "literal_error",
            "Input should be 'off', 'shadow' or 'enforce'",
            json!({"expected": ["off", "shadow", "enforce"]}),
        )
    })?;
    if body.expected_version < 0 {
        return Err(body_error(
            "expected_version",
            "greater_than_equal",
            "Input should be greater than or equal to 0",
            json!({"ge": 0}),
        ));
    }
    let probabilities = [
        (
            "small_safe_min_probability",
            body.small_safe_min_probability,
        ),
        (
            "corroborating_min_probability",
            body.corroborating_min_probability,
        ),
        ("min_margin", body.min_margin),
        ("quality_floor", body.quality_floor),
    ];
    for (field, value) in probabilities {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return Err(body_error(
                field,
                "greater_than_equal",
                "Input should be a finite probability between 0 and 1",
                json!({"ge": 0.0, "le": 1.0}),
            ));
        }
    }
    for (field, value) in [
        ("holdout_percent", body.holdout_percent),
        ("max_routed_share_percent", body.max_routed_share_percent),
    ] {
        if !value.is_finite() || !(0.0..=100.0).contains(&value) {
            return Err(body_error(
                field,
                "greater_than_equal",
                "Input should be a finite percentage between 0 and 100",
                json!({"ge": 0.0, "le": 100.0}),
            ));
        }
    }
    if !body.min_net_saving_ms.is_finite() || body.min_net_saving_ms < 0.0 {
        return Err(body_error(
            "min_net_saving_ms",
            "greater_than_equal",
            "Input should be greater than or equal to 0",
            json!({"ge": 0}),
        ));
    }
    for (field, value) in [
        ("max_prompt_tokens", body.max_prompt_tokens),
        ("max_completion_tokens", body.max_completion_tokens),
        ("max_laya_latency_ms", body.max_laya_latency_ms),
    ] {
        if value.is_some_and(|guard| guard < 1) {
            return Err(body_error(
                field,
                "greater_than_equal",
                "Input should be greater than or equal to 1",
                json!({"ge": 1}),
            ));
        }
    }
    let note = body
        .note
        .map(|raw| raw.trim().to_owned())
        .filter(|note| !note.is_empty());
    if note.as_ref().is_some_and(|note| note.chars().count() > 500) {
        return Err(body_error(
            "note",
            "string_too_long",
            "String should have at most 500 characters",
            json!({"max_length": 500}),
        ));
    }
    Ok(crate::laya_policy::PolicyUpdate {
        mode,
        enabled: body.enabled,
        small_safe_min_probability: body.small_safe_min_probability,
        corroborating_min_probability: body.corroborating_min_probability,
        min_margin: body.min_margin,
        holdout_percent: body.holdout_percent,
        quality_floor: body.quality_floor,
        max_routed_share_percent: body.max_routed_share_percent,
        min_net_saving_ms: body.min_net_saving_ms,
        allow_truncated: body.allow_truncated,
        max_prompt_tokens: body.max_prompt_tokens,
        max_completion_tokens: body.max_completion_tokens,
        max_laya_latency_ms: body.max_laya_latency_ms,
        expected_version: body.expected_version,
        note,
    })
}

#[utoipa::path(
    get,
    path = "/api/admin/laya-policies",
    tag = "admin-tenants",
    summary = "List every tenant's Laya policies",
    responses((status = 200, body = inline(AnyObject)))
)]
pub async fn list_laya_policies(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    if principal.kind != crate::admin_auth::AdminKind::SuperAdmin {
        return forbidden_admin().into_response();
    }
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match crate::laya_policy::list_policy_rows(pool, None).await {
        Ok(policies) => Json(json!({"policies": policies})).into_response(),
        Err(error) => internal(error),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/tenants/{tenant_id}/laya-policies",
    tag = "admin-tenants",
    summary = "List a tenant's Laya policies",
    params(("tenant_id" = String, Path)),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn list_tenant_laya_policies(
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
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match crate::laya_policy::list_policy_rows(pool, Some(tenant)).await {
        Ok(policies) => Json(json!({"tenant_id": tenant, "policies": policies})).into_response(),
        Err(error) => internal(error),
    }
}

#[utoipa::path(
    put,
    path = "/api/admin/tenants/{tenant_id}/laya-policies/{traffic_class}",
    tag = "admin-tenants",
    summary = "Write a tenant's Laya policy for one traffic class",
    params(
        ("tenant_id" = String, Path),
        ("traffic_class" = String, Path)
    ),
    request_body = serde_json::Value,
    responses(
        (status = 200, body = serde_json::Value),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn put_tenant_laya_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, traffic_class)): Path<(String, String)>,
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
    let class = match laya_class(&traffic_class) {
        Ok(class) => class,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let parsed: LayaPolicyBody = match axum::Json::<LayaPolicyBody>::from_bytes(&body) {
        Ok(axum::Json(parsed)) => parsed,
        Err(_) => return invalid_json().into_response(),
    };
    let update = match validate_laya_policy_body(parsed) {
        Ok(update) => update,
        Err(refusal) => return refusal.into_response(),
    };
    let actor =
        crate::laya_policy::PolicyActor::admin(principal.kind.as_str(), &principal.ref_hash);
    match crate::laya_policy::admin_put_policy(pool, tenant, class, &update, &actor).await {
        Ok(policy) => {
            // Refresh this replica's cache immediately; peers follow on the epoch poll.
            refresh_laya_cache(&state, pool).await;
            let updated_at: Option<DateTime<Utc>> = sqlx::query_scalar(
                "SELECT updated_at
                   FROM inference_laya_policy
                  WHERE tenant_id = $1 AND traffic_class = $2",
            )
            .bind(tenant)
            .bind(class.as_str())
            .fetch_optional(pool)
            .await
            .unwrap_or(None);
            Json(crate::laya_policy::policy_json(&policy, updated_at)).into_response()
        }
        Err(crate::laya_policy::PolicyWriteError::Conflict { current }) => Refusal {
            status: StatusCode::CONFLICT,
            body: json!({"detail": "policy_version_conflict", "current_version": current}),
            headers: Vec::new(),
        }
        .into_response(),
        Err(crate::laya_policy::PolicyWriteError::Database(error)) => internal(error),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/tenants/{tenant_id}/laya-policies/{traffic_class}/history",
    tag = "admin-tenants",
    summary = "List a tenant's Laya policy history for one traffic class",
    params(
        ("tenant_id" = String, Path),
        ("traffic_class" = String, Path)
    ),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn get_tenant_laya_policy_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, traffic_class)): Path<(String, String)>,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tenant = match tenant(&state, &principal, &tenant_id, false) {
        Ok(tenant) => tenant,
        Err(refusal) => return refusal.into_response(),
    };
    let class = match laya_class(&traffic_class) {
        Ok(class) => class,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match crate::laya_policy::load_policy_history(pool, tenant, class).await {
        Ok(history) => {
            Json(json!({"tenant_id": tenant, "traffic_class": class.as_str(), "history": history}))
                .into_response()
        }
        Err(error) => internal(error),
    }
}

async fn refresh_laya_cache(state: &AppState, pool: &sqlx::PgPool) {
    if let Ok(snapshot) = crate::laya_policy::load_policy_snapshot(pool).await {
        state.deps().laya_policy.replace_snapshot(snapshot);
    }
}

fn extract_default_entry(value: Value) -> Result<(String, Value), Refusal> {
    let Value::Object(mut object) = value else {
        return Err(invalid_json());
    };
    let class = object
        .remove("traffic_class")
        .and_then(|value| value.as_str().map(str::to_owned))
        .ok_or_else(|| body_error("traffic_class", "missing", "Field required", Value::Null))?;
    Ok((class, Value::Object(object)))
}

/// Parse a default-policy bulk write body. Accepted shapes are `{"policies":[{traffic_class,...}]}`,
/// a bare array of entries, and an object keyed by traffic class; exactly the three classes must
/// be present once each. Every entry uses the same field validation as a tenant policy write.
fn parse_default_policy_entries(
    body: &[u8],
) -> Result<Vec<(crate::laya::TrafficClass, crate::laya_policy::PolicyUpdate)>, Refusal> {
    let value: Value = match axum::Json::<Value>::from_bytes(body) {
        Ok(axum::Json(value)) => value,
        Err(_) => return Err(invalid_json()),
    };
    let mut raw_entries = Vec::new();
    match value {
        Value::Array(items) => {
            for item in items {
                raw_entries.push(extract_default_entry(item)?);
            }
        }
        Value::Object(mut object) => {
            if let Some(policies) = object.remove("policies") {
                match policies {
                    Value::Array(items) => {
                        for item in items {
                            raw_entries.push(extract_default_entry(item)?);
                        }
                    }
                    Value::Object(by_class) => {
                        for (class, entry) in by_class {
                            raw_entries.push((class, entry));
                        }
                    }
                    _ => return Err(invalid_json()),
                }
            } else {
                for (class, entry) in object {
                    raw_entries.push((class, entry));
                }
            }
        }
        _ => return Err(invalid_json()),
    }
    let mut updates = Vec::with_capacity(raw_entries.len());
    let mut seen = std::collections::BTreeSet::new();
    for (raw_class, entry) in raw_entries {
        let class = laya_class(&raw_class)?;
        if !seen.insert(class.as_str()) {
            return Err(body_error(
                "policies",
                "value_error",
                "each traffic_class may appear only once",
                json!({"traffic_class": raw_class}),
            ));
        }
        let parsed: LayaPolicyBody = match serde_json::from_value(entry) {
            Ok(parsed) => parsed,
            Err(_) => return Err(invalid_json()),
        };
        updates.push((class, validate_laya_policy_body(parsed)?));
    }
    if updates.len() != 3 {
        return Err(body_error(
            "policies",
            "value_error",
            "exactly tool_free_short, tool_free_long and tool_bearing are required",
            json!({"expected": ["tool_free_short", "tool_free_long", "tool_bearing"]}),
        ));
    }
    Ok(updates)
}

#[utoipa::path(
    get,
    path = "/api/admin/laya-policies/default",
    tag = "admin-tenants",
    summary = "List the tenant-agnostic Laya default policies",
    responses((status = 200, body = inline(AnyObject)))
)]
pub async fn list_default_laya_policies(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    if principal.kind != crate::admin_auth::AdminKind::SuperAdmin {
        return forbidden_admin().into_response();
    }
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match crate::laya_policy::list_default_policy_rows(pool).await {
        Ok(policies) => Json(json!({"policies": policies})).into_response(),
        Err(error) => internal(error),
    }
}

#[utoipa::path(
    put,
    path = "/api/admin/laya-policies/default",
    tag = "admin-tenants",
    summary = "Atomically write the three Laya default policies",
    request_body = serde_json::Value,
    responses(
        (status = 200, body = serde_json::Value),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn put_default_laya_policies(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    if principal.kind != crate::admin_auth::AdminKind::SuperAdmin {
        return forbidden_admin().into_response();
    }
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let updates = match parse_default_policy_entries(&body) {
        Ok(updates) => updates,
        Err(refusal) => return refusal.into_response(),
    };
    let actor =
        crate::laya_policy::PolicyActor::admin(principal.kind.as_str(), &principal.ref_hash);
    match crate::laya_policy::admin_put_default_policies(pool, &updates, &actor).await {
        Ok(_policies) => {
            refresh_laya_cache(&state, pool).await;
            match crate::laya_policy::list_default_policy_rows(pool).await {
                Ok(rows) => Json(json!({"policies": rows})).into_response(),
                Err(error) => internal(error),
            }
        }
        Err(crate::laya_policy::PolicyWriteError::Conflict { current }) => Refusal {
            status: StatusCode::CONFLICT,
            body: json!({"detail": "policy_version_conflict", "current_version": current}),
            headers: Vec::new(),
        }
        .into_response(),
        Err(crate::laya_policy::PolicyWriteError::Database(error)) => internal(error),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/laya-policies/default/{traffic_class}",
    tag = "admin-tenants",
    summary = "Read one Laya default policy for a traffic class",
    params(("traffic_class" = String, Path)),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn get_default_laya_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(traffic_class): Path<String>,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    if principal.kind != crate::admin_auth::AdminKind::SuperAdmin {
        return forbidden_admin().into_response();
    }
    let class = match laya_class(&traffic_class) {
        Ok(class) => class,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match crate::laya_policy::load_default_policy(pool, class).await {
        Ok(Some(policy)) => {
            let updated_at: Option<DateTime<Utc>> = sqlx::query_scalar(
                "SELECT updated_at
                   FROM inference_laya_policy_default
                  WHERE traffic_class = $1",
            )
            .bind(class.as_str())
            .fetch_optional(pool)
            .await
            .unwrap_or(None);
            Json(crate::laya_policy::default_policy_json(&policy, updated_at)).into_response()
        }
        Ok(None) => Refusal::detail(
            StatusCode::NOT_FOUND,
            "default laya policy not found",
            "default_policy_not_found",
        )
        .into_response(),
        Err(error) => internal(error),
    }
}

#[utoipa::path(
    put,
    path = "/api/admin/laya-policies/default/{traffic_class}",
    tag = "admin-tenants",
    summary = "Write one Laya default policy for a traffic class",
    params(("traffic_class" = String, Path)),
    request_body = serde_json::Value,
    responses(
        (status = 200, body = serde_json::Value),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn put_default_laya_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(traffic_class): Path<String>,
    body: Bytes,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    if principal.kind != crate::admin_auth::AdminKind::SuperAdmin {
        return forbidden_admin().into_response();
    }
    let class = match laya_class(&traffic_class) {
        Ok(class) => class,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let parsed: LayaPolicyBody = match axum::Json::<LayaPolicyBody>::from_bytes(&body) {
        Ok(axum::Json(parsed)) => parsed,
        Err(_) => return invalid_json().into_response(),
    };
    let update = match validate_laya_policy_body(parsed) {
        Ok(update) => update,
        Err(refusal) => return refusal.into_response(),
    };
    let actor =
        crate::laya_policy::PolicyActor::admin(principal.kind.as_str(), &principal.ref_hash);
    match crate::laya_policy::admin_put_default_policy(pool, class, &update, &actor).await {
        Ok(policy) => {
            refresh_laya_cache(&state, pool).await;
            let updated_at: Option<DateTime<Utc>> = sqlx::query_scalar(
                "SELECT updated_at
                   FROM inference_laya_policy_default
                  WHERE traffic_class = $1",
            )
            .bind(class.as_str())
            .fetch_optional(pool)
            .await
            .unwrap_or(None);
            Json(crate::laya_policy::default_policy_json(&policy, updated_at)).into_response()
        }
        Err(crate::laya_policy::PolicyWriteError::Conflict { current }) => Refusal {
            status: StatusCode::CONFLICT,
            body: json!({"detail": "policy_version_conflict", "current_version": current}),
            headers: Vec::new(),
        }
        .into_response(),
        Err(crate::laya_policy::PolicyWriteError::Database(error)) => internal(error),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/laya-policies/default/{traffic_class}/history",
    tag = "admin-tenants",
    summary = "List the Laya default policy history for one traffic class",
    params(("traffic_class" = String, Path)),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn get_default_laya_policy_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(traffic_class): Path<String>,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    if principal.kind != crate::admin_auth::AdminKind::SuperAdmin {
        return forbidden_admin().into_response();
    }
    let class = match laya_class(&traffic_class) {
        Ok(class) => class,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match crate::laya_policy::load_default_policy_history(pool, class).await {
        Ok(history) => Json(json!({
            "tenant_id": null,
            "traffic_class": class.as_str(),
            "history": history,
        }))
        .into_response(),
        Err(error) => internal(error),
    }
}

/// The fixed summary window: the last 24 hours.
const LAYA_SUMMARY_HOURS: i64 = 24;

fn summary_scope(principal: &AdminPrincipal) -> Result<Option<Uuid>, Refusal> {
    match principal.kind {
        crate::admin_auth::AdminKind::SuperAdmin => Ok(None),
        crate::admin_auth::AdminKind::TenantAdmin => {
            let tenant = principal
                .tenant_id
                .as_deref()
                .and_then(|raw| Uuid::parse_str(raw.trim()).ok())
                .ok_or_else(forbidden_admin)?;
            Ok(Some(tenant))
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/laya/calibration",
    tag = "admin-tenants",
    summary = "Laya shadow calibration aggregates over a bounded window",
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn get_laya_calibration_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let hours = LAYA_SUMMARY_HOURS;
    let scope = match summary_scope(&principal) {
        Ok(scope) => scope,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let rows = sqlx::query(
        "SELECT traffic_class, rubric_version,
                count(*)::bigint AS observations,
                count(*) FILTER (WHERE called_laya)::bigint AS called,
                count(*) FILTER (WHERE laya_error IS NOT NULL
                                   AND laya_error NOT LIKE 'abstain_%')::bigint AS errors,
                count(*) FILTER (WHERE laya_error LIKE 'abstain_%')::bigint AS abstains,
                count(*) FILTER (WHERE truncated)::bigint AS truncated,
                count(*) FILTER (WHERE small_safe_choice = 'small')::bigint AS small_safe,
                count(*) FILTER (WHERE corroborating_choice = 'no_external_or_tools')::bigint AS corroborating_safe,
                COALESCE(avg(laya_latency_ms)::double precision, 0::double precision) AS avg_latency_ms,
                COALESCE(percentile_cont(0.95) WITHIN GROUP (ORDER BY laya_latency_ms::double precision), 0::double precision) AS p95_latency_ms,
                COALESCE(avg(state_tokens)::double precision, 0::double precision) AS avg_state_tokens
           FROM inference_laya_shadow
          WHERE created_at >= now() - ($1::int * interval '1 hour')
            AND ($2::uuid IS NULL OR tenant_id = $2)
          GROUP BY traffic_class, rubric_version
          ORDER BY traffic_class, rubric_version",
    )
    .bind(hours as i32)
    .bind(scope)
    .fetch_all(pool)
    .await;
    match rows {
        Ok(rows) => {
            let mut groups = Vec::with_capacity(rows.len());
            for row in &rows {
                let mapped = (|| -> Result<Value, sqlx::Error> {
                    Ok(json!({
                        "traffic_class": row.try_get::<String, _>("traffic_class")?,
                        "rubric_version": row.try_get::<String, _>("rubric_version")?,
                        "observations": row.try_get::<i64, _>("observations")?,
                        "called": row.try_get::<i64, _>("called")?,
                        "errors": row.try_get::<i64, _>("errors")?,
                        "abstains": row.try_get::<i64, _>("abstains")?,
                        "truncated": row.try_get::<i64, _>("truncated")?,
                        "small_safe": row.try_get::<i64, _>("small_safe")?,
                        "corroborating_safe": row.try_get::<i64, _>("corroborating_safe")?,
                        "avg_latency_ms": row.try_get::<f64, _>("avg_latency_ms")?,
                        "p95_latency_ms": row.try_get::<f64, _>("p95_latency_ms")?,
                        "avg_state_tokens": row.try_get::<f64, _>("avg_state_tokens")?,
                    }))
                })();
                match mapped {
                    Ok(group) => groups.push(group),
                    Err(error) => return internal(error),
                }
            }
            Json(json!({"hours": hours, "tenant_id": scope, "groups": groups})).into_response()
        }
        Err(error) => internal(error),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/laya/quality",
    tag = "admin-tenants",
    summary = "Laya quality-sample and judge aggregates over a bounded window",
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn get_laya_quality_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let principal = match require_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let hours = LAYA_SUMMARY_HOURS;
    let scope = match summary_scope(&principal) {
        Ok(scope) => scope,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let rows = sqlx::query(
        "SELECT traffic_class, arm,
                count(*)::bigint AS samples,
                count(*) FILTER (WHERE judge_score IS NOT NULL)::bigint AS judged,
                count(*) FILTER (WHERE judge_error IS NOT NULL)::bigint AS judge_errors,
                COALESCE(avg(judge_score)::double precision, 0::double precision) AS avg_judge_score,
                count(*) FILTER (WHERE COALESCE(outcome_flags->>'unopened', 'false') = 'true'
                                   OR COALESCE(outcome_flags->>'truncated', 'false') = 'true'
                                   OR (outcome_flags->>'status' IS NOT NULL
                                       AND outcome_flags->>'status' NOT IN ('200', 'completed')))::bigint AS flagged,
                COALESCE(avg(latency_ms)::double precision, 0::double precision) AS avg_latency_ms,
                COALESCE(avg(completion_tokens)::double precision, 0::double precision) AS avg_completion_tokens,
                COALESCE(avg(ttft_ms)::double precision, 0::double precision) AS avg_ttft_ms
           FROM inference_quality_sample
          WHERE created_at >= now() - ($1::int * interval '1 hour')
            AND ($2::uuid IS NULL OR tenant_id = $2)
          GROUP BY traffic_class, arm
          ORDER BY traffic_class, arm",
    )
    .bind(hours as i32)
    .bind(scope)
    .fetch_all(pool)
    .await;
    match rows {
        Ok(rows) => {
            let mut groups = Vec::with_capacity(rows.len());
            for row in &rows {
                let mapped = (|| -> Result<Value, sqlx::Error> {
                    Ok(json!({
                        "traffic_class": row.try_get::<String, _>("traffic_class")?,
                        "arm": row.try_get::<String, _>("arm")?,
                        "samples": row.try_get::<i64, _>("samples")?,
                        "judged": row.try_get::<i64, _>("judged")?,
                        "judge_errors": row.try_get::<i64, _>("judge_errors")?,
                        "avg_judge_score": row.try_get::<f64, _>("avg_judge_score")?,
                        "flagged": row.try_get::<i64, _>("flagged")?,
                        "avg_latency_ms": row.try_get::<f64, _>("avg_latency_ms")?,
                        "avg_completion_tokens": row.try_get::<f64, _>("avg_completion_tokens")?,
                        "avg_ttft_ms": row.try_get::<f64, _>("avg_ttft_ms")?,
                    }))
                })();
                match mapped {
                    Ok(group) => groups.push(group),
                    Err(error) => return internal(error),
                }
            }
            Json(json!({"hours": hours, "tenant_id": scope, "groups": groups})).into_response()
        }
        Err(error) => internal(error),
    }
}

// ── the operator's provider, model and token for the paid tiers ──────────────────────────────

/// Only the platform's own administrator may see or change what the platform pays for.
async fn require_super_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AdminPrincipal, Refusal> {
    let principal = require_admin(state, headers).await?;
    if principal.kind != crate::admin_auth::AdminKind::SuperAdmin {
        return Err(forbidden_admin());
    }
    Ok(principal)
}

fn paid_tier(raw: &str) -> Result<PaidTier, Refusal> {
    PaidTier::from_model(raw).ok_or_else(|| {
        Refusal::detail(
            StatusCode::NOT_FOUND,
            "tier must be 'large' or 'extra-large'",
            "tier_unknown",
        )
    })
}

/// Serve a saved change on this replica now; the others follow within the poll interval.
async fn apply_platform_models(state: &AppState, pool: &sqlx::PgPool) -> Result<(), Response> {
    match platform_model::refresh(state.router(), pool, provider_sealer(state).as_ref()).await {
        Ok(crate::routing::ReloadOutcome::Rejected { reason }) => Err(Refusal::detail(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("the selection is saved but could not be applied: {reason}"),
            "platform_model_not_applied",
        )
        .into_response()),
        Ok(_) => Ok(()),
        Err(error) => Err(internal(error)),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/platform-models",
    tag = "admin-platform",
    summary = "List what serves the paid tiers",
    responses((status = 200, body = inline(AnyObject)))
)]
pub async fn list_platform_models(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(refusal) = require_super_admin(&state, &headers).await {
        return refusal.into_response();
    }
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let rows = match platform_model::list(pool).await {
        Ok(rows) => rows,
        Err(error) => return internal(error),
    };
    let base = state.router().base_catalog();
    let models: Vec<Value> = PaidTier::ALL
        .into_iter()
        .map(|tier| {
            rows.iter()
                .find(|row| row.tier == tier.model())
                .map_or_else(
                    || platform_model::catalog_json(&base, tier),
                    platform_model::PlatformModelRow::metadata_json,
                )
        })
        .collect();
    Json(json!({"models": models})).into_response()
}

#[utoipa::path(
    put,
    path = "/api/admin/platform-models/{tier}",
    tag = "admin-platform",
    summary = "Select the provider, model and token for a paid tier",
    params(("tier" = String, Path)),
    request_body = serde_json::Value,
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 422, body = inline(AnyObject))
    )
)]
pub async fn put_platform_model(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tier): Path<String>,
    body: Bytes,
) -> Response {
    let principal = match require_super_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tier = match paid_tier(&tier) {
        Ok(tier) => tier,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let document: Value = match axum::Json::<Value>::from_bytes(&body) {
        Ok(axum::Json(document)) => document,
        Err(_) => return invalid_json().into_response(),
    };
    let input = match platform_model::parse_input(&document, &state.config().byo_base_url_allowlist)
    {
        Ok(input) => input,
        Err(message) => return provider_error(ProviderError::Invalid(message)),
    };
    let row = match platform_model::upsert(
        pool,
        provider_sealer(&state).as_ref(),
        &state.router().base_catalog(),
        tier,
        &input,
        &provider_actor(&principal),
    )
    .await
    {
        Ok(row) => row,
        Err(error) => return provider_error(error),
    };
    match apply_platform_models(&state, pool).await {
        Ok(()) => Json(row.metadata_json()).into_response(),
        Err(response) => response,
    }
}

#[utoipa::path(
    delete,
    path = "/api/admin/platform-models/{tier}",
    tag = "admin-platform",
    summary = "Return a paid tier to the catalog's own provider",
    params(("tier" = String, Path)),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 404, body = inline(AnyObject))
    )
)]
pub async fn delete_platform_model(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tier): Path<String>,
) -> Response {
    let principal = match require_super_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tier = match paid_tier(&tier) {
        Ok(tier) => tier,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    match platform_model::delete(pool, tier, &provider_actor(&principal)).await {
        Ok(true) => {}
        Ok(false) => {
            return Refusal::detail(
                StatusCode::NOT_FOUND,
                "no selection is stored for this tier",
                "platform_model_not_found",
            )
            .into_response();
        }
        Err(error) => return internal(error),
    }
    match apply_platform_models(&state, pool).await {
        Ok(()) => Json(platform_model::catalog_json(
            &state.router().base_catalog(),
            tier,
        ))
        .into_response(),
        Err(response) => response,
    }
}

#[utoipa::path(
    post,
    path = "/api/admin/platform-models/{tier}/test",
    tag = "admin-platform",
    summary = "Call the provider that serves a paid tier",
    params(("tier" = String, Path)),
    responses(
        (status = 200, body = inline(AnyObject)),
        (status = 404, body = inline(AnyObject))
    )
)]
pub async fn test_platform_model(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tier): Path<String>,
) -> Response {
    let principal = match require_super_admin(&state, &headers).await {
        Ok(principal) => principal,
        Err(refusal) => return refusal.into_response(),
    };
    let tier = match paid_tier(&tier) {
        Ok(tier) => tier,
        Err(refusal) => return refusal.into_response(),
    };
    let pool = match laya_pool(&state) {
        Ok(pool) => pool,
        Err(refusal) => return refusal.into_response(),
    };
    let Some((provider, model)) = state.router().alias_provider(tier.model()) else {
        return Refusal::detail(
            StatusCode::NOT_FOUND,
            "no provider serves this tier",
            "platform_model_not_found",
        )
        .into_response();
    };
    let request =
        serde_json::from_value::<crate::contract::schemas::ChatCompletionRequest>(json!({
            "model": tier.model(),
            "messages": [{"role": "user", "content": "Reply with the word ok."}],
            "max_tokens": 16,
        }))
        .expect("a minimal completion request");
    let started = Instant::now();
    let result = provider.complete(&request, Some(model.as_str())).await;
    let latency_ms = started.elapsed().as_millis() as i64;
    // A vendor's error body may quote the token, so no body is relayed or audited.
    let error = result.as_ref().err().map(|error| match error {
        crate::provider::UpstreamError::Status {
            status: 401 | 403, ..
        } => "the provider refused the API token".to_owned(),
        crate::provider::UpstreamError::Status { status, .. } => {
            format!("the provider answered HTTP {status}; check the model name and the base URL")
        }
        crate::provider::UpstreamError::BadRequest { .. } => {
            "the provider rejected the request; check the model name".to_owned()
        }
        other => other.describe(),
    });
    let answer = json!({
        "ok": error.is_none(),
        "provider": provider.name(),
        "model": model,
        "latency_ms": latency_ms,
        "error": error,
    });
    if let Err(error) = platform_model::audit(
        pool,
        tier,
        "test",
        &provider_actor(&principal),
        answer.clone(),
    )
    .await
    {
        tracing::warn!(%error, "platform model test not audited");
    }
    Json(answer).into_response()
}
