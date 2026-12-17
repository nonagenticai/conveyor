//! S15 property (c/j) runtime case — an unreachable **required** pack after readiness is
//! `knowledge_degraded`, never an empty hit set.
//!
//! The upstream is an offline stub: it answers the required pack's leaf list (so readiness holds
//! before the read) and is then withdrawn, returning `503`. The knowledge read must surface the
//! action's `409 knowledge_degraded` rather than answering from an empty set.
//!
//! @verify=STRATA.3
//!
//! `cargo test -p conveyor-api --test knowledge_degraded`.

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unreachable_pack_after_start_reports_degraded() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the capability catalogue seed");
    let running = support::Running::start(&pg).await;

    // The tenant's own upstream token: `knowledge.query` refuses without it, before any call.
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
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

    // The stub answers the required pack's leaves until `withdrawn` is set; then the endpoint
    // is gone (503), which is the runtime case readiness cannot pre-empt.
    let withdrawn = Arc::new(AtomicBool::new(false));
    let app = axum::Router::new().route(
        "/api/platform/packs/{key}/{version}/stores",
        axum::routing::get({
            let withdrawn = withdrawn.clone();
            move || {
                let withdrawn = withdrawn.clone();
                async move {
                    if withdrawn.load(Ordering::SeqCst) {
                        (
                            axum::http::StatusCode::SERVICE_UNAVAILABLE,
                            axum::Json(json!({"error": "withdrawn"})),
                        )
                    } else {
                        (
                            axum::http::StatusCode::OK,
                            axum::Json(
                                json!({"stores": [{"id": uuid::Uuid::now_v7(), "kind": "leaf"}]}),
                            ),
                        )
                    }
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

    // One seeded capability, bound to `required` knowledge.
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
                "pack_key": "degraded",
                "pack_version": 1,
                "required": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // Readiness holds for the required pack before the endpoint is withdrawn. (The seeded
    // capability has no executor agent, so it is not globally `ready` for an unrelated reason;
    // the pack half of readiness is what this scenario exercises.)
    let (status, body) = running
        .invoke(
            "capabilities.get",
            TOKEN,
            json!({"capability_id": capability}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let get = output(&body);
    let blocking = get["blocking"].as_array().expect("blocking array");
    assert!(
        blocking
            .iter()
            .all(|row| !row["code"].as_str().unwrap_or("").contains("pack")),
        "the required pack resolved at readiness: {body}"
    );
    let knowledge = get["knowledge"].as_array().expect("knowledge array");
    assert_eq!(
        knowledge.len(),
        1,
        "the required binding is recorded: {body}"
    );
    assert_eq!(knowledge[0]["pack_key"], "degraded", "{body}");

    // The required pack endpoint disappears after readiness.
    withdrawn.store(true, Ordering::SeqCst);

    // The knowledge read is the degraded failure, not an empty hit set.
    let (status, body) = running
        .invoke(
            "knowledge.query",
            TOKEN,
            json!({"capability_id": capability, "query": "anything"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "knowledge_degraded", "{body}");
    assert!(
        body.get("output").is_none(),
        "the failure carries no empty context: {body}"
    );
}
