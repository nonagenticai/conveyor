//! #2377 P5 — the tenant kill switch.
//!
//! `cargo test -p conveyor-actions --test kill_switch`.
//!
//! @verify=KILLSWITCH.1 `killswitch_collapses_automatic`: a halted tenant de-escalates an
//! `automatic` capability to `approval` (`decided_by = "halt"`), refuses an above-write action
//! before any input validation with `409 tenant_halted`, keeps a read open, and returns to
//! `automatic` on release.
//! @verify=KILLSWITCH.2 `killswitch_audited`: halt then release write exactly two outbox events
//! (`authority.halted`, `authority.released`) carrying the reason, and release removes the
//! `tenant_halt` row.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::ActionError;
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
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
/// (`authority.autonomy_set`, `authority.halt_set`) are destructive and gated: a call with no
/// approved approval naming the target is refused `403 approval_required`.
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
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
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

/// A halt de-escalates the dial, refuses an above-write action before validation, leaves reads
/// open, and releases back to `automatic`.
/// @verify=killswitch-collapses-automatic
#[tokio::test]
async fn killswitch_collapses_automatic() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // One capability whose scope is `blog.publish` — a `publish` effect, above `write`.
    let created = call(
        &pg,
        &seeded,
        "capabilities.create",
        json!({
            "code": "killswitch_probe",
            "label": "Kill switch probe",
            "action_patterns": ["blog.publish"],
        }),
    )
    .await
    .expect("capabilities.create");
    let capability_id = created["id"].clone();
    assert!(
        capability_id.is_string(),
        "the capability has an id: {created}"
    );

    // The grant above `write` is what lets the ceiling stand past `assist`.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the job-authority grant");
    conveyor_store::job_authority::set(
        &mut tx,
        seeded.tenant,
        "delivery",
        "blog.publish",
        true,
        "dev:alice",
    )
    .await
    .expect("grant delivery/blog.publish");
    tx.commit().await.expect("commit the grant");

    let capability_target = format!(
        "capability/{}/autonomy",
        capability_id
            .as_str()
            .expect("the capability id is a string")
    );
    let autonomy_approval =
        approved(&pg, &seeded, "authority.autonomy_set", &capability_target).await;
    call_naming(
        &pg,
        &seeded,
        "authority.autonomy_set",
        json!({"capability_id": capability_id, "ceiling": "automatic"}),
        Some(autonomy_approval),
    )
    .await
    .expect("authority.autonomy_set automatic");

    let before = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({"capability_id": capability_id}),
    )
    .await
    .expect("authority.autonomy before halt");
    assert_eq!(
        before["mode"].as_str(),
        Some("automatic"),
        "an above-write grant under an automatic ceiling: {before}"
    );

    let halt_approval = approved(&pg, &seeded, "authority.halt_set", "tenant/halt").await;
    call_naming(
        &pg,
        &seeded,
        "authority.halt_set",
        json!({"halted": true, "reason": "drill"}),
        Some(halt_approval),
    )
    .await
    .expect("authority.halt_set halt");

    let halted = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({"capability_id": capability_id}),
    )
    .await
    .expect("authority.autonomy while halted");
    assert_eq!(
        halted["mode"].as_str(),
        Some("approval"),
        "the halt collapses automatic to approval: {halted}"
    );
    assert_eq!(
        halted["decided_by"].as_str(),
        Some("halt"),
        "the halt is what decided the mode: {halted}"
    );

    // The halt precheck runs before the input is parsed: `{}` is not a valid `blog.publish`
    // input, yet the refusal is the halt, not a validation error.
    let refused = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: "blog.publish".to_owned(),
            input: json!({}),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some("rid-blog-publish".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await;
    let error = match refused {
        Ok(outcome) => panic!(
            "a halted tenant must refuse blog.publish, got {}",
            outcome.body
        ),
        Err(error) => error,
    };
    assert_eq!(
        error.status, 409,
        "the halt refusal is a 409: {}",
        error.detail
    );
    assert_eq!(
        error.code, "tenant_halted",
        "the halt refusal code: {}",
        error.detail
    );

    // Reads stay open while halted, so the halt can be inspected.
    let read = call(
        &pg,
        &seeded,
        "capabilities.get",
        json!({"code": "killswitch_probe"}),
    )
    .await
    .expect("a read succeeds while halted");
    assert_eq!(
        read["id"], capability_id,
        "the read returns the created capability: {read}"
    );

    let release_approval = approved(&pg, &seeded, "authority.halt_set", "tenant/halt").await;
    call_naming(
        &pg,
        &seeded,
        "authority.halt_set",
        json!({"halted": false, "reason": "resume"}),
        Some(release_approval),
    )
    .await
    .expect("authority.halt_set release");

    let released = call(
        &pg,
        &seeded,
        "authority.autonomy",
        json!({"capability_id": capability_id}),
    )
    .await
    .expect("authority.autonomy after release");
    assert_eq!(
        released["mode"].as_str(),
        Some("automatic"),
        "release restores the stored ceiling: {released}"
    );
}

/// Halt and release are audited as exactly two outbox events, and release removes the row.
/// @verify=killswitch-audited
#[tokio::test]
async fn killswitch_audited() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let halt_approval = approved(&pg, &seeded, "authority.halt_set", "tenant/halt").await;
    call_naming(
        &pg,
        &seeded,
        "authority.halt_set",
        json!({"halted": true, "reason": "drill"}),
        Some(halt_approval),
    )
    .await
    .expect("authority.halt_set halt");
    let release_approval = approved(&pg, &seeded, "authority.halt_set", "tenant/halt").await;
    call_naming(
        &pg,
        &seeded,
        "authority.halt_set",
        json!({"halted": false, "reason": "resume"}),
        Some(release_approval),
    )
    .await
    .expect("authority.halt_set release");

    let events: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT type, payload->>'reason', payload->>'actor_id'
           FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'tenant_halt'
          ORDER BY created_at, type",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the tenant-halt outbox events");

    assert_eq!(
        events.len(),
        2,
        "one halt and one release are audited: {events:?}"
    );
    assert_eq!(events[0].0, "authority.halted", "first event: {events:?}");
    assert_eq!(
        events[1].0, "authority.released",
        "second event: {events:?}"
    );
    assert_eq!(
        events[0].1.as_deref(),
        Some("drill"),
        "the halt payload carries its reason: {events:?}"
    );
    assert!(
        events[0].2.is_some(),
        "the halt payload carries the actor: {events:?}"
    );

    let remaining: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tenant_halt WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the remaining halt rows");
    assert_eq!(remaining, 0, "release removes the tenant_halt row");
}
