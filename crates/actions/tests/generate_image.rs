//! #174 — `media.generate_image` over the estate's MOSS-Image host.
//!
//! Three properties, one per acceptance criterion on the issue: a render stores one tenant document
//! and one ledger row; a size the host cannot serve is refused before anything leaves the process;
//! and the action declares that it spends the tenant's money. The BYO properties: the destination
//! is the tenant's `image_gen` row only, the sealed `image_gen.token` is the required bearer, the
//! registered `{model,size}` settings reach the request, and a licence refusal names app `conveyor`.
//!
//! The stub answers the engine's own `/v1/images/generations` shape (`data[0].b64_json`), because the
//! action is a passthrough — the translation it must not do is the legacy `/api/image/generate` one,
//! which belongs to w2v's provider.

#[path = "support/mod.rs"]
mod support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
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

/// What one image-host request carried.
#[derive(Clone, Debug)]
struct ImageCall {
    authorization: Option<String>,
    tenant_header: Option<String>,
    body: Value,
}

/// One local image-host stub: counts calls, records the headers and body, and can refuse with a
/// fixed status/body for the licence-refusal test.
struct ImageHost {
    base: String,
    hits: Arc<AtomicUsize>,
    calls: Arc<Mutex<Vec<ImageCall>>>,
    task: tokio::task::JoinHandle<()>,
}

struct HostState {
    hits: Arc<AtomicUsize>,
    calls: Arc<Mutex<Vec<ImageCall>>>,
    refusal: Option<(StatusCode, Value)>,
}

impl ImageHost {
    async fn start() -> ImageHost {
        Self::start_with_refusal(None).await
    }

    async fn refusing(status: u16, body: Value) -> ImageHost {
        Self::start_with_refusal(Some((
            StatusCode::from_u16(status).expect("a status"),
            body,
        )))
        .await
    }

    async fn start_with_refusal(refusal: Option<(StatusCode, Value)>) -> ImageHost {
        let hits = Arc::new(AtomicUsize::new(0));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let state = Arc::new(HostState {
            hits: hits.clone(),
            calls: calls.clone(),
            refusal,
        });
        let app = axum::Router::new()
            .route("/v1/images/generations", axum::routing::post(image_host))
            .route("/health", axum::routing::get(|| async { "ok" }))
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the image stub");
        let base = format!("http://{}", listener.local_addr().expect("addr"));
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        ImageHost {
            base,
            hits,
            calls,
            task,
        }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn calls(&self) -> Vec<ImageCall> {
        self.calls
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

impl Drop for ImageHost {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn image_host(
    State(state): State<Arc<HostState>>,
    headers: HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> axum::response::Response {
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
        .push(ImageCall {
            authorization: header("authorization"),
            tenant_header: header("x-tenant-id"),
            body: body.clone(),
        });
    if let Some((status, refusal)) = &state.refusal {
        return (*status, axum::Json(refusal.clone())).into_response();
    }
    let size = body
        .get("size")
        .and_then(Value::as_str)
        .unwrap_or("512x512");
    axum::Json(json!({
        "created": 1_700_000_000,
        "data": [{
            "b64_json": PNG_1X1,
            "mime_type": "image/png",
            "width": 1024,
            "height": 1024,
            "seed": 4242,
            "revised_prompt": "a red fox",
            "size": size,
        }],
        "output_format": "png",
        "size": size,
    }))
    .into_response()
}

fn request(user_id: Uuid, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: "media.generate_image".to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-image".to_owned()),
        trace_id: Some("trace-image".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        // The ledger row is written for an ATTRIBUTABLE call: the agent run that asked for the
        // image is the caller S16 records, exactly as it does for `completions.create`.
        usage: Some(UsageContext {
            caller_kind: CallerKind::AgentRun,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: Some("agent@1".to_owned()),
            prompt_version: Some("1".to_owned()),
            prompt_sha256: None,
            correlation_id: Some("corr-image".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
    }
}

const IMAGE_TOKEN: &str = "image-token-5f1c9a7e";

/// @verify=IMGBYO.P1.1 — the tenant row, sealed token and registered settings drive the call.
/// @verify=M5A-SV-1.1 — one render stores one tenant document and reports a spend effect.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn generate_image_writes_one_object() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = ImageHost::start().await;
    // A configured deployment env var must be ignored when the tenant row exists.
    support::set_env("CONVEYOR_EXTERNAL_IMAGE_GEN_URL", "http://127.0.0.1:1");
    support::register_service_endpoint(
        &pg,
        seeded.tenant,
        "image_gen",
        &host.base,
        Some(json!({"model": "moss-image", "size": "768x768"})),
    )
    .await;
    support::seal_tenant_secret(&pg, seeded.tenant, "image_gen.token", IMAGE_TOKEN).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox in snow"})),
    )
    .await
    .expect("the render");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(host.hits(), 1, "exactly one render");
    let calls = host.calls();
    assert_eq!(
        calls[0].authorization,
        Some(format!("Bearer {IMAGE_TOKEN}")),
        "the request carries the tenant's sealed image_gen.token"
    );
    assert_eq!(
        calls[0].tenant_header,
        Some(format!("Bearer {IMAGE_TOKEN}")),
        "the licence gate reads X-Tenant-Id: Bearer <token>"
    );
    assert_eq!(calls[0].body["prompt"], json!("a red fox in snow"));
    assert_eq!(
        calls[0].body["model"],
        json!("moss-image"),
        "the registered model is forwarded"
    );
    assert_eq!(
        calls[0].body["size"],
        json!("768x768"),
        "the registered size is the default canvas"
    );

    // A caller-supplied size still wins over the registered default, while the model is forwarded.
    let explicit = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            json!({"prompt": "a fox", "size": "1024x1024", "seed": 4242, "steps": 12}),
        ),
    )
    .await
    .expect("the render");
    assert_eq!(explicit.status, 200, "{}", explicit.body);
    let calls = host.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].body["size"], json!("1024x1024"));
    assert_eq!(calls[1].body["model"], json!("moss-image"));
    assert_eq!(
        explicit.body["output"]["data"][0]["seed"], 4242,
        "the engine's document is passed through unchanged"
    );
    assert_eq!(
        calls[0].authorization,
        Some(format!("Bearer {IMAGE_TOKEN}"))
    );

    // One render produces one object, one document row and one `inference_call`; check the second
    // render's stored document is still a real PNG and the ledger has one row per call.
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
    assert_eq!(rows.len(), 2, "two renders, two documents");
    for row in &rows {
        assert_eq!(row.kind, "document");
        assert_eq!(row.title, "Generated image");
        assert_eq!(row.status, "active");
        assert_eq!(row.meta["content_type"], "image/png");
    }
    let row = rows
        .iter()
        .find(|row| {
            outcome.body["output"]["document"]["id"].as_str() == Some(row.id.to_string().as_str())
        })
        .expect("the first render's document");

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
        "the caller is given the document, not the base64"
    );

    let calls: Vec<(String, Option<String>, Option<f64>)> =
        sqlx::query_as("SELECT model, usage_unit, usage_units::float8 FROM inference_call")
            .fetch_all(&pg.super_pool)
            .await
            .expect("the ledger");
    assert_eq!(calls.len(), 2, "one ledger row per render");
    for call in &calls {
        assert_eq!(call.0, "image_gen", "the surface is the pricing identity");
        assert_eq!(call.1.as_deref(), Some("image"));
        assert_eq!(call.2, Some(1.0), "one render, one image");
    }
}

/// @verify=IMGBYO.P1.2 — a missing tenant row or missing token is refused even when env is set.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_tenant_row_or_token_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = ImageHost::start().await;
    // The env leg is configured to a live host: it must not rescue either refusal.
    support::set_env("CONVEYOR_EXTERNAL_IMAGE_GEN_URL", &host.base);

