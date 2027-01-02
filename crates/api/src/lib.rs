#![forbid(unsafe_code)]
//! HTTP surface: routers, the utoipa document, RFC 9457 `problem+json`, request ids,
//! health, metrics, `/api/me` and the S04 action surface.
//!
//! Every hand-written route is registered through `utoipa_axum::routes!`, so the served
//! router and the OpenAPI document are one object: a handler without `#[utoipa::path]`
//! does not compile in. A plain `Router::merge` would merge routes only and silently drop
//! the second crate's paths from the document — the reason `--print-openapi` would disagree
//! with what serves.
//!
//! The action routes are the one deliberate exception: their literal path items are
//! **generated from the `ActionSpec` registry** (`conveyor_actions::openapi`) rather than
//! written by hand, so there is still exactly one declaration per operation.

pub mod actions;
pub mod authoring_sources;
pub mod board;
mod body_budget;
pub mod book_download;
pub mod config;
pub mod copilot;
pub mod design;
pub mod dev;
pub mod documents;
pub mod error;
pub mod extract;
pub mod invocations;
pub mod issues;
pub mod job_routes;
pub mod jobs_artefacts;
pub mod meetings;
pub mod memory;
pub mod metrics;
pub mod models;
pub mod provisioning;
pub mod record;
pub mod request_id;
pub mod routes;
pub mod services;
pub mod state;
pub mod unit_readiness;
mod web;

use axum::body::{Body, Bytes};
use axum::extract::{FromRequest, Request, State};
use axum::http::{Method, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::memory::{BodyLimit, limit_body};

pub use config::{Config, ConfigError};
pub use error::{ApiError, FieldError, ProblemDetail};
pub use extract::{Caller, RequireLicence};
pub use metrics::Metrics;
pub use state::{AppState, Authenticator};

/// Document-level metadata. `info` is authored here, not taken from Cargo.toml, so the
/// published spec has one owner.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "conveyor",
        version = "0.1.0",
        description = "Tenant-isolated board, governance and processes service."
    ),
    tags(
        (name = "health", description = "Liveness and readiness"),
        (name = "identity", description = "Who the caller is and which tenant it acts in"),
        (name = "realtime", description = "The replaying server-sent event stream"),
        (name = "actions", description = "The action manifest and one invocation per action"),
        (name = "board", description = "The board read projections (GET only)"),
        (name = "channels", description = "Inbound channel callbacks (Telegram)"),
        (name = "copilot", description = "Conversations, turns and proposals"),
        (name = "platform", description = "Super-admin tenant provisioning and recovery"),
        (name = "signup", description = "Early-access signup intake and approval"),
        (name = "tenant-services", description = "Portal-admin tenant service endpoints (BYO provider registry)"),
        (name = "billing", description = "A tenant's cost and usage, read from billing_service"),
        (name = "jobs", description = "The runner's byte routes: pod-side reads/writes fenced by a job token, and the tenant-scoped human artefact reads"),
        (name = "issues", description = "The live issue registry read from GitHub")
    )
)]
struct ApiDoc;

