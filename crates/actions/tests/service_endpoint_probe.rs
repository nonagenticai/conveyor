//! conveyor#3209 P1: `service_endpoint.test` probes the format's path with the format's token
//! header, applies the destination policy and never echoes a token.
//!
//! Loopback stubs are reached only through the test-only `CONVEYOR_PROBE_ALLOW_LOOPBACK` hatch;
//! the refusal itself is proved with the hatch unset and by the unit guard vectors.

use crate::support;

use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use conveyor_domain::TenantId;
use serde_json::json;

/// Process-global environment and stub serialization.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const ALLOW_LOOPBACK: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";

#[derive(Clone, Default)]
struct Observed {
    hits: Arc<AtomicUsize>,
    bearer: Arc<StdMutex<Option<String>>>,
    api_key: Arc<StdMutex<Option<String>>>,
    goog_key: Arc<StdMutex<Option<String>>>,
    anthropic_version: Arc<StdMutex<Option<String>>>,
    path: Arc<StdMutex<Option<String>>>,
}

impl Observed {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
    fn bearer(&self) -> Option<String> {
        self.bearer.lock().expect("stub mutex").clone()
    }
    fn api_key(&self) -> Option<String> {
        self.api_key.lock().expect("stub mutex").clone()
    }
    fn goog_key(&self) -> Option<String> {
        self.goog_key.lock().expect("stub mutex").clone()
    }
    fn anthropic_version(&self) -> Option<String> {
        self.anthropic_version.lock().expect("stub mutex").clone()
    }
    fn path(&self) -> Option<String> {
        self.path.lock().expect("stub mutex").clone()
    }
}

async fn stub(status: StatusCode) -> (String, Observed) {
    let observed = Observed::default();
    let recorded = observed.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the probe stub");
    let base = format!("http://{}/", listener.local_addr().expect("stub address"));
    let app = axum::Router::new().fallback(move |headers: HeaderMap, uri: axum::http::Uri| {
        let recorded = recorded.clone();
        async move {
            recorded.hits.fetch_add(1, Ordering::SeqCst);
            *recorded.path.lock().expect("stub mutex") = Some(uri.path().to_owned());
            let header = |name: &str| {
                headers
                    .get(name)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned)
            };
            *recorded.bearer.lock().expect("stub mutex") = header("authorization");
            *recorded.api_key.lock().expect("stub mutex") = header("x-api-key");
            *recorded.goog_key.lock().expect("stub mutex") = header("x-goog-api-key");
            *recorded.anthropic_version.lock().expect("stub mutex") = header("anthropic-version");
            (status, axum::Json(json!({"stub": true})))
        }
    });
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, observed)
}

async fn register_raw(
    pg: &support::Pg,
    tenant: TenantId,
    service: &str,
    destination: &str,
    api_format: Option<&str>,
    model: Option<&str>,
    provider: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO tenant_service_endpoint
            (tenant_id, service, destination_url, provider, api_format, model)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                provider = COALESCE(excluded.provider, tenant_service_endpoint.provider),
                api_format = COALESCE(excluded.api_format, tenant_service_endpoint.api_format),
                model = COALESCE(excluded.model, tenant_service_endpoint.model)",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(destination)
    .bind(provider)
    .bind(api_format)
    .bind(model)
    .execute(&pg.super_pool)
    .await
    .expect("register the test endpoint row");
}

/// @verify=CONN.1 — a registered service is probed once with the format's token header, and the
/// token is never echoed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_registered_service_is_probed_and_the_credential_is_never_echoed() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "probe-a", "alice", "Alice").await;
    support::set_env(ALLOW_LOOPBACK, "1");
    let (base, observed) = stub(StatusCode::OK).await;
    register_raw(&pg, alice.tenant, "tts", &base, None, Some("tts-1"), None).await;
    support::seal_tenant_secret(&pg, alice.tenant, "tts.token", "tok-probe-secret").await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = &body["output"];
    assert_eq!(out["service"], "tts");
    assert_eq!(out["source"], "tenant");
    assert_eq!(out["state"], "reachable");
    assert_eq!(out["http_status"], 200);
    assert_eq!(out["status_class"], "2xx");
    assert!(out["latency_ms"].is_number(), "{body}");
    assert_eq!(out["detail"], json!(null));
    assert_eq!(observed.path().as_deref(), Some("/health"));
    assert_eq!(
        observed.bearer().as_deref(),
        Some("Bearer tok-probe-secret")
    );
    assert_eq!(observed.hits(), 1, "one bounded request");
    assert!(!body.to_string().contains("tok-probe-secret"));

    support::unset_env(ALLOW_LOOPBACK);
}