    let missing_row = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("no tenant row must refuse");
    assert_eq!(missing_row.status, 503, "{}", missing_row.detail);
    assert_eq!(missing_row.code, "action-service-unconfigured");
    assert!(
        missing_row.detail.contains("image_gen"),
        "the refusal names the service: {}",
        missing_row.detail
    );
    assert_eq!(host.hits(), 0, "the env host was never called");

    support::register_service_endpoint(&pg, seeded.tenant, "image_gen", &host.base, None).await;
    let missing_token = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a missing token must refuse");
    assert_eq!(missing_token.status, 503, "{}", missing_token.detail);
    assert_eq!(missing_token.code, "action-service-unconfigured");
    assert!(
        missing_token.detail.contains("image_gen.token"),
        "the refusal names the required secret: {}",
        missing_token.detail
    );
    assert!(
        missing_token
            .detail
            .contains("needs licence app `conveyor`"),
        "the refusal names the required licence app: {}",
        missing_token.detail
    );
    assert_eq!(host.hits(), 0, "nothing was sent without a token");
}

/// @verify=IMGBYO.P1.3 — the image host's licence refusal is typed under app `conveyor`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_image_service_licence_refusal_is_typed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = ImageHost::refusing(
        401,
        json!({"error": {"code": "token_not_found", "message": "license token not found"}}),
    )
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "image_gen", &host.base, None).await;
    support::seal_tenant_secret(&pg, seeded.tenant, "image_gen.token", IMAGE_TOKEN).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, json!({"prompt": "a red fox"})),
    )
    .await
    .expect_err("a licence refusal must not be an ok call");
    assert_eq!(host.hits(), 1, "the destination answered");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-licence-refused");
    assert!(
        error.detail.contains("image_gen.token"),
        "the refusal names the secret: {}",
        error.detail
    );
    assert!(
        error.detail.contains("needs licence app `conveyor`"),
        "the refusal names the required app: {}",
        error.detail
    );
    assert!(
        error.detail.contains("token_not_found"),
        "the destination marker is preserved: {}",
        error.detail
    );
}

/// P1.1 — an unknown field is refused by the schema, not silently dropped.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_field_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = ImageHost::start().await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            json!({"prompt": "a red fox", "cfg_scale": 3.0}),
        ),
    )
    .await
    .expect_err("an unknown field must be refused");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(host.hits(), 0, "refused before the call");
}

/// @verify=M5A-SV-1.2 — a size the host cannot serve is refused before any render is spent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_invalid_size_is_refused_before_the_call() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let host = ImageHost::start().await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            json!({"prompt": "a red fox", "size": "2048x2048"}),
        ),
    )
    .await
    .expect_err("2048x2048 is not served on this host");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(host.hits(), 0, "a refused size must not cost a render");

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the documents");
    assert_eq!(rows, 0, "nothing was stored");
}

/// P1.3 — the agent surface carries the effect, so a caller can see what it costs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_image_action_is_spend() {
    let _pg = support::Pg::fresh().await;
    let spec = registry()
        .get("media.generate_image")
        .expect("the action is registered");
    let entry = agent_surface::entry(spec);
    assert_eq!(entry.effect, "spend");
    assert_eq!(entry.kind, "external");
    assert!(entry.idempotent, "a replay returns the first render");
}