/// Every documented hand-written route. `--print-openapi` serialises exactly this, folded
/// with the generated action operations.
fn api_router() -> OpenApiRouter<AppState> {
    // One `routes!` per endpoint. `routes!(a, b, c)` builds ONE MethodRouter from all the
    // handlers, so three GET handlers with three paths overlap and panic at startup.
    //
    // The job output route carries the media artefact ceiling as a route-specific transport
    // envelope (256 MiB), overriding the global 16 MiB default below; the instruction's declared
    // `max_bytes` stays the actual per-output cap.
    let job_output = OpenApiRouter::new()
        .routes(routes!(job_routes::job_output))
        .layer(middleware::from_fn_with_state(
            BodyLimit::raw(job_routes::MAX_JOB_OUTPUT_BYTES),
            limit_body,
        ));
    // #3353 P1: an authoring source upload may carry a video/package container up to the
    // document cap; the route-level envelope admits the multipart body (the document writer
    // still enforces the per-type byte cap).
    let authoring_sources = OpenApiRouter::new()
        .routes(routes!(authoring_sources::upload_source))
        .routes(routes!(authoring_sources::list_sources))
        .layer(middleware::from_fn_with_state(
            BodyLimit::raw(conveyor_actions::documents::MAX_VIDEO_UPLOAD_BYTES + 1024 * 1024),
            limit_body,
        ));
    let channel_inbound = OpenApiRouter::new()
        .routes(routes!(routes::channels::channel_inbound))
        .layer(middleware::from_fn_with_state(
            BodyLimit::json(routes::channels::MAX_INBOUND_BODY_BYTES).coded("update_too_large"),
            limit_body,
        ));
    // The signup routes take small JSON bodies, so they have limits of their own size.
    let signup_intake = OpenApiRouter::new()
        .routes(routes!(routes::signup::intake))
        .layer(middleware::from_fn_with_state(
            BodyLimit::json(routes::signup::MAX_INTAKE_BODY_BYTES),
            limit_body,
        ));
    let signup_decision = OpenApiRouter::new()
        .routes(routes!(routes::signup::telegram_decision))
        .layer(middleware::from_fn_with_state(
            BodyLimit::json(routes::signup::MAX_DECISION_BODY_BYTES),
            limit_body,
        ));
    let signup_operator = OpenApiRouter::new()
        .routes(routes!(routes::signup::approve))
        .routes(routes!(routes::signup::removal))
        .routes(routes!(routes::signup::resolve))
        .layer(middleware::from_fn_with_state(
            BodyLimit::json(routes::signup::MAX_OPERATOR_BODY_BYTES),
            limit_body,
        ));
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(routes::health::health))
        .routes(routes!(routes::health::live))
        .routes(routes!(routes::health::ready))
        .routes(routes!(routes::version::version))
        .routes(routes!(routes::me::me))
        // U1 (#998): the live issue registry; the same cache serves the pack's
        // `/design/data/issues.json` (served live from GitHub).
        .routes(routes!(issues::issues))
        .routes(routes!(routes::events::events))
        // A connector callback authenticates with its per-binding secret, never a bearer
        // token: it is deliberately outside `Caller` and the licence gate. One path serves
        // every connector kind (S06d).
        .merge(channel_inbound)
        .routes(routes!(board::projects))
        .routes(routes!(board::project))
        .routes(routes!(board::board))
        .routes(routes!(board::board_cards))
        .routes(routes!(board::board_webhooks))
        .routes(routes!(board::card))
        .routes(routes!(board::card_comments))
        // The rendered artefacts. Not actions: a browser cannot POST an invocation or send a
        // bearer header (CONTRACT §6), and these share the renderer with `models.render`.
        // One `routes!` per handler — combining GET handlers builds one MethodRouter and the
        // router panics at startup.
        .routes(routes!(documents::document_content))
        .merge(authoring_sources)
        .routes(routes!(authoring_sources::promote_source))
        // #144 — the runner's pod-side routes. They carry a job token, never a session: a pod has
        // no Caller and no licence, and the fence is the job row itself (ADR 0007 §Decision 4).
        .routes(routes!(job_routes::job_input))
        .routes(routes!(job_routes::job_progress))
        .routes(routes!(job_routes::job_result))
        .merge(job_output)
        // The human read path for a dispatched job's artefacts: a browser holds a session and a
        // licence, not a job token. Tenant-scoped store reads; no action, no schema change.
        .routes(routes!(jobs_artefacts::list_job_artefacts))
        .routes(routes!(jobs_artefacts::get_job_artefact))
        .routes(routes!(models::render_model))
        .routes(routes!(models::export_model_xmi))
        // S10 — the copilot. The chat transport is a route, not an action: streaming does not fit
        // an invocation, and that exemption is declared and asserted (S10-D6).
        .routes(routes!(copilot::actions))
        .routes(routes!(copilot::conversations::create))
        .routes(routes!(copilot::conversations::list))
        .routes(routes!(copilot::conversations::get))
        .routes(routes!(copilot::conversations::agents))
        .routes(routes!(copilot::conversations::list_turns))
        .routes(routes!(copilot::turns::create))
        // S2 2.2: the conversation surface — live hydration and declared surface actions.
        .routes(routes!(copilot::surface::get_surface))
        .routes(routes!(copilot::surface::surface_action))
        // S7.2: the asynchronous board question — a question card + bound run, answered back.
        .routes(routes!(copilot::ask::ask))
        // The Platform surface and the billing read. Routes, not actions: provisioning needs
        // a service credential the external-action engine cannot send, and the billing read
        // is a tenant-admin-or-super-admin projection with no invocation semantics.
        .routes(routes!(routes::platform::list))
        .routes(routes!(routes::platform::detail))
        .routes(routes!(routes::platform::readiness))
        .routes(routes!(routes::platform::create))
        .routes(routes!(routes::platform::invite_admin))
        .routes(routes!(routes::platform::retry))
        // conveyor#3583: the Platform member and invite management routes.
        .routes(routes!(routes::platform::list_members))
        .routes(routes!(routes::platform::set_member_role))
        .routes(routes!(routes::platform::remove_member))
        .routes(routes!(routes::platform::list_invites))
        .routes(routes!(routes::platform::create_invite))
        .routes(routes!(routes::platform::revoke_invite))
        // conveyor#2441 P3: early-access signup intake, Telegram decision and the
        // super-admin queue.
        .merge(signup_intake)
        .merge(signup_decision)
        .merge(signup_operator)
        .routes(routes!(routes::signup::list))
        .routes(routes!(routes::signup::detail))
        .routes(routes!(routes::signup::reject))
        .routes(routes!(routes::signup::retry))
        .routes(routes!(routes::signup::removal_retry))
        // Portal-admin tenant services (the `tenant_service_endpoint` registry).
        .routes(routes!(routes::tenant_services::catalog))
        .routes(routes!(routes::tenant_services::list_services))
        .routes(routes!(routes::tenant_services::get_service))
        .routes(routes!(routes::tenant_services::put_service))
        .routes(routes!(routes::tenant_services::delete_service))
        .routes(routes!(routes::tenant_services::test_service))
        .routes(routes!(routes::billing::tenant_billing))
}

