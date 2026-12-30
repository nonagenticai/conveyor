//! S15 (v1-s15-1) — the proof the gate named and no shipped test carried: **a capability bound
//! to a published pack returns a hit carrying `pack` and `layer`**.
//!
//! The conveyor owns the binding; strata owns retrieval. This test pins the conveyor's half
//! against a stub strata: the pack resolves to its leaf, the query names exactly that leaf and
//! the capability code as metadata, and the upstream hit is returned unchanged — so a hit that
//! carries `pack` and `layer` reaches the caller instead of being flattened. The live half (the
//! cluster's real strata_rag with a conveyor token) stays the ignored `strata_live` target.
//!
//! `cargo test -p conveyor-actions --test knowledge_binding`.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pack_bound_capability_returns_a_hit_carrying_pack_and_layer() {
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

    // A stub strata: the pack's one leaf, and a query answer whose hit carries pack+layer.
    let leaf = Uuid::now_v7();
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Value::Null));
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
                let seen = seen.clone();
                move |axum::Json(body): axum::Json<Value>| {
                    let seen = seen.clone();
                    async move {
                        *seen.lock().expect("stub lock") = body;
                        axum::Json(json!({"results": [{
                            "chunk_id": "chunk-1",
                            "document_id": "doc-1",
                            "layer": "domain",
                            "pack": "design@1",
                            "text": "the answer",
                        }]}))
                    }
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &base);

    // One seeded capability, bound to the pack.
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
    // The pack-hit source (v1-w1c-6): the query wrote exactly one retrieval row with its hits.
    let recorded: (i64, i64) = sqlx::query_as(
        "SELECT count(*)::bigint, coalesce(max(hits), 0)::bigint
           FROM knowledge_retrieval WHERE tenant_id = $1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the retrieval ledger");
    assert_eq!(recorded.0, 1, "one row per retrieval");
    assert!(recorded.1 >= 1, "the returned hit is counted");
    let out = output(&body);
    assert_eq!(out["packs"], json!(["design@1"]));
    let hit = &out["hits"][0];
    assert_eq!(hit["pack"], "design@1", "the hit keeps its pack");
    assert_eq!(hit["layer"], "domain", "the hit keeps its layer");

    // The upstream was asked for exactly the pack's leaf, filtered by the capability code.
    let request = seen.lock().expect("stub lock").clone();
    assert_eq!(request["leaf_ids"], json!([leaf]));
    assert_eq!(request["metadata"]["capability"], out["capability_code"]);
}

/// @verify=PBF-41.2 — AS-41 svc-41.2: a capability with no published pack binding is refused
/// and no query reaches the knowledge service (and no retrieval row is written).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unbound_capability_query_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let capability_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Unbound capability', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("cap.unbound.{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    tx.commit().await.expect("commit");

    // A reachable stub: if the unbound query reached the service, the hit count would move.
    let hits = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = hits.clone();
    let app = axum::Router::new()
        .route(
            "/api/platform/packs/{key}/{version}/stores",
            axum::routing::get(|| async {
                axum::Json(json!({"stores": [{"id": Uuid::now_v7(), "kind": "leaf"}]}))
            }),
        )
        .route(
            "/api/query",
            axum::routing::post({
                let seen = seen.clone();
                move || {
                    let seen = seen.clone();
                    async move {
                        seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        axum::Json(json!({"results": []}))
                    }
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &base);

    let (status, body) = running
        .invoke(
            "knowledge.query",
            TOKEN,
            json!({"capability_id": capability_id, "query": "what is the answer"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "an unbound capability is refused: {body}");
    assert_eq!(body["type"], "knowledge_not_ready", "{body}");
    assert_eq!(body["errors"][0]["code"], "knowledge_unbound", "{body}");
    assert_eq!(body["errors"][0]["field"], "capability_id", "{body}");

    let retrieval_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM knowledge_retrieval WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count knowledge_retrieval rows");
    assert_eq!(retrieval_rows, 0, "no retrieval row is written");
    assert_eq!(
        hits.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "no query reaches the knowledge service"
    );
}

/// RQ-07 (T8) — a bound pack whose credential does not resolve refuses `409 knowledge_not_ready`,
/// naming the credential, before the first call to the knowledge service.
///
/// The tenant's own destination row makes the missing credential deterministic: the deployment's
/// licence token is never sent to a tenant-chosen host, so no process environment is involved.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bound_query_without_a_credential_is_not_ready_before_any_call() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let capability_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Bound capability', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("cap.uncredentialed.{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    tx.commit().await.expect("commit");

    let hits = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = hits.clone();
    let app = axum::Router::new().fallback(move || {
        let seen = seen.clone();
        async move {
            seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            axum::Json(json!({"stores": []}))
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::register_service_endpoint(&pg, seeded.tenant, "strata_rag", &base, None).await;

    let (status, body) = running
        .invoke(
            "capabilities.bind_knowledge",
            TOKEN,
            json!({"capability_id": capability_id, "pack_key": "design", "pack_version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    hits.store(0, std::sync::atomic::Ordering::SeqCst);

    let (status, body) = running
        .invoke(
            "knowledge.query",
            TOKEN,
            json!({"capability_id": capability_id, "query": "what is the answer"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "knowledge_not_ready", "{body}");
    assert_eq!(
        body["errors"][0]["code"], "knowledge_not_configured",
        "{body}"
    );
    assert_eq!(body["errors"][0]["field"], "strata_rag.token", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("strata_rag.token")),
        "the refusal names the missing credential: {body}"
    );
    assert_eq!(
        hits.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "nothing reached the knowledge service"
    );
}
