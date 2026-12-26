//! Billing attribution on the direct compose/gateway model transports (improvement sweep
//! 2026-12-24 gap (d)): a `produce.*` compose call and a tenant-only gateway call carry the same
//! `X-Tenant-Id`, `X-Actor-Id` and tenant-level `X-Project-Id` headers the engine's external
//! model path (`invoke.rs`) stamps, so inference-router records a project on the cost event.

use crate::support;

use std::sync::{Arc, Mutex};

use axum::http::HeaderMap;
use conveyor_actions::service_endpoint::gateway::{ModelAttribution, ModelRegistration, complete};
use conveyor_domain::TenantId;
use serde_json::{Value, json};

/// One test at a time: the loopback probe hatch is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const TOKEN: &str = "dev:alice";

/// The billing fixed vector: tenant -> tenant-level project id (uuid hex reversed).
const VECTOR_TENANT: &str = "0195f48b-d000-7000-8000-000000000100";
const VECTOR_PROJECT: &str = "00100000-0000-0008-0007-000db84f5910";

struct Stub {
    base: String,
    headers: Arc<Mutex<Vec<HeaderMap>>>,
}

impl Stub {
    async fn start() -> Stub {
        let headers: Arc<Mutex<Vec<HeaderMap>>> = Arc::new(Mutex::new(Vec::new()));
        let seen = headers.clone();
        let app = axum::Router::new().fallback(axum::routing::any(
            move |request_headers: HeaderMap, axum::Json(body): axum::Json<Value>| {
                let seen = seen.clone();
                async move {
                    seen.lock().expect("the stub header log").push(request_headers);
                    let content = if body["response_format"]["type"] == json!("json_object") {
                        r#"{"title":"a working title","objective":"explain the pipeline","audience":"operators","key_messages":["first","second","third"],"tone":"plain","success_criteria":["the brief is usable"]}"#
                    } else {
                        "ok"
                    };
                    axum::Json(json!({
                        "choices": [{
                            "finish_reason": "stop",
                            "message": {"role": "assistant", "content": content}
                        }],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                    }))
                }
            },
        ));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the model stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            headers,
        }
    }

    fn headers(&self) -> Vec<HeaderMap> {
        self.headers.lock().expect("the stub header log").clone()
    }
}

fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// @verify=PROJATTR.1 — a produce.brief compose call carries the three attribution headers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn produce_brief_sends_tenant_actor_and_project_headers() {
    let _serial = SERIAL.lock().await;
    let _router_env = support::ROUTER_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let stub = Stub::start().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &stub.base, None).await;
    // conveyor#3769 P5: this stub is the exact configured estate router for the test.
    support::set_env(
        conveyor_actions::service_endpoint::attribution::INTERNAL_ROUTER_URL_ENV,
        &stub.base,
    );
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "produce.brief",
            TOKEN,
            json!({
                "topic": "a stable shot pipeline",
                "audience": "operators",
                "target_duration_ms": 3000
            }),
            None,
            None,
            None,
        )
        .await;
    running.shutdown().await;
    assert_eq!(status, 200, "produce.brief: {body}");

    let headers = stub.headers();
    assert_eq!(headers.len(), 1, "one compose model call reached the stub");
    let tenant = seeded.tenant.to_string();
    let actor = seeded.user_id.to_string();
    let project = conveyor_actions::invoke::tenant_level_project_id(seeded.tenant).to_string();
    assert_eq!(header(&headers[0], "x-tenant-id"), Some(tenant.as_str()));
    assert_eq!(header(&headers[0], "x-actor-id"), Some(actor.as_str()));
    assert_eq!(
        header(&headers[0], "x-project-id"),
        Some(project.as_str()),
        "the router records the tenant-level project id from X-Project-Id"
    );
    support::unset_env(conveyor_actions::service_endpoint::attribution::INTERNAL_ROUTER_URL_ENV);
}

/// @verify=PROJATTR.2 — a tenant-only attribution sends tenant + project and no actor; an absent
/// attribution sends none of the three headers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gateway_complete_sends_tenant_project_and_omits_actor_without_a_handler() {
    let _serial = SERIAL.lock().await;
    let _router_env = support::ROUTER_ENV.lock().await;
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    let stub = Stub::start().await;
    support::set_env(
        conveyor_actions::service_endpoint::attribution::INTERNAL_ROUTER_URL_ENV,
        &stub.base,
    );
    let registration = ModelRegistration {
        service: "llm_medium".to_owned(),
        destination_url: stub.base.clone(),
        provider: Some("acme".to_owned()),
        api_format: "inference_router".to_owned(),
        model: Some("local-llm".to_owned()),
        settings: json!({}),
    };
    let input = json!({"messages": [{"role": "user", "content": "hi"}]});

    let tenant = TenantId::parse(VECTOR_TENANT).expect("the fixed-vector tenant");
    let attribution = ModelAttribution::for_tenant(tenant);
    let output = complete(&registration, Some("tok"), &input, Some(&attribution))
        .await
        .expect("the gateway completion");
    assert!(output["choices"].is_array(), "{output}");

    let plain = complete(&registration, Some("tok"), &input, None)
        .await
        .expect("a completion without attribution");
    assert!(plain["choices"].is_array(), "{plain}");

    let headers = stub.headers();
    assert_eq!(headers.len(), 2);
    assert_eq!(header(&headers[0], "x-tenant-id"), Some(VECTOR_TENANT));
    assert_eq!(
        header(&headers[0], "x-project-id"),
        Some(VECTOR_PROJECT),
        "billing's fixed vector for the tenant-level project id"
    );
    assert_eq!(
        header(&headers[0], "x-actor-id"),
        None,
        "a tenant-only attribution never invents an actor"
    );
    assert_eq!(header(&headers[1], "x-tenant-id"), None);
    assert_eq!(header(&headers[1], "x-project-id"), None);
    assert_eq!(header(&headers[1], "x-actor-id"), None);
    support::unset_env(conveyor_actions::service_endpoint::attribution::INTERNAL_ROUTER_URL_ENV);
}
