//! S15 property (c)/(j) — a required pack that becomes unreachable **after** readiness returns
//! the `knowledge_degraded` failure, never an empty answer.
//!
//! The conveyor owns the binding; strata owns retrieval. This test pins the runtime half against
//! a stub strata that answers while the pack is reachable and is then withdrawn: the required
//! binding must fail the read with `409 knowledge_degraded` instead of degrading to zero hits.
//! The live half (a real `strata_rag`) stays the ignored `strata_live` target.
//!
//! `cargo test -p conveyor-api --test knowledge_degraded`.

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

// @verify=STRATA.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unreachable_pack_after_start_reports_degraded() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the capability catalogue seed");
    let running = support::Running::start(&pg).await;

    // The tenant's own upstream token: `knowledge.query` refuses without it, before any call.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "strata_rag.token",
        b"stub-token",
        "tenant",
    )
    .await
    .expect("seed the tenant's strata token");
    tx.commit().await.expect("commit");

    // A stub strata: the pack's one leaf and a query answer. It is withdrawn once the first read
    // has proved the pack is reachable.
    let leaf = Uuid::now_v7();
    let app = axum::Router::new()
        .route(
            "/api/platform/packs/{key}/{version}/stores",
            axum::routing::get({
                let leaf = leaf.to_string();
                move || async move { axum::Json(json!({"stores": [{"id": leaf, "kind": "leaf"}]})) }
            }),
        )
        .route(
            "/api/query",
            axum::routing::post(|| async {
                axum::Json(json!({"results": [{
                    "chunk_id": "chunk-1",
                    "document_id": "doc-1",
                    "layer": "domain",
                    "pack": "design@1",
                    "text": "the answer",
                }]}))
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let _ = stopped.await;
            })
            .await;
    });
    support::set_env("CONVEYOR_STRATA_RAG_URL", &base);

    // One seeded capability, bound to the pack as REQUIRED.
    let (status, body) = running
        .invoke(
            "capabilities.list",
            TOKEN,
            json!({"limit": 50}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let capability = output(&body)["items"][0]["id"]
        .as_str()
        .expect("a seeded capability")
        .to_owned();
    let (status, body) = running
        .invoke(
            "capabilities.bind_knowledge",
            TOKEN,
            json!({
                "capability_id": capability,
                "pack_key": "design",
                "pack_version": 1,
                "required": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // Reachable: the read succeeds and carries the pack.
    let (status, body) = running
        .invoke(
            "knowledge.query",
            TOKEN,
            json!({"capability_id": capability, "query": "what is the answer"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["packs"], json!(["design@1"]), "{body}");

    // Withdraw the pack endpoint after readiness. The required binding must now fail the read.
    let _ = stop.send(());
    let _ = server.await;

    let (status, body) = running
        .invoke(
            "knowledge.query",
            TOKEN,
            json!({"capability_id": capability, "query": "what is the answer"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("knowledge_degraded"), "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("required knowledge") || detail.contains("design@1"),
        "the refusal does not name the required pack: {body}"
    );
}
