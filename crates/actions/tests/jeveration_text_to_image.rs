//! `media.jeveration_text_to_image` — text-to-image on the Jeveration model host.
//!
//! The BYO properties are the point: the destination is the tenant's `jeveration` service-endpoint
//! row only (no environment fallback and no platform hint), the sealed `jeveration.token` is the
//! required bearer, the returned `image_b64` PNG is stored as one tenant document and the call is
//! metered as one `jeveration` image unit. A host `429` cooldown maps to the engine's retryable
//! `503 action-upstream-throttled` refusal with no automatic retry.

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use conveyor_actions::agent_surface;
use conveyor_actions::integrations::objects::Objects;
use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// A real 1×1 PNG: the object store's content-type check reads the magic bytes, so a stub payload
/// has to be an actual image rather than arbitrary base64.
const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

const TEST_AUTH_HEADER_DUMMY: &str = "dummy-bearer-not-a-secret";

/// What one text-to-image request carried.
#[derive(Clone, Debug)]
struct HostCall {
    authorization: Option<String>,
    tenant_header: Option<String>,
    body: Value,
}

/// One local text-to-image host stub: counts calls, records the headers and body, and can refuse
/// with a fixed status (and optional `Retry-After`) for the cooldown test.
struct Host {
    base: String,
    hits: Arc<AtomicUsize>,
    calls: Arc<Mutex<Vec<HostCall>>>,
    task: tokio::task::JoinHandle<()>,
}

struct HostState {
    hits: Arc<AtomicUsize>,
    calls: Arc<Mutex<Vec<HostCall>>>,
    refusal: Option<(StatusCode, Option<HeaderValue>, Value)>,
}

impl Host {
    async fn start() -> Host {
        Self::start_with_refusal(None).await
    }

    async fn refusing(status: u16, retry_after: Option<&'static str>, body: Value) -> Host {
        Self::start_with_refusal(Some((
            StatusCode::from_u16(status).expect("a status"),
            retry_after.map(HeaderValue::from_static),
            body,
        )))
        .await
    }

