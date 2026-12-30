//! The closure decision has one way in: `projects.close_request` opens the gate and a person
//! decides it through `approvals.decide`.
//!
//! Every other action that could open, record, approve or skip a closure is refused, and a refused
//! attempt leaves an approved closure as it was. Preparing and requesting a closure stays open to
//! agents. Who counts as a person is `person_decides.rs`'s subject.

use crate::person_decides::{close_approval, close_with, closure_gate, decision_rows, register};
use crate::support;

use conveyor_store::approval::{
    ApprovalStoreError, CLOSURE_GATES, NewApproval, insert_approval_tx,
};
use serde_json::{Value, json};
use support::close::*;
use uuid::Uuid;

async fn call(running: &support::Running, action: &str, input: Value) -> (u16, Value) {
    running.invoke(action, TOKEN, input, None, None, None).await
}

/// Every approval of the tenant that names a closure gate.
async fn closure_gates(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = ANY($2)")
        .bind(seeded.tenant_id)
        .bind(CLOSURE_GATES.map(str::to_owned).to_vec())
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the closure gates")
}

/// Store a closure gate newer than `gate`, with or without its closure asset.
async fn newer_gate(pg: &support::Pg, gate: Uuid, status: &str, with_asset: bool) {
    sqlx::query(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
         SELECT tenant_id, project_id, gate, kind, $2, requested_by,
                CASE WHEN $3 THEN meta ELSE meta - 'closure_asset_id' END
           FROM approval WHERE id = $1",
    )
    .bind(gate)
    .bind(status)
    .bind(with_asset)
    .execute(&pg.super_pool)
    .await
    .expect("insert a newer closure gate");
}

/// `approvals.request` opens no project closure gate, for a person or a machine, and the closure
/// that a person approved still closes the project.
/// @verify=CLOSUREROUTE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_general_request_does_not_open_a_closure_gate() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    let decided = decision_rows(&pg, gate).await;
    let before = closure_gates(&pg, &seeded).await;

    for kind in ["agent", "service", "human"] {
        register(&pg, TOKEN, kind).await;
        let (status, body) = call(
            &running,
            "approvals.request",
            json!({
                "project_id": project,
                "gate": "closure",
                "kind": "pm",
                "description": "Another closure",
                "evidence_waiver_reason": "the test's subject is the gate",
            }),
        )
        .await;
        assert_eq!(status, 422, "{kind}: {body}");
        assert_eq!(body["type"], "closure_gate_internal", "{kind}: {body}");
        assert_eq!(closure_gates(&pg, &seeded).await, before, "{kind}");
    }

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the approved closure still closes: {body}");
    assert_eq!(decision_rows(&pg, gate).await, decided);
}

/// The store refuses it too, so a process or workflow step that names the gate opens nothing.
/// @verify=CLOSUREROUTE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_writer_opens_a_closure_gate_without_its_asset() {
    let (pg, _running, seeded) = fixture().await;
    for (kind, meta) in [
        ("process", json!({"position": 1, "attempt": 1})),
        ("workflow", json!({"node_id": "close", "position": 1})),
        ("pm", json!({"closure_asset_id": null})),
        ("pm", json!({"closure_asset_id": "not an id"})),
    ] {
        let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the transaction");
        let new = NewApproval {
            meta: meta.clone(),
            ..NewApproval::new("closure", kind)
        };
        let refused = insert_approval_tx(&mut tx, seeded.tenant, &new).await;
        assert!(
            matches!(&refused, Err(ApprovalStoreError::ClosureGateReserved { gate }) if gate == "closure"),
            "{kind} {meta}: {refused:?}"
        );
        tx.commit().await.expect("commit");
    }
    assert_eq!(closure_gates(&pg, &seeded).await, 0);
}

