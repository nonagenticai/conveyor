//! conveyor#4717, first slice — the tenant's autonomy setting: who may decide a kind of gate.
//!
//! The setting is the tenant's policy row for that gate: `approver_kind = 'agent'` with
//! `conditions = {"agent_role": "quality|release|governance|operations"}`, written by a person.
//! Without it a person decides (#4616). Most tests store the row directly, so that they are about
//! the decision and not about saving the setting; saving it is AUTONOMY.2 and AUTONOMY.6.

use crate::support;

use conveyor_domain::RunStatus;
use conveyor_store as store;
use serde_json::{Value, json};
use support::close::*;
use uuid::Uuid;

use crate::person_decides::{close_approval, close_with, closure_gate, decision_rows, register};

/// The roles an agent may judge as.
const ROLES: [&str; 4] = ["quality", "release", "governance", "operations"];

/// Gates that stay with a person whatever the tenant chose: payments, erasing for good, the
/// setting itself, the repository gate set and what makes work visible outside.
const PERSON_GATES: [&str; 14] = [
    "erp.payment_create",
    "erp.payment_capture",
    "erp.payment_refund",
    "documents.delete",
    "models.delete",
    "secrets.delete",
    "stakeholders.delete",
    "wbs.delete",
    "projects.deliverable_delete",
    "custom_fields.clear_value",
    "members.remove",
    "approval_policies.set",
    "dev.gate_set_set",
    "site.publish_page",
];

/// An active admin of the tenant whose account is registered as an agent.
async fn agent_account(pg: &support::Pg, seeded: &support::Seeded, name: &str) -> (Uuid, String) {
    let login = format!("dev:{name}");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ($1, $2, $3, 'agent') RETURNING id",
    )
    .bind(&login)
    .bind(format!("{name}@dev.invalid"))
    .bind(name)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the agent account");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(seeded.tenant_id)
        .bind(id)
        .execute(&pg.super_pool)
        .await
        .expect("insert the agent's membership");
    (id, login)
}

/// Store the tenant's policy row for `gate` naming an agent, with these conditions.
async fn agent_policy(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    conditions: &Value,
    updated_by: Option<Uuid>,
) {
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions, updated_by)
         VALUES ($1, $2, 'required', 'forbidden', 'agent', $3, $4)
         ON CONFLICT (tenant_id, action) DO UPDATE
            SET approver_kind = 'agent', conditions = excluded.conditions,
                updated_by = excluded.updated_by, updated_at = now()",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .bind(conditions)
    .bind(updated_by)
    .execute(&pg.super_pool)
    .await
    .expect("store the policy row");
}

/// The setting a person of the tenant saved: `gate` is decided by this agent role.
async fn role_chosen(pg: &support::Pg, seeded: &support::Seeded, gate: &str, role: &str) {
    agent_policy(
        pg,
        seeded,
        gate,
        &json!({"agent_role": role}),
        Some(seeded.user_id),
    )
    .await;
}

/// A pending gate requested by `requested_by`, on a card when one is given.
async fn gate_for(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    requested_by: Uuid,
    card: Option<Uuid>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, requested_by, card_id)
         VALUES ($1, $2, 'action', 'pending', $3, $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .bind(requested_by)
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a pending gate")
}

async fn decide(
    running: &support::Running,
    login: &str,
    approval: Uuid,
    delegation: Option<&str>,
) -> (u16, Value) {
    let mut input = json!({
        "approval_id": approval, "decision": "approve", "note": "the evidence was read",
    });
    if let Some(delegation) = delegation {
        input["delegation_ref"] = json!(delegation);
    }
    running
        .invoke("approvals.decide", login, input, None, None, None)
        .await
}

async fn gate_status(pg: &support::Pg, approval: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the gate")
}

/// The decision was refused: the gate is still pending and carries no decision.
async fn still_pending(pg: &support::Pg, approval: Uuid, what: &str) {
    assert_eq!(gate_status(pg, approval).await, "pending", "{what}");
    assert_eq!(
        decision_rows(pg, approval).await,
        Vec::<Value>::new(),
        "{what}"
    );
}

