//! A closure that was rejected, or whose request lapsed, is requested again.
//!
//! The earlier gate and its decisions stay as they were stored, the approver of the new request
//! reads that there was a rejection, and only a person's approval of the new request closes.

use crate::person_decides::{close_approval, close_with, decision_rows, register};
use crate::support;

use serde_json::{Value, json};
use support::close::*;
use uuid::Uuid;

/// Grant the tenant's agents these actions through the `mcp` channel: an account registered as an
/// agent or service acts through that grant set, over HTTP too, and none of these is in the
/// compiled default. An action not named falls back to its compiled default.
async fn grant_agents(pg: &support::Pg, seeded: &support::Seeded, actions: &[&str]) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the grant");
    let entries: Vec<(&str, bool)> = actions.iter().map(|action| (*action, true)).collect();
    conveyor_store::rbac::set_channel_policy_tx(&mut tx, seeded.tenant, "mcp", &entries)
        .await
        .expect("grant the actions");
    tx.commit().await.expect("commit the grant");
}

/// A programme project ready to request its closure, with the delegation its request cites.
async fn requestable(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
) -> (String, String) {
    let delegation = support::delegation_ref(running, TOKEN).await;
    let project = programme_project(pg, running, seeded).await;
    charter(running, &project).await;
    baseline(pg, running, seeded, &project).await;
    let contract = contract(pg, running, seeded, &project, &delegation).await;
    review(running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(pg, running, seeded, &project, None).await;
    satisfy_closure_completeness(pg, seeded, &project).await;
    (project, delegation)
}

async fn request(running: &support::Running, project: &str, delegation: &str) -> (u16, Value) {
    running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({"id": project, "closure": "Delivered.", "delegation_ref": delegation,
                   "evidence": {}, "reason": "The scope is delivered."}),
            None,
            None,
            None,
        )
        .await
}

async fn requested(running: &support::Running, project: &str, delegation: &str) -> String {
    let (status, body) = request(running, project, delegation).await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "approval_id")
}

async fn refused(running: &support::Running, project: &str, delegation: &str) {
    let (status, body) = request(running, project, delegation).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_already_requested", "{body}");
}

async fn decide(running: &support::Running, gate: &str, decision: &str) -> (u16, Value) {
    running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": gate, "decision": decision, "note": "Private: not yet."}),
            None,
            None,
            None,
        )
        .await
}

async fn reject(running: &support::Running, gate: &str) {
    let (status, body) = decide(running, gate, "reject").await;
    assert_eq!(status, 200, "{body}");
}

/// A stored gate, whole, with its decisions.
async fn stored(pg: &support::Pg, gate: &str) -> (Value, Vec<Value>) {
    let id: Uuid = gate.parse().expect("the gate id");
    let row = sqlx::query_scalar("SELECT to_jsonb(a) FROM approval a WHERE a.id = $1")
        .bind(id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the gate");
    (row, decision_rows(pg, id).await)
}

async fn count_gates(pg: &support::Pg, project: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE project_id = $1::uuid AND gate = 'closure'",
    )
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the closure gates")
}

async fn stays_open(running: &support::Running, project: &str, approval: Uuid, why: &str) {
    let (status, body) = close_with(running, project, approval).await;
    assert_eq!(status, 409, "{why}: {body}");
    assert_eq!(body["type"], "closure_gate_pending", "{why}: {body}");
    assert_eq!(project_status(running, project).await, "active", "{why}");
}