/// A review outcome is recorded already decided. None is recorded on a closure gate.
/// @verify=CLOSUREROUTE.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_outcome_is_not_a_closure_decision() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let before = closure_gates(&pg, &seeded).await;

    for kind in ["agent", "human"] {
        register(&pg, TOKEN, kind).await;
        for gate in CLOSURE_GATES {
            for (action, input) in [
                (
                    "review.reject",
                    json!({"gate": gate, "project_id": project, "checklist_row": "C1",
                           "reason": "not a closure decision"}),
                ),
                (
                    "review.waive",
                    json!({"gate": gate, "project_id": project, "waived_rule": "C1",
                           "reason": "not a closure decision"}),
                ),
            ] {
                let (status, body) = call(&running, action, input).await;
                assert_eq!(status, 422, "{action} {gate} by {kind}: {body}");
                assert_eq!(body["type"], "closure_gate_internal", "{body}");
            }
        }
    }
    assert_eq!(closure_gates(&pg, &seeded).await, before);

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the approved closure still closes: {body}");
}

/// An agent composes and submits a closure asset; a person approves it.
/// @verify=CLOSUREROUTE.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_asset_is_approved_by_a_person() {
    let (pg, running, seeded) = fixture().await;
    let project = programme_project(&pg, &running, &seeded).await;
    register(&pg, TOKEN, "agent").await;
    let (status, body) = call(
        &running,
        "governed_assets.compose",
        json!({"kind": "closure", "project_id": project, "title": "Closure", "body": "Delivered."}),
    )
    .await;
    assert_eq!(status, 201, "an agent prepares the closure: {body}");
    let asset = text(output(&body), "id");
    let (status, body) = call(&running, "governed_assets.submit", json!({"id": asset})).await;
    assert_eq!(status, 200, "an agent submits the closure: {body}");

    let approve_as_reviewer = || {
        running.invoke(
            "governed_assets.approve",
            support::REVIEWER,
            json!({"id": asset}),
            None,
            None,
            None,
        )
    };
    let stored = || {
        sqlx::query_as::<_, (String, bool, i64)>(
            "SELECT status, meta ? 'approval', version FROM governed_asset WHERE id = $1::uuid",
        )
        .bind(&asset)
        .fetch_one(&pg.super_pool)
    };
    let before = stored().await.expect("read the asset");
    assert_eq!((before.0.as_str(), before.1), ("in_review", false));
    for kind in ["agent", "service"] {
        register(&pg, support::REVIEWER, kind).await;
        let (status, body) = approve_as_reviewer().await;
        assert_eq!(status, 403, "{kind}: {body}");
        assert_eq!(body["type"], "closure_person_required", "{kind}: {body}");
        assert_eq!(stored().await.expect("read the asset"), before, "{kind}");
    }

    register(&pg, support::REVIEWER, "human").await;
    let (status, body) = approve_as_reviewer().await;
    assert_eq!(status, 200, "a person: {body}");
    let after = stored().await.expect("read the asset");
    assert_eq!((after.0.as_str(), after.1), ("approved", true));
}

/// A programme is not created closed, by anyone.
/// @verify=CLOSUREROUTE.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_is_not_created_closed() {
    let (pg, running, seeded) = fixture().await;
    for kind in ["agent", "human"] {
        register(&pg, TOKEN, kind).await;
        for closed in ["closed", " closed ", "Closed"] {
            let (status, body) = call(
                &running,
                "programmes.create",
                json!({"name": "Born closed", "status": closed}),
            )
            .await;
            assert_eq!(status, 409, "{closed:?} by {kind}: {body}");
            assert_eq!(body["type"], "programme_closure_asset_missing", "{body}");
        }
    }
    let stored: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM programme WHERE tenant_id = $1 AND name = 'Born closed'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the programmes");
    assert_eq!(stored, 0);

    register(&pg, TOKEN, "agent").await;
    let (status, body) = call(
        &running,
        "programmes.create",
        json!({"name": "Born active", "status": "active"}),
    )
    .await;
    assert_eq!(status, 201, "an agent creates an open programme: {body}");
}