    async fn start_with_refusal(refusal: Option<(StatusCode, Option<HeaderValue>, Value)>) -> Host {
        let hits = Arc::new(AtomicUsize::new(0));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let state = Arc::new(HostState {
            hits: hits.clone(),
            calls: calls.clone(),
            refusal,
        });
        let health_hits = hits.clone();
        let app = axum::Router::new()
            .route("/v1/text-to-image", axum::routing::post(text_to_image))
            .route(
                "/health",
                axum::routing::get(move || {
                    let health_hits = health_hits.clone();
                    async move {
                        health_hits.fetch_add(1, Ordering::SeqCst);
                        "ok"
                    }
                }),
            )
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the Jeveration stub");
        let base = format!("http://{}", listener.local_addr().expect("addr"));
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Host {
            base,
            hits,
            calls,
            task,
        }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn calls(&self) -> Vec<HostCall> {
        self.calls
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn text_to_image(
    State(state): State<Arc<HostState>>,
    headers: HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> Response {
    state.hits.fetch_add(1, Ordering::SeqCst);
    let header = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    };
    state
        .calls
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(HostCall {
            authorization: header("authorization"),
            tenant_header: header("x-tenant-id"),
            body: body.clone(),
        });
    if let Some((status, retry_after, refusal)) = &state.refusal {
        let mut response = (*status, axum::Json(refusal.clone())).into_response();
        if let Some(value) = retry_after {
            response.headers_mut().insert("retry-after", value.clone());
        }
        return response;
    }
    let seed = body.get("seed").and_then(Value::as_u64).unwrap_or(7);
    axum::Json(json!({
        "image_b64": PNG_1X1,
        "width": 512,
        "height": 512,
        "seed": seed,
        "elapsed_ms": 145.6,
        "cuda": {"allocated": 1}
    }))
    .into_response()
}

fn request(user_id: Uuid, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: "media.jeveration_text_to_image".to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-jeveration".to_owned()),
        trace_id: Some("trace-jeveration".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        // The ledger row is written for an ATTRIBUTABLE call: the agent run that asked for the
        // image is the caller the ledger records.
        usage: Some(UsageContext {
            caller_kind: CallerKind::AgentRun,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: Some("agent@1".to_owned()),
            prompt_version: Some("1".to_owned()),
            prompt_sha256: None,
            correlation_id: Some("corr-jeveration".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
    }
}

/// Register the tenant's Jeveration endpoint and seal its bearer.
async fn register(pg: &support::Pg, tenant: conveyor_domain::TenantId, base: &str) {
    support::register_service_endpoint(pg, tenant, "jeveration", base, None).await;
    support::seal_tenant_secret(pg, tenant, "jeveration.token", TEST_AUTH_HEADER_DUMMY).await;
}

/// Point the tenant's already-sealed Jeveration endpoint at another stub in the same test.
async fn retarget(pg: &support::Pg, tenant: conveyor_domain::TenantId, base: &str) {
    support::register_service_endpoint(pg, tenant, "jeveration", base, None).await;
}

/// @verify=JEVT2I.P1.1 — jeveration is a registered BYO service key with no environment fallback.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn jeveration_is_registrable_and_byo_only() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::unset_env("CONVEYOR_EXTERNAL_JEVERATION_URL");

    let service = conveyor_actions::service_endpoint::service::lookup("jeveration")
        .expect("jeveration is in the service vocabulary");
    assert!(
        service.tenant_registrable,
        "a tenant admin registers the destination"
    );
    assert!(
        service.env_var.is_none(),
        "JSON is BYO only: no deployment environment fallback"
    );
    assert_eq!(
        service.absent_behavior, "unconfigured",
        "no platform default URL is advertised: an absent row is unconfigured"
    );
    assert!(
        !conveyor_actions::service_endpoint::service::reads_env("jeveration"),
        "the engine must never fall back to an environment variable for jeveration"
    );
    assert!(
        service.formats.contains(&"/v1/text-to-image"),
        "the catalogue lists the text-to-image format: {:?}",
        service.formats
    );

    let running = support::Running::start(&pg).await;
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
    let rows = body["output"]["services"]
        .as_array()
        .expect("the services array");
    assert_eq!(
        rows.len(),
        17,
        "the catalogue's seventeen canonical services: {body}"
    );
    let row = rows
        .iter()
        .find(|row| row["service"] == "jeveration")
        .expect("jeveration is listed");
    assert_eq!(row["source"], "unconfigured");
    assert_eq!(row["destination_url"], json!(null));
    assert_eq!(row["token_present"], false);
    assert_eq!(row["provider"], json!(null));
    assert_eq!(row["api_format"], json!(null));
    assert_eq!(row["model"], json!(null));
}

/// @verify=JEVT2I.P2.1 — the tenant row, sealed token and prompt/seed drive one stored PNG and
/// one ledger row.
/// @verify=JPRICE.3 — the bound action test also observes the $0.04/image catalogue rate and
/// the derived $0.040000 cost of that render.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tenant_endpoint_and_token_produce_one_stored_document() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = Host::start().await;
    // A configured deployment env var must be ignored: jeveration is DB-BYO only.
    support::set_env("CONVEYOR_EXTERNAL_JEVERATION_URL", "http://127.0.0.1:1");
    register(&pg, seeded.tenant, &host.base).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            json!({"prompt": "a red fox in snow", "seed": 42}),
        ),
    )
    .await
    .expect("the render");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(host.hits(), 1, "exactly one render");
    let calls = host.calls();
    assert_eq!(
        calls[0].authorization,
        Some(format!("Bearer {TEST_AUTH_HEADER_DUMMY}")),
        "the request carries the tenant's sealed jeveration.token"
    );
    assert_eq!(
        calls[0].tenant_header,
        Some(seeded.tenant.to_string()),
        "the tenant attribution header carries the tenant id, not the bearer"
    );
    assert_eq!(
        calls[0].body,
        json!({"prompt": "a red fox in snow", "seed": 42}),
        "the request body is the caller's prompt and seed only"
    );
    assert_eq!(
        outcome.body["output"]["seed"], 42,
        "the host answer is passed through"
    );
    assert_eq!(outcome.body["output"]["width"], 512);
    assert_eq!(outcome.body["output"]["height"], 512);

    #[derive(sqlx::FromRow)]
    struct Row {
        id: Uuid,
        kind: String,
        title: String,
        status: String,
        object_key: Option<String>,
        content_hash: Option<String>,
        meta: Value,
    }
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT id, kind, title, status, object_key, content_hash, meta FROM document",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("the document rows");
    assert_eq!(rows.len(), 1, "one render, one document");
    let row = &rows[0];
    assert_eq!(row.kind, "document");
    assert_eq!(row.title, "Generated image");
    assert_eq!(row.status, "active");
    assert_eq!(row.meta["content_type"], "image/png");

    let key = row.object_key.as_deref().expect("the row addresses bytes");
    assert_eq!(
        key,
        conveyor_actions::integrations::objects::key_for(
            seeded.tenant_id,
            row.id,
            row.content_hash.as_deref().expect("a hash")
        )
    );
    let objects = Objects::from_env().expect("the test object backend");
    let stored = objects.get(key).await.expect("the stored bytes");
    assert!(
        stored.starts_with(&[0x89, b'P', b'N', b'G']),
        "the bytes the row addresses are the PNG the host returned"
    );
    assert_eq!(
        row.meta["size_bytes"].as_i64(),
        Some(stored.len() as i64),
        "the meta records the decoded length, not the base64 length"
    );
    let expected_hash: String = Sha256::digest(&stored)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(
        row.content_hash.as_deref(),
        Some(expected_hash.as_str()),
        "the hash is of the decoded bytes"
    );
    assert_eq!(
        outcome.body["output"]["document"]["id"].as_str(),
        Some(row.id.to_string().as_str()),
        "the caller is given the document, not only the base64"
    );

    let call: (String, Option<String>, Option<f64>) =
        sqlx::query_as("SELECT model, usage_unit, usage_units::float8 FROM inference_call")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the ledger");
    assert_eq!(call.0, "jeveration", "the surface is the pricing identity");
    assert_eq!(call.1.as_deref(), Some("image"));
    assert_eq!(call.2, Some(1.0), "one render, one image");

    // The catalogue prices the surface at $0.04 per image: the read-time join every report uses
    // resolves this call to one priced image unit and a $0.040000 cost.
    let priced: (String, Option<f64>, Option<f64>) = sqlx::query_as(
        "SELECT p.unit, p.unit_usd::float8, (ic.usage_units * p.unit_usd)::float8
           FROM inference_call ic
           JOIN commercial_price p
             ON p.model = coalesce(ic.served_model, ic.model)
            AND ((p.unit = 'token' AND ic.usage_unit IS NULL) OR p.unit = ic.usage_unit)",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("the priced ledger row");
    assert_eq!(priced.0, "image");
    let rate = priced.1.expect("the catalogue unit rate");
    assert!((rate - 0.04).abs() < 1e-9, "unit rate is $0.04: {rate}");
    let cost = priced.2.expect("the derived cost");
    assert!((cost - 0.04).abs() < 1e-9, "one image costs $0.04: {cost}");
}

/// @verify=JEVT2I.P2.2 — a missing tenant row or missing token is a typed refusal before any call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_tenant_row_or_token_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = Host::start().await;
    // Even a configured env var must not rescue either refusal: jeveration is BYO only.
    support::set_env("CONVEYOR_EXTERNAL_JEVERATION_URL", &host.base);

    let missing_row = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("no tenant row must refuse");
    assert_eq!(missing_row.status, 503, "{}", missing_row.detail);
    // conveyor#3209 / the tenant-services v1 contract freeze the catalogued-service refusal as
    // `unconfigured` (image_gen's `unconfigured` sibling); the pre-contract
    // `action-service-unconfigured` code applies only to uncatalogued deployment services.
    assert_eq!(missing_row.code, "unconfigured");
    assert!(
        missing_row.detail.contains("jeveration"),
        "the refusal names the service: {}",
        missing_row.detail
    );
    assert_eq!(host.hits(), 0, "the env host was never called");

    support::register_service_endpoint(&pg, seeded.tenant, "jeveration", &host.base, None).await;
    let missing_token = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a missing token must refuse");
    assert_eq!(missing_token.status, 503, "{}", missing_token.detail);
    assert_eq!(missing_token.code, "unconfigured");
    assert!(
        missing_token.detail.contains("jeveration"),
        "the refusal names the service: {}",
        missing_token.detail
    );
    assert_eq!(host.hits(), 0, "nothing was sent without a sealed token");
}

/// @verify=JEVT2I.P2.3 — prompt, seed and unknown-field bounds are refused by the schema before
/// any call; the 4000-character boundary is accepted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prompt_seed_and_unknown_fields_are_refused_before_the_call() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = Host::start().await;
    register(&pg, seeded.tenant, &host.base).await;

    for (label, input) in [
        ("empty prompt", json!({"prompt": ""})),
        ("prompt past the cap", json!({"prompt": "a".repeat(4001)})),
        ("negative seed", json!({"prompt": "a red fox", "seed": -1})),
        (
            "unknown field",
            json!({"prompt": "a red fox", "size": "512x512"}),
        ),
        ("missing prompt", json!({})),
    ] {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(seeded.user_id, input),
        )
        .await
        .expect_err("an invalid input must be refused");
        assert_eq!(error.status, 422, "{label}: {}", error.detail);
        assert_eq!(host.hits(), 0, "{label} must be refused before any call");
    }