/// The OpenAPI document. Needs no environment and no database: this is what makes
/// `--print-openapi` safe to run in a bare workspace (CONTRACT §16).
///
/// The utoipa router produces the base (the hand-written routes); the action operations are
/// folded in from the `ActionSpec` registry as JSON.
pub fn openapi() -> serde_json::Value {
    let (_, spec) = api_router().split_for_parts();
    let base = serde_json::to_value(&spec).expect("the OpenAPI document serializes");
    conveyor_actions::openapi::fold(base, conveyor_actions::registry())
}

/// The HTTP application the binary serves.
///
/// `/metrics` is added after `split_for_parts` on purpose: it is a Prometheus text
/// endpoint, not a JSON operation, and must not appear in the OpenAPI document. The MCP
/// transport is likewise not a REST operation.
pub fn app(state: AppState) -> Router {
    let (router, _) = api_router().split_for_parts();
    let mut router = router
        .route("/api/actions", get(actions::manifest))
        // The `spec_exempt` fallback (S4-D2): an unknown name is `action-not-found`, not a
        // router-level 404, and it is the same handler the literal routes use.
        .route(
            "/api/actions/{name}/invocations",
            post(actions::invoke_http),
        )
        // The poll half of the async invocation surface (#579). `spec_exempt`: it is a REST
        // endpoint over an engine record, not an action, and it is not in the registry.
        .route("/api/invocations/{id}", get(invocations::get))
        // T19 (#606): the calendar read of attendance; derived, read-only, not an action.
        .route("/api/meetings/{id}/ics", get(meetings::ics))
        // #2377 U2: the signed short-lived book delivery stream (no bearer; the HMAC handle
        // carries the tenant and expiry).
        .route("/api/downloads/file", get(book_download::file));

    // One literal route per registered action. Static segments win over `{name}`, so the
    // fallback only ever sees a name that is not in the registry.
    for spec in conveyor_actions::registry().iter() {
        let mut route = post(actions::invoke_http);
        // `documents.create` can carry a real HD video (video/mp4 or application/zip) as a base64
        // JSON envelope; only this route gets the document-create envelope. The action's own
        // byte cap (10 MiB ordinary, the configured limit for video/package) stays the rule.
        if spec.name.as_ref() == "documents.create" {
            let limit = state.config.document_create_limit;
            route = route.layer(middleware::from_fn_with_state(
                BodyLimit::create(limit),
                limit_body,
            ));
        }
        // The andon cord has a small pool of its own, and needs no more than a reason.
        if memory::is_control(spec.name.as_ref()) {
            route = route.layer(middleware::from_fn_with_state(
                BodyLimit::json(MAX_CONTROL_BODY_BYTES),
                limit_body,
            ));
        }
        router = router.route(&spec.route_path(), route);
    }

    let mcp = Router::new()
        .route_service(
            "/mcp",
            conveyor_actions::mcp::service(conveyor_actions::mcp::McpDeps {
                pool: state.pool.clone(),
                app_key: state.config.app_key.clone(),
            }),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), mcp_auth))
        .layer(middleware::from_fn_with_state(
            BodyLimit::json(conveyor_actions::mcp::MAX_BODY_BYTES),
            limit_body,
        ));
    router = router.merge(mcp);

    router
        .route("/metrics", axum::routing::get(metrics::metrics))
        // The dev cookie, same-origin: the server now serves the UI itself, so the old
        // dev-server proxy's login endpoint has to exist here too. It 404s unless dev auth is
        // enabled (the handler checks).
        .route("/__dev/login", post(web::dev_login))
        // The dev sign-out: clears the cookie so the console returns to the signed-out screen.
        // It 404s unless dev auth is enabled (the handler checks).
        .route("/__dev/logout", post(dev::dev_logout))
        // Every unmatched path is a problem document, never axum's empty-bodied 404 — unless
        // this build carries the static UI, in which case a non-API path is the SPA entry.
        .fallback(web::not_found_or_web)
        // axum's default body limit is 2 MiB, which would refuse a legal document upload BEFORE the action
        // ever saw it: the 10 MiB cap travels as base64 in JSON, i.e. ~14 MB of body. The limit here is the
        // transport envelope, not a rule — `documents.create` still enforces the 10 MiB byte cap, and this
        // only makes sure the request reaches it.
        .layer(middleware::from_fn_with_state(
            BodyLimit::json(memory::ORDINARY_BODY_BYTES),
            limit_body,
        ))
        // Every body claims memory while it is read, whichever route reads it.
        .layer(middleware::from_fn_with_state(
            state.clone(),
            memory::claim_bodies,
        ))
        // Inner of the request-id layer, so the problem body it builds is completed with
        // `instance` and `request_id` on the way out.
        .layer(middleware::from_fn(framework_problems))
        // The game host's hard boundary, applied outside the routes: axum routes pre-empt the
        // fallback, so `/mcp` (a real route) and the live design window could not otherwise be
        // refused on the game host. It runs before mcp_auth; the operator host is untouched.
        .layer(middleware::from_fn_with_state(
            state.clone(),
            web::game_host_gate,
        ))
        .layer(middleware::from_fn(request_id::layer))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// The 404 fallback: an unmatched path is RFC 9457, with the method and path in `detail`.