/// The rejection stays as it was stored and approves nothing; the approver of the new request
/// reads that there was one; the project closes once a person approves the new request.
/// @verify=CLOSEAGAIN.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejected_closure_is_requested_again() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = requestable(&pg, &running, &seeded).await;
    // An agent may ask again; it decides nothing.
    register(&pg, TOKEN, "agent").await;
    grant_agents(&pg, &seeded, &["projects.close_request"]).await;
    let first = requested(&running, &project, &delegation).await;
    refused(&running, &project, &delegation).await;
    reject(&running, &first).await;
    let rejected = stored(&pg, &first).await;
    assert_eq!(rejected.0["status"], "rejected");
    assert_eq!(rejected.1.len(), 1);

    let second = requested(&running, &project, &delegation).await;
    assert_ne!(first, second);
    refused(&running, &project, &delegation).await;
    let (row, decisions) = stored(&pg, &second).await;
    assert_eq!(row["status"], "pending", "{row}");
    assert!(decisions.is_empty(), "no decision is carried over");
    let day = rejected.1[0]["created_at"]
        .as_str()
        .and_then(|at| at.get(..10))
        .expect("the day of the rejection");
    assert_eq!(
        row["meta"]["description"],
        format!(
            "1 earlier closure request was rejected, on {day} (approval {first}); the reason is \
             on that decision. The scope is delivered."
        )
    );
    assert_eq!(row["meta"]["earlier_rejection"]["approval_id"], first);
    assert_eq!(row["meta"]["earlier_rejection"]["count"], 1);
    assert!(
        !row["meta"].to_string().contains("Private"),
        "the note stays on its decision: {row}"
    );
    assert_ne!(
        row["meta"]["closure_asset_id"], rejected.0["meta"]["closure_asset_id"],
        "the new request carries its own closure asset"
    );

    // Neither the old decision, a second one on the old gate, nor an agent approves the new one.
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    stays_open(&running, &project, approval, "undecided").await;
    let (status, body) = decide(&running, &first, "approve").await;
    assert_eq!(status, 409, "a rejected gate is not decided again: {body}");
    stays_open(&running, &project, approval, "after the old gate").await;
    register(&pg, support::REVIEWER, "agent").await;
    let (status, body) = decide(&running, &second, "approve").await;
    assert_eq!(status, 403, "an agent does not approve it: {body}");
    register(&pg, support::REVIEWER, "human").await;
    stays_open(&running, &project, approval, "after an agent").await;

    approve(&running, &second).await;
    refused(&running, &project, &delegation).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
    assert_eq!(
        stored(&pg, &first).await,
        rejected,
        "the rejected gate and its decision are unchanged"
    );
}

/// An expired or voided request is replaced as well, and does not hide an earlier rejection.
/// @verify=CLOSEAGAIN.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lapsed_request_does_not_hide_an_earlier_rejection() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = requestable(&pg, &running, &seeded).await;
    let mut gate = requested(&running, &project, &delegation).await;
    let mut last_rejected = None;
    // Each round: the open request lapses, a new one replaces it and is rejected.
    for (round, lapsed) in ["expired", "voided", "expired"].into_iter().enumerate() {
        sqlx::query("UPDATE approval SET status = $2 WHERE id = $1::uuid")
            .bind(&gate)
            .bind(lapsed)
            .execute(&pg.super_pool)
            .await
            .expect("let the request lapse");
        let next = requested(&running, &project, &delegation).await;
        let (row, _) = stored(&pg, &next).await;
        let description = row["meta"]["description"].as_str().unwrap_or_default();
        match &last_rejected {
            None => {
                assert!(row["meta"].get("earlier_rejection").is_none(), "{row}");
                assert_eq!(description, "The scope is delivered.");
            }
            Some(earlier) => {
                let seen = &row["meta"]["earlier_rejection"];
                assert_eq!(seen["count"], round, "{row}");
                assert_eq!(seen["approval_id"], *earlier, "{row}");
                assert!(
                    description.starts_with(&format!("{round} earlier closure request")),
                    "{row}"
                );
            }
        }
        reject(&running, &next).await;
        last_rejected = Some(next);
        gate = requested(&running, &project, &delegation).await;
    }
}