/// An agent is refused on a fresh `gate` and a person's decision on it is accepted and stored as
/// a person's.
async fn a_person_decides_and_the_agent_does_not(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    agent: &str,
    gate: &str,
    what: &str,
) {
    let approval = gate_for(pg, seeded, gate, seeded.user_id, None).await;
    let (status, body) = decide(running, agent, approval, None).await;
    assert_eq!(status, 403, "{gate}, {what}: {body}");
    assert_eq!(body["type"], "human_only_gate", "{gate}, {what}: {body}");
    still_pending(pg, approval, what).await;

    let (status, body) = decide(running, REVIEWER, approval, None).await;
    assert_eq!(status, 200, "a person on {gate}, {what}: {body}");
    assert_eq!(gate_status(pg, approval).await, "approved", "{gate}");
    let rows = decision_rows(pg, approval).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["decided_by_kind"], "human", "{rows:?}");
    assert_eq!(rows[0]["via"]["agent_role"], Value::Null, "{rows:?}");
}

/// Put the project's closure gate back to pending, without its decision.
async fn reopen_closure_gate(pg: &support::Pg, project: &str) -> Uuid {
    let gate = closure_gate(pg, project).await;
    sqlx::query("DELETE FROM approval_decision WHERE approval_id = $1")
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("clear the fixture's closure decision");
    sqlx::query("UPDATE approval SET status = 'pending' WHERE id = $1")
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("reopen the fixture's closure gate");
    gate
}

/// A card with these recorded makers, on a project of its own.
async fn card_made_by(
    pg: &support::Pg,
    seeded: &support::Seeded,
    assignee: Option<Uuid>,
    creator: Option<Uuid>,
) -> Uuid {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Autonomy work') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("AUTO-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Autonomy board', 0) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1024, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the lane");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'autonomy_work', 'Autonomy work')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = excluded.label
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the card type");
    sqlx::query_scalar(
        "INSERT INTO card
             (tenant_id, board_id, list_id, card_type_id, name, position, assignee_id, created_by)
         VALUES ($1, $2, $3, $4, 'The work', 1024, $5, $6) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(assignee)
    .bind(creator)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the card")
}

/// A pending gate on a running run that `starter` started and `requested_by` asked for.
async fn gate_on_a_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    starter: Uuid,
    requested_by: Uuid,
) -> Uuid {
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the run");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Autonomy run') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("AUTO-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run = store::run::insert_run_tx(
        &mut tx,
        seeded.tenant,
        &store::run::NewRun::new(project, None),
    )
    .await
    .expect("insert the run");
    store::run::set_run_started_by_tx(&mut tx, seeded.tenant, run.id, starter)
        .await
        .expect("record the run's starter");
    store::run::transition_run_tx(&mut tx, seeded.tenant, run.id, RunStatus::Running)
        .await
        .expect("the run is running");
    let approval = store::approval::open_gate_with_meta_tx(
        &mut tx,
        seeded.tenant,
        run.id,
        gate,
        "gate",
        1,
        None,
        Some(requested_by),
        json!({}),
    )
    .await
    .expect("open the gate on the run");
    tx.commit().await.expect("commit the gate");
    approval.id
}

/// Grant the tenant's agents these actions over HTTP, so that what refuses them is the rule under
/// test and not a missing grant.
async fn grant_agents(pg: &support::Pg, seeded: &support::Seeded, actions: &[&str]) {
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the grant");
    let entries: Vec<(&str, bool)> = actions.iter().map(|action| (*action, true)).collect();
    store::rbac::set_channel_policy_tx(&mut tx, seeded.tenant, "mcp", &entries)
        .await
        .expect("grant the actions");
    tx.commit().await.expect("commit the grant");
}

/// The stored policy row of a gate: approver kind, conditions and who set it.
async fn stored_policy(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
) -> Option<(String, Value, Option<Uuid>)> {
    sqlx::query_as(
        "SELECT approver_kind, conditions, updated_by FROM approval_policy
          WHERE tenant_id = $1 AND action = $2",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("read the policy row")
}

/// A tenant that chose nothing: an agent is refused on the closing gates, a person is not.
///
/// This is the rule of #4616 and it is green on that base: it guards the default against the
/// setting this slice adds.
/// @verify=AUTONOMY.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_decides_by_default() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for gate in store::approval::CLOSURE_GATES {
        assert_eq!(stored_policy(&pg, &seeded, gate).await, None, "{gate}");
        a_person_decides_and_the_agent_does_not(
            &pg,
            &running,
            &seeded,
            &agent,
            gate,
            "without a setting",
        )
        .await;
    }
}

