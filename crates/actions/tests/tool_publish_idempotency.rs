//! T13 — publishing the toolkit catalogue twice with one idempotency key returns the same
//! versions and writes one publication row per toolkit key.
//!
//! @verify=TOOL.12
//! Scenario: publishing twice returns the same version

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};

/// The invocation envelope's `output`, whichever shape the engine answered.
fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test]
async fn publishing_twice_returns_the_same_version() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let key = "toolkit-publish-idempotency";

    let (status, first) = running
        .invoke(
            "toolkits.publish",
            "dev:alice",
            json!({}),
            None,
            Some(key),
            None,
        )
        .await;
    assert_eq!(status, 200, "the first publish: {first}");

    let (status, second) = running
        .invoke(
            "toolkits.publish",
            "dev:alice",
            json!({}),
            None,
            Some(key),
            None,
        )
        .await;
    assert_eq!(status, 200, "the second publish: {second}");

    let first_rows = output(&first)["toolkits"]
        .as_array()
        .expect("the first wave's toolkits");
    let second_rows = output(&second)["toolkits"]
        .as_array()
        .expect("the second wave's toolkits");
    assert_eq!(first_rows.len(), second_rows.len());
    for (before, after) in first_rows.iter().zip(second_rows.iter()) {
        assert_eq!(before["key"], after["key"]);
        assert_eq!(
            before["toolkit_version"], after["toolkit_version"],
            "the second publish returns the same version for {}",
            before["key"]
        );
    }

    // One publication row per toolkit key: a publish is content-addressed, so the second call is
    // `unchanged` (or the idempotency replay), never a new version row.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped read");
    let (rows,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM toolkit WHERE tenant_id = $1 AND key = $2")
            .bind(seeded.tenant_id)
            .bind(first_rows[0]["key"].as_str().expect("a toolkit key"))
            .fetch_one(&mut *tx)
            .await
            .expect("count the publication rows");
    tx.commit().await.expect("commit the read");
    assert_eq!(rows, 1, "one publication row per toolkit key");
}
