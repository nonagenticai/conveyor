//! conveyor#3655 — tenant-services v1 contract v2 close-out (TSF3.1.1–TSF3.7.1).
//!
//! P1: the contract v2 files are byte-pinned and the catalogue carries the 18 canonical keys.
//! P2: a query string survives `join_endpoint` and the strata deployment URL must be HTTPS.
//! P3: a strata token-only PUT clears a previously stored `destination_url`.
//! P5: `research.media_search` resolves the tenant `media_discovery` row and canonical token.
//! P7: a draft probe with no stored format uses the first declared format's probe path.

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::http::HeaderMap;
use conveyor_actions::integrations::strata_dependency::{
    self, StrataDependencyError, StrataService, TokenOrigin, UrlOrigin,
};
use conveyor_actions::service_endpoint::gateway::join_endpoint;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};

const CATALOGUE_SHA: &str = "2693128a1813a4e67dbeae6c94f044424b2e96984b03ccca041296c9415db909";
const DESTINATION_POLICY_SHA: &str =
    "dbc6f095fb67fb3c70e08a050d7e4c97c9e8642db2d876ebc7ccc4ffcaa14f0f";
const CONTRACT_SHA: &str = "1bdab2519c8321ebea5f265fb0dab355e2ff661851607fcf30849b5ef072c9a6";

/// @verify=TSF3.1.1 — the contract v2 files match their pinned SHA-256s and the catalogue order
/// is the 18 canonical keys with `media_discovery` between `docling` and `strata_rag`.
#[test]
fn contract_v2_files_are_pinned() {
    use conveyor_actions::spec::sha256_hex;
    let root = env!("CARGO_MANIFEST_DIR");
    let dir = format!("{root}/../../docs/contracts/tenant-services/v1");
    let catalogue = std::fs::read(format!("{dir}/catalogue.json")).expect("read catalogue.json");
    assert_eq!(
        sha256_hex(&catalogue),
        CATALOGUE_SHA,
        "catalogue.json matches the pinned SHA-256"
    );
    let policy = std::fs::read(format!("{dir}/destination-policy.json"))
        .expect("read destination-policy.json");
    assert_eq!(
        sha256_hex(&policy),
        DESTINATION_POLICY_SHA,
        "destination-policy.json matches the pinned SHA-256"
    );
    let contract = std::fs::read(format!("{dir}/contract.md")).expect("read contract.md");
    assert_eq!(
        sha256_hex(&contract),
        CONTRACT_SHA,
        "contract.md matches the pinned SHA-256"
    );
    let contract = String::from_utf8(contract).expect("contract.md is UTF-8");
    assert!(contract.contains(CATALOGUE_SHA));
    assert!(contract.contains(DESTINATION_POLICY_SHA));

    let document: Value = serde_json::from_slice(&catalogue).expect("catalogue JSON");
    let keys: Vec<&str> = document["services"]
        .as_array()
        .expect("services array")
        .iter()
        .map(|service| service["key"].as_str().expect("service key"))
        .collect();
    assert_eq!(
        keys,
        vec![
            "llm_small",
            "llm_medium",
            "llm_large",
            "decision_model",
            "embedding",
            "reranker",
            "vlm",
            "ocr",
            "asr",
            "tts",
            "image_gen",
            "video_gen",
            "unlimited_svg",
            "jeveration",
            "docling",
            "media_discovery",
            "strata_rag",
            "strata_ingest",
        ]
    );
    let index = keys
        .iter()
        .position(|key| *key == "media_discovery")
        .expect("media_discovery is in the catalogue");
    assert_eq!(keys[index - 1], "docling");
    assert_eq!(keys[index + 1], "strata_rag");

    // The ServiceKeyIn enum carries the key in the same catalogue order.
    let service_enum = document["api"]["dto"]["ServiceKeyIn"]["fields"]["service"]["enum"]
        .as_array()
        .expect("ServiceKeyIn service enum");
    let enum_keys: Vec<&str> = service_enum.iter().filter_map(Value::as_str).collect();
    assert_eq!(enum_keys, keys);

    // The destination policy carries the new reason codes and vectors.
    let policy: Value = serde_json::from_slice(&policy).expect("policy JSON");
    for code in [
        "host_not_allowed",
        "invalid_url",
        "not_public",
        "unresolved_host",
    ] {
        assert!(
            policy["reason_codes"].get(code).is_some(),
            "reason_codes carries {code}"
        );
    }
    assert_eq!(policy["vectors"].as_array().expect("vectors").len(), 32);
}

