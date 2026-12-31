//! The HTTP surface.
//!
//! `ROUTES` is the single declaration of what this service exposes: `router()` builds axum from
//! it and `--check-lock` compares it to the captured contract. A route that exists in one and not
//! the other is a failure, so a handler cannot be added or dropped silently.

pub mod admin;
pub mod canary;
pub mod completions;
pub mod health;
pub mod ledger;
pub mod messages;
pub mod models;
pub mod providers;
pub mod replay;
pub mod whoami;

use axum::Router;
use axum::routing::{get, patch, post, put};

use crate::metrics;
use crate::state::AppState;

/// `(METHOD, path)` for every operation this service registers.
pub const ROUTES: &[(&str, &str)] = &[
    ("GET", "/"),
    ("GET", "/health"),
    ("GET", "/health/live"),
    ("GET", "/health/ready"),
    ("GET", "/api/models"),
    ("GET", "/api/providers"),
    ("GET", "/api/providers/{name}/models"),
    ("GET", "/api/whoami"),
    ("POST", "/api/chat/completions"),
    ("GET", "/api/internal/inference-calls"),
    ("GET", "/api/internal/inference-calls/pinning-summary"),
    ("GET", "/api/internal/inference-calls/repeat-groups"),
    ("GET", "/api/internal/inference-calls/summary"),
    ("GET", "/api/internal/inference-calls/{call_id}/capture"),
    ("GET", "/api/internal/served-models/timeline"),
    ("GET", "/api/replay/invocation-log"),
    (
        "PATCH",
        "/api/replay/invocation-log/by-correlation/{correlation_id}",
    ),
    ("PATCH", "/api/replay/invocation-log/{log_id}"),
    ("POST", "/api/canary/promote-prompt"),
    ("POST", "/api/canary/prompt/configure"),
    ("GET", "/api/canary/prompt/{worker_name}"),
    ("POST", "/api/canary/rollback-prompt"),
    ("GET", "/api/admin/catalog"),
    ("GET", "/api/admin/tenants/{tenant_id}/calls"),
    ("GET", "/api/admin/tenants/{tenant_id}/inference-policy"),
    ("PUT", "/api/admin/tenants/{tenant_id}/inference-policy"),
    (
        "POST",
        "/api/admin/tenants/{tenant_id}/inference-policy/activate",
    ),
    ("GET", "/api/admin/tenants/{tenant_id}/providers"),
    ("GET", "/api/admin/tenants/{tenant_id}/providers/{name}"),
    ("PUT", "/api/admin/tenants/{tenant_id}/providers/{name}"),
    ("DELETE", "/api/admin/tenants/{tenant_id}/providers/{name}"),
    (
        "POST",
        "/api/admin/tenants/{tenant_id}/providers/{name}/test",
    ),
    ("GET", "/api/admin/platform-models"),
    ("PUT", "/api/admin/platform-models/{tier}"),
    ("DELETE", "/api/admin/platform-models/{tier}"),
    ("POST", "/api/admin/platform-models/{tier}/test"),
    ("GET", "/api/admin/laya-policies"),
    ("GET", "/api/admin/laya-policies/default"),
    ("PUT", "/api/admin/laya-policies/default"),
    ("GET", "/api/admin/laya-policies/default/{traffic_class}"),
    ("PUT", "/api/admin/laya-policies/default/{traffic_class}"),
    (
        "GET",
        "/api/admin/laya-policies/default/{traffic_class}/history",
    ),
    ("GET", "/api/admin/laya/calibration"),
    ("GET", "/api/admin/laya/quality"),
    ("GET", "/api/admin/tenants/{tenant_id}/laya-policies"),
    (
        "PUT",
        "/api/admin/tenants/{tenant_id}/laya-policies/{traffic_class}",
    ),
    (
        "GET",
        "/api/admin/tenants/{tenant_id}/laya-policies/{traffic_class}/history",
    ),
];

