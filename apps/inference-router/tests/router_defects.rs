//! Regression tests for the inference-router defects in issue #3074: refusal frame null errors,
//! policy alias alignment, legacy mode stripping, target DNS guarding, secret-shaped params,
//! keyless credentials and per-attempt failover attribution.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use conveyor_inference_router::admin_policy::{CredentialMap, validate_with};
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::policy::{PolicyDoc, ResolvedHop, resolve};
use conveyor_inference_router::provider::{self, UpstreamError};
use conveyor_inference_router::router::completions::stream_error_frame;
use conveyor_inference_router::routing::Refusal;
use conveyor_inference_router::tenant_provider;
use serde_json::{Value, json};

/// @verify=IRDEF.1
#[test]
fn stream_error_frame_wraps_null_error() {
    let frame_json = |body: Value, status: StatusCode| -> Value {
        let refusal = Refusal {
            status,
            body,
            headers: Vec::new(),
        };
        let frame = stream_error_frame(&refusal);
        let text = String::from_utf8(frame.to_vec()).expect("utf8");
        let payload = text
            .strip_prefix("data: ")
            .and_then(|rest| rest.strip_suffix("\n\n"))
            .expect("SSE data frame");
        serde_json::from_str(payload).expect("frame JSON")
    };

    let null_error = frame_json(json!({"error": null}), StatusCode::BAD_GATEWAY);
    assert_eq!(null_error["error"]["type"], "upstream_error");
    assert_eq!(null_error["error"]["code"], 502);
    assert_eq!(
        null_error["error"]["message"],
        "the upstream stream could not be opened"
    );

    let detail = frame_json(
        json!({"detail": "upstream broke"}),
        StatusCode::SERVICE_UNAVAILABLE,
    );
    assert_eq!(detail["error"]["message"], "upstream broke");
    assert_eq!(detail["error"]["code"], 503);

    let passthrough_body =
        json!({"error": {"message": "bad request", "type": "invalid_request_error"}});
    let passthrough = frame_json(passthrough_body.clone(), StatusCode::BAD_REQUEST);
    assert_eq!(passthrough, passthrough_body);
}

fn medium_platform_policy() -> PolicyDoc {
    serde_json::from_value(json!({
        "schema": 1,
        "setup": "local",
        "tiers": {"medium": [{
            "target": {"kind": "platform", "provider": "pgx-local"},
            "model": "local-llm",
            "failover_on_error": true,
            "failover_on_validation": false
        }]}
    }))
    .expect("policy document")
}

fn assert_platform_local_llm(hops: &[ResolvedHop]) {
    assert_eq!(hops.len(), 1);
    assert_eq!(hops[0].hop.target.kind, "platform");
    assert_eq!(hops[0].hop.target.provider, "pgx-local");
    assert_eq!(hops[0].hop.model, "local-llm");
}

/// @verify=IRDEF.2
#[test]
fn default_and_empty_model_stay_on_policy_medium() {
    let document = medium_platform_policy();
    for model in ["", "default", "gemma"] {
        let hops = resolve(&document, model, true, None)
            .unwrap_or_else(|| panic!("{model:?} must resolve through tier medium"));
        assert_platform_local_llm(&hops);
    }
    let omitted = resolve(&document, "gemma", false, None).expect("omitted model");
    assert_platform_local_llm(&omitted);
}

/// @verify=IRDEF.3
#[test]
fn known_catalog_aliases_resolve_under_policy() {
    let document = medium_platform_policy();
    for alias in [
        "small",
        "tier-low",
        "medium",
        "tier-medium",
        "tier-flash",
        "tier-high",
        "local-llm",
    ] {
        let hops = resolve(&document, alias, true, None)
            .unwrap_or_else(|| panic!("{alias} must resolve through the policy"));
        assert_platform_local_llm(&hops);
    }
    assert!(
        resolve(&document, "tier-small", true, None).is_none(),
        "tier-small is not a declared catalog alias"
    );
}

/// @verify=IRDEF.5
#[test]
fn owner_commercial_is_rejected_and_legacy_byo_mode_is_stripped() {
    let document = json!({
        "schema": 1,
        "setup": "owner_commercial",
        "byo_mode": "legacy",
        "tiers": {"medium": [{
            "target": {"kind": "platform", "provider": "pgx-local"},
            "model": "local-llm"
        }]}
    });
    let (parsed, violations) =
        validate_with(&document, &["pgx-local".to_owned()], &CredentialMap::new());
    assert!(
        violations
            .iter()
            .any(|violation| violation.path == "setup" && violation.code == "setup2_disabled"),
        "{violations:?}"
    );
    assert!(
        violations
            .iter()
            .all(|violation| violation.path != "byo_mode"),
        "the retired key is not a validation surface: {violations:?}"
    );
    let canonical = parsed.expect("parsed").canonical();
    assert!(!canonical.contains("byo_mode"), "{canonical}");
}

