//! S15 property (c) — the runtime degraded case: a required pack that becomes unreachable
//! **after** the tenant is running fails the knowledge read `409 knowledge_degraded`, never an
//! empty context.
//!
//! `capability_readiness.rs` covers the refusal **before** a run starts. This target covers the
//! other moment: the process started with a reachable pack endpoint, answered a live read, and
//! then the endpoint was withdrawn. The same process must refuse the next read rather than
//! return `hits: []` as if the knowledge were merely empty.
//!
//! `cargo test -p conveyor-api --test knowledge_degraded`.

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=STRATA.3
async fn unreachable_pack_after_start_reports_degraded() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // A capability with one REQUIRED pack binding. The capability has no agents: this target is
    // the knowledge read itself, not a run.
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Degraded', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("degraded-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the capability");
    let pack_key = format!("degraded-pack-{}", Uuid::now_v7().simple());
    sqlx::query(
        "INSERT INTO capability_knowledge
             (tenant_id, capability_id, pack_key, pack_version, required)
         VALUES ($1, $2, $3, 1, true)",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(&pack_key)
    .execute(&pg.super_pool)
    .await
    .expect("bind the required pack");

    // The tenant's own upstream token: `knowledge.query` refuses without it, before any call.
    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    // A reachable strata: the pack resolves to one leaf and the query answers one hit. This is
    // readiness — the read is proved live before the endpoint is withdrawn.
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
            axum::routing::post({
                let pack = format!("{pack_key}@1");
                move || async move {
                    axum::Json(json!({"results": [{
                        "chunk_id": "chunk-1",
                        "text": "a live hit from the required pack",
                        "pack": pack,
                        "layer": "platform",
                        "source": "conveyor",
                    }]}))
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the strata stub");
    let base = format!("http://{}", listener.local_addr().expect("stub address"));
    let stub = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_STRATA_RAG_URL", &base);

    let query = json!({
        "capability_id": capability,
        "query": "what is a work package",
        "top_k": 3,
    });
    let (status, body) = running
        .invoke("knowledge.query", TOKEN, query.clone(), None, None, None)
        .await;
    assert_eq!(status, 200, "the live read before the withdrawal: {body}");
    assert_eq!(
        output(&body)["hits"].as_array().map(Vec::len),
        Some(1),
        "{body}"
    );

    // The required pack's endpoint is withdrawn after start. No restart, no new server: the
    // same process now cannot reach the pack.
    support::set_env("CONVEYOR_STRATA_RAG_URL", "http://127.0.0.1:1");

    let (status, body) = running
        .invoke("knowledge.query", TOKEN, query, None, None, None)
        .await;
    assert_eq!(
        status, 409,
        "an unreachable required pack is refused: {body}"
    );
    assert_eq!(
        body["type"], "knowledge_degraded",
        "the refusal is the degraded failure, not a generic one: {body}"
    );
    assert!(
        body.get("output").is_none(),
        "a degraded read answers no context at all; an empty one would hide the failure: {body}"
    );
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&pack_key),
        "the refusal names the unreachable pack: {body}"
    );

    stub.abort();
    running.shutdown().await;
}