async fn not_found(method: Method, uri: Uri) -> ApiError {
    ApiError::not_found(format!("no route for {method} {}", uri.path()))
}

/// Turn the framework's own rejections into `problem+json` (CONTRACT §5: no plain-text or
/// empty-body errors).
///
/// A handler's `ApiError` is already a problem; these responses bypass one:
/// - a **405** from a `MethodRouter` (`Allow` header, plain body),
/// - a **`Query`/`Path` extraction rejection** (400, `text/plain`),
/// - the router's default **404**, if a future router stops using [`not_found`].
///
/// The layer sits inside the request-id middleware, so the body it produces receives
/// `instance` and `request_id` before it is sent.
async fn framework_problems(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let response = next.run(request).await;
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok());
    if content_type.is_some_and(|value| value.starts_with("application/problem+json")) {
        return response;
    }
    // A 400 that already carries JSON (rmcp's transport, for one) is not an extractor
    // rejection and is left alone; the Query/Path rejections are `text/plain`.
    let plain = content_type.is_none_or(|value| value.starts_with("text/plain"));
    let error = match status {
        StatusCode::NOT_FOUND => ApiError::not_found(format!("no route for {method} {path}")),
        StatusCode::METHOD_NOT_ALLOWED => ApiError::new(
            status,
            "method_not_allowed",
            format!("{method} is not allowed for {path}"),
        ),
        StatusCode::BAD_REQUEST if plain => {
            ApiError::bad_request("the request parameters could not be parsed")
        }
        _ => return response,
    };
    // RFC 9110 requires `Allow` on a 405; keep the framework's header.
    let allow = response.headers().get(header::ALLOW).cloned();
    let mut rewritten = error.into_response();
    if let Some(allow) = allow {
        rewritten.headers_mut().insert(header::ALLOW, allow);
    }
    rewritten
}

