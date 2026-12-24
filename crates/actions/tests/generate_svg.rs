//! #1746 — `media.generate_svg` over the estate's unlimited-svg host.
//!
//! Two properties, one per criterion that needs a live engine path: a render uploads the
//! document's bytes as one multipart part and stores the returned SVG as a second document; and an
//! unconfigured endpoint refuses before anything leaves the process.
//!
//! The stub answers the host's own shape (`{"svg", "bytes", "seconds"}`), because the action is a
//! passthrough: the host's response is what the caller and the artefact both see.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::body::Bytes;
use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use uuid::Uuid;

/// A real 1×1 PNG: the document route checks the bytes against the declared content type.
const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

/// The SVG the stub returns: a complete, parseable document.
const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><rect width="1" height="1"/></svg>"#;

/// The SVG host's stub: answers one render, keeps the multipart body it was sent.
async fn stub_svg_host() -> (String, Arc<AtomicUsize>, Arc<std::sync::Mutex<Vec<u8>>>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let body = Arc::new(std::sync::Mutex::new(Vec::new()));
    let counter = hits.clone();
    let seen = body.clone();
    let app = axum::Router::new().route(
        "/api/svg",
        axum::routing::post(move |bytes: Bytes| {
            let counter = counter.clone();
            let seen = seen.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                *seen.lock().expect("the body lock") = bytes.to_vec();
                axum::Json(json!({
                    "svg": SVG,
                    "bytes": SVG.len(),
                    "seconds": 0.1,
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the SVG stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits, body)
}

fn request(action: &str, user_id: Uuid, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-svg".to_owned()),
        trace_id: Some("trace-svg".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::AgentRun,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: Some("agent@1".to_owned()),
            prompt_version: Some("1".to_owned()),
            prompt_sha256: None,
            correlation_id: Some("corr-svg".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
    }
}

/// @verify=svg-action-registered
/// P1.1 — the action is in the registry with the handler the host serves.
#[test]
fn the_action_is_declared() {
    let spec = registry()
        .iter()
        .find(|spec| spec.name == "media.generate_svg")
        .expect("media.generate_svg is registered");
    assert_eq!(spec.timeout_ms, 1_200_000);
    assert!(spec.captures_usage);
}

/// @verify=svg-action-renders
/// @verify=M5A-SV-2.1 — a render stores the SVG as a tenant document and one ledger row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_svg_render_stores_a_document() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "a diagram",
                "content_type": "image/png",
                "content_base64": PNG_1X1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document = created["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned();

    let (base, hits, uploaded) = stub_svg_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "unlimited_svg", &base, None).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_svg",
            seeded.user_id,
            json!({"document": document}),
        ),
    )
    .await
    .expect("the render");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(hits.load(Ordering::SeqCst), 1, "exactly one render");

    let body = uploaded.lock().expect("the body lock").clone();
    let disposition = b"name=\"file\"";
    assert!(
        body.windows(disposition.len())
            .any(|window| window == disposition),
        "the image is uploaded as the part the host reads"
    );
    assert!(
        body.windows(8).any(|window| window == b"\x89PNG\r\n\x1a\n"),
        "the uploaded part carries the document's bytes"
    );

    let rows: Vec<(String, Value)> =
        sqlx::query_as("SELECT title, meta FROM document WHERE title = 'Vector drawing'")
            .fetch_all(&pg.super_pool)
            .await
            .expect("the SVG row");
    assert_eq!(rows.len(), 1, "one render, one SVG document");
    assert_eq!(rows[0].1["content_type"], "image/svg+xml");

    let call: (String, Option<String>, Option<f64>) =
        sqlx::query_as("SELECT model, usage_unit, usage_units::float8 FROM inference_call")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the ledger");
    assert_eq!(
        call.0, "unlimited_svg",
        "the surface is the pricing identity"
    );
    assert_eq!(call.1.as_deref(), Some("image"), "one converted image");
    assert_eq!(call.2, Some(1.0), "one render is one unit");
}

/// @verify=svg-action-unconfigured
/// @verify=M5A-SV-2.2 — an unconfigured host is a typed refusal, before any call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_render_without_an_endpoint_refuses() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "a diagram",
                "content_type": "image/png",
                "content_base64": PNG_1X1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document = created["output"]["id"].as_str().expect("id").to_owned();

    let (base, hits, _) = stub_svg_host().await;
    // A reachable stub, but the tenant has no registration: the engine must refuse rather than
    // guess the host the stub is running on.
    let _ = base;
    support::unset_env("CONVEYOR_EXTERNAL_UNLIMITED_SVG_URL");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_svg",
            seeded.user_id,
            json!({"document": document}),
        ),
    )
    .await
    .expect_err("an unconfigured host is refused");

    assert_eq!(hits.load(Ordering::SeqCst), 0, "nothing left the process");
    assert!(
        format!("{error}").contains("unconfigured"),
        "the refusal is typed: {error}"
    );
}

/// @verify=svg-toolkit-declared
/// P2 — the toolkit is embedded and declares the published state; its live probe and one recorded
/// render are the receipts the T14 gate reads (`t14_live_receipts.rs`).
#[test]
fn the_toolkit_ships_published() {
    let manifests =
        conveyor_actions::toolkits::manifests().expect("the embedded toolkit manifests parse");
    let manifest = manifests
        .iter()
        .find(|manifest| manifest.key == "unlimited_svg")
        .expect("the unlimited_svg toolkit is embedded");
    assert_eq!(
        manifest.status, "published",
        "published only with its live probe and one recorded render"
    );
    assert_eq!(manifest.service, "unlimited_svg");
}
