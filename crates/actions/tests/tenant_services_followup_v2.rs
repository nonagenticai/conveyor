//! conveyor#3594 — tenant-services v1 close-out follow-ups (TSF2.1.1–TSF2.7.1).
//!
//! P1: the tenant-services errors are RFC 9457 problem details and the contract files are pinned
//! to the new catalogue SHA.
//! P2: the direct model callers refuse a missing or unknown `api_format` before any HTTP call.
//! P3: a minted `source:"licences"` envelope is valid only for the deployment standard-dependency
//! URL; a tenant-chosen destination requires a raw bearer and slot sync never pushes a minted
//! envelope as `api_key`.
//! P4: tts/asr use only their canonical service secrets; no `licence.token` fallback.
//! P7: a closed top-level `provider` value is `invalid_field`.

use crate::support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};

const CATALOGUE_SHA: &str = "2693128a1813a4e67dbeae6c94f044424b2e96984b03ccca041296c9415db909";
const DESTINATION_POLICY_SHA: &str =
    "dbc6f095fb67fb3c70e08a050d7e4c97c9e8642db2d876ebc7ccc4ffcaa14f0f";
const MINTED_TTS: &str =
    r#"{"token":"minted-tts-token","expires_at":"2030-01-01T00:00:00Z","source":"licences"}"#;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn wav() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(44);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&36u32.to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&24_000u32.to_le_bytes());
    bytes.extend_from_slice(&48_000u32.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes
}

#[derive(Clone, Default)]
struct Recorder {
    hits: Arc<AtomicUsize>,
    auth: Arc<Mutex<Option<String>>>,
    tenant_header: Arc<Mutex<Option<String>>>,
    reply: Arc<Mutex<Value>>,
}

