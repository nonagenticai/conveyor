//! conveyor#3769 P5/P7/P10.2 — attribution headers reach only the exact estate inference-router
//! host, external clients refuse redirects, and the estate router probe stays on the internal
//! origin's `/health`.
//!
//! @verify=JUDGE-ROUTER.5.1
//! @verify=JUDGE-ROUTER.5.2
//! @verify=JUDGE-ROUTER.5.3
//! @verify=JUDGE-ROUTER.7.1
//! @verify=JUDGE-ROUTER.10.2

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::http::HeaderMap;
use conveyor_actions::invoke::tenant_level_project_id;
use conveyor_actions::service_endpoint::attribution::{
    INTERNAL_ROUTER_URL_ENV, attribution_headers, estate_router_destination, internal_health_url,
    validate_internal_router_url,
};
use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use serde_json::json;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const ROUTER: &str = "http://inference-router.conveyor.svc.cluster.local:8150/inference-router";

fn attr<'a>(headers: &'a [(&'static str, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.as_str())
}

fn header_map(headers: &HeaderMap) -> std::collections::HashMap<String, String> {
    headers
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_owned(), value.to_owned()))
        })
        .collect()
}

fn header<'a>(
    headers: &'a std::collections::HashMap<String, String>,
    name: &str,
) -> Option<&'a str> {
    headers.get(name).map(String::as_str)
}

/// The attribution headers are sent to the exact estate router host only.
///
/// @verify=JUDGE-ROUTER.5.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn attribution_headers_only_sent_to_exact_router_host() {
    let _env = support::ROUTER_ENV.lock().await;
    support::set_env(INTERNAL_ROUTER_URL_ENV, ROUTER);
    let tenant = TenantId::parse("0195f48b-d000-7000-8000-000000000100").expect("tenant");
    let actor = Uuid::parse_str("0195f48b-d000-7000-8000-000000000101").expect("actor");
    let project = tenant_level_project_id(tenant);

    let on_router = attribution_headers(
        "http://inference-router.conveyor.svc.cluster.local:8150/inference-router/api/chat/completions",
        tenant,
        Some(actor),
        project,
    );
    let expected_tenant = tenant.to_string();
    let expected_actor = actor.to_string();
    let expected_project = project.to_string();
    assert_eq!(
        attr(&on_router, "X-Tenant-Id"),
        Some(expected_tenant.as_str()),
        "the exact estate router receives X-Tenant-Id: {on_router:?}"
    );
    assert_eq!(
        attr(&on_router, "X-Actor-Id"),
        Some(expected_actor.as_str()),
        "the exact estate router receives X-Actor-Id: {on_router:?}"
    );
    assert_eq!(
        attr(&on_router, "X-Project-Id"),
        Some(expected_project.as_str()),
        "the exact estate router receives X-Project-Id: {on_router:?}"
    );

    // A BYO model destination (third-party provider or another tenant-selected endpoint)
    // carries none of the attribution trio.
    for byo in [
        "https://api.openai.com/v1/chat/completions",
        "https://llm.example.com/inference-router/api/chat/completions",
        "http://127.0.0.1:9999/api/chat/completions",
    ] {
        let headers = attribution_headers(byo, tenant, Some(actor), project);
        assert!(
            headers.is_empty(),
            "{byo} must receive no attribution headers, got {headers:?}"
        );
        assert!(!estate_router_destination(byo), "{byo}");
    }
    support::unset_env(INTERNAL_ROUTER_URL_ENV);
}

/// Spoofed host names, a double-dot host, a wrong path and BYO endpoints receive no headers.
///
/// @verify=JUDGE-ROUTER.5.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn spoofed_hosts_and_byo_endpoints_receive_no_attribution_headers() {
    let _env = support::ROUTER_ENV.lock().await;
    support::set_env(INTERNAL_ROUTER_URL_ENV, ROUTER);
    let tenant = TenantId::parse("0195f48b-d000-7000-8000-000000000100").expect("tenant");
    let actor = Uuid::parse_str("0195f48b-d000-7000-8000-000000000101").expect("actor");
    let project = tenant_level_project_id(tenant);

    for destination in [
        // a spoofed first label / subdomain
        "http://evil.inference-router.conveyor.svc.cluster.local:8150/inference-router/api/chat/completions",
        // a suffix on the host
        "http://inference-router.conveyor.svc.cluster.local.evil.example:8150/inference-router/api/chat/completions",
        // a double-dot host
        "http://inference-router..conveyor.svc.cluster.local:8150/inference-router/api/chat/completions",
        // the exact host with a wrong path
        "http://inference-router.conveyor.svc.cluster.local:8150/admin",
        "http://inference-router.conveyor.svc.cluster.local:8150/inference-router-evil",
        // another port
        "http://inference-router.conveyor.svc.cluster.local:8151/inference-router/api/chat/completions",
        // BYO
        "https://api.openai.com/v1/chat/completions",
    ] {
        let headers = attribution_headers(destination, tenant, Some(actor), project);
        assert!(
            headers.is_empty(),
            "{destination} must receive no attribution header, got {headers:?}"
        );
        assert!(!estate_router_destination(destination), "{destination}");
    }

    // An invalid internal router URL fails boot naming the variable.
    for bad in [
        "https://router.conveyor.svc.cluster.local",
        "http://api.example.com/inference-router",
        "http://user:pass@router.conveyor.svc.cluster.local:8150",
        "http://router.conveyor.svc.cluster.local:8150?x=1",
        "http://router..conveyor.svc.cluster.local",
    ] {
        let error = validate_internal_router_url(bad).expect_err("invalid internal URL");
        assert!(
            error.contains(INTERNAL_ROUTER_URL_ENV),
            "{bad}: the boot error names the variable, got {error}"
        );
    }
    support::unset_env(INTERNAL_ROUTER_URL_ENV);
}

