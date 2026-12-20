//! T13 P2 — `approval_policies.get` tells the truth for ungated actions.
//!
//! An action whose spec declares no approval target is not gated at the invoke boundary, so no
//! tenant policy applies to it; answering the strict default made every read action read
//! `required`, which is not a decision any tenant can make or waive. `not_applicable` is a
//! read-only presentation value: the store keeps its `required`/`waived` spellings, and a
//! destructive action under an earned auto waiver still reads `waived`.

#[path = "support/mod.rs"]
mod support;

use chrono::{Duration, Utc};
use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Internal,
        request_id: Some("rid-approval-policy-truth".to_owned()),
        trace_id: Some("trace-approval-policy-truth".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn policy(pg: &support::Pg, seeded: &support::Seeded, action: &str) -> Value {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "approval_policies.get",
            json!({"action": action}),
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("approval_policies.get {action}: {}", error.detail))
    .body["output"]
        .clone()
}

/// The earned waiver written straight to the table, as the policy test's own fixture does.
async fn seed_earned_waiver(
    pg: &support::Pg,
    tenant: TenantId,
    action: &str,
    expires_at: chrono::DateTime<chrono::Utc>,
) {
    let mut tx = store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the earned waiver");
    store::approval_policy::set(
        &mut tx,
        tenant,
        &store::approval_policy::ApprovalPolicy {
            action: action.to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Waived,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"max_reverts": 0}),
            expires_at: Some(expires_at),
            required_decisions: 1,
        },
        None,
    )
    .await
    .expect("seed the earned waiver");
    tx.commit().await.expect("commit the earned waiver");
}

/// action-contract.4 — an ungated action has no applicable policy.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn not_applicable_for_ungated() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let view = policy(&pg, &seeded, "cards.get").await;
    assert_eq!(view["approval"], json!("not_applicable"), "{view}");

    // A destructive action with a declared target keeps the strict default.
    let view = policy(&pg, &seeded, "cards.archive").await;
    assert_eq!(view["approval"], json!("required"), "{view}");

    // An action under an earned auto waiver still reads waived.
    seed_earned_waiver(
        &pg,
        seeded.tenant,
        "cards.archive",
        Utc::now() + Duration::hours(1),
    )
    .await;
    let view = policy(&pg, &seeded, "cards.archive").await;
    assert_eq!(view["approval"], json!("waived"), "{view}");
}