/// A machine does not close a programme; a person's close still meets the closure conditions
/// (`programmes_update_runs_the_closure_gate_before_closing`).
/// @verify=CLOSUREROUTE.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_is_closed_by_a_person() {
    let (pg, running, _seeded) = fixture().await;
    let (status, body) = call(&running, "programmes.create", json!({"name": "Open"})).await;
    assert_eq!(status, 201, "{body}");
    let programme = text(output(&body), "id");
    let stored = || {
        sqlx::query_as::<_, (String, i64)>(
            "SELECT status, version FROM programme WHERE id = $1::uuid",
        )
        .bind(&programme)
        .fetch_one(&pg.super_pool)
    };
    for kind in ["agent", "service"] {
        register(&pg, TOKEN, kind).await;
        let (status, body) = update_programme_closed(&running, &programme).await;
        assert_eq!(status, 403, "{kind}: {body}");
        assert_eq!(body["type"], "closure_person_required", "{kind}: {body}");
        assert_eq!(
            stored().await.expect("read the programme"),
            ("active".to_owned(), 1),
            "{kind}"
        );
    }

    let (status, body) = running
        .invoke(
            "programmes.update",
            TOKEN,
            json!({"id": programme, "name": "Renamed"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a machine still edits a programme: {body}");

    register(&pg, TOKEN, "human").await;
    let (status, body) = running
        .invoke(
            "programmes.update",
            TOKEN,
            json!({"id": programme, "status": "closed"}),
            Some("\"2\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "a person meets the conditions: {body}");
    assert_eq!(body["type"], "programme_closure_asset_missing", "{body}");
}

/// A stored gate without a closure asset does not hide the gate that names one. A rejected or
/// pending request with an asset still stands in front of an older approval, also behind such a
/// stray gate.
/// @verify=CLOSUREROUTE.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_a_gate_with_a_closure_asset_counts() {
    for (newer, closes) in [
        (vec![("pending", false)], true),
        (vec![("rejected", true)], false),
        (vec![("rejected", true), ("pending", false)], false),
        (vec![("pending", true), ("approved", false)], false),
    ] {
        let (pg, running, seeded) = fixture().await;
        let project = closable_project(&pg, &running, &seeded).await;
        let gate = closure_gate(&pg, &project).await;
        for (status, with_asset) in &newer {
            newer_gate(&pg, gate, status, *with_asset).await;
        }
        let approval = close_approval(&pg, &running, &seeded, &project).await;
        let (status, body) = close_with(&running, &project, approval).await;
        if closes {
            assert_eq!(status, 200, "{newer:?}: {body}");
            continue;
        }
        assert_eq!(status, 409, "{newer:?}: {body}");
        assert_eq!(body["type"], "closure_gate_pending", "{newer:?}: {body}");
        assert!(
            body["detail"]
                .as_str()
                .unwrap_or_default()
                .contains(newer[0].0),
            "the refusal names the status {newer:?}: {body}"
        );
        assert_eq!(project_status(&running, &project).await, "active");
    }
}

/// An agent requests the closure and the close, a person approves both, and the agent carries the
/// close out.
/// @verify=CLOSUREROUTE.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_prepares_requests_and_carries_out_a_closure() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&running, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(&pg, &running, &seeded, &project, None).await;
    satisfy_closure_completeness(&pg, &seeded, &project).await;

    register(&pg, TOKEN, "agent").await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");

    // The other closure approvals are requested through `approvals.request` as before.
    for name in ["pm.close", "tranches.review"] {
        let (status, body) = call(
            &running,
            "approvals.request",
            json!({
                "project_id": project,
                "gate": name,
                "kind": "action",
                "description": "Prepared by an agent",
                "evidence_waiver_reason": "the test's subject is the request",
            }),
        )
        .await;
        assert_eq!(status, 200, "{name}: {body}");
        assert_eq!(output(&body)["status"], "pending", "{name}: {body}");
    }
}
