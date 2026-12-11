//! T13 toolkit catalogue — publication is immutable at the database (SPEC_V2 §11.8; issue
//! #2092 P2.2, TOOL.8).
//!
//! `crates/store/src/tool.rs` states the invariant: a published toolkit version is an immutable
//! row set; a changed manifest inserts the next `toolkit_version`, and the only in-place
//! transition is `status` (draft → published → retired). Migration
//! `0171_toolkit_publication_immutable.sql` makes the database refuse a rewrite of a published
//! row's defining columns.

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use uuid::Uuid;

/// @verify=TOOL.8
#[tokio::test]
async fn a_published_toolkit_row_is_immutable() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A published toolkit version, written the way the publish path writes its first row.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("a scoped write");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status)
         VALUES ($1, 'coding', 1, 'Coding', 'coding', 'nonagentic', 'published')
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the published toolkit");
    tx.commit().await.expect("commit the published toolkit");

    // A rewrite of what was published — here the destination — is refused by the trigger, and
    // the refusal names the toolkit.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("a scoped write");
    let refused = sqlx::query("UPDATE toolkit SET service = 'elsewhere' WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await;
    let error = refused.expect_err("a published toolkit row is immutable");
    let message = error.to_string();
    assert!(
        message.contains("coding"),
        "the refusal names the toolkit: {message}"
    );
    assert!(
        message.contains("published"),
        "the refusal states the rule: {message}"
    );
    tx.rollback().await.expect("roll back the refused write");

    // The lifecycle transition the store does perform — published → retired — is still allowed,
    // so the trigger refuses edits, not status changes.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("a scoped write");
    sqlx::query("UPDATE toolkit SET status = 'retired' WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .expect("a status transition is not a rewrite");
    tx.commit().await.expect("commit the retirement");

    // And a draft row is freely editable: the invariant starts at publication.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("a scoped write");
    sqlx::query(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status)
         VALUES ($1, 'drafting', 1, 'Drafting', 'drafting', 'nonagentic', 'draft')",
    )
    .bind(seeded.tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("insert a draft toolkit");
    sqlx::query(
        "UPDATE toolkit SET service = 'elsewhere' WHERE tenant_id = $1 AND key = 'drafting'",
    )
    .bind(seeded.tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("a draft row is editable");
    tx.commit().await.expect("commit the draft rewrite");
}
