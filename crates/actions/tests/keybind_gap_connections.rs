//! Dedicated tests for the closed-unit connection write/probe/clear/precedence keys (gap unit
//! #3414). The successor tests in `service_endpoint_probe.rs` and
//! `service_endpoint_registration.rs` keep their own tags untouched.

use crate::support;

use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::http::{HeaderMap, StatusCode};
use serde_json::json;

const ALLOW_LOOPBACK: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";

#[derive(Clone, Default)]
struct Observed {
    hits: Arc<AtomicUsize>,
    bearer: Arc<StdMutex<Option<String>>>,
    path: Arc<StdMutex<Option<String>>>,
}

impl Observed {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
    fn bearer(&self) -> Option<String> {
        self.bearer.lock().expect("stub mutex").clone()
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
            *recorded.bearer.lock().expect("stub mutex") = headers
                .get("authorization")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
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
    tenant: conveyor_domain::TenantId,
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

/// @verify=CONN.P4.1 — the probe is one bounded GET within 3 s, reports a typed result and never
/// echoes the credential.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_probe_is_bounded_typed_and_secret_free() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "keybind-probe-a", "alice", "Alice").await;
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

/// @verify=CONN.P4.2 — clearing the credential keeps the destination, and a conflicting write is
/// refused with a typed 422.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clearing_a_credential_keeps_the_destination() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "keybind-probe-b", "alice", "Alice").await;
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
    assert_eq!(body["output"]["source"], "tenant");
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

/// @verify=CONN.P3.1 — the tenant row is the destination and wins; removing it falls to the typed
/// unconfigured / standard-dependency state instead of an invented host.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_row_is_the_destination_and_falls_to_a_typed_state() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "keybind-probe-c", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // A model service with no tenant row is unconfigured (no environment/platform default).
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
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(body["output"]["destination_url"], json!(null));

    // With a tenant row the source is tenant and the destination is the tenant's own URL.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tenant-tts.example/",
                "token": "tok-tenant",
                "model": "tts-1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(
        body["output"]["destination_url"],
        "https://tenant-tts.example/"
    );

    // Removing the row restores the typed unconfigured state.
    let (status, body) = running
        .invoke(
            "service_endpoint.delete",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured");

    // strata_rag keeps its standard-dependency fallback when the tenant override is removed.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "strata_rag",
                "destination_url": "https://strata-tenant.example/",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(
        body["output"]["destination_url"],
        "https://strata-tenant.example/"
    );
    let (status, body) = running
        .invoke(
            "service_endpoint.delete",
            "dev:alice",
            json!({"service": "strata_rag"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "standard_dependency");
}

/// @verify=mig157.2 @verify=bug0157.3 — the write path still refuses a plaintext destination
/// and writes nothing, while the widened 0163 CHECK only carries legacy rows.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_write_path_refuses_a_plaintext_destination() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "keybind-probe-d", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "llm_small",
                "destination_url": "http://plaintext.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "m",
                "token": "t",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|error| error["code"] == "destination_not_allowed")),
        "the plaintext destination is refused as destination_not_allowed: {body}"
    );
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "llm_small"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(body["output"]["destination_url"], json!(null));
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tenant_service_endpoint WHERE tenant_id = $1")
            .bind(alice.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the endpoint rows");
    assert_eq!(rows, 0, "nothing is written on a refused destination");
}