/// A person saves the setting for one gate kind. The row says agent role, who set it and when;
/// the agent decides that kind and no other.
/// @verify=AUTONOMY.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_chooses_an_agent_role_for_a_gate_kind() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let before: chrono::DateTime<chrono::Utc> = sqlx::query_scalar("SELECT now()")
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the clock");

    let (status, body) = running
        .invoke(
            "approval_policies.set",
            TOKEN,
            json!({
                "action": "closure",
                "approval": "required",
                "self_approval": "forbidden",
                "approver_kind": "agent",
                "conditions": {"agent_role": "governance"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a person saves the setting: {body}");
    assert_eq!(output(&body)["approver_kind"], "agent", "{body}");
    assert_eq!(
        output(&body)["conditions"],
        json!({"agent_role": "governance"}),
        "{body}"
    );

    assert_eq!(
        stored_policy(&pg, &seeded, "closure").await,
        Some((
            "agent".to_owned(),
            json!({"agent_role": "governance"}),
            Some(seeded.user_id)
        ))
    );
    let set_at: chrono::DateTime<chrono::Utc> = sqlx::query_scalar(
        "SELECT updated_at FROM approval_policy WHERE tenant_id = $1 AND action = 'closure'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read when it was set");
    assert!(set_at >= before, "{set_at} is not after {before}");

    let approval = gate_for(&pg, &seeded, "closure", seeded.user_id, None).await;
    let (status, body) = decide(&running, &agent, approval, None).await;
    assert_eq!(status, 200, "the chosen gate kind: {body}");
    assert_eq!(gate_status(&pg, approval).await, "approved");

    for gate in ["tranches.review", "projects.close", "charter", "baseline"] {
        assert_eq!(stored_policy(&pg, &seeded, gate).await, None, "{gate}");
        a_person_decides_and_the_agent_does_not(
            &pg,
            &running,
            &seeded,
            &agent,
            gate,
            "only the closure was given to an agent role",
        )
        .await;
    }

    // An agent row that names no role, or a role nobody knows, is not a setting and is not saved.
    for conditions in [json!({}), json!({"agent_role": "wizard"})] {
        let (status, body) = running
            .invoke(
                "approval_policies.set",
                TOKEN,
                json!({
                    "action": "charter",
                    "approval": "required",
                    "self_approval": "forbidden",
                    "approver_kind": "agent",
                    "conditions": conditions,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{conditions}: {body}");
        assert_eq!(stored_policy(&pg, &seeded, "charter").await, None);
    }
}

/// With the setting, an agent that is not the requester and not the maker approves the closure
/// and the project closes on it. The decision is the agent's, or a rule's under its delegation.
/// @verify=AUTONOMY.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_role_other_than_requester_and_maker_may_decide() {
    for (delegated, kind) in [(false, "agent"), (true, "rule")] {
        let (pg, running, seeded) = fixture().await;
        let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
        let (agent_id, agent) = agent_account(&pg, &seeded, "role-agent").await;
        role_chosen(&pg, &seeded, "closure", "quality").await;
        let gate = reopen_closure_gate(&pg, &project).await;

        let delegation = delegated.then_some(delegation.as_str());
        let (status, body) = decide(&running, &agent, gate, delegation).await;
        assert_eq!(status, 200, "{kind}: {body}");
        assert_eq!(gate_status(&pg, gate).await, "approved", "{kind}");
        let rows = decision_rows(&pg, gate).await;
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0]["approver_id"], agent_id.to_string(), "{rows:?}");
        assert_eq!(rows[0]["decided_by_kind"], kind, "{rows:?}");

        let approval = close_approval(&pg, &running, &seeded, &project).await;
        let (status, body) = close_with(&running, &project, approval).await;
        assert_eq!(status, 200, "the closure closes on the {kind}: {body}");
        assert_eq!(project_status(&running, &project).await, "closed");
        assert_eq!(decision_rows(&pg, gate).await, rows, "the record stays");
    }
}

/// With the setting, the agent that asked for the gate and the agent recorded as the maker of the
/// work are both refused; an independent one is not.
/// @verify=AUTONOMY.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_requester_or_the_maker_cannot_decide() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (maker_id, maker) = agent_account(&pg, &seeded, "maker-agent").await;
    let (_, judge) = agent_account(&pg, &seeded, "judge-agent").await;
    for gate in ["work_accepted", "closure"] {
        role_chosen(&pg, &seeded, gate, "quality").await;
    }

    let own = gate_for(&pg, &seeded, "work_accepted", maker_id, None).await;
    let (status, body) = decide(&running, &maker, own, None).await;
    assert_eq!(status, 409, "the requester: {body}");
    still_pending(&pg, own, "the requester").await;

    // The card the gate judges names its maker: who it is assigned to, or who created it.
    for (what, assignee, creator) in [
        ("the assignee", Some(maker_id), Some(seeded.user_id)),
        ("the creator", None, Some(maker_id)),
    ] {
        let card = card_made_by(&pg, &seeded, assignee, creator).await;
        let gate = gate_for(&pg, &seeded, "work_accepted", seeded.user_id, Some(card)).await;
        let (status, body) = decide(&running, &maker, gate, None).await;
        assert_eq!(status, 403, "{what}: {body}");
        assert_eq!(body["type"], "implementer_cannot_decide", "{what}: {body}");
        still_pending(&pg, gate, what).await;

        let (status, body) = decide(&running, &judge, gate, None).await;
        assert_eq!(status, 200, "an independent agent after {what}: {body}");
    }

    // The author of the closure review does not decide the closure that rests on it.
    let authored = sqlx::query(
        "UPDATE document SET created_by = $2
          WHERE project_id = $1::uuid AND category = 'closure-review'",
    )
    .bind(&project)
    .bind(maker_id)
    .execute(&pg.super_pool)
    .await
    .expect("record the author of the closure review");
    assert!(authored.rows_affected() > 0, "the project has a review");
    let gate = reopen_closure_gate(&pg, &project).await;
    let (status, body) = decide(&running, &maker, gate, None).await;
    assert_eq!(status, 403, "the author of the review: {body}");
    assert_eq!(body["type"], "implementer_cannot_decide", "{body}");
    still_pending(&pg, gate, "the author of the review").await;
}

/// Rows that name an agent for every one of these gates change nothing: payments, erasing for
/// good and the other fixed gates are a person's, with and without a delegation.
/// @verify=AUTONOMY.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn money_and_erasing_for_good_stay_with_a_person() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for gate in PERSON_GATES {
        role_chosen(&pg, &seeded, gate, "operations").await;
        let approval = gate_for(&pg, &seeded, gate, seeded.user_id, None).await;
        let (status, body) = decide(&running, &agent, approval, Some(&delegation)).await;
        assert_eq!(status, 403, "{gate} under a delegation: {body}");
        assert_eq!(body["type"], "human_only_gate", "{gate}: {body}");
        still_pending(&pg, approval, gate).await;

        a_person_decides_and_the_agent_does_not(
            &pg,
            &running,
            &seeded,
            &agent,
            gate,
            "with a row that names an agent role",
        )
        .await;
    }
}