    let largest = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            json!({"prompt": "a".repeat(4000), "seed": 7}),
        ),
    )
    .await
    .expect("a 4000-character prompt is at the cap and accepted");
    assert_eq!(largest.status, 200, "{}", largest.body);
    assert_eq!(
        host.hits(),
        1,
        "only the accepted boundary call reached the host"
    );
}

/// @verify=JEVT2I.P2.4 — a host 429 cooldown maps to the retryable throttled refusal and the
/// engine makes exactly one request.
/// @verify=THROTTLE.P1.1 — a host 429 with `Retry-After: 5` carries the bounded hint in
/// `retry_after_secs`, makes one request, and never echoes the upstream body.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_host_429_maps_to_a_throttled_refusal_without_retry() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = Host::refusing(
        429,
        Some("5"),
        json!({"error": "cooldown", "token": "upstream-secret"}),
    )
    .await;
    register(&pg, seeded.tenant, &host.base).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a 429 cooldown is a refusal to the caller");
    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-upstream-throttled");
    assert!(
        error.detail.contains("429"),
        "the refusal names the upstream status: {}",
        error.detail
    );
    assert_eq!(
        error.retry_after_secs,
        Some(5),
        "the upstream Retry-After header is carried and bounded"
    );
    assert!(
        !error.detail.contains("upstream-secret"),
        "the upstream body is never echoed: {}",
        error.detail
    );
    assert_eq!(
        host.hits(),
        1,
        "the engine does not retry a 429 inside the call"
    );
}

