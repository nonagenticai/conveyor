//! The close gate's refusals beyond the happy path (SPEC_V2 §8.3; conveyor#1460 CR.1/CR.3/CR.6).
//!
//! The process artefact (`close_gate.bpmn`) records "the owner or SRO decision", dispatches an
//! independent acceptance, and reads the four running registers. These tests prove the gate
//! refuses a delegated rule act, a builder-authored document set and an archived register row.
//!
//! `cargo test -p conveyor-actions --test close_gate`.

#[path = "support/mod.rs"]
mod support;

use serde_json::json;
use support::close::*;
use uuid::Uuid;

/// Make the closure gate's decision a delegated rule act (the one writer admits it when it
/// cites a decision document; the close gate must still refuse it).
async fn make_closure_decision_a_rule(pg: &support::Pg, seeded: &support::Seeded, project: &str) {
    let gate: Uuid = sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE tenant_id = $1 AND project_id = $2::uuid AND gate = 'closure'",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the closure gate");
    sqlx::query(
        "UPDATE approval_decision SET decided_by_kind = 'rule'
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .execute(&pg.super_pool)
    .await
    .expect("turn the decision into a rule act");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_undeclared_delegate_cannot_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    make_closure_decision_a_rule(&pg, &seeded, &project).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body.to_string().contains("closure_human_decision_required"),
        "a rule act without a human decision cannot close: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_builder_published_document_does_not_close() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&running, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    // Every required document is authored by the close requester: the set has no independent
    // acceptance, so the closure is refused even though every category is published.
    for category in MANDATORY_DOCUMENTS {
        publish_output(&pg, seeded.tenant, &running, &project, category).await;
    }
    change_register_item(&pg, &seeded, &project).await;
    satisfy_closure_completeness(&pg, &seeded, &project).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body.to_string().contains("closure_acceptance_missing"),
        "a builder-only document set is not an independent acceptance: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

/// #1830: a closure gate approved by a delegated rule act carries no human decision. The close
/// guard refuses it (`closure_human_decision_required`) and the decision writer refuses a
/// non-pending gate, so a superseding close request is the one recovery path; a pending gate or a
/// human-approved gate still refuses a second request.
/// @verify=SUPERSEDE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rule_only_approved_closure_gate_is_superseded() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    make_closure_decision_a_rule(&pg, &seeded, &project).await;

    let superseding = close_request(&running, &project, &delegation).await;

    let project_id: Uuid = project.parse().expect("the project uuid");
    let latest: (Uuid, String) = sqlx::query_as(
        "SELECT id, status FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND gate = 'closure'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the latest closure gate");
    assert_eq!(
        latest.0.to_string(),
        superseding,
        "the returned gate is the latest"
    );
    assert_eq!(latest.1, "pending", "the superseding gate is pending");

    // The superseding gate must cite a NEW draft closure asset, not the approved asset the
    // superseded gate names — otherwise the close guard would read the old evidence.
    let new_asset: String = sqlx::query_scalar(
        "SELECT meta->>'closure_asset_id' FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(latest.0)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the superseding gate cites a closure asset");
    let old_asset: String = sqlx::query_scalar(
        "SELECT meta->>'closure_asset_id' FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND gate = 'closure' AND id <> $3
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(latest.0)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the superseded gate cites its own closure asset");
    assert_ne!(
        new_asset, old_asset,
        "the superseding gate cites the new closure asset"
    );
    let new_status: String = sqlx::query_scalar(
        "SELECT status FROM governed_asset WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&new_asset)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the new closure asset");
    assert_eq!(
        new_status, "draft",
        "a superseding request writes a new draft closure asset"
    );
}

/// @verify=SUPERSEDE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pending_closure_gate_refuses_a_second_request() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by)
         VALUES ($1, $2, 'closure', 'pm', 'pending', $3)",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert a pending closure gate");

    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "A second closure request.",
                "delegation_ref": delegation,
                "evidence": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body.to_string().contains("closure_already_requested"),
        "a pending gate blocks a second request: {body}"
    );
}

/// @verify=SUPERSEDE.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_human_approved_closure_gate_refuses_a_second_request() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;

    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "A second closure request.",
                "delegation_ref": delegation,
                "evidence": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body.to_string().contains("closure_already_requested"),
        "a human-approved gate blocks a second request: {body}"
    );
}

/// @verify=SUPERSEDE.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_human_decision_on_the_superseding_gate_closes() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    make_closure_decision_a_rule(&pg, &seeded, &project).await;

    let superseding = close_request(&running, &project, &delegation).await;
    approve(&running, &superseding).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_archived_register_does_not_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "UPDATE project_register_item SET status = 'archived'
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'risk'",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("archive the risk row");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body.to_string().contains("closure_register_missing"),
        "an archived row does not close its kind: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}