/// @verify=CONN.2 — an unreachable or unauthorised destination is a typed refusal and writes
/// nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unreachable_or_unauthorised_destination_is_typed_and_writes_nothing() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "probe-b", "alice", "Alice").await;
    support::set_env(ALLOW_LOOPBACK, "1");
    let (base, observed) = stub(StatusCode::UNAUTHORIZED).await;
    register_raw(&pg, alice.tenant, "asr", &base, None, Some("asr-1"), None).await;
    support::seal_tenant_secret(&pg, alice.tenant, "asr.token", "tok-asr-keep").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "asr"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "unauthorized");
    assert_eq!(body["output"]["http_status"], 401);
    assert_eq!(observed.hits(), 1);

    // A closed loopback port is unreachable, never an internal error.
    register_raw(
        &pg,
        alice.tenant,
        "asr",
        "http://127.0.0.1:1/",
        None,
        Some("asr-1"),
        None,
    )
    .await;
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "asr"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "unreachable");
    assert_eq!(body["output"]["http_status"], json!(null));

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "asr"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(body["output"]["token_present"], true);

    support::unset_env(ALLOW_LOOPBACK);
}

/// @verify=CONN.3 — the closed settings round-trip, and an unknown key is refused by name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn presets_round_trip_and_unknown_keys_are_refused() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "probe-c", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.presets.example/",
                "token": "tok-tts",
                "model": "tts-1",
                "settings": {"voice": "alloy", "language": "en-US"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["settings"],
        json!({"voice": "alloy", "language": "en-US"})
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["settings"],
        json!({"voice": "alloy", "language": "en-US"})
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let tts = body["output"]["services"]
        .as_array()
        .expect("the list carries the services")
        .iter()
        .find(|row| row["service"] == "tts")
        .expect("tts is listed");
    assert_eq!(
        tts["settings"],
        json!({"voice": "alloy", "language": "en-US"})
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.presets.example/",
                "token": "tok-tts",
                "model": "tts-1",
                "settings": {"verbosity": "high"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error["field"] == "settings.verbosity" && error["code"] == "unknown_setting"
            }))
    );
}

/// @verify=CONN.5 — clearing the token keeps the destination; a conflicting write is a 422.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clearing_the_credential_keeps_the_endpoint() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "probe-d", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.clear.example/",
                "token": "tok-to-clear",
                "model": "tts-1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], true);

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.clear.example/",
                "model": "tts-1",
                "clear_token": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], false);

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["destination_url"],
        "https://tts.clear.example/"
    );
    assert_eq!(body["output"]["token_present"], false);

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.clear.example/",
                "model": "tts-1",
                "token": "tok-new",
                "clear_token": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "clear_token_conflict");
}

