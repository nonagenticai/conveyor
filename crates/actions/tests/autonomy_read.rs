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
    call_naming(pg, seeded, action, input, None).await
}

/// Like [`call`], but an approved `approval_id` is named. The #2377 authority writes
/// (`authority.autonomy_set`) are destructive and gated: a call with no approved approval naming
/// the capability is refused `403 approval_required`.
async fn call_naming(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    approval_id: Option<Uuid>,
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
            approval_id,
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

/// An APPROVED gate for `action` whose `meta.target` is `target` — the #2377 destructive rule.
async fn approved(pg: &support::Pg, seeded: &support::Seeded, action: &str, target: &str) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the approval insert");
    let new = conveyor_store::approval::NewApproval {
        run_id: None,
        card_id: None,
        project_id: None,
        eval_id: None,
        gate: action.to_owned(),
        kind: "gate".to_owned(),
        required_decisions: 1,
        requested_by: None,
        expires_at: None,
        callback_url: None,
        correlation_id: None,
        meta: json!({"target": target}),
    };
    let approval = conveyor_store::approval::insert_approval_tx(&mut tx, seeded.tenant, &new)
        .await
        .expect("insert the gate");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval.id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    tx.commit().await.expect("commit the gate");
    approval.id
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

    let approval = approved(
        &pg,
        &seeded,
        "authority.autonomy_set",
        &format!("capability/{capability_id}/autonomy"),
    )
    .await;
    call_naming(
        &pg,
        &seeded,
        "authority.autonomy_set",
        json!({"capability_id": capability_id, "ceiling": "automatic"}),
        Some(approval),
    )
    .await
    .expect("authority.autonomy_set the tenant ceiling");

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

    let tenant_approval = approved(
        &pg,
        &seeded,
        "authority.autonomy_set",
        &format!("capability/{capability_id}/autonomy"),
    )
    .await;
    call_naming(
        &pg,
        &seeded,
        "authority.autonomy_set",
        json!({"capability_id": capability_id, "ceiling": "assist"}),
        Some(tenant_approval),
    )
    .await
    .expect("authority.autonomy_set the tenant ceiling");

    let programme_approval = approved(
        &pg,
        &seeded,
        "authority.autonomy_set",
        &format!("capability/{capability_id}/autonomy"),
    )
    .await;
    call_naming(
        &pg,
        &seeded,
        "authority.autonomy_set",
        json!({
            "capability_id": capability_id,
            "programme_id": programme_id,
            "ceiling": "automatic",
        }),
        Some(programme_approval),
    )
    .await
    .expect("authority.autonomy_set the programme ceiling");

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