/// @verify=TSF3.2.1 — every contract destination-policy vector produces its expected verdict and
/// reason code, and every reason code emitted is a key of the policy's `reason_codes`.
#[test]
fn destination_policy_vectors_and_reason_codes_are_closed() {
    use conveyor_actions::service_endpoint::destination::{
        evaluate, policy_document, redirect_refusal,
    };
    use std::net::IpAddr;

    let document = policy_document();
    let codes = document["reason_codes"]
        .as_object()
        .expect("the policy carries reason_codes");
    let parse_ips = |value: Option<&Value>| -> Vec<IpAddr> {
        value
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|raw| raw.parse::<IpAddr>().expect("a policy address"))
                    .collect()
            })
            .unwrap_or_default()
    };
    let vectors = document["vectors"]
        .as_array()
        .expect("the policy carries vectors");
    assert!(!vectors.is_empty());
    for vector in vectors {
        let id = vector["id"].as_str().expect("vector id");
        let expected = vector["expected"].as_str().expect("vector expected");
        let reason = vector["reason_code"].as_str().expect("vector reason_code");
        assert!(
            codes.contains_key(reason),
            "{id}: unknown reason {reason:?}"
        );
        if let Some(status) = vector.get("response_status").and_then(Value::as_u64) {
            let refusal = redirect_refusal(status as u16)
                .unwrap_or_else(|| panic!("{id}: a {status} answer is refused"));
            assert_eq!(refusal.reason_code, reason, "{id}");
            assert!(codes.contains_key(refusal.reason_code), "{id}");
            continue;
        }
        let url = vector["url"].as_str().expect("vector url");
        let initial = parse_ips(vector.get("resolved_addresses_initial"));
        let connect = vector
            .get("resolved_addresses_connect")
            .map(|_| parse_ips(vector.get("resolved_addresses_connect")));
        let result = evaluate(url, &initial, connect.as_deref());
        match expected {
            "allow" => {
                let got = result.unwrap_or_else(|error| panic!("{id}: must allow: {error:?}"));
                assert!(codes.contains_key(got), "{id}: emitted {got:?}");
                assert_eq!(got, reason, "{id}: allowed for the wrong reason");
            }
            "refuse" => {
                let refused = result
                    .err()
                    .unwrap_or_else(|| panic!("{id}: {url} must be refused as {reason}"));
                assert!(codes.contains_key(refused.reason_code), "{id}");
                assert_eq!(
                    refused.reason_code, reason,
                    "{id}: refused for the wrong reason: {refused:?}"
                );
            }
            other => panic!("{id}: unknown expected verdict {other}"),
        }
    }
}

/// @verify=TSF3.2.2 — a query string on the base destination survives the format-path join, with
/// prefix dedupe preserved.
#[test]
fn query_string_survives_join() {
    assert_eq!(
        join_endpoint(
            "https://api.example.com/v1?api-version=2024-02-01",
            "/v1/chat/completions"
        ),
        "https://api.example.com/v1/chat/completions?api-version=2024-02-01"
    );
    assert_eq!(
        join_endpoint(
            "https://api.example.com/v1?api-version=2024-02-01",
            "/v1/models"
        ),
        "https://api.example.com/v1/models?api-version=2024-02-01"
    );
    assert_eq!(
        join_endpoint("https://provider.example/v1", "/v1/chat/completions"),
        "https://provider.example/v1/chat/completions"
    );
    // The policy admits the URL with its query string.
    let checked = conveyor_actions::service_endpoint::destination::check_url(
        "https://api.example.com/v1?api-version=2024-02-01",
    )
    .expect("an https URL with a query string is allowed");
    assert_eq!(checked.port, 443);
}

