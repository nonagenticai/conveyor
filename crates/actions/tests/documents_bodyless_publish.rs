//! The publication content gate.
//!
//! A published output must be something a public reader can serve: a text body (the pack renders
//! it) or object-stored bytes with the hash the byte route verifies. Before this gate widened, a
//! byte-backed row could never publish and an empty row could enter the public window through
//! `documents.update`. These tests pin both halves: the object-backed transition succeeds, and a
//! row with neither body nor bytes is refused through every path that can set the bit.

#[path = "support/mod.rs"]
mod support;

use serde_json::json;
use uuid::Uuid;

/// The action's result, wrapped or not (`HandlerOutput::created` wraps in `output`).
fn output(body: &serde_json::Value) -> &serde_json::Value {
    body.get("output").unwrap_or(body)
}

/// A row that carries bytes: an object key and its hash, no text body.
async fn insert_object_backed(pg: &support::Pg, tenant: Uuid, title: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, kind, title, object_key, content_hash, meta)
         VALUES ($1, 'document', $2, $3, $4, $5)
         RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(format!("tenants/{}/{}/object", tenant, Uuid::now_v7()))
    .bind("a".repeat(64))
    .bind(json!({"content_type": "image/svg+xml", "size_bytes": 42}))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert an object-backed document")
}

/// A row with no body, no object and no hash: publishing it would leave it invisible.
async fn insert_empty(pg: &support::Pg, tenant: Uuid, title: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, kind, title) VALUES ($1, 'document', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a document with no content")
}

#[tokio::test(flavor = "multi_thread")]
async fn an_object_backed_document_publishes() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let id = insert_object_backed(&pg, seeded.tenant_id, "A render stored as bytes").await;
    // #2083: entering the public window is a decision; the byte row's gate names the document.
    support::publish_gate(&pg, seeded.tenant, &id.to_string()).await;

    let (status, out) = running
        .invoke(
            "documents.publish",
            "dev:alice",
            json!({"id": id.to_string(), "publish": true}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{out}");
    let published = output(&out);
    assert!(
        published
            .get("published_at")
            .is_some_and(|at| !at.is_null()),
        "the response carries the publication: {out}"
    );

    let published_at_is_set: bool =
        sqlx::query_scalar("SELECT published_at IS NOT NULL FROM document WHERE id = $1")
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the row's publication bit");
    assert!(published_at_is_set, "an object-backed row is public");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_document_with_no_content_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let id = insert_empty(&pg, seeded.tenant_id, "A ruling with nothing in it").await;

    let (status, refused) = running
        .invoke(
            "documents.publish",
            "dev:alice",
            json!({"id": id.to_string(), "publish": true}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert!(
        refused.to_string().contains("text_body_missing"),
        "the refusal names the missing content: {refused}"
    );

    let published_at_is_null: bool =
        sqlx::query_scalar("SELECT published_at IS NULL FROM document WHERE id = $1")
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the row's publication bit");
    assert!(
        published_at_is_null,
        "a refused publish never makes the row public"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_update_path_cannot_publish_an_empty_row() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let id = insert_empty(&pg, seeded.tenant_id, "An empty ruling, updated public").await;

    let (status, refused) = running
        .invoke(
            "documents.update",
            "dev:alice",
            json!({"id": id.to_string(), "publishable": true}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert!(
        refused.to_string().contains("text_body_missing"),
        "the update path shares the publish gate: {refused}"
    );

    let published_at_is_null: bool =
        sqlx::query_scalar("SELECT published_at IS NULL FROM document WHERE id = $1")
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the row's publication bit");
    assert!(published_at_is_null, "the update never made the row public");
}