/// An agent can neither change the setting, nor ask for the change, nor decide it. That holds for
/// an account registered as an agent and for one on the agent-operated registration.
/// @verify=AUTONOMY.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_a_person_changes_the_autonomy_setting() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    // The registered agent-operated account; its stored kind is a person's.
    let operated: Uuid = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
        .parse()
        .expect("the registered account id");
    sqlx::query(
        "INSERT INTO app_user (id, oidc_subject, email, display_name, kind)
         VALUES ($1, 'dev:operated', 'operated@dev.invalid', 'operated', 'human')",
    )
    .bind(operated)
    .execute(&pg.super_pool)
    .await
    .expect("insert the agent-operated account");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(seeded.tenant_id)
        .bind(operated)
        .execute(&pg.super_pool)
        .await
        .expect("insert its membership");
    grant_agents(
        &pg,
        &seeded,
        &[
            "approval_policies.set",
            "approvals.request",
            "approvals.decide",
        ],
    )
    .await;

    for login in [agent.as_str(), "dev:operated"] {
        for input in [
            json!({"action": "closure", "approval": "required", "self_approval": "forbidden",
                   "approver_kind": "human"}),
            json!({"action": "closure", "approval": "required", "self_approval": "forbidden",
                   "approver_kind": "agent", "conditions": {"agent_role": "quality"}}),
        ] {
            let (status, body) = running
                .invoke("approval_policies.set", login, input, None, None, None)
                .await;
            assert_eq!(status, 403, "{login} changes the setting: {body}");
            assert_eq!(body["type"], "human_only_gate", "{login}: {body}");
            assert_eq!(
                stored_policy(&pg, &seeded, "closure").await,
                None,
                "{login}"
            );
        }

        let (status, body) = running
            .invoke(
                "approvals.request",
                login,
                json!({
                    "gate": "approval_policies.set",
                    "kind": "gate",
                    "target": "closure",
                    "description": "Give the closure to an agent role",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 403, "{login} asks for the change: {body}");
        assert_eq!(body["type"], "human_only_gate", "{login}: {body}");

        role_chosen(&pg, &seeded, "approval_policies.set", "governance").await;
        let change = gate_for(
            &pg,
            &seeded,
            "approval_policies.set",
            support::reviewer_id(&pg).await,
            None,
        )
        .await;
        let (status, body) = decide(&running, login, change, None).await;
        assert_eq!(status, 403, "{login} decides the change: {body}");
        still_pending(&pg, change, login).await;
    }

    let (status, body) = running
        .invoke(
            "approval_policies.set",
            TOKEN,
            json!({"action": "closure", "approval": "required", "self_approval": "forbidden",
                   "approver_kind": "agent", "conditions": {"agent_role": "quality"}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a person changes the setting: {body}");
    assert_eq!(
        stored_policy(&pg, &seeded, "closure")
            .await
            .map(|row| row.2),
        Some(Some(seeded.user_id))
    );
}

/// The stored decision names the role the agent judged as, also under a delegation.
/// @verify=AUTONOMY.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_decision_records_the_role_that_judged() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (agent_id, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for role in ROLES {
        role_chosen(&pg, &seeded, "tranches.review", role).await;
        for (delegation, kind) in [(None, "agent"), (Some(delegation.as_str()), "rule")] {
            let gate = gate_for(&pg, &seeded, "tranches.review", seeded.user_id, None).await;
            let (status, body) = decide(&running, &agent, gate, delegation).await;
            assert_eq!(status, 200, "{role} as {kind}: {body}");
            let rows = decision_rows(&pg, gate).await;
            assert_eq!(rows.len(), 1, "{rows:?}");
            assert_eq!(rows[0]["via"]["agent_role"], role, "{rows:?}");
            assert_eq!(rows[0]["decided_by_kind"], kind, "{rows:?}");
            assert_eq!(rows[0]["approver_id"], agent_id.to_string(), "{rows:?}");
        }
    }
}

/// A missing row, a row without a role, an unknown or unreadable role and a row that no person
/// set all leave the decision with a person.
/// @verify=AUTONOMY.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unreadable_or_unknown_setting_leaves_the_decision_with_a_person() {
    let (pg, running, seeded) = fixture().await;
    let (agent_id, agent) = agent_account(&pg, &seeded, "role-agent").await;
    a_person_decides_and_the_agent_does_not(
        &pg,
        &running,
        &seeded,
        &agent,
        "closure",
        "a missing setting",
    )
    .await;

    let person = Some(seeded.user_id);
    for (what, conditions, set_by) in [
        ("no role", json!({}), person),
        ("an unknown role", json!({"agent_role": "wizard"}), person),
        ("an empty role", json!({"agent_role": ""}), person),
        ("a role that is a number", json!({"agent_role": 7}), person),
        ("a null role", json!({"agent_role": null}), person),
        (
            "a list of roles",
            json!({"agent_role": ["quality"]}),
            person,
        ),
        (
            "a term nobody knows",
            json!({"agent_role": "quality", "unless": "x"}),
            person,
        ),
        ("nobody set it", json!({"agent_role": "quality"}), None),
        (
            "an agent set it",
            json!({"agent_role": "quality"}),
            Some(agent_id),
        ),
    ] {
        agent_policy(&pg, &seeded, "closure", &conditions, set_by).await;
        a_person_decides_and_the_agent_does_not(&pg, &running, &seeded, &agent, "closure", what)
            .await;
    }

    // The same gate with a readable setting: the refusals above came from the setting.
    role_chosen(&pg, &seeded, "closure", "quality").await;
    let gate = gate_for(&pg, &seeded, "closure", seeded.user_id, None).await;
    let (status, body) = decide(&running, &agent, gate, None).await;
    assert_eq!(status, 200, "{body}");
}

/// The gate's record names the agent twice over: as its requester, or as the starter of the run
/// it was opened on. Neither position lets it decide, with or without a delegation.
/// @verify=AUTONOMY.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_same_requester_cannot_decide_through_another_recorded_role() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (agent_id, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let (engine_id, _) = agent_account(&pg, &seeded, "engine-agent").await;
    role_chosen(&pg, &seeded, "work_accepted", "release").await;
    register(&pg, REVIEWER, "human").await;

    for delegation in [None, Some(delegation.as_str())] {
        // Recorded as the requester; somebody else started the run.
        let gate = gate_on_a_run(&pg, &seeded, "work_accepted", seeded.user_id, agent_id).await;
        let (status, body) = decide(&running, &agent, gate, delegation).await;
        assert_eq!(status, 409, "the requester: {body}");
        still_pending(&pg, gate, "the requester").await;

        // The starter of the run; the engine's own account is recorded as the requester.
        let gate = gate_on_a_run(&pg, &seeded, "work_accepted", agent_id, engine_id).await;
        let (status, body) = decide(&running, &agent, gate, delegation).await;
        assert_eq!(status, 403, "the starter of the run: {body}");
        assert_eq!(body["type"], "gate_decider_is_starter", "{body}");
        still_pending(&pg, gate, "the starter of the run").await;
    }
}

