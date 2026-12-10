//! T13 toolkit catalogue, #2092 slice B — TOOL.11: the BYO publication surface is satisfied.
//!
//! `crates/api/tests/tool_byo_publication.rs::a_byo_toolkit_publishes_or_is_waived` is the
//! scenario's `Verify:` target. v1-w4a-6's surface exists (`toolkits.import_openapi`); this test
//! proves its PUBLICATION half end to end: a tenant's own OpenAPI document becomes a draft, waits
//! at the human publication gate, and publishes as a tenant-catalogued toolkit. No waiver is
//! recorded because the surface publishes.

// @verify=TOOL.11
#[path = "../../actions/tests/support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use serde_json::json;

#[tokio::test(flavor = "multi_thread")]
async fn a_byo_toolkit_publishes_or_is_waived() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The tenant's own document — a BYO toolkit definition, not an estate manifest.
    let document = json!({
        "openapi": "3.0.3",
        "info": {"title": "Tenant ping", "version": "1.0.0"},
        "paths": {
            "/ping": {
                "get": {
                    "operationId": "ping",
                    "summary": "Ping the tenant's service",
                    "responses": {"200": {"description": "ok"}}
                }
            }
        }
    });
    let (status, imported) = running
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "byo_ping",
                "title": "BYO ping",
                "document": document,
                "base_url": "https://byo.example.test",
                "auth_adapter": "none"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the tenant import: {imported}");
    let draft_id = imported["output"]["draft_id"]
        .as_str()
        .expect("the draft id")
        .to_owned();

    // The publication waits for a person, then publishes under the approved gate.
    let (status, pending) = running
        .invoke(
            "tool_authoring.publish",
            "dev:alice",
            json!({"draft_id": draft_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the publication gate: {pending}");
    let approval_id = pending["output"]["approval_id"]
        .as_str()
        .expect("the publication gate id")
        .to_owned();
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the reviewer's decision: {decided}");
    let (status, published) = running
        .invoke(
            "tool_authoring.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "approval_id": approval_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the BYO publication: {published}");
    assert_eq!(published["output"]["outcome"], "published", "{published}");

    // The published row is the tenant's own toolkit, with its imported operation.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let (status, catalog): (String, String) = sqlx::query_as(
        "SELECT status, meta ->> 'catalog'
           FROM toolkit
          WHERE tenant_id = $1 AND key = 'byo_ping'
          ORDER BY toolkit_version DESC
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the published toolkit");
    let tools: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM tool t
           JOIN toolkit k ON k.id = t.toolkit_id AND k.tenant_id = t.tenant_id
          WHERE t.tenant_id = $1 AND k.key = 'byo_ping'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("count the imported operations");
    tx.commit().await.expect("commit");
    assert_eq!(
        (status.as_str(), catalog.as_str(), tools),
        ("published", "tenant", 1),
        "the BYO toolkit published with its operation"
    );
}