/// @verify=TSF3.2.3 — the deployment strata URL is refused `insecure_scheme` when it is plain
/// HTTP, and an HTTPS URL is accepted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strata_deployment_url_requires_https() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seal_tenant_secret(&pg, alice.tenant, "strata_rag.token", "tenant-rag-token").await;
    strata_dependency::clear_minted_token_cache();

    let mut env = support::EnvGuard::new();
    env.unset("CONVEYOR_STRATA_RAG_URL");
    env.unset("STRATA_RAG_URL");
    env.set(
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        "http://strata-rag.strata-rag.svc.cluster.local:8092",
    );

    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope the refused resolution");
    let refused = strata_dependency::resolve_strata_dependency(
        &mut tx,
        alice.tenant,
        StrataService::Rag,
        Some(alice.user_id),
    )
    .await
    .expect_err("a plain HTTP deployment strata URL must be refused");
    tx.rollback().await.expect("rollback");

    assert!(
        matches!(&refused, StrataDependencyError::InvalidDestination { .. }),
        "the refusal is a destination refusal: {refused:?}"
    );
    assert!(
        refused.to_string().contains("insecure_scheme"),
        "the refusal reason code is insecure_scheme: {refused}"
    );

    env.set(
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        "https://strata-rag.strata-rag.svc.cluster.local:8092",
    );
    strata_dependency::clear_minted_token_cache();
    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope the accepted resolution");
    let accepted = strata_dependency::resolve_strata_dependency(
        &mut tx,
        alice.tenant,
        StrataService::Rag,
        Some(alice.user_id),
    )
    .await
    .expect("an HTTPS deployment strata URL is accepted");
    tx.rollback().await.expect("rollback");
    assert_eq!(
        accepted.base_url,
        "https://strata-rag.strata-rag.svc.cluster.local:8092"
    );
    assert_eq!(accepted.token, "tenant-rag-token");

    drop(env);
}

/// @verify=TSF3.4.1 — the admin REST PUT handler refuses an unknown body member as an RFC 9457
/// `application/problem+json` `invalid_field` problem naming the member.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_rest_put_unknown_field_is_invalid_field_problem() {
    use axum::body::to_bytes;
    use axum::extract::{Path, State};
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use conveyor_api::memory::Bounded;
    use conveyor_api::routes::tenant_services::{PortalAdmin, put_service};
    use conveyor_auth::PortalAdminPrincipal;

    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let Err(error) = put_service(
        State(running.state.clone()),
        PortalAdmin(PortalAdminPrincipal {
            actor_ref: "sha256:test-operator".to_owned(),
            sa_azp: "portal-bff-provisioner".to_owned(),
        }),
        Path((alice.tenant_id, "llm_medium".to_owned())),
        Ok(Bounded(json!({"bogus": true}))),
    )
    .await
    else {
        panic!("an unknown PUT body member is refused");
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
    let body: Value = serde_json::from_slice(&bytes).expect("the problem body is JSON");
    assert_eq!(body["type"], "invalid_field", "{body}");
    assert_eq!(body["errors"][0]["field"], "bogus", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_field", "{body}");

    running.shutdown().await;
}

/// @verify=TSF3.3.1 — a token-only strata PUT clears a previously stored `destination_url`, so
/// the row resolves to the deployment URL.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strata_token_only_clears_destination() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    strata_dependency::clear_minted_token_cache();

    let mut env = support::EnvGuard::new();
    env.unset("CONVEYOR_STRATA_RAG_URL");
    env.unset("STRATA_RAG_URL");
    env.set(
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        "https://deployment-strata.internal:8092",
    );

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "strata_rag",
                "destination_url": "https://tenant-strata.example:8092",
                "token": "tok-one",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["destination_url"], "https://tenant-strata.example:8092",
        "{body}"
    );

    // A token-only PUT (omitted destination_url) clears the stored destination.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({"service": "strata_rag", "token": "tok-two"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["destination_url"], Value::Null, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(body["output"]["token_present"], true, "{body}");

    let destination: Option<String> = sqlx::query_scalar(
        "SELECT destination_url FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'strata_rag'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the strata row");
    assert_eq!(destination, None, "the stored destination_url was cleared");

    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope the dependency read");
    let dependency = strata_dependency::resolve_strata_dependency(
        &mut tx,
        alice.tenant,
        StrataService::Rag,
        Some(alice.user_id),
    )
    .await
    .expect("the token-only override resolves the deployment URL");
    tx.rollback().await.expect("rollback");
    assert_eq!(
        dependency.base_url,
        "https://deployment-strata.internal:8092"
    );
    assert_eq!(
        dependency.url_origin,
        UrlOrigin::Environment("CONVEYOR_EXTERNAL_STRATA_RAG_URL")
    );
    assert_eq!(dependency.token, "tok-two");
    assert_eq!(dependency.token_origin, TokenOrigin::TenantSecret);

    running.shutdown().await;
    drop(env);
}

