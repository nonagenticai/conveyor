//! #2377 P4 — an explicit deny wins, and silence above `write` is not a grant.
//!
//! `cargo test -p conveyor-actions --test authority_deny`.
//!
//! @verify=P4-AUT-DENY.1 `explicit_deny_wins`: a tenant allow for `delivery`/`blog.publish`
//! overwritten by a deny resolves `false`, and the stored row is the deny.
//! @verify=P4-AUT-DENY.2 `no_implicit_allow_above_write`: with no stored row, an action above
//! `write` is refused while an action at or below `write` is allowed — the
//! `unwrap_or(!above_write)` rule.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;

/// A stored deny beats an earlier allow: `resolve_row` returns the row, allow or deny.
/// @verify=autonomy-explicit-deny-wins
#[tokio::test]
async fn explicit_deny_wins() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("the scoped transaction");
    conveyor_store::job_authority::set(
        &mut tx,
        seeded.tenant,
        "delivery",
        "blog.publish",
        true,
        "dev:alice",
    )
    .await
    .expect("grant the cell as user A");
    conveyor_store::job_authority::set(
        &mut tx,
        seeded.tenant,
        "delivery",
        "blog.publish",
        false,
        "dev:alice",
    )
    .await
    .expect("deny the same cell");

    let allowed = conveyor_store::job_authority::effective(
        &mut tx,
        seeded.tenant,
        "delivery",
        "blog.publish",
        true,
    )
    .await
    .expect("the effective decision");
    assert!(!allowed, "the explicit deny wins over the earlier allow");

    let stored =
        conveyor_store::job_authority::get(&mut tx, seeded.tenant, "delivery", "blog.publish")
            .await
            .expect("the stored row")
            .expect("the deny row exists");
    assert!(!stored.allowed, "the stored row is the deny: {stored:?}");
    assert_eq!(stored.updated_by.as_deref(), Some("dev:alice"));
    tx.commit().await.expect("commit the deny");
}

/// An absent row is never an implicit allow above `write`; at or below `write` it may be.
/// @verify=no-implicit-allow-above-write
#[tokio::test]
async fn no_implicit_allow_above_write() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("the scoped transaction");

    // `blog.publish` is not a §6.7 cell and no row is stored: above `write` this is a refusal.
    let above = conveyor_store::job_authority::effective(
        &mut tx,
        seeded.tenant,
        "delivery",
        "blog.publish",
        true,
    )
    .await
    .expect("the above-write decision");
    assert!(!above, "an absent row above `write` is not a grant");

    // At or below `write` an absent row is allowed — `cards.create` for delivery is a write.
    let at_or_below = conveyor_store::job_authority::effective(
        &mut tx,
        seeded.tenant,
        "delivery",
        "cards.create",
        false,
    )
    .await
    .expect("the at/below-write decision");
    assert!(
        at_or_below,
        "an action at or below `write` needs no stored grant"
    );

    tx.commit().await.expect("commit the read");
}