/// @verify=THROTTLE.P1.2 — a missing or invalid upstream `Retry-After` leaves no hint.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_host_429_without_a_valid_retry_after_has_no_hint() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let missing = Host::refusing(429, None, json!({"error": "cooldown"})).await;
    register(&pg, seeded.tenant, &missing.base).await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a 429 cooldown is a refusal to the caller");
    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-upstream-throttled");
    assert_eq!(error.retry_after_secs, None, "a missing header is no hint");
    assert_eq!(missing.hits(), 1);

    let invalid = Host::refusing(429, Some("not-a-number"), json!({"error": "cooldown"})).await;
    retarget(&pg, seeded.tenant, &invalid.base).await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a 429 cooldown is a refusal to the caller");
    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-upstream-throttled");
    assert_eq!(error.retry_after_secs, None, "an invalid header is no hint");
    assert_eq!(invalid.hits(), 1);
}

/// @verify=THROTTLE.P1.3 — an oversized delta-seconds or an HTTP-date is parsed and clamped.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_host_429_retry_after_is_clamped_and_accepts_http_dates() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let huge = Host::refusing(429, Some("999999"), json!({"error": "cooldown"})).await;
    register(&pg, seeded.tenant, &huge.base).await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a 429 cooldown is a refusal to the caller");
    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-upstream-throttled");
    assert_eq!(
        error.retry_after_secs,
        Some(600),
        "an oversized delta-seconds value is clamped to the sane bound"
    );
    assert_eq!(huge.hits(), 1);

    let dated = Host::refusing(
        429,
        Some("Wed, 21 Oct 2099 07:28:00 GMT"),
        json!({"error": "cooldown"}),
    )
    .await;
    retarget(&pg, seeded.tenant, &dated.base).await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a 429 cooldown is a refusal to the caller");
    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-upstream-throttled");
    assert_eq!(
        error.retry_after_secs,
        Some(600),
        "an HTTP-date far in the future is parsed and clamped to the sane bound"
    );
    assert_eq!(dated.hits(), 1);
}