impl Recorder {
    fn new(reply: Value) -> Recorder {
        Recorder {
            hits: Arc::new(AtomicUsize::new(0)),
            auth: Arc::new(Mutex::new(None)),
            tenant_header: Arc::new(Mutex::new(None)),
            reply: Arc::new(Mutex::new(reply)),
        }
    }
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
    fn auth(&self) -> Option<String> {
        self.auth.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
    fn tenant_header(&self) -> Option<String> {
        self.tenant_header
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }
}

async fn record_json(
    State(recorder): State<Recorder>,
    uri: axum::http::Uri,
    headers: HeaderMap,
) -> Json<Value> {
    // A destination with no async-job surface: the /v1/jobs probe is not a destination call
    // (no job id in the answer -> the job transport falls back to the sync route) and is
    // neither counted nor recorded.
    if uri.path().starts_with("/v1/jobs") {
        return Json(json!({"error": "not_found"}));
    }
    recorder.hits.fetch_add(1, Ordering::SeqCst);
    *recorder.auth.lock().unwrap_or_else(|p| p.into_inner()) = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    *recorder
        .tenant_header
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = headers
        .get("x-tenant-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let reply = recorder
        .reply
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    Json(reply)
}

async fn multi_stub(reply: Value) -> (String, Recorder) {
    let recorder = Recorder::new(reply);
    let app = axum::Router::new()
        .fallback(axum::routing::any(record_json))
        .with_state(recorder.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let base = format!("http://{}", listener.local_addr().expect("stub addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, recorder)
}

async fn register_row(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    service: &str,
    destination: &str,
    api_format: Option<&str>,
    model: Option<&str>,
) {
    sqlx::query(
        "ALTER TABLE tenant_service_endpoint
         DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
    )
    .execute(&pg.super_pool)
    .await
    .expect("drop the https-only shape for a loopback stub row");
    sqlx::query(
        "INSERT INTO tenant_service_endpoint
            (tenant_id, service, destination_url, api_format, model)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                api_format = excluded.api_format,
                model = COALESCE(excluded.model, tenant_service_endpoint.model)",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(destination)
    .bind(api_format)
    .bind(model)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant service endpoint row");
}

/// @verify=TSF2.1.1 — a `service_endpoint` refusal over HTTP is an RFC 9457 problem whose
/// `type` is the contract code and whose `errors[].code` carries the field code.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn service_endpoint_refusal_is_an_rfc9457_problem() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, headers, body) = running
        .invoke_full(
            "service_endpoint.set",
            "dev:alice",
            json!({"service": "not-a-canonical-service"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        headers.get("content-type").map(String::as_str),
        Some("application/problem+json"),
        "the error content type is application/problem+json"
    );
    assert_eq!(body["type"], "unknown_service", "{body}");
    assert_eq!(body["status"], 422, "{body}");
    assert!(body["title"].as_str().is_some(), "{body}");
    assert!(body["detail"].as_str().is_some(), "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors.iter().any(|error| {
            error["field"] == "service"
                && error["code"] == "unknown_service"
                && error["detail"].as_str().is_some()
        }),
        "errors[].code carries the field code: {body}"
    );

    running.shutdown().await;
}

/// @verify=TSF2.1.2 — the contract files are byte-pinned to the new catalogue SHA and the RFC
/// 9457 error section is present.
#[test]
fn contract_files_match_the_new_catalogue_pin() {
    use conveyor_actions::spec::sha256_hex;
    let root = env!("CARGO_MANIFEST_DIR");
    let dir = format!("{root}/../../docs/contracts/tenant-services/v1");
    let catalogue = std::fs::read(format!("{dir}/catalogue.json")).expect("read catalogue.json");
    assert_eq!(
        sha256_hex(&catalogue),
        CATALOGUE_SHA,
        "catalogue.json matches the new pinned SHA-256"
    );
    let policy = std::fs::read(format!("{dir}/destination-policy.json"))
        .expect("read destination-policy.json");
    assert_eq!(sha256_hex(&policy), DESTINATION_POLICY_SHA);
    let contract = std::fs::read_to_string(format!("{dir}/contract.md")).expect("read contract.md");
    assert!(
        contract.contains("application/problem+json"),
        "the contract describes the RFC 9457 content type"
    );
    assert!(
        contract.contains("\"errors\":[{\"field\""),
        "the contract describes errors[{{field,code,detail}}]"
    );
    assert!(
        contract.contains(CATALOGUE_SHA),
        "the contract's pin table carries the new catalogue SHA"
    );
}

/// @verify=TSF2.2.1 — compose refuses a model row with no `api_format` before calling the
/// gateway.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compose_refuses_missing_api_format() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub) = multi_stub(json!({"choices": []})).await;
    support::register_service_endpoint(&pg, alice.tenant, "llm_medium", &base, None).await;
    sqlx::query(
        "UPDATE tenant_service_endpoint SET api_format = NULL
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("clear the llm_medium api_format");

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "produce.brief",
            "dev:alice",
            json!({
                "topic": "a missing api format must refuse",
                "constraints": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "missing_required_field", "{body}");
    let errors = body["errors"].as_array().expect("errors");
    assert!(
        errors.iter().any(
            |error| error["field"] == "api_format" && error["code"] == "missing_required_field"
        ),
        "{body}"
    );
    assert_eq!(stub.hits(), 0, "no upstream call was made");

    running.shutdown().await;
}

/// @verify=TSF2.2.2 — convert refuses an `api_format` outside the service formats before any
/// upstream call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn convert_refuses_unknown_api_format() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub) = multi_stub(json!({"choices": []})).await;
    register_row(
        &pg,
        alice.tenant,
        "llm_medium",
        &base,
        Some("not-in-the-catalogue"),
        Some("model-x"),
    )
    .await;

    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope the convert call");
    let error = conveyor_actions::integrations::convert::convert(
        &mut tx,
        alice.tenant,
        &conveyor_actions::integrations::convert::ConvertRequest {
            title: "A document",
            kind: "text",
            media_type: "text/plain",
            content_base64: None,
            text: Some("Some procedure text."),
            url: None,
            model: None,
        },
    )
    .await
    .expect_err("an unknown api_format must refuse");
    let _ = tx.rollback().await;
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "invalid_format", "{error:?}");
    assert_eq!(error.errors[0].field, "api_format");
    assert_eq!(error.errors[0].code, "invalid_format");
    assert_eq!(stub.hits(), 0, "no upstream call was made");
}

/// @verify=TSF2.3.1 — a minted `source:"licences"` envelope is refused for a tenant-chosen
/// destination and the minted token is never sent (probe and call).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn minted_envelope_to_tenant_destination_is_refused() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub) = multi_stub(json!({"audio_base64": "", "sample_rate": 24000})).await;
    register_row(&pg, alice.tenant, "tts", &base, None, Some("tts-1")).await;
    support::seal_tenant_secret(&pg, alice.tenant, "tts.token", MINTED_TTS).await;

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
    assert_eq!(
        body["output"]["state"], "unconfigured",
        "the probe refuses the minted envelope for a tenant destination: {body}"
    );
    assert!(
        body["output"]["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("minted licence envelope")),
        "{body}"
    );
    assert_eq!(stub.hits(), 0, "the probe sent no request");
    assert_eq!(stub.auth(), None, "the minted token was not sent");

    let (status, body) = running
        .invoke(
            "produce.speech",
            "dev:alice",
            json!({"text": "a tenant-chosen destination must not receive the minted token"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert_eq!(stub.hits(), 0, "the call sent no request");
    assert_eq!(stub.auth(), None, "the minted token was not sent");

    running.shutdown().await;
}

/// @verify=TSF2.3.2 — a minted envelope is accepted for the deployment standard-dependency URL.
#[test]
fn minted_envelope_to_deployment_url_is_allowed() {
    use conveyor_actions::service_endpoint::service::{
        bearer_for_destination, is_deployment_standard_destination,
    };
    for destination in [
        "https://api.nonagentic.ai/tts",
        "https://api.nonagentic.ai/tts/",
        "https://api.nonagentic.ai/tts/v1",
        "https://api.nonagentic.ai/tts/api",
    ] {
        assert!(
            is_deployment_standard_destination("tts", destination),
            "{destination} normalises to the deployment standard URL"
        );
        assert_eq!(
            bearer_for_destination("tts", destination, MINTED_TTS.as_bytes().to_vec())
                .expect("the minted envelope is allowed for the deployment URL"),
            Some("minted-tts-token".to_owned())
        );
    }
    assert!(
        !is_deployment_standard_destination("tts", "https://api.nonagentic.ai/asr"),
        "another service's deployment path is not this service's standard URL"
    );
    assert!(
        !is_deployment_standard_destination("tts", "https://tenant.example/tts"),
        "a tenant host is not the deployment standard URL"
    );
    assert!(
        bearer_for_destination(
            "tts",
            "https://tenant.example/tts",
            MINTED_TTS.as_bytes().to_vec()
        )
        .is_err(),
        "a minted envelope is refused for a tenant host"
    );

    // The strata deployment fallback is an internal HTTPS URL carrying a base path.
    let mut env = support::EnvGuard::new();
    env.set(
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        "https://strata-rag.internal:8080/api",
    );
    for destination in [
        "https://strata-rag.internal:8080/api",
        "https://strata-rag.internal:8080/api/",
        "https://strata-rag.internal:8080/api/v1",
    ] {
        assert!(
            is_deployment_standard_destination("strata_rag", destination),
            "{destination} is the deployment standard dependency"
        );
        assert!(
            bearer_for_destination("strata_rag", destination, MINTED_TTS.as_bytes().to_vec())
                .is_ok(),
            "a minted envelope is allowed at the deployment dependency"
        );
    }
    assert!(
        !is_deployment_standard_destination("strata_rag", "https://tenant.example:8080/api"),
        "a tenant host is refused even with the same path"
    );
    assert!(
        !is_deployment_standard_destination("strata_rag", "http://strata-rag.internal:8080/api"),
        "a plain HTTP deployment URL is not a standard destination"
    );
}

/// @verify=TSF2.3.3 — a raw tenant token is sent to a tenant-chosen destination.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn raw_tenant_token_to_tenant_destination_is_allowed() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub) = multi_stub(json!({"ok": true})).await;
    register_row(&pg, alice.tenant, "tts", &base, None, Some("tts-1")).await;
    support::seal_tenant_secret(&pg, alice.tenant, "tts.token", "raw-tenant-tts-token").await;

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
    assert_eq!(body["output"]["state"], "reachable", "{body}");
    assert_eq!(stub.hits(), 1, "one probe request");
    assert_eq!(
        stub.auth().as_deref(),
        Some("Bearer raw-tenant-tts-token"),
        "the raw tenant bearer was sent"
    );

    running.shutdown().await;
}

#[derive(Clone, Default)]
struct ProvidersRecorder {
    puts: Arc<Mutex<Vec<Value>>>,
    requests: Arc<AtomicUsize>,
}

async fn providers_get(State(state): State<ProvidersRecorder>) -> Json<Value> {
    state.requests.fetch_add(1, Ordering::SeqCst);
    Json(json!({}))
}

async fn providers_put(
    State(state): State<ProvidersRecorder>,
    Json(body): Json<Value>,
) -> Json<Value> {
    state.requests.fetch_add(1, Ordering::SeqCst);
    state
        .puts
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(body);
    Json(json!({}))
}

/// @verify=TSF2.3.4 — slot sync never pushes a minted envelope as the provider `api_key`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn slot_sync_never_pushes_minted_envelope() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let state = ProvidersRecorder::default();
    let app = axum::Router::new()
        .route(
            "/api/tenant/providers",
            axum::routing::get(providers_get).put(providers_put),
        )
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind providers stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    support::seal_tenant_secret(&pg, alice.tenant, "strata_rag.token", "strata-owner-token").await;
    register_row(&pg, alice.tenant, "strata_rag", &base, None, None).await;
    register_row(
        &pg,
        alice.tenant,
        "llm_medium",
        "https://93.184.216.34/v1",
        Some("openai_chat"),
        Some("chat-model"),
    )
    .await;
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "llm_medium.token",
        r#"{"token":"minted-llm-secret","expires_at":"2030-01-01T00:00:00Z","source":"licences"}"#,
    )
    .await;

    let batch =
        conveyor_actions::integrations::slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
            .await
            .expect("drain the slot outbox");
    assert!(
        batch
            .failed
            .iter()
            .any(|failure| failure.service == "llm_medium"
                && failure.error.contains("minted licence envelope")),
        "the minted envelope is refused: {batch:?}"
    );
    let puts = state.puts.lock().unwrap_or_else(|p| p.into_inner()).clone();
    assert!(puts.is_empty(), "no providers PUT was sent: {puts:?}");
    assert!(
        !puts
            .iter()
            .any(|body| body.to_string().contains("minted-llm-secret")),
        "the minted token never reached the provider api_key: {puts:?}"
    );
}

/// @verify=TSF2.4.1 — speech and transcribe use their canonical `tts.token` / `asr.token`
/// credentials and succeed without any `licence.token`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn speech_and_transcribe_use_canonical_service_token() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (speech_base, speech_stub) = multi_stub(json!({
        "audio_base64": base64(&wav()),
        "sample_rate": 24000,
        "duration_sec": 0.0,
        "provider": "kokoro",
        "voice": "af_heart",
        "format": "wav",
        "speech_seconds": 0.0,
        "pause_seconds": 0.0,
    }))
    .await;
    let (asr_base, asr_stub) = multi_stub(json!({"text": "hello from the canonical token"})).await;
    register_row(&pg, alice.tenant, "tts", &speech_base, None, Some("tts-1")).await;
    register_row(&pg, alice.tenant, "asr", &asr_base, None, Some("whisper-1")).await;
    support::seal_tenant_secret(&pg, alice.tenant, "tts.token", "canonical-tts-token").await;
    support::seal_tenant_secret(&pg, alice.tenant, "asr.token", "canonical-asr-token").await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "produce.speech",
            "dev:alice",
            json!({"text": "a canonical credential line"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(speech_stub.hits(), 1);
    assert_eq!(
        speech_stub.auth().as_deref(),
        Some("Bearer canonical-tts-token"),
        "speech carries tts.token"
    );
    assert_eq!(
        speech_stub.tenant_header().as_deref(),
        Some("Bearer canonical-tts-token"),
        "the licence gate reads X-Tenant-Id: Bearer <token>"
    );

    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "audio",
                "content_type": "audio/wav",
                "content_base64": base64(&wav()),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document = output(&created)["id"]
        .as_str()
        .expect("the document id")
        .to_owned();
    let (status, body) = running
        .invoke(
            "media.transcribe",
            "dev:alice",
            json!({"document": document}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(asr_stub.hits(), 1);
    assert_eq!(
        asr_stub.auth().as_deref(),
        Some("Bearer canonical-asr-token"),
        "transcribe carries asr.token"
    );
    assert_eq!(
        asr_stub.tenant_header().as_deref(),
        Some("Bearer canonical-asr-token")
    );

    running.shutdown().await;
}

/// @verify=TSF2.4.2 — a missing canonical token is refused with a typed unconfigured error and
/// no upstream call even when a legacy `licence.token` exists.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_canonical_token_is_refused_without_licence_fallback() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (speech_base, speech_stub) = multi_stub(json!({"audio_base64": ""})).await;
    register_row(&pg, alice.tenant, "tts", &speech_base, None, Some("tts-1")).await;
    support::seal_tenant_secret(&pg, alice.tenant, "licence.token", "legacy-licence-token").await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "produce.speech",
            "dev:alice",
            json!({"text": "must not use the legacy licence token"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("tts.token")),
        "the refusal names the canonical secret: {body}"
    );
    assert_eq!(speech_stub.hits(), 0, "no upstream call was made");

    running.shutdown().await;
}

/// @verify=TSF2.7.1 — a PUT naming a provider outside the catalogue closed set is
/// `invalid_field` naming `provider`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closed_provider_value_is_invalid_field() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "video_gen",
                "destination_url": "https://video.provider.example/v1",
                "token": "tok-video-secret",
                "provider": "kling-pro",
                "model": "v9",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_field", "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors.iter().any(|error| {
            error["field"] == "provider"
                && error["code"] == "invalid_field"
                && error["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains("runway"))
        }),
        "the refusal names provider and the closed set: {body}"
    );

    running.shutdown().await;
}
