//! The close gate's refusals beyond the happy path (SPEC_V2 §8.3; conveyor#1460 CR.1/CR.3/CR.6).
//!
//! The process artefact (`close_gate.bpmn`) records "the owner or SRO decision", dispatches an
//! independent acceptance, and reads the four running registers. These tests prove the gate
//! refuses a delegated rule act, a builder-authored document set and an archived register row.
//!
//! `cargo test -p conveyor-actions --test close_gate`.

mod support;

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
        publish_output(&running, &project, category).await;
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