/// A publication carries the same choice: a person gives it to an agent role through
/// `approval_policies.set`, the agent's approval then publishes, and an approval of an agent no
/// longer publishes once the person takes the gate back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_publication_given_to_an_agent_role_is_published_on_its_decision() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for (code, given_back, expected) in [
        ("agent_publish", false, 200),
        ("agent_publish_given_back", true, 403),
    ] {
        let set =
            |input: Value| running.invoke("approval_policies.set", TOKEN, input, None, None, None);
        let (status, body) = set(json!({
            "action": "capabilities.publish", "approval": "required",
            "self_approval": "forbidden", "approver_kind": "agent",
            "conditions": {"agent_role": "quality"},
        }))
        .await;
        assert_eq!(status, 200, "{body}");

        let (status, body) = running
            .invoke(
                "capabilities.design",
                TOKEN,
                json!({"code": code, "label": "A capability"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        let capability = output(&body)["id"].clone();
        let version = format!("\"{}\"", output(&body)["version"]);
        let (status, body) = running
            .invoke(
                "approvals.request",
                TOKEN,
                json!({"gate": "capabilities.publish", "kind": "human_approval",
                       "target": capability, "description": "publish the capability"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        let gate: Uuid = output(&body)["id"]
            .as_str()
            .and_then(|id| id.parse().ok())
            .expect("the gate's id");
        let (status, body) = decide(&running, &agent, gate, None).await;
        assert_eq!(status, 200, "{body}");
        if given_back {
            let (status, body) = set(json!({
                "action": "capabilities.publish", "approval": "required",
                "self_approval": "forbidden", "approver_kind": "human",
            }))
            .await;
            assert_eq!(status, 200, "{body}");
        }

        let (status, body) = running
            .invoke_approved(
                "capabilities.publish",
                TOKEN,
                json!({"capability_id": capability}),
                Some(&version),
                gate,
            )
            .await;
        assert_eq!(status, expected, "{code}: {body}");
        if expected == 403 {
            assert_eq!(body["type"], "human_decision_required", "{body}");
        }
    }
}