/// The `/mcp` credential gate. It runs BEFORE the rmcp service, so an unresolvable tenant
/// is an HTTP `401` and never reaches `tools/list`; the resolved `Session` is left in the
/// request extensions for the handler.
///
/// A body whose parsed values would take too much memory is refused here as well, because rmcp
/// parses the whole message itself. The body is read up to rmcp's own limit.
async fn mcp_auth(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let (mut parts, body) = request.into_parts();
    if let Err(error) = ready(&mut parts, state).await {
        return error.into_response();
    }
    if parts.method != Method::POST {
        return next.run(Request::from_parts(parts, body)).await;
    }
    let body = match Bytes::from_request(Request::from_parts(parts.clone(), body), &()).await {
        Ok(body) => body,
        Err(rejection) => return rejection.into_response(),
    };
    match memory::admit(&parts.extensions, &body, MAX_MCP_PARSED_BYTES, MCP_COPIES) {
        Ok(()) => {}
        Err(memory::Unparsed::Values(detail)) => return mcp_refusal(detail),
        Err(memory::Unparsed::NoRoom) => return ApiError::overloaded().into_response(),
    }
    // The claim travels in the extensions: rmcp hands them to the call, which may outlive this
    // request.
    next.run(Request::from_parts(parts, Body::from(body))).await
}

/// How many copies of a message's values rmcp holds while it reads one: it buffers them to tell the
/// kinds of message apart before it builds the values themselves.
const MCP_COPIES: usize = 3;

/// The most memory the parsed values of one MCP message may take, each copy.
const MAX_MCP_PARSED_BYTES: usize = 160 * 1024 * 1024;

/// The transport limit of the andon cord's own actions.
const MAX_CONTROL_BODY_BYTES: usize = 16 * 1024;

/// The answer rmcp gives to a message it cannot read: `400` with a JSON-RPC "invalid request".
fn mcp_refusal(detail: &str) -> Response {
    let error = serde_json::json!({
        "jsonrpc": "2.0",
        "id": null,
        "error": {"code": -32600, "message": format!("Invalid request: {detail}")},
    });
    (StatusCode::BAD_REQUEST, Json(error)).into_response()
}