#[derive(utoipa::OpenApi)]
#[openapi(
    info(
        title = "inference-router",
        description = "OpenAI-compatible inference proxy with intelligent routing and failover \
                       across configurable provider backends.",
        version = env!("CARGO_PKG_VERSION")
    ),
    paths(
        health::root,
        health::health,
        health::liveness,
        health::readiness,
        models::list_models,
        providers::list_providers,
        providers::list_provider_models,
        whoami::whoami,
        completions::create_chat_completion,
        ledger::list_inference_calls,
        ledger::pinning_summary,
        ledger::repeat_groups,
        ledger::calls_summary,
        ledger::capture_call,
        ledger::served_models_timeline,
        replay::list_invocation_log,
        replay::patch_invocation_log_by_correlation,
        replay::patch_invocation_log,
        canary::promote_prompt,
        canary::configure_prompt,
        canary::get_prompt_canary,
        canary::rollback_prompt,
        admin::get_catalog,
        admin::list_tenant_calls,
        admin::get_inference_policy,
        admin::put_inference_policy,
        admin::activate_inference_policy,
        admin::list_tenant_providers,
        admin::get_tenant_provider,
        admin::put_tenant_provider,
        admin::delete_tenant_provider,
        admin::test_tenant_provider,
        admin::list_platform_models,
        admin::put_platform_model,
        admin::delete_platform_model,
        admin::test_platform_model,
        admin::list_laya_policies,
        admin::list_default_laya_policies,
        admin::put_default_laya_policies,
        admin::get_default_laya_policy,
        admin::put_default_laya_policy,
        admin::get_default_laya_policy_history,
        admin::list_tenant_laya_policies,
        admin::put_tenant_laya_policy,
        admin::get_tenant_laya_policy_history,
        admin::get_laya_calibration_summary,
        admin::get_laya_quality_summary
    ),
    components(schemas(
        crate::contract::schemas::Body_activate_inference_policy_api_admin_tenants__tenant_id__inference_policy_activate_post,
        crate::contract::schemas::ChatCompletionRequest,
        crate::contract::schemas::ChatCompletionResponse,
        crate::contract::schemas::ChatMessage,
        crate::contract::schemas::Choice,
        crate::contract::schemas::ConfigurePromptCanaryRequest,
        crate::contract::schemas::ConfigurePromptCanaryResponse,
        crate::contract::schemas::HTTPValidationError,
        health::HealthResponse,
        crate::contract::schemas::InvocationLogListResponse,
        crate::contract::schemas::InvocationLogRow,
        crate::contract::schemas::JsonSchemaSpec,
        health::LivenessResponse,
        crate::contract::schemas::ModelListResponse,
        crate::contract::schemas::ModelObject,
        crate::contract::schemas::PatchInvocationLogRequest,
        crate::contract::schemas::PatchInvocationLogResponse,
        crate::contract::schemas::PromotePromptRequest,
        crate::contract::schemas::PromotePromptResponse,
        crate::contract::schemas::PromptCanaryState,
        crate::contract::schemas::ProviderListResponse,
        crate::contract::schemas::ProviderModelListResponse,
        crate::contract::schemas::ProviderModelObject,
        crate::contract::schemas::ProviderObject,
        health::ReadinessResponse,
        crate::contract::schemas::ResponseFormat,
        crate::contract::schemas::RollbackPromptRequest,
        crate::contract::schemas::RollbackPromptResponse,
        crate::contract::schemas::ToolCall,
        crate::contract::schemas::ToolCallFunction,
        crate::contract::schemas::ToolFunctionSpec,
        crate::contract::schemas::ToolSpec,
        crate::contract::schemas::Usage,
        crate::contract::schemas::ValidationError,
        crate::contract::schemas::WhoamiResponse
    ))
)]
struct ApiDoc;

/// The document the service publishes (and `--check-lock` compares to the capture).
pub fn openapi() -> utoipa::openapi::OpenApi {
    <ApiDoc as utoipa::OpenApi>::openapi()
}

