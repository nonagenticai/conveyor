//! T13 toolkit catalogue, #2092 slice B — TOOL.12: publishing twice with one idempotency key
//! returns the same version and writes one publication row.
//!
//! `crates/api/tests/tool_publish_idempotency.rs::publishing_twice_returns_the_same_version` is
//! the scenario's `Verify:` target. The key is the input's `idempotency_key`; its record is
//! `toolkit_publication` (migrations/0165_toolkit_publication_invariants.sql).

// @verify=TOOL.12
#[path = "../../actions/tests/support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use serde_json::json;

#[tokio::test(flavor = "multi_thread")]
async fn publishing_twice_returns_the_same_version() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let key = "publish-once-2168";
    let input = json!({"idempotency_key": key});
    let (first_status, first) = running
        .invoke(
            "toolkits.publish",
            "dev:alice",
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(first_status, 200, "the first publish: {first}");
    let versions: Vec<(String, i64)> = first["output"]["toolkits"]
        .as_array()
        .expect("the published rows")
        .iter()
        .map(|row| {
            (
                row["key"].as_str().expect("a toolkit key").to_owned(),
                row["toolkit_version"].as_i64().expect("a version"),
            )
        })
        .collect();
    assert!(!versions.is_empty(), "the wave published: {first}");

    let (second_status, second) = running
        .invoke("toolkits.publish", "dev:alice", input, None, None, None)
        .await;
    assert_eq!(second_status, 200, "the keyed replay: {second}");
    assert_eq!(
        second["output"], first["output"],
        "the second publish returns the same versions"
    );

    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let publications: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM toolkit_publication
          WHERE tenant_id = $1 AND idempotency_key = $2",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .fetch_one(&mut *tx)
    .await
    .expect("count the publication rows");
    let toolkit_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM toolkit WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count the toolkit rows");
    tx.commit().await.expect("commit");
    assert_eq!(publications, 1, "one publication row exists for the key");
    assert_eq!(
        toolkit_rows as usize,
        versions.len(),
        "the replay wrote no second toolkit row"
    );
}
