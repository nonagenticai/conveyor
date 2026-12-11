//! T13 toolkit catalogue, #2092 slice B — TOOL.8: a published toolkit row is immutable.
//!
//! `crates/api/tests/toolkit_publication.rs::a_published_toolkit_row_is_immutable` is the
//! scenario's `Verify:` target. The trigger is `toolkit_published_is_immutable`
//! (migrations/0166_toolkit_publication_invariants.sql): a content write on a published row is
//! refused with the toolkit named; the status transition stays the one allowed write.

// @verify=TOOL.8
#[path = "../../actions/tests/support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;

#[tokio::test]
async fn a_published_toolkit_row_is_immutable() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    sqlx::query(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'immutable', 1, 'Immutable', 'immutable', 'none', 'tenant', 'published')",
    )
    .bind(seeded.tenant_id)
    .execute(&mut *tx)
    .await
    .expect("insert the published toolkit");
    tx.commit().await.expect("commit the fixture");

    // A content write is refused by the database, and the message names the toolkit.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let attempted = sqlx::query(
        "UPDATE toolkit SET title = 'rewritten'
          WHERE tenant_id = $1 AND key = 'immutable'",
    )
    .bind(seeded.tenant_id)
    .execute(&mut *tx)
    .await;
    let refusal = attempted.expect_err("a published toolkit's title must be immutable");
    let message = refusal.to_string();
    assert!(
        message.contains("immutable") && message.contains("published"),
        "the toolkit 'immutable' is refused with its rule named: {message}"
    );
    let _ = tx.rollback().await;

    // The status transition is the one allowed write (tools.retire / toolkits.publish).
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    sqlx::query(
        "UPDATE toolkit SET status = 'retired', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND key = 'immutable'",
    )
    .bind(seeded.tenant_id)
    .execute(&mut *tx)
    .await
    .expect("published -> retired is the allowed transition");
    tx.commit().await.expect("commit the transition");
}