/// @verify=CONN.6 @verify=TSVC.PROBE.P1.4 — loopback, link-local and metadata targets are refused before any
/// socket, and a redirect is not followed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn loopback_link_local_and_metadata_targets_are_refused_and_redirects_are_not_followed() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "probe-e", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    support::unset_env(ALLOW_LOOPBACK);

    for destination in [
        "https://127.0.0.1/",
        "https://[::1]/",
        "https://169.254.169.254/",
        "https://[fd00:ec2::254]/",
    ] {
        let (status, body) = running
            .invoke(
                "service_endpoint.test",
                "dev:alice",
                json!({
                    "service": "llm_small",
                    "destination_url": destination,
                    "provider": "acme",
                    "api_format": "openai_chat",
                    "model": "m",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        assert_eq!(
            body["output"]["state"], "destination_not_allowed",
            "{destination} must be refused before any request: {body}"
        );
        assert_eq!(body["output"]["source"], "draft");
        assert_eq!(body["output"]["http_status"], json!(null));
    }

    // A stored unsafe destination is also a typed refusal.
    register_raw(
        &pg,
        alice.tenant,
        "tts",
        "https://169.254.169.254/",
        None,
        Some("tts-1"),
        None,
    )
    .await;
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "destination_not_allowed");
    assert_eq!(body["output"]["source"], "tenant");

    // A 3xx is not followed: the stub answers a redirect and the target is never hit.
    support::set_env(ALLOW_LOOPBACK, "1");
    let (target_base, target) = stub(StatusCode::OK).await;
    let redirect_target = target_base.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the redirect stub");
    let redirect_base = format!(
        "http://{}/",
        listener.local_addr().expect("redirect stub address")
    );
    let app = axum::Router::new().fallback(move || {
        let redirect_target = redirect_target.clone();
        async move {
            (
                StatusCode::FOUND,
                [(axum::http::header::LOCATION, redirect_target)],
            )
                .into_response()
        }
    });
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    register_raw(
        &pg,
        alice.tenant,
        "tts",
        &redirect_base,
        None,
        Some("tts-1"),
        None,
    )
    .await;
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "unexpected_status");
    assert_eq!(body["output"]["status_class"], "3xx");
    assert_eq!(target.hits(), 0, "the redirect target is never requested");

    support::unset_env(ALLOW_LOOPBACK);
}

/// The probe uses the format's path and token header (Anthropic: `/v1/models` + `x-api-key`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_probe_uses_the_format_path_and_token_header() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "probe-f", "alice", "Alice").await;
    support::set_env(ALLOW_LOOPBACK, "1");
    let (base, observed) = stub(StatusCode::OK).await;
    register_raw(
        &pg,
        alice.tenant,
        "llm_small",
        &base,
        Some("anthropic_messages"),
        Some("claude-test"),
        Some("acme"),
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "llm_small.token", "tok-anthropic").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "llm_small"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "reachable");
    assert_eq!(observed.path().as_deref(), Some("/v1/models"));
    assert_eq!(observed.api_key().as_deref(), Some("tok-anthropic"));
    assert_eq!(observed.bearer(), None);
    assert_eq!(observed.goog_key(), None);
    assert!(!body.to_string().contains("tok-anthropic"));

    support::unset_env(ALLOW_LOOPBACK);
}

/// @verify=TSFU.4.1 — an `anthropic_messages` probe carries `x-api-key` and the required
/// `anthropic-version: 2023-06-01` header, with or without a token.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn anthropic_probe_sends_version_header() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "probe-anthropic-version", "alice", "Alice").await;
    support::set_env(ALLOW_LOOPBACK, "1");
    let (base, observed) = stub(StatusCode::OK).await;
    register_raw(
        &pg,
        alice.tenant,
        "llm_medium",
        &base,
        Some("anthropic_messages"),
        Some("claude-test"),
        Some("anthropic"),
    )
    .await;
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "llm_medium.token",
        "tok-anthropic-version",
    )
    .await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "llm_medium"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "reachable", "{body}");
    assert_eq!(observed.path().as_deref(), Some("/v1/models"));
    assert_eq!(
        observed.api_key().as_deref(),
        Some("tok-anthropic-version"),
        "the probe carries x-api-key"
    );
    assert_eq!(
        observed.anthropic_version().as_deref(),
        Some("2023-06-01"),
        "the probe carries the Anthropic version header"
    );
    assert_eq!(observed.bearer(), None);
    assert!(!body.to_string().contains("tok-anthropic-version"));

    // A tokenless anthropic_messages probe still carries the required version header.
    sqlx::query("DELETE FROM secret WHERE tenant_id = $1 AND name = 'llm_medium.token'")
        .bind(alice.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("remove the llm_medium credential");
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "llm_medium"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "reachable", "{body}");
    assert_eq!(observed.api_key(), None, "no token is sent");
    assert_eq!(observed.bearer(), None, "no token is sent");
    assert_eq!(
        observed.anthropic_version().as_deref(),
        Some("2023-06-01"),
        "a tokenless anthropic probe still carries the Anthropic version header"
    );

    support::unset_env(ALLOW_LOOPBACK);
}

