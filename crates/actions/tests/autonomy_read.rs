//! #2377 P4 — the autonomy ladder reads its ceiling and names the lowering layer.
//!
//! `cargo test -p conveyor-actions --test authority_read`.
//!
//! @verify=P4-AUT-READ.1 `autonomy_ceiling_derived`: a capability whose pattern is
//! `blog.publish` carries a tenant ceiling of `automatic`, but with no grant above `write` the
//! read stops at `assist` and `decided_by` names the grant that lowered it.
//! @verify=P4-AUT-READ.2 `programme_override`: the programme's ceiling and the tenant default are
//! separate rows — with a delivery grant above `write`, the programme reads `automatic` and the
//! tenant reads `assist`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::ActionError;
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// The action surface, as an admin user, with no precondition. Fails on any non-200/201.
async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| {
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

/// Create a capability whose pattern governs `blog.publish`, and return its id.
async fn capability_with_blog_publish(
    pg: &support::Pg,
    seeded: &support::Seeded,
    code: &str,
) -> Uuid {
    let created = call(
        pg,
        seeded,
        "capabilities.create",
        json!({
            "code": code,
            "label": "Autonomy probe",
            "action_patterns": ["blog.publish"],
        }),
    )
    .await
    .expect("capabilities.create");
    Uuid::parse_str(created["id"].as_str().expect("a created capability id"))
        .expect("the capability id is a uuid")
}

/// A stored ceiling alone is not a grant: absence of a grant above `write` stops the ladder.
/// @verify=autonomy-ceiling-derived
#[tokio::test]
async fn autonomy_ceiling_derived() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let capability_id = capability_with_blog_publish(&pg, &seeded, "autonomy_ceiling").await;

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("the scoped transaction");
    conveyor_store::autonomy::set_ceiling_tx(
        &mut tx,
        seeded.tenant,
        capability_id,
        None,
        "automatic",
        None,
    )
    .await
    .expect("set the tenant ceiling");
    tx.commit().await.expect("commit the ceiling");

    // No job_authority row is granted, so the ceiling cannot raise the mode on its own.
    let read = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({"capability_id": capability_id}),
    )
    .await
    .expect("authority.autonomy");

    assert_ne!(
        read["mode"].as_str(),
        Some("automatic"),
        "no grant above `write` may lift the ladder: {read}"
    );
    assert_eq!(
        read["decided_by"].as_str(),
        Some("grant"),
        "the read names the lowering layer: {read}"
    );
}

/// The programme ceiling and the tenant default are independent rows; the programme wins.
/// @verify=autonomy-programme-override
#[tokio::test]
async fn programme_override() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let capability_id = capability_with_blog_publish(&pg, &seeded, "programme_override").await;

    let programme_id: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(seeded.tenant_id)
            .bind(format!("Autonomy programme {}", Uuid::now_v7().simple()))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the programme");

    // A delivery grant above `write` lets the stored ceiling stand on both scopes.
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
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
    .expect("grant delivery its blog publish");
    tx.commit().await.expect("commit the grant");

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("the scoped transaction");
    conveyor_store::autonomy::set_ceiling_tx(
        &mut tx,
        seeded.tenant,
        capability_id,
        None,
        "assist",
        None,
    )
    .await
    .expect("set the tenant ceiling");
    tx.commit().await.expect("commit the ceiling");

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("the scoped transaction");
    conveyor_store::autonomy::set_ceiling_tx(
        &mut tx,
        seeded.tenant,
        capability_id,
        Some(programme_id),
        "automatic",
        None,
    )
    .await
    .expect("set the programme ceiling");
    tx.commit().await.expect("commit the ceiling");

    let programme = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({"capability_id": capability_id, "programme_id": programme_id}),
    )
    .await
    .expect("authority.autonomy (programme)");
    assert_eq!(
        programme["mode"].as_str(),
        Some("automatic"),
        "the programme ceiling stands above a grant: {programme}"
    );
    assert_eq!(
        programme["ceiling"].as_str(),
        Some("automatic"),
        "{programme}"
    );

    let tenant = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({"capability_id": capability_id}),
    )
    .await
    .expect("authority.autonomy (tenant)");
    assert_eq!(
        tenant["mode"].as_str(),
        Some("assist"),
        "the tenant scope keeps its own row: {tenant}"
    );
    assert_eq!(tenant["ceiling"].as_str(), Some("assist"), "{tenant}");

    // The two scopes are separate stored rows (the store's own read).
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("the scoped read transaction");
    let programme_row = conveyor_store::autonomy::get_ceiling_tx(
        &mut tx,
        seeded.tenant,
        capability_id,
        Some(programme_id),
    )
    .await
    .expect("read the programme ceiling")
    .expect("the programme ceiling row");
    assert_eq!(programme_row.ceiling, "automatic");
    let tenant_row =
        conveyor_store::autonomy::get_ceiling_tx(&mut tx, seeded.tenant, capability_id, None)
            .await
            .expect("read the tenant ceiling")
            .expect("the tenant ceiling row");
    assert_eq!(tenant_row.ceiling, "assist");
    tx.commit().await.expect("commit the read");
}
