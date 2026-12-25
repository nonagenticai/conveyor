//! #3563 — a draft operation keeps a timeout up to the 1,500 s tool cap (#3563).
//!
//! Kept in its own test file: `crates/actions/tests/tool_authoring.rs` is content-bound by the
//! T15 gate receipt, and this lane's timeout alignment must not stale that receipt.

use crate::support;

use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// A draft operation keeps a declared timeout up to the 1,500 s tool cap instead of being
/// clamped to 300 s (#3563).
///
/// @verify=timeout-authored-tool-clamp
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_draft_operation_keeps_a_timeout_up_to_the_tool_cap() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    // A loopback destination the draft names; no request is ever sent to it.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the destination stub");
    let base = format!("http://{}", listener.local_addr().expect("stub address"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, axum::Router::new()).await;
    });
    let (status, body) = running
        .invoke(
            "tool_authoring.draft",
            "dev:alice",
            json!({
                "key": "caps",
                "title": "Caps",
                "source": {
                    "kind": "openapi",
                    "key": "caps",
                    "base_url": base
                },
                "operations": [{
                    "key": "slow_op",
                    "method": "POST",
                    "path": "/slow",
                    "input_schema": {
                        "type": "object",
                        "properties": {},
                        "additionalProperties": false
                    },
                    "timeout_secs": 1500
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    let drafted = body.get("output").cloned().unwrap_or_else(|| body.clone());
    assert_eq!(status, 201, "draft: {body}");
    let draft_id = drafted["draft_id"].as_str().expect("draft id");
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let meta: Value = sqlx::query_scalar(
        "SELECT meta FROM governed_asset
          WHERE tenant_id = $1 AND kind = 'tool_draft' AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(draft_id).expect("draft id"))
    .fetch_one(&mut *tx)
    .await
    .expect("read the draft meta");
    tx.commit().await.expect("commit");
    assert_eq!(
        meta["operations"][0]["timeout_secs"], 1500,
        "the draft keeps 1500 s instead of clamping to 300: {meta}"
    );
    assert_eq!(meta["operations"][0]["key"], "slow_op", "{meta}");
}