#[derive(Clone, Debug, Default)]
struct Seen {
    method: String,
    path: String,
    authorization: Option<String>,
    tenant_header: Option<String>,
}

#[derive(Clone, Default)]
struct MediaStubState {
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<Seen>>>,
}

async fn media_answer(
    axum::extract::State(state): axum::extract::State<MediaStubState>,
    headers: HeaderMap,
    method: axum::http::Method,
    uri: axum::http::Uri,
) -> Json<Value> {
    state.hits.fetch_add(1, Ordering::SeqCst);
    let header = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    };
    state
        .seen
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(Seen {
            method: method.to_string(),
            path: uri.path().to_owned(),
            authorization: header("authorization"),
            tenant_header: header("x-tenant-id"),
        });
    Json(json!({"items": [{"id": "m1", "title": "clip"}]}))
}

async fn media_stub() -> (String, MediaStubState) {
    let state = MediaStubState::default();
    let app = axum::Router::new()
        .fallback(axum::routing::any(media_answer))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the media stub");
    let base = format!("http://{}", listener.local_addr().expect("stub addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, state)
}

/// @verify=TSF3.5.2 — `research.media_search` resolves the tenant `media_discovery` row and
/// sealed `media_discovery.token` (never the env URL), and fails closed `unconfigured` without
/// the row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn research_media_uses_tenant_row() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub) = media_stub().await;
    support::register_service_endpoint(&pg, alice.tenant, "media_discovery", &base, None).await;
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "media_discovery.token",
        "tenant-media-token",
    )
    .await;
    let mut env = support::EnvGuard::new();
    env.unset("CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL");
    env.unset("RESEARCH_MEDIA_URL");
    env.unset("RESEARCH_MEDIA_TOKEN");

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "research.media_search",
            "dev:alice",
            json!({"query": "clip test", "limit": 5}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["status"], "found", "{body}");
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        1,
        "one call reached the row stub"
    );
    let seen = stub
        .seen
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(seen[0].method, "POST");
    assert_eq!(seen[0].path, "/api/search");
    assert_eq!(
        seen[0].authorization.as_deref(),
        Some("Bearer tenant-media-token"),
        "the tenant token is the bearer: {seen:?}"
    );
    assert_eq!(
        seen[0].tenant_header.as_deref(),
        Some("Bearer tenant-media-token"),
        "X-Tenant-Id carries Bearer <token>: {seen:?}"
    );

    // A tenant with no media_discovery row fails closed unconfigured and sends nothing.
    let _bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (status, body) = running
        .invoke(
            "research.media_search",
            "dev:bob",
            json!({"query": "clip test"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        1,
        "the unconfigured tenant sent no request"
    );

    running.shutdown().await;
    drop(env);
}

#[derive(Clone, Default)]
struct ProbeState {
    path: Arc<Mutex<Option<String>>>,
    hits: Arc<AtomicUsize>,
}

async fn probe_answer(
    axum::extract::State(state): axum::extract::State<ProbeState>,
    uri: axum::http::Uri,
) -> Json<Value> {
    state.hits.fetch_add(1, Ordering::SeqCst);
    *state
        .path
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = Some(uri.path().to_owned());
    Json(json!({"status": "ok"}))
}

/// @verify=TSF3.7.1 — a draft probe of `llm_medium` with no stored row and no draft/stored
/// `api_format` probes the first declared format's path (`/v1/models`), never `/health`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn probe_without_format_uses_first_declared_format() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let state = ProbeState::default();
    let app = axum::Router::new()
        .fallback(axum::routing::any(probe_answer))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the probe stub");
    let base = format!("http://{}", listener.local_addr().expect("stub addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({
                "service": "llm_medium",
                "destination_url": base,
                "provider": "acme",
                "model": "model-name",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "draft", "{body}");
    assert_eq!(body["output"]["state"], "reachable", "{body}");
    assert_eq!(state.hits.load(Ordering::SeqCst), 1, "one probe request");
    let path = state
        .path
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    assert_eq!(
        path.as_deref(),
        Some("/v1/models"),
        "the first declared format (openai_chat) probes /v1/models, never /health: {body}"
    );
    assert_ne!(path.as_deref(), Some("/health"));

    running.shutdown().await;
    support::unset_env("CONVEYOR_PROBE_ALLOW_LOOPBACK");
}