/// The HTTP application the binary serves.
pub fn router(state: AppState) -> Router {
    // Both completion paths, wrapped in one admission counter. The reference's middleware counts a
    // POST on exactly these two routes, before the body is parsed — so its 422 is counted and the
    // handler's own 401 is not. `/v1/chat/completions` is the OpenAI-SDK alias, deliberately NOT in
    // `ROUTES`/utoipa for the same reason as `/v1/models`: the reference registers it
    // `include_in_schema=False`, and `--check-lock` compares against the captured 27.
    let completions: Router<AppState> = Router::new()
        .route(
            "/api/chat/completions",
            post(completions::create_chat_completion),
        )
        .route(
            "/v1/chat/completions",
            post(completions::create_chat_completion),
        )
        .route_layer(axum::middleware::from_fn(metrics::count_completion_request));
    // The Anthropic Messages dialect, for clients that cannot speak OpenAI (Claude Code). It is
    // an adapter onto `create_chat_completion`, so it is counted by the same admission counter
    // and metered by the same path. Deliberately outside `ROUTES`/utoipa: the served contract is
    // the captured Python document, and `--check-lock` compares implementation to capture.
    // The body limit is raised above axum's 2 MB default because a real Claude Code turn carries
    // the whole conversation — measured at 3.2 MB against the direct route.
    let messages: Router<AppState> = Router::new()
        .route("/v1/messages", post(messages::create_message))
        .route("/v1/messages/count_tokens", post(messages::count_tokens))
        .layer(axum::extract::DefaultBodyLimit::max(messages::MAX_BODY))
        .route_layer(axum::middleware::from_fn(metrics::count_completion_request));
    Router::new()
        .route("/", get(health::root))
        .route("/health", get(health::health))
        .route("/health/live", get(health::liveness))
        .route("/health/ready", get(health::readiness))
        .route("/api/models", get(models::list_models))
        // The OpenAI-SDK alias: worker_management's provider model-list calls `GET /v1/models`.
        // Deliberately NOT in `ROUTES`/utoipa — the reference registers it
        // `include_in_schema=False`, and `--check-lock` compares against the captured 27.
        .route("/v1/models", get(models::list_models))
        .route("/api/providers", get(providers::list_providers))
        .route(
            "/api/providers/{name}/models",
            get(providers::list_provider_models),
        )
        .route("/api/whoami", get(whoami::whoami))
        .merge(completions)
        .merge(messages)
        .route(
            "/api/internal/inference-calls",
            get(ledger::list_inference_calls),
        )
        .route(
            "/api/internal/inference-calls/pinning-summary",
            get(ledger::pinning_summary),
        )
        .route(
            "/api/internal/inference-calls/repeat-groups",
            get(ledger::repeat_groups),
        )
        .route(
            "/api/internal/inference-calls/summary",
            get(ledger::calls_summary),
        )
        .route(
            "/api/internal/inference-calls/{call_id}/capture",
            get(ledger::capture_call),
        )
        .route(
            "/api/internal/served-models/timeline",
            get(ledger::served_models_timeline),
        )
        .route(
            "/api/replay/invocation-log",
            get(replay::list_invocation_log),
        )
        .route(
            "/api/replay/invocation-log/by-correlation/{correlation_id}",
            patch(replay::patch_invocation_log_by_correlation),
        )
        .route(
            "/api/replay/invocation-log/{log_id}",
            patch(replay::patch_invocation_log),
        )
        .route("/api/canary/promote-prompt", post(canary::promote_prompt))
        .route(
            "/api/canary/prompt/configure",
            post(canary::configure_prompt),
        )
        .route(
            "/api/canary/prompt/{worker_name}",
            get(canary::get_prompt_canary),
        )
        .route("/api/canary/rollback-prompt", post(canary::rollback_prompt))
        .route("/api/admin/catalog", get(admin::get_catalog))
        .route(
            "/api/admin/tenants/{tenant_id}/calls",
            get(admin::list_tenant_calls),
        )
        .route(
            "/api/admin/tenants/{tenant_id}/inference-policy",
            get(admin::get_inference_policy).put(admin::put_inference_policy),
        )
        .route(
            "/api/admin/tenants/{tenant_id}/inference-policy/activate",
            post(admin::activate_inference_policy),
        )
        .route(
            "/api/admin/tenants/{tenant_id}/providers",
            get(admin::list_tenant_providers),
        )
        .route(
            "/api/admin/tenants/{tenant_id}/providers/{name}",
            get(admin::get_tenant_provider)
                .put(admin::put_tenant_provider)
                .delete(admin::delete_tenant_provider),
        )
        .route(
            "/api/admin/tenants/{tenant_id}/providers/{name}/test",
            post(admin::test_tenant_provider),
        )
        .route(
            "/api/admin/platform-models",
            get(admin::list_platform_models),
        )
        .route(
            "/api/admin/platform-models/{tier}",
            put(admin::put_platform_model).delete(admin::delete_platform_model),
        )
        .route(
            "/api/admin/platform-models/{tier}/test",
            post(admin::test_platform_model),
        )
        .route("/api/admin/laya-policies", get(admin::list_laya_policies))
        .route(
            "/api/admin/laya-policies/default",
            get(admin::list_default_laya_policies).put(admin::put_default_laya_policies),
        )
        .route(
            "/api/admin/laya-policies/default/{traffic_class}",
            get(admin::get_default_laya_policy).put(admin::put_default_laya_policy),
        )
        .route(
            "/api/admin/laya-policies/default/{traffic_class}/history",
            get(admin::get_default_laya_policy_history),
        )
        .route(
            "/api/admin/laya/calibration",
            get(admin::get_laya_calibration_summary),
        )
        .route(
            "/api/admin/laya/quality",
            get(admin::get_laya_quality_summary),
        )
        .route(
            "/api/admin/tenants/{tenant_id}/laya-policies",
            get(admin::list_tenant_laya_policies),
        )
        .route(
            "/api/admin/tenants/{tenant_id}/laya-policies/{traffic_class}",
            put(admin::put_tenant_laya_policy),
        )
        .route(
            "/api/admin/tenants/{tenant_id}/laya-policies/{traffic_class}/history",
            get(admin::get_tenant_laya_policy_history),
        )
        .with_state(state)
}

/// The state the health tests need: no providers, defaults. Not for production.
#[cfg(test)]
pub(crate) fn test_state() -> AppState {
    use std::time::Duration;

    let config = crate::config::Config::from_lookup(|_| None).expect("defaults");
    let catalog = crate::catalog::Catalog::from_yaml("providers: []\ndefault_chain: []\n")
        .expect("an empty catalog");
    let router = crate::routing::RouterService::new(catalog, Duration::from_secs(1))
        .expect("no providers to build");
    AppState::new(config, router)
}