/// @verify=IRDEF.6
#[test]
fn base_url_validation_refuses_literal_private_hosts() {
    let internal_suffix = format!("https://router.{}/v1", "internal");
    let blocked = [
        "https://127.0.0.1/v1",
        "https://10.0.0.1/v1",
        "https://169.254.169.254/latest",
        "https://[::1]/v1",
        "https://localhost/v1",
        "https://metadata.google\x2einternal",
        internal_suffix.as_str(),
    ];
    for raw in blocked {
        let error = tenant_provider::validate_base_url(raw, &[]).expect_err(raw);
        assert!(
            error.contains("loopback, private, link-local or metadata")
                || error.contains("fully qualified domain name"),
            "{raw}: {error}"
        );
    }
    assert_eq!(
        tenant_provider::validate_base_url("https://api.example.com/v1", &[])
            .expect("public https host"),
        "https://api.example.com/v1"
    );
}

#[derive(Clone)]
struct CountingStub {
    hits: Arc<AtomicUsize>,
}

async fn chat_stub(State(stub): State<CountingStub>, Json(body): Json<Value>) -> Response {
    stub.hits.fetch_add(1, Ordering::SeqCst);
    let model = body
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("byo-model");
    Json(json!({
        "id": "chatcmpl-guard",
        "model": model,
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "ok"},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
    }))
    .into_response()
}

/// @verify=IRDEF.7
#[tokio::test]
async fn byo_hostname_resolving_to_loopback_is_refused_at_connect() {
    // The one integration binary runs in a single process under the work-package test runner; an
    // earlier hatch test in the same process may have enabled the debug-only loopback hatch.
    #[cfg(debug_assertions)]
    provider::disallow_loopback_targets_for_tests();
    let hits = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route("/v1/chat/completions", post(chat_stub))
        .with_state(CountingStub {
            hits: Arc::clone(&hits),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "byo-model",
        "messages": [{"role": "user", "content": "hi"}],
        "max_tokens": 1
    }))
    .expect("request");

    let blocked = provider::build_byo(
        "byo:blocked",
        "openai",
        &format!("http://localhost:{}/v1", address.port()),
        Some("sk-test".to_owned()),
        "byo-model",
        &json!({}),
        Duration::from_secs(2),
    )
    .expect("build blocked provider");
    let error = blocked
        .complete(&request, None)
        .await
        .expect_err("loopback-resolving hostname must be refused");
    assert!(
        matches!(error, UpstreamError::Transport { .. }),
        "{error:?}"
    );
    assert_eq!(hits.load(Ordering::SeqCst), 0);

    // Literal private IPs skip hyper's DNS resolver, so build_byo must refuse them before any
    // client is constructed. Other tests in the merged binary arm the process-wide loopback
    // test hatch for their own stubs; check with the hatch off and restore it afterwards.
    let previous_hatch = provider::set_loopback_targets_allowed_for_tests(false);
    let literal_blocked = [
        format!("http://127.0.0.1:{}/v1", address.port()),
        format!("http://[::1]:{}/v1", address.port()),
        "https://10.0.0.1/v1".to_owned(),
        "https://172.16.0.1/v1".to_owned(),
        "https://192.168.1.1/v1".to_owned(),
        "https://169.254.169.254/latest".to_owned(),
        "https://[fe80::1]/v1".to_owned(),
        "https://[fc00::1]/v1".to_owned(),
        "https://[::ffff:127.0.0.1]/v1".to_owned(),
    ];
    let mut failures = Vec::new();
    for target in &literal_blocked {
        match provider::build_byo(
            "byo:literal-blocked",
            "openai",
            target,
            Some("sk-test".to_owned()),
            "byo-model",
            &json!({}),
            Duration::from_secs(2),
        ) {
            Err(error) => {
                if !error
                    .to_string()
                    .contains("loopback, private, link-local or metadata")
                {
                    failures.push(format!("{target}: {error}"));
                }
            }
            Ok(_) => failures.push(format!("{target} must be refused")),
        }
    }
    provider::set_loopback_targets_allowed_for_tests(previous_hatch);
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}