/// Two requests at the same moment open one gate; the other is refused like any second request.
/// Both are held on the project's row until both have reached it.
/// @verify=CLOSEAGAIN.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_requests_at_the_same_moment_open_one_gate() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = requestable(&pg, &running, &seeded).await;
    let first = requested(&running, &project, &delegation).await;
    reject(&running, &first).await;

    let mut hold = pg.super_pool.begin().await.expect("begin");
    sqlx::query("SELECT 1 FROM project WHERE id = $1::uuid FOR UPDATE")
        .bind(&project)
        .execute(&mut *hold)
        .await
        .expect("hold the project");
    let release = async {
        let mut waiting = 0_i64;
        for _ in 0..200 {
            waiting = sqlx::query_scalar(
                "SELECT count(*) FROM pg_stat_activity
                  WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the waiting sessions");
            if waiting >= 2 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        hold.commit().await.expect("release the project");
        waiting
    };
    let (one, two, waiting) = tokio::join!(
        request(&running, &project, &delegation),
        request(&running, &project, &delegation),
        release,
    );
    assert_eq!(waiting, 2, "both requests were under way");
    let mut statuses = [one.0, two.0];
    statuses.sort_unstable();
    assert_eq!(statuses, [201, 409], "{} / {}", one.1, two.1);
    let refusal = if one.0 == 409 { &one.1 } else { &two.1 };
    assert_eq!(refusal["type"], "closure_already_requested", "{refusal}");
    assert_eq!(
        count_gates(&pg, &project).await,
        2,
        "the rejected and one new"
    );
}

/// A rejected gate that names no closure asset stands before an older approval as well, and the
/// closure is requested again after it.
/// @verify=CLOSEAGAIN.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejected_gate_without_an_asset_is_followed_by_a_new_request() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    refused(&running, &project, &delegation).await;
    let stray: String = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by)
         VALUES ($1, $2::uuid, 'closure', 'gate', 'rejected', $3) RETURNING id::text",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the rejected gate");
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    stays_open(&running, &project, approval, "after the rejection").await;

    let next = requested(&running, &project, &delegation).await;
    let (row, _) = stored(&pg, &next).await;
    assert_eq!(
        row["meta"]["earlier_rejection"]["approval_id"], stray,
        "{row}"
    );
    stays_open(&running, &project, approval, "undecided").await;
    approve(&running, &next).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "{body}");
}

/// A closure is requested while an older gate that names no closure asset is pending: the older
/// gate stays as it was. A second request is refused while the new one waits for its decision.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_older_pending_gate_without_an_asset_does_not_stop_a_request() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = requestable(&pg, &running, &seeded).await;
    let older: String = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by)
         VALUES ($1, $2::uuid, 'closure', 'gate', 'pending', $3) RETURNING id::text",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the older gate");
    let before = stored(&pg, &older).await;

    let next = requested(&running, &project, &delegation).await;
    assert_ne!(next, older);
    assert_eq!(
        stored(&pg, &older).await,
        before,
        "the older gate is unchanged"
    );

    refused(&running, &project, &delegation).await;
    assert_eq!(count_gates(&pg, &project).await, 2, "the older and one new");

    approve(&running, &next).await;
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        stored(&pg, &older).await,
        before,
        "the older gate is unchanged"
    );
}

/// Whoever asked for a closure does not approve it: the decision is refused, nothing is stored and
/// the gate keeps waiting. Another person then approves the same gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_requester_of_a_closure_does_not_approve_it() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = requestable(&pg, &running, &seeded).await;
    let gate = requested(&running, &project, &delegation).await;
    let (name, requester): (String, Uuid) =
        sqlx::query_as("SELECT gate, requested_by FROM approval WHERE id = $1::uuid")
            .bind(&gate)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the gate");
    assert_eq!((name.as_str(), requester), ("closure", seeded.user_id));
    let before = stored(&pg, &gate).await;
    assert_eq!(before.0["status"], "pending");
    assert!(before.1.is_empty(), "{:?}", before.1);

    let (status, body) = running
        .invoke(
            "approvals.decide",
            TOKEN,
            json!({"approval_id": gate, "decision": "approve", "note": "the evidence was read"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["detail"], "the requester cannot decide their own gate",
        "{body}"
    );
    assert_eq!(stored(&pg, &gate).await, before, "nothing is stored");

    approve(&running, &gate).await;
    let (after, decisions) = stored(&pg, &gate).await;
    assert_eq!(after["status"], "approved");
    assert_eq!(decisions.len(), 1, "{decisions:?}");
}