/// A redirect from the exact estate router host is refused and the target receives nothing.
///
/// @verify=JUDGE-ROUTER.5.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cross_host_redirect_drops_attribution_headers() {
    let _env = support::ROUTER_ENV.lock().await;
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The redirect target: a cross-host destination that must never be reached.
    let target_hits = Arc::new(AtomicUsize::new(0));
    let target_state = target_hits.clone();
    let target_app = axum::Router::new().fallback(move |_headers: HeaderMap| {
        let state = target_state.clone();
        async move {
            state.fetch_add(1, Ordering::SeqCst);
            axum::Json(json!({"reached": true}))
        }
    });
    let target_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind target");
    let target_base = format!("http://{}", target_listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(target_listener, target_app).await;
    });

    // The estate router origin: captures the attribution headers, then answers 302 to target.
    let seen: Arc<Mutex<Vec<std::collections::HashMap<String, String>>>> =
        Arc::new(Mutex::new(Vec::new()));
    let seen_state = seen.clone();
    let redirect_to = format!("{target_base}/elsewhere");
    let origin_app = axum::Router::new().fallback(move |headers: HeaderMap| {
        let seen = seen_state.clone();
        let redirect_to = redirect_to.clone();
        async move {
            seen.lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .push(header_map(&headers));
            let mut response = axum::response::Response::new(axum::body::Body::from("redirecting"));
            *response.status_mut() = axum::http::StatusCode::FOUND;
            response.headers_mut().insert(
                axum::http::header::LOCATION,
                axum::http::HeaderValue::from_str(&redirect_to)
                    .expect("the redirect location is a header value"),
            );
            response
        }
    });
    let origin_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind origin");
    let origin_base = format!("http://{}", origin_listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(origin_listener, origin_app).await;
    });

    // The exact configured estate router is this loopback stub (debug test hatch).
    support::set_env(INTERNAL_ROUTER_URL_ENV, &origin_base);
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &origin_base, None).await;
    sqlx::query(
        "UPDATE tenant_service_endpoint SET model = 'tier-flash', provider = 'router' \
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(seeded.tenant.as_uuid())
    .execute(&pg.super_pool)
    .await
    .expect("set the registered model");

    let request = InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: json!({
            "model": "tier-flash",
            "messages": [{"role": "user", "content": "hello"}],
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-redirect".to_owned()),
        trace_id: Some("trace-redirect".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::ProcessStep,
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            call_role: Some("subject".to_owned()),
            correlation_id: None,
            benchmark_case_id: None,
        }),
    };
    let error = invoke(&pg.runtime, registry(), seeded.tenant, request)
        .await
        .expect_err("a 302 from the router must be refused, not followed");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "destination_not_allowed", "{error:?}");
    assert!(
        error.detail.contains("redirect_not_allowed"),
        "the redirect refusal is explicit: {}",
        error.detail
    );
    assert_eq!(
        target_hits.load(Ordering::SeqCst),
        0,
        "no request reaches the redirect target"
    );
    let captured = seen
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    assert_eq!(captured.len(), 1, "the first host received the one request");
    let expected_tenant = seeded.tenant.to_string();
    assert_eq!(
        header(&captured[0], "x-tenant-id"),
        Some(expected_tenant.as_str()),
        "the exact estate router host received the attribution headers: {:?}",
        captured[0]
    );
    support::unset_env(INTERNAL_ROUTER_URL_ENV);
}

