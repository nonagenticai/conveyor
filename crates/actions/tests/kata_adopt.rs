//! T5 P3 — **the kata cannot approve its own adoption** (SPEC_V2 §6.3, §9.3, §15.1 D31/D45; #77).
//!
//! Adoption is a person's gate, and the decision is a DIFFERENT person's: `kata.adopt` requires
//! an approved `kata.adopt` gate for `kata/<id>`, refuses `403 kata_self_approval` when the
//! approving decision was made by the kata's own `created_by` or by a non-human principal, and
//! records the deciding approver as the adopter. The kata's own executor principal (a machine
//! holding `kata_executor`) is refused even earlier: `kata.adopt` declares `evals:approve`,
//! which is granted to `Admin` literally and never to that role.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::approval::{NewApproval, insert_approval_tx};
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

use support::kata::KATA_REVIEWER;

/// A measured improvement with an `improved` verdict: candidate 0.9, baseline 0.4 on the
/// held-out side, opened and driven as the kata tenant's own principal.
async fn measured_adoptable(pg: &support::Pg) -> (support::Running, support::kata::Anchor, String) {
    let anchor = support::kata::kata_tenant(pg).await;
    let instrument = support::kata::instrument(
        pg,
        &anchor.seeded,
        &[0.9, 0.9],
        &[0.0, 0.0],
        &[0.4, 0.4],
        &[0.9, 0.9],
    )
    .await;
    let running = support::Running::start(pg).await;
    let kata_id = support::kata::proposed(
        &running,
        &anchor,
        instrument.version_id,
        "self-approval",
        "process:self",
        "process:self:v2",
        0.1,
    )
    .await;
    let (status, body) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({
                "kata_id": kata_id,
                "candidate_run_id": instrument.candidate_run_id,
                "baseline_run_id": instrument.baseline_run_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["status"], "measured");
    assert_eq!(body["output"]["measurement"]["verdict"], "improved");
    (running, anchor, kata_id)
}

/// The refusal left the kata exactly where it was: measured, with no adoption row.
async fn assert_unadopted(running: &support::Running, token: &str, kata_id: &str) {
    let (status, body) = running
        .invoke("kata.get", token, json!({"id": kata_id}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["status"], "measured",
        "the refused adoption left the kata unadopted: {body}"
    );
    assert_eq!(body["output"]["adoption"], json!(null), "{body}");
}

/// Open an adoption gate for exactly this kata and return its id.
///
/// Requested through the real action, so `meta.target` is computed by the same function the
/// handler compares against — a fixture cannot mistype the target into a gate that authorises
/// nothing.
async fn request_adoption_gate(running: &support::Running, login: &str, kata_id: &str) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            login,
            json!({
                "gate": "kata.adopt",
                "kind": "action",
                "action": "kata.adopt",
                "input": {"kata_id": kata_id},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "open the adoption gate: {body}");
    Uuid::parse_str(body["output"]["id"].as_str().expect("the adoption gate id"))
        .expect("the adoption gate id is a uuid")
}

async fn decide(running: &support::Running, token: &str, gate: Uuid) {
    let (status, body) = running
        .invoke(
            "approvals.decide",
            token,
            json!({"approval_id": gate, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "decide the adoption gate: {body}");
}

#[tokio::test]
async fn the_kata_cannot_approve_its_own_adoption() {
    let pg = support::Pg::fresh().await;
    let reviewer = support::kata::reviewer(&pg).await;
    let (running, anchor, kata_id) = measured_adoptable(&pg).await;

    // No gate named: the adoption is refused before the kata is even read — the control is the
    // door, not a check the handler may forget.
    let (status, body) = running
        .invoke(
            "kata.adopt",
            KATA_REVIEWER,
            json!({"kata_id": kata_id, "note": "no gate"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "approval_required", "{body}");
    assert_unadopted(&running, anchor.token, &kata_id).await;

    // The kata's own actor decides the gate. The store accepts the decision (a different human
    // requested it), and the handler refuses the adoption by name.
    let gate = request_adoption_gate(&running, KATA_REVIEWER, &kata_id).await;
    decide(&running, anchor.token, gate).await;
    let (status, body) = running
        .invoke_approved(
            "kata.adopt",
            KATA_REVIEWER,
            json!({"kata_id": kata_id, "note": "the kata approves itself"}),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "kata_self_approval", "{body}");
    assert_unadopted(&running, anchor.token, &kata_id).await;

    // A different human's decision adopts it, and the row records that person — the adoption is
    // the decision, never the caller.
    let gate = request_adoption_gate(&running, anchor.token, &kata_id).await;
    decide(&running, KATA_REVIEWER, gate).await;
    let (status, body) = running
        .invoke_approved(
            "kata.adopt",
            KATA_REVIEWER,
            json!({"kata_id": kata_id, "note": "worth keeping"}),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["status"], "adopted");
    assert_eq!(
        body["output"]["adoption"]["adopted_by"],
        reviewer.user_id.to_string(),
        "the row records the person whose decision resolved the gate: {body}"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn a_non_human_approving_decision_cannot_adopt() {
    let pg = support::Pg::fresh().await;
    // The caller is a human in the kata tenant (the refusal is about the DECISION's approver,
    // not this caller).
    let _reviewer = support::kata::reviewer(&pg).await;
    let (running, anchor, kata_id) = measured_adoptable(&pg).await;

    // The state is only reachable when a tenant's approval policy names a non-human approver
    // kind for this gate (`record_decision_tx` refuses one by default, `store/src/approval.rs`).
    // The handler must refuse it regardless of that configuration — D-T5-4's "the decision
    // refuses a non-user principal" is the kata's own guarantee, not a tenant's to waive.
    let mut tx = begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope");
    let mut new = NewApproval::new("kata.adopt", "action");
    new.required_decisions = 1;
    new.meta = json!({"target": format!("kata/{kata_id}")});
    let approval = insert_approval_tx(&mut tx, anchor.seeded.tenant, &new)
        .await
        .expect("insert the adoption gate");
    let agent_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ('dev:kata-agent', 'agent@dev.invalid', 'Kata agent', 'service') RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("the agent principal");
    sqlx::query(
        "INSERT INTO approval_decision (approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, 'approve', 'agent')",
    )
    .bind(approval.id)
    .bind(agent_id)
    .execute(&mut *tx)
    .await
    .expect("the agent's decision");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval.id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    tx.commit().await.expect("commit the gate");

    let (status, body) = running
        .invoke_approved(
            "kata.adopt",
            KATA_REVIEWER,
            json!({"kata_id": kata_id, "note": "an agent decided"}),
            None,
            approval.id,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "kata_self_approval", "{body}");
    assert_unadopted(&running, anchor.token, &kata_id).await;

    running.shutdown().await;
}

#[tokio::test]
async fn a_machine_principal_cannot_adopt() {
    let pg = support::Pg::fresh().await;
    let (running, anchor, kata_id) = measured_adoptable(&pg).await;

    // The kata runs as its own machine principal: a service app_user holding `kata_executor`.
    // `evals:approve` is the Admin role's literally and never this role's, so the scope layer
    // refuses the call before the handler (and the handler's own actor-kind check stands behind
    // it).
    let machine_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ('dev:robot', 'robot@dev.invalid', 'Robot', 'service') RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("insert the machine principal");
    let mut tx = begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role)
         VALUES ($1, $2, 'kata_executor')",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(machine_id)
    .execute(&mut *tx)
    .await
    .expect("the machine's membership");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "kata.adopt",
            "dev:robot",
            json!({ "kata_id": kata_id, "note": "the kata approves itself" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(
        body["type"], "action-forbidden",
        "a machine holds no evals:approve, so adoption is refused: {body}"
    );
    assert_unadopted(&running, anchor.token, &kata_id).await;

    running.shutdown().await;
}