/// The strata `standard_dependency` view and probe read the same legacy environment aliases as
/// the uniform dependency rule: `CONVEYOR_STRATA_RAG_URL` and `STRATA_RAG_URL` after the
/// canonical name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strata_view_and_probe_accept_the_legacy_environment_aliases() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "probe-strata", "alice", "Alice").await;
    let (base, observed) = stub(StatusCode::OK).await;
    support::unset_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL");
    support::set_env("CONVEYOR_STRATA_RAG_URL", &base);
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "strata_rag"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "standard_dependency");
    assert_eq!(body["output"]["destination_url"], json!(base));

    support::unset_env("CONVEYOR_STRATA_RAG_URL");
    support::set_env("STRATA_RAG_URL", &base);
    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let strata = body["output"]["services"]
        .as_array()
        .expect("services")
        .iter()
        .find(|row| row["service"] == "strata_rag")
        .expect("strata_rag row");
    assert_eq!(strata["destination_url"], json!(base));

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "strata_rag"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "standard_dependency");
    assert_eq!(body["output"]["state"], "reachable");
    assert_eq!(observed.path().as_deref(), Some("/health"));

    support::unset_env("STRATA_RAG_URL");
    support::unset_env(ALLOW_LOOPBACK);
}

/// The probe and runtime agree: a tenant-chosen strata destination with no sealed tenant token
/// is `unconfigured` and no request is sent — the deployment bundle token is never presented to a
/// tenant-chosen host.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_strata_tenant_override_without_a_sealed_token_is_unconfigured_and_quiet() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "probe-strata-token", "alice", "Alice").await;
    let (base, observed) = stub(StatusCode::OK).await;
    register_raw(&pg, alice.tenant, "strata_rag", &base, None, None, None).await;
    support::unset_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL");
    support::unset_env("CONVEYOR_STRATA_RAG_URL");
    support::unset_env("STRATA_RAG_URL");
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "strata_rag"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(body["output"]["state"], "unconfigured");
    assert_eq!(
        observed.hits(),
        0,
        "an override without a tenant token must not be probed with a deployment credential"
    );
    support::unset_env(ALLOW_LOOPBACK);
}

/// @verify=CONN.P2.2 @verify=CONN.P3.2 — gated live probe of the public GPU routes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn live_probe_of_the_cluster_gpu_services() {
    if std::env::var("CONVEYOR_LIVE_GPU").as_deref() != Ok("1") {
        eprintln!(
            "CONN.P2.2/CONN.P3.2 NOT-RUN: CONVEYOR_LIVE_GPU is not 1. Run: \
             CONVEYOR_LIVE_GPU=1 CONVEYOR_GPU_PROBE_TOKEN=<token> \
             cargo test -p conveyor-actions --test service_endpoint_probe \
             live_probe_of_the_cluster_gpu_services"
        );
        return;
    }
    let token = match std::env::var("CONVEYOR_GPU_PROBE_TOKEN") {
        Ok(token) if !token.trim().is_empty() => token,
        _ => {
            eprintln!("CONN.P2.2/CONN.P3.2 NOT-RUN: CONVEYOR_GPU_PROBE_TOKEN is not set");
            return;
        }
    };
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "probe-live", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    for (service, url, model) in [
        ("tts", "https://api.nonagentic.ai/tts/", "tts-1"),
        ("asr", "https://api.nonagentic.ai/asr/", "asr-1"),
        (
            "image_gen",
            "https://api.nonagentic.ai/image-gen/",
            "image-1",
        ),
    ] {
        let (status, body) = running
            .invoke(
                "service_endpoint.set",
                "dev:alice",
                json!({
                    "service": service,
                    "destination_url": url,
                    "token": token.as_str(),
                    "model": model,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "registering {service}: {body}");
        let (status, body) = running
            .invoke(
                "service_endpoint.test",
                "dev:alice",
                json!({"service": service}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "probing {service}: {body}");
        assert!(
            body["output"]["state"] != "destination_not_allowed"
                && body["output"]["state"] != "unreachable",
            "the registered {service} route is live: {body}"
        );
        assert!(!body.to_string().contains(&token));
    }

    // video_gen has no designated external provider; unconfigured is the honest state.
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "video_gen"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured");
    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "video_gen"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "unconfigured");
}