/// A BYO service endpoint that redirects to another host is refused; the target receives nothing.
///
/// @verify=JUDGE-ROUTER.7.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn external_clients_refuse_redirects() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let target_hits = Arc::new(AtomicUsize::new(0));
    let target_state = target_hits.clone();
    let target_app = axum::Router::new().fallback(move |_headers: HeaderMap| {
        let state = target_state.clone();
        async move {
            state.fetch_add(1, Ordering::SeqCst);
            axum::Json(json!({"reached": true}))
        }
    });
    let target_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind target");
    let target_base = format!("http://{}", target_listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(target_listener, target_app).await;
    });

    let origin_hits = Arc::new(AtomicUsize::new(0));
    let origin_state = origin_hits.clone();
    let redirect_to = format!("{target_base}/elsewhere");
    let origin_app = axum::Router::new().fallback(move |_headers: HeaderMap| {
        let state = origin_state.clone();
        let redirect_to = redirect_to.clone();
        async move {
            state.fetch_add(1, Ordering::SeqCst);
            let mut response = axum::response::Response::new(axum::body::Body::from("redirecting"));
            *response.status_mut() = axum::http::StatusCode::FOUND;
            response.headers_mut().insert(
                axum::http::header::LOCATION,
                axum::http::HeaderValue::from_str(&redirect_to)
                    .expect("the redirect location is a header value"),
            );
            response
        }
    });
    let origin_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind origin");
    let origin_base = format!("http://{}", origin_listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(origin_listener, origin_app).await;
    });
    support::set_env(support::STUB_ENV, &origin_base);
    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "fixtures.echo",
            TOKEN,
            json!({"message": "hello"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        body["type"] == "destination_not_allowed" || detail.contains("redirect"),
        "the invocation fails with the redirect refusal error: {body}"
    );
    assert_eq!(
        target_hits.load(Ordering::SeqCst),
        0,
        "no request reaches the redirect target"
    );
    assert_eq!(origin_hits.load(Ordering::SeqCst), 1);
    support::unset_env(support::STUB_ENV);
}

/// The estate inference-router probe calls `/health` on the internal origin, not `/api/health`,
/// and the result detail never contains the internal URL.
///
/// @verify=JUDGE-ROUTER.10.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn estate_probe_uses_internal_health_not_api_health() {
    let _env = support::ROUTER_ENV.lock().await;
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let health_hits = Arc::new(AtomicUsize::new(0));
    let health_state = health_hits.clone();
    let api_health_hits = Arc::new(AtomicUsize::new(0));
    let api_health_state = api_health_hits.clone();
    let internal_app = axum::Router::new()
        .route(
            "/health",
            axum::routing::get(move || {
                let state = health_state.clone();
                async move {
                    state.fetch_add(1, Ordering::SeqCst);
                    (axum::http::StatusCode::OK, axum::Json(json!({"ok": true})))
                }
            }),
        )
        .route(
            "/api/health",
            axum::routing::get(move || {
                let state = api_health_state.clone();
                async move {
                    state.fetch_add(1, Ordering::SeqCst);
                    (
                        axum::http::StatusCode::NOT_FOUND,
                        axum::Json(json!({"error": "not found"})),
                    )
                }
            }),
        );
    let internal_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind internal router stub");
    let internal_base = format!("http://{}", internal_listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(internal_listener, internal_app).await;
    });

    support::set_env(INTERNAL_ROUTER_URL_ENV, &internal_base);
    // The tenant stores an estate inference_router destination; the operator's internal URL
    // replaces it for the probe.
    support::register_service_endpoint(
        &pg,
        seeded.tenant,
        "llm_medium",
        "https://api.nonagentic.ai/inference-router",
        None,
    )
    .await;
    sqlx::query(
        "UPDATE tenant_service_endpoint SET model = 'local-llm', provider = 'inference-router' \
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(seeded.tenant.as_uuid())
    .execute(&pg.super_pool)
    .await
    .expect("set the estate model");

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            TOKEN,
            json!({"service": "llm_medium"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = body.get("output").unwrap_or(&body);
    assert_eq!(out["state"], "reachable", "{body}");
    assert_eq!(out["http_status"], 200, "{body}");
    assert_eq!(
        health_hits.load(Ordering::SeqCst),
        1,
        "the probe calls /health on the internal origin"
    );
    assert_eq!(
        api_health_hits.load(Ordering::SeqCst),
        0,
        "the probe never calls /api/health"
    );
    // The result detail never echoes the internal URL.
    let detail = out["detail"].as_str().unwrap_or_default();
    assert!(
        !detail.contains("127.0.0.1") && !detail.contains(&internal_base),
        "the detail never contains the internal URL: {detail}"
    );
    assert!(
        !body.to_string().contains(&internal_base),
        "the probe result never echoes the internal URL: {body}"
    );
    assert_eq!(
        internal_health_url("http://router.router.svc.cluster.local:8150/api").as_deref(),
        Some("http://router.router.svc.cluster.local:8150/health")
    );
    support::unset_env(INTERNAL_ROUTER_URL_ENV);
}