async fn ready(parts: &mut axum::http::request::Parts, state: AppState) -> Result<(), ApiError> {
    use axum::extract::FromRequestParts;
    Caller::from_request_parts(parts, &state).await?;
    RequireLicence::from_request_parts(parts, &state).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use axum::extract::Query;
    use axum::http::Request;
    use tower::ServiceExt;

    /// The error paths with no `AppState`: the fallback and the rewriting layer are
    /// stateless, so the test serves the same router the binary does.
    fn errors_app() -> Router {
        #[derive(serde::Deserialize)]
        struct Params {
            limit: i64,
        }
        async fn query_handler(Query(params): Query<Params>) -> String {
            params.limit.to_string()
        }
        Router::new()
            .route("/health", get(|| async { "ok" }))
            .route("/api/events", get(query_handler))
            .fallback(not_found)
            .layer(middleware::from_fn(framework_problems))
            .layer(middleware::from_fn(request_id::layer))
    }

    async fn problem(request: Request<Body>) -> (StatusCode, serde_json::Value) {
        let response = errors_app().oneshot(request).await.expect("request");
        let status = response.status();
        assert_eq!(
            response
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("application/problem+json"),
            "{status} must be a problem document"
        );
        let bytes = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).expect("a JSON problem body"),
        )
    }

    #[tokio::test]
    async fn an_unknown_path_is_a_404_problem_with_instance_and_request_id() {
        let (status, body) = problem(
            Request::builder()
                .uri("/nope")
                .header(request_id::HEADER, "req-404")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        for member in [
            "type",
            "title",
            "status",
            "detail",
            "instance",
            "request_id",
        ] {
            assert!(body.get(member).is_some(), "missing {member}: {body}");
        }
        assert_eq!(body["type"], "not_found");
        assert_eq!(body["status"], 404);
        assert_eq!(body["instance"], "/nope");
        assert_eq!(body["request_id"], "req-404");
        assert!(body["detail"].as_str().unwrap().contains("/nope"));
    }

    #[tokio::test]
    async fn a_wrong_method_is_a_405_problem_and_keeps_allow() {
        let response = errors_app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert!(
            response.headers().get(header::ALLOW).is_some(),
            "RFC 9110 requires Allow on a 405"
        );
        assert_eq!(
            response
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("application/problem+json")
        );
        let bytes = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["type"], "method_not_allowed");
        assert_eq!(body["status"], 405);
        assert!(body.get("instance").is_some());
        assert!(body.get("request_id").is_some());
    }

    #[tokio::test]
    async fn a_query_rejection_is_a_400_problem_not_plain_text() {
        let (status, body) = problem(
            Request::builder()
                .uri("/api/events?limit=not-a-number")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["type"], "bad_request");
        assert_eq!(body["status"], 400);
        assert_eq!(body["instance"], "/api/events");
    }

    #[test]
    fn the_openapi_document_contains_the_identity_route_and_the_health_routes() {
        let spec = openapi();
        let paths = spec["paths"].as_object().expect("paths");
        for path in [
            "/api/me",
            "/health",
            "/health/live",
            "/health/ready",
            "/version",
            "/api/projects",
            "/api/projects/{id}",
            "/api/boards/{id}",
            "/api/boards/{id}/cards",
            "/api/boards/{id}/webhooks",
            "/api/cards/{id}",
            "/api/cards/{id}/comments",
            "/api/channels/{binding_id}/inbound",
        ] {
            assert!(paths.contains_key(path), "the document is missing {path}");
        }
        assert!(
            !paths.contains_key("/metrics"),
            "/metrics is a text scrape endpoint, not a documented JSON operation"
        );
    }

    #[test]
    fn every_action_has_a_documented_operation() {
        let spec = openapi();
        let registry = conveyor_actions::registry();
        // T17 (#87) adds the five `authoring.*` actions: 513 -> 518.
        // T19 (#606) adds the twelve `meetings.*` actions: 518 -> 530.
        // T5 (#77) adds eight internal kata actions: 530 -> 538; external stays 18.
        // S21 step 9 (#649) adds `cards.assign`: 538 -> 539.
        // T6 (#80) adds nine internal `development_projects.*` actions: 539 -> 548.
        // #77 T5 (main) adds `proofs.render`: 631 -> 632 (internal).
        // #842 (main) adds two internal actions (`feedback.create|list`): 632 -> 634.
        // #859 (main) adds one internal action (`proofs.attest`): 634 -> 635.
        // #854 T16 adds the SOP batch intake (`procedures.ingest_batch`): 635 -> 636 (internal).
        // #935 adds two internal actions (`cards.spec_get|spec_put`): 636 -> 638.
        // #958 adds one internal action (`procedures.convert_source`): 638 -> 639.
        // #976 adds one internal action (`tools.contract_check`): 639 -> 640.
        // T20 U1 (#1130) adds the six `positions.*` actions: 640 -> 646.
        // T20 U3 (#1141) adds the four `raci.*` actions: 646 -> 650.
        // T20 U2 (#1136) adds the eight seat-authority actions
        // (`positions.chain|escalate_for|delegate|revoke_delegation`,
        // `authority.grant|revoke|list|resolve`): 650 -> 658.
        // #1213 adds one internal action (`architecture.waivers_list`): 658 -> 659.
        // #1243 adds one internal action (`architecture.artifacts_retire`): 659 -> 660.
        // T20 U4 (#1169) adds the ten collaboration-layer actions: 660 -> 670.
        // #1257 (U8) adds the four `portfolios.*` actions: 670 -> 674.
        // #1259 (U2) adds `presence.list` and `runs.nudge` on top of main's registry
        // (#1317 workers.leases, #1308 coach.list/lessons.get/lessons.list).
        // #1388 (U9) adds `incidents.list`, `runbooks.mark` and `runbooks.list`; #1420 adds
        // the six `dev.*` composition actions; T13 (#1452) adds the internal
        // `actions.available` read; #1591 adds four internal plan/binding/dependency
        // actions, #1592 six programme-stream actions, #1593 five architecture
        // iteration actions, and #1606 the internal `capability_agents.usage` report.
        // #1735 (S18 executor tools) adds the three internal `benchmark_sandbox.*` actions
        // (`read_file`, `edit_file`, `run_tests`): 763 -> 766.
        // #1716 (B04) adds the four internal `blog.dossier_*` actions: 777 -> 781.
        // #1819 adds the internal `media.captions`: 781 -> 782. #1804 adds the eight internal
        // storyboard actions (`storyboards.*` seven and `vo_lines.set`): 782 -> 790,
        // 754 internal + 36 external at #1804's base. Main's later production, storyboard and
        // youtube lanes plus #1992's three internal `app_review.*` actions reach 826 internal +
        // 37 external (863). #1749 (M5V) adds 24 internal studio/media actions at the
        // 2026-12-11 merge: 850 internal + 37 external = 887. (`tools.publish` replaces the
        // internal `tool_authoring.publish`, net zero.) Main's later lanes add #2030's
        // `service_endpoint.test`, #1953's four, #1802's five and #1976's `decks.animate`,
        // and #1979's seven `blog.*` actions: 857 internal + 37 external = 894. #2188 adds the
        // internal `storyboards.export` read and #2122 the internal `review.artifacts` read:
        // 859 internal + 37 external = 896. #2318 (U1) adds the six §10.4 named verbs
        // (`jobs.create|update|release|retire`, `programme_config.get|set`): 865 internal + 37
        // external = 902. #2089 adds the internal `architecture.types_create` and
        // `architecture.artifacts_delete` at the 2026-12-12 merge: 867 internal + 37 external
        // (904). #2331 (U2) adds the nine §10.4 production/benefits/capabilities verbs
        // (`produce.asset|deck|publish_youtube|render`, `benefits.baseline|close|transition`,
        // `capabilities.design|publish`): 875 internal + 38 external = 913. #2276 adds the seven
        // internal cadence-cycle and MSP-track verbs (`cadences.plan|demo|retro|refine`,
        // `benefits.strategy|realization_plan|report`); #2345 adds the internal `speech.voices`
        // catalogue; main adds `decks.slide_preview` and `decks.templates` at the 2026-12-12
        // merge; #2347 adds the two internal `webdesign.redesign|refine` actions at the
        // 2026-12-13 merge, with #2423's `proofs.catalogue`, the #2359 lane's `run.gate` and
        // `tools.progress`, #2418's three internal per-clip studio operations
        // (`studio.clip_regenerate|clip_renarrate|clip_voiceover`), #2416's narration and
        // audiobook actions, #2409's internal `media.inspect_app` action, #2588's nine
        // external `coding_workspaces.*` actions, conveyor#2568's
        // conversations.import_turns|upsert, and #2377's `capabilities.*` /
        // `capability_domains.*` replacing `business_capabilities.*`, plus #2377 U3's five
        // internal actions (`site.plan|publish|verify`, `lead.capture`, `email.send`,
        // 21 `book.*`): count regenerated by check-registry-invariants.py.
        assert_eq!(
            registry.len(),
            1549,
            "the live registry: S04–S11 + S16 (216) + S17's 8 benchmark actions (224) + S13's 6 \
             workflows actions (230) + S19 Part B's 7 eval actions (237) + S13's 3 workflow_runs \
             (240) + S15's 3 knowledge/memory actions (243) + S15 step 5's 7 capability actions \
             (250) + the RBAC pass's 7 (roles.*, invites.*, members.remove) (257) + S13 step 8's \
             agent.run and inference.chat (259) + S13 step 9's workflow_traces.export (260) + S20's six \
             eval_climbs.* (266) + S20's eval_runs.regrade (267) + the web-UI lane's runs.get (268) + \
             S13's cards.list (269) + S19 Part C's seven (report, the three eval_audits.*, the two \
             eval_findings.*, export) (276) + S18 step 2's benchmark_runs.trend (277) + T1's 27
             plan-spine actions (378, internal 360) + S13's SOP/map \
             surface (procedures.*, process_maps.*) and S19's eval_grades.* + laya.judge (288) + \
             S13 session 3's four process_maps writes (292) + S06d's seven channels admin actions (299) + \
             #70's five console actions (documents.compose, projects.update, publish.start, \
             publish.status, repositories.update) (304) + #92's card_types.list (305) + T0's fifteen \
             organisation actions (320) + #139's eleven media kinds and the media.capabilities probe \
             (332) + #161's decks.render (333) + #182 slice A's five youtube actions \
             (client_set, client_get, connect, status, disconnect) (338) + slice B's three \
             publishing actions (upload, privacy, retract) (341) + the work store's five \
             (#156: documents.publish, documents.request_publish, documents.revision_list/get/restore) \
             (346) + #174's media.generate_image (347) + #173's produce.speech and media.transcribe \
             (349) + #160's inference_endpoint.get and inference_endpoint.set (351) + T1's 27
             plan-spine actions (378) + #170's six ops.* cluster reads (384) + #171's three
(404) + #282's three approval-policy actions (approval_policies.list, approval_policies.get, approval_policies.set) (407) + T3's six PM actions (pm.charter|plan|get|route_gate|close, changes.request) (413) + #305's fourteen MSP edit/read actions (benefits update/delete/link_list/unlink/transition_list/transition_upsert, tranches update/delete/review_list, cadences update/delete, wbs.delete, registers.delete, stakeholders.profile_delete) (427) + #154's analyse.site (428) + #164's analyse.video (429) + #303's two retirement actions (benefits.retire, tranches.retire) (431) + #295's cards.ledger_append and cards.ledger_list (433) + T9's twenty-six architecture actions (artifacts list/get/entries/links/create/update/approve/supersede/link, repository_search, profile get/tailor, board open/get/decide, contracts request/get/list/approve/supersede, phases_advance, reviews record/waive, maturity assess/plan, skills_assess) (459) + T13's tools.call (460) + #366's two spreadsheet actions (462) + T4's four coach actions (coach.interrupt|triage|remedy|escalate) (466) + T14's three estate-toolkit actions (toolkits.publish, tools.probe, tools.usage) (469) + #385's three \
             architecture reads (maturity_list, skills_list, board_list) (472) + T11's eight metrics actions (metrics.flow, metrics.job, metrics.usage, metrics.programme, metrics.maturity, metrics.reconcile, metrics.threshold_get, metrics.threshold_update) (480) + T16's five procedures actions (procedures.ingest_sop, procedures.ingest_process, procedures.ingest_rdf, procedures.validate, procedures.review_source) (485) + T7's six operations actions (ops.incident|triage|mitigate|postmortem|resolve, ops.flag_flip) (491) + #450's retirement of the worker-graph read, with the four V1 displays served internally (490) + #462's programmes.refresh (491) + #508's six \
             write-path actions (projects.activate|pause|archive|baseline|programme_meta, \
             tranches.authorise) (497) + #511's five \
             rework-path actions (programmes.baseline|baseline_approve|baselines_list, \
             projects.charter, projects.reopen) (502) + #524's closure-request action \
             (projects.close_request) (503) + T15's ten authoring/BYO actions \
             (toolkits.import_openapi|register_mcp|discover_mcp, \
             tool_authoring.draft|validate|test|review|publish|promote, tools.dispatch) (596) + \
             #526's reviews_get (504), its four SAFe demo and \
             lesson actions (508), its two retro actions (510), its cadences.approve_plan \
             (511) and its tranches.resume (512), plus the five tenant-asset authoring actions \
             (authoring.intake|draft|review|publish, authoring.assets) (517) + T5's ten kata \
             actions (kata.open|observe|analyse|propose|measure|adopt|propagate|close, \
             kata.get|list) (527) + v1-w1c-3's ladder.prepare and laya.classify (529) + \
             v1-w1c-4's five decision-option actions \
             (decision_options.create|update|publish|refine|get) (534) + #15's five \
             prompt_recipes actions (create, get, list, activate, retire) (539) + #560's five \
             scientific read actions (scientific_stats.meta_analysis|confidence_interval|trend, \
             scientific_formal.translate|verify) (546) + #556/#590's eight internal storage, tool-binding \
             and resume actions (554) + #526's five governed_assets actions (559). \
             Main's a94d2634 commits add T12's kata.standardise|stretch|sustain and #655's \
             authoring.intakes; S21 step 10's ladder.case, ladder.precheck and \
             decision_option_sets.get|set are retired with the duplicate ladder path; T11's \
             metrics.reconciliation read is the 604th action; T11's billing shim adds one \
             external read (`billing.rollup`), the 619th (619: 594 internal, 25 external); \
             v1-w2c-5's `trace_links.view` is the 620th (595 internal, 25 external). \
             The count is asserted here because this crate serves the registry; a lane that adds \
             an action bumps it."
        );
        let paths = spec["paths"].as_object().expect("paths");
        for action in registry.iter() {
            let path = action.route_path();
            assert!(
                paths.contains_key(&path),
                "{path} is not in the served document"
            );
            assert!(
                paths[&path].get("post").is_some(),
                "{path} has no POST operation"
            );
        }
        assert!(paths["/api/actions"].get("get").is_some());
    }
}