/// @verify=THROTTLE.P2.1 — the action-invoke problem response carries the clamped upstream
/// `Retry-After` as a response header.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_action_invoke_problem_carries_the_retry_after_header() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = Host::refusing(
        429,
        Some("5"),
        json!({"error": "cooldown", "token": "upstream-secret"}),
    )
    .await;
    register(&pg, seeded.tenant, &host.base).await;
    let running = support::Running::start(&pg).await;

    let (status, headers, body) = running
        .invoke_full(
            "media.jeveration_text_to_image",
            "dev:alice",
            json!({"prompt": "a red fox"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "action-upstream-throttled", "{body}");
    assert_eq!(body["status"], 503, "{body}");
    assert_eq!(
        headers.get("retry-after").map(String::as_str),
        Some("5"),
        "the problem response carries the upstream Retry-After header: {headers:?}"
    );
    assert!(
        !body.to_string().contains("upstream-secret"),
        "the upstream body is never echoed in the problem: {body}"
    );
    assert_eq!(host.hits(), 1);
}

/// @verify=THROTTLE.P2.2 — an action-invoke 503 with no valid upstream hint has no header.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_action_invoke_problem_without_a_hint_has_no_retry_after_header() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let missing = Host::refusing(429, None, json!({"error": "cooldown"})).await;
    register(&pg, seeded.tenant, &missing.base).await;
    let (status, headers, body) = running
        .invoke_full(
            "media.jeveration_text_to_image",
            "dev:alice",
            json!({"prompt": "a red fox"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "action-upstream-throttled", "{body}");
    assert!(
        !headers.contains_key("retry-after"),
        "a missing header emits no Retry-After: {headers:?}"
    );
    assert_eq!(missing.hits(), 1);

    let invalid = Host::refusing(429, Some("not-a-number"), json!({"error": "cooldown"})).await;
    retarget(&pg, seeded.tenant, &invalid.base).await;
    let (status, headers, body) = running
        .invoke_full(
            "media.jeveration_text_to_image",
            "dev:alice",
            json!({"prompt": "a red fox"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "action-upstream-throttled", "{body}");
    assert!(
        !headers.contains_key("retry-after"),
        "an invalid header emits no Retry-After: {headers:?}"
    );
    assert_eq!(invalid.hits(), 1);
}

/// @verify=THROTTLE.P2.3 — non-throttle upstream errors keep their mapping, carry no hint, and
/// never echo the upstream body.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_throttled_upstream_errors_do_not_carry_retry_after() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let refused = Host::refusing(
        422,
        Some("5"),
        json!({"error": "bad input", "token": "upstream-secret"}),
    )
    .await;
    register(&pg, seeded.tenant, &refused.base).await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a 422 upstream refusal is a refusal to the caller");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "action-external-refused");
    assert_eq!(error.retry_after_secs, None);
    assert!(
        !error.detail.contains("upstream-secret"),
        "{}",
        error.detail
    );
    let (status, headers, body) = running
        .invoke_full(
            "media.jeveration_text_to_image",
            "dev:alice",
            json!({"prompt": "a red fox"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-external-refused", "{body}");
    assert!(!headers.contains_key("retry-after"), "{headers:?}");
    assert!(!body.to_string().contains("upstream-secret"), "{body}");
    assert_eq!(refused.hits(), 2);

    let failed = Host::refusing(
        503,
        Some("5"),
        json!({"error": "down", "token": "upstream-secret"}),
    )
    .await;
    retarget(&pg, seeded.tenant, &failed.base).await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a 503 upstream failure is an upstream failure");
    assert_eq!(error.status, 502, "{}", error.detail);
    assert_eq!(error.code, "action-upstream-failed");
    assert_eq!(error.retry_after_secs, None);
    assert!(
        !error.detail.contains("upstream-secret"),
        "{}",
        error.detail
    );
    let (status, headers, body) = running
        .invoke_full(
            "media.jeveration_text_to_image",
            "dev:alice",
            json!({"prompt": "a red fox"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 502, "{body}");
    assert_eq!(body["type"], "action-upstream-failed", "{body}");
    assert!(!headers.contains_key("retry-after"), "{headers:?}");
    assert!(!body.to_string().contains("upstream-secret"), "{body}");
    assert_eq!(failed.hits(), 2);
}

/// @verify=BYOPROBE.1 — a catalogued BYO toolkit probes the tenant-registered destination, and
/// a deployment environment URL never redirects it away from the tenant row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tools_probe_reads_the_tenant_jeveration_endpoint() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = Host::start().await;
    // A deployment env var points at a dead port: the probe must use the tenant row instead.
    support::set_env("CONVEYOR_EXTERNAL_JEVERATION_URL", "http://127.0.0.1:1");
    register(&pg, seeded.tenant, &host.base).await;

    let running = support::Running::start(&pg).await;
    let (status, published) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish: {published}");

    let (status, probe) = running
        .invoke(
            "tools.probe",
            "dev:alice",
            json!({"toolkit": "jeveration", "dry_run": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "probe: {probe}");
    let row = &probe["output"]["toolkits"][0];
    assert_eq!(row["key"], "jeveration", "{probe}");
    assert_eq!(row["service"], "jeveration", "{probe}");
    assert_eq!(row["toolkit_version"], 1, "{probe}");
    assert_eq!(row["probe"], "live", "{probe}");
    assert_eq!(row["http_status"], 200, "{probe}");
    assert!(row["latency_ms"].is_number(), "{probe}");
    assert_eq!(
        host.hits(),
        1,
        "the probe called the tenant registration's health path, not the env URL"
    );
}

/// @verify=BYOPROBE.2 — a catalogued BYO toolkit with no tenant row stays unconfigured; its
/// environment variable is never probed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tools_probe_does_not_fall_back_to_env_for_byo() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = Host::start().await;
    // The env destination answers, but jeveration is BYO-only: without a tenant row it must not
    // be reached by the probe.
    support::set_env("CONVEYOR_EXTERNAL_JEVERATION_URL", &host.base);

    let running = support::Running::start(&pg).await;
    let (status, published) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish: {published}");

    let (status, probe) = running
        .invoke(
            "tools.probe",
            "dev:alice",
            json!({"toolkit": "jeveration", "dry_run": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "probe: {probe}");
    let row = &probe["output"]["toolkits"][0];
    assert_eq!(row["key"], "jeveration", "{probe}");
    assert_eq!(row["probe"], "unconfigured", "{probe}");
    assert!(
        row["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("no tenant registration")),
        "the refusal names the missing tenant registration: {probe}"
    );
    assert_eq!(
        host.hits(),
        0,
        "the environment destination must not be probed for a BYO-only service"
    );
}

/// The agent surface carries the effect, so a caller can see what it costs.
#[test]
fn the_jeveration_action_is_spend() {
    let spec = registry()
        .get("media.jeveration_text_to_image")
        .expect("the action is registered");
    let entry = agent_surface::entry(spec);
    assert_eq!(entry.effect, "spend");
    assert_eq!(entry.kind, "external");
    assert!(entry.idempotent, "a replay returns the first render");
}

fn t14_live_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/evidence/t14/live")
}

fn t14_dated_dirs() -> Vec<std::path::PathBuf> {
    let mut dirs: Vec<std::path::PathBuf> = std::fs::read_dir(t14_live_dir())
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", t14_live_dir().display()))
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    dirs.reverse();
    dirs
}

fn t14_read_json(path: &std::path::Path) -> Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is not JSON: {error}", path.display()))
}

/// @verify=JEVPUB-1.1 — the dated T14 receipts content-verify the jeveration probe and call.
#[test]
fn jeveration_toolkit_live_probe_and_call_receipts_are_content_verified() {
    let day = t14_dated_dirs()
        .into_iter()
        .find(|day| {
            let probe_path = day.join("01-probe.json");
            if !probe_path.is_file() {
                return false;
            }
            let probe = t14_read_json(&probe_path);
            let live = probe
                .get("toolkits")
                .and_then(Value::as_array)
                .is_some_and(|rows| {
                    rows.iter().any(|row| {
                        row.get("key").and_then(Value::as_str) == Some("jeveration")
                            && row.get("probe").and_then(Value::as_str) == Some("live")
                            && row.get("http_status").and_then(Value::as_u64) == Some(200)
                            && row.get("service").and_then(Value::as_str) == Some("jeveration")
                            && row
                                .get("toolkit_version")
                                .and_then(Value::as_u64)
                                .is_some_and(|version| version >= 1)
                    })
                });
            live && day.join("14-call-jeveration.json").is_file()
                && day.join("14-call-jeveration-input.json").is_file()
        })
        .unwrap_or_else(|| {
            panic!(
                "no dated T14 jeveration live probe and call receipt pair under {}",
                t14_live_dir().display()
            )
        });

    let probe = t14_read_json(&day.join("01-probe.json"));
    let row = probe
        .get("toolkits")
        .and_then(Value::as_array)
        .and_then(|rows| {
            rows.iter()
                .find(|row| row.get("key").and_then(Value::as_str) == Some("jeveration"))
        })
        .expect("the dated probe names jeveration");
    assert_eq!(
        row.get("probe").and_then(Value::as_str),
        Some("live"),
        "the jeveration probe is not live: {row}"
    );
    assert_eq!(
        row.get("http_status").and_then(Value::as_u64),
        Some(200),
        "the jeveration probe did not answer 200: {row}"
    );
    assert_eq!(
        row.get("service").and_then(Value::as_str),
        Some("jeveration"),
        "the jeveration toolkit dispatches to its BYO service: {row}"
    );
    assert!(
        row.get("toolkit_version")
            .and_then(Value::as_u64)
            .is_some_and(|version| version >= 1),
        "the jeveration probe names no pinned version: {row}"
    );

    let call = t14_read_json(&day.join("14-call-jeveration.json"));
    assert!(
        call.get("request_id")
            .and_then(Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the live call carries no engine request id: {call}"
    );
    assert!(
        call.get("duration_ms").and_then(Value::as_f64).is_some(),
        "the live call carries no engine duration: {call}"
    );
    let output = call.get("output").expect("the live call carries an output");
    assert!(
        output
            .get("image_b64")
            .and_then(Value::as_str)
            .is_some_and(|image| !image.is_empty()),
        "the live call returned no rendered image: {output}"
    );
    assert_eq!(
        output.get("width").and_then(Value::as_u64),
        Some(512),
        "the rendered image width is not 512: {output}"
    );
    assert_eq!(
        output.get("height").and_then(Value::as_u64),
        Some(512),
        "the rendered image height is not 512: {output}"
    );
    assert!(
        output
            .get("seed")
            .and_then(Value::as_i64)
            .is_some_and(|seed| seed >= 0),
        "the rendered image carries no seed: {output}"
    );
    assert_eq!(
        output
            .pointer("/document/content_type")
            .and_then(Value::as_str),
        Some("image/png"),
        "the stored document is not the rendered PNG: {output}"
    );
    assert!(
        output
            .pointer("/document/id")
            .and_then(Value::as_str)
            .is_some_and(|id| !id.is_empty()),
        "the stored image document carries no id: {output}"
    );
    assert!(
        output
            .pointer("/document/size_bytes")
            .and_then(Value::as_u64)
            .is_some_and(|bytes| bytes > 0),
        "the stored image document carries no positive size: {output}"
    );

    let input = t14_read_json(&day.join("14-call-jeveration-input.json"));
    let payload = input
        .get("input")
        .expect("the recorded request carries its input payload");
    assert!(
        payload
            .get("prompt")
            .and_then(Value::as_str)
            .is_some_and(|prompt| !prompt.trim().is_empty()),
        "the recorded request carries no image prompt: {input}"
    );
    if let Some(seed) = payload.get("seed").and_then(Value::as_i64) {
        assert_eq!(
            output.get("seed").and_then(Value::as_i64),
            Some(seed),
            "the answer seed does not match the recorded request seed: {input}"
        );
    }

    let manifest = conveyor_actions::toolkits::manifest::manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key == "jeveration")
        .expect("the jeveration manifest is embedded");
    assert_eq!(
        manifest.status, "published",
        "the jeveration manifest is not published"
    );
    assert!(
        manifest
            .tools
            .iter()
            .any(|tool| tool.key == "text_to_image"
                && tool.action == "media.jeveration_text_to_image"),
        "the published toolkit no longer binds text_to_image: {manifest:?}"
    );
}

/// @verify=JEVPUB-1.2 — the seed and T14 catalogue record jeveration as published, and the
/// draft record no longer classifies it as a draft.
#[test]
fn jeveration_toolkit_publication_records_match_the_t14_catalogue() {
    let manifest = conveyor_actions::toolkits::manifest::manifests()
        .expect("the embedded toolkit manifests parse")
        .iter()
        .find(|manifest| manifest.key == "jeveration")
        .expect("the jeveration manifest is embedded");
    assert_eq!(
        manifest.status, "published",
        "seed/toolkits/jeveration.json is not published"
    );

    let catalogue: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/evidence/t14/toolkit-catalogue.json"
    )))
    .expect("the T14 catalogue is JSON");
    let entry = catalogue
        .get("entries")
        .and_then(Value::as_array)
        .and_then(|entries| {
            entries
                .iter()
                .find(|entry| entry.get("subject").and_then(Value::as_str) == Some("jeveration"))
        })
        .expect("the T14 catalogue records jeveration");
    assert_eq!(
        entry.get("status").and_then(Value::as_str),
        Some("published"),
        "the catalogue does not record jeveration as published: {entry}"
    );
    assert_eq!(
        entry.get("toolkit").and_then(Value::as_str),
        Some("jeveration"),
        "the catalogue entry names the wrong toolkit: {entry}"
    );

    let drafts: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/evidence/t14/estate-toolkit-drafts.json"
    )))
    .expect("the T14 draft record is JSON");
    assert!(
        !drafts
            .get("drafts")
            .and_then(Value::as_array)
            .expect("the draft record carries drafts")
            .iter()
            .any(|row| row.get("toolkit").and_then(Value::as_str) == Some("jeveration")),
        "the draft record still classifies the published jeveration toolkit as a draft"
    );
}
