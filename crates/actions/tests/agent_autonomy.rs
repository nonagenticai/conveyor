//! conveyor#4717, first slice — the tenant's autonomy setting: who may decide a kind of gate.
//!
//! The setting is the tenant's policy row for that gate: `approver_kind = 'agent'` with
//! `conditions = {"agent_role": "quality|release|governance|operations"}`, written by a person.
//! Without it a person decides (#4616). Most tests store the row directly, so that they are about
//! the decision and not about saving the setting; saving it is AUTONOMY.2 and AUTONOMY.6.

use crate::support;

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, UsageContext, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_domain::development::ApproverKind;
use conveyor_domain::inference::CallerKind;
use conveyor_domain::{DeciderKind, Decision, DecisionKind, RunStatus};
use conveyor_store as store;
use conveyor_store::approval_policy::{ApprovalPolicy, ApprovalRequirement, SelfApproval};
use serde_json::{Value, json};
use support::close::*;
use uuid::Uuid;

use crate::person_decides::{
    agent_operated_approver, close_approval, close_with, closure_gate, decision_rows,
    given_through, policy_names, register,
};

/// The roles an agent may judge as.
const ROLES: [&str; 4] = ["quality", "release", "governance", "operations"];

/// Gates that stay with a person whatever the tenant chose: payments, erasing for good, the
/// setting itself, the repository gate set and what makes work visible outside. [`FIXED_GATES`] is
/// the whole list.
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
pub(crate) async fn agent_account(
    pg: &support::Pg,
    seeded: &support::Seeded,
    name: &str,
) -> (Uuid, String) {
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
pub(crate) async fn agent_policy(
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
pub(crate) async fn role_chosen(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    role: &str,
) {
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

pub(crate) async fn decide(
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

pub(crate) async fn gate_status(pg: &support::Pg, approval: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the gate")
}

/// The decision was refused: the gate is still pending and carries no decision.
pub(crate) async fn still_pending(pg: &support::Pg, approval: Uuid, what: &str) {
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

/// An account of its own that asks for no gate and decides none: the author of a review.
pub(crate) async fn review_author(pg: &support::Pg) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name, kind)
         VALUES ($1, 'Review author', 'human') RETURNING id",
    )
    .bind(format!("dev:author-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the author's account")
}

/// Record an account of its own as the author of the project's closure review.
pub(crate) async fn reviewed_by_another(pg: &support::Pg, project: &str) {
    let author = review_author(pg).await;
    let authored = sqlx::query(
        "UPDATE document SET created_by = $2
          WHERE project_id = $1::uuid AND category = 'closure-review'",
    )
    .bind(project)
    .bind(author)
    .execute(&pg.super_pool)
    .await
    .expect("record the author of the closure review");
    assert!(authored.rows_affected() > 0, "the project has a review");
}

/// A published review written by `author`, in `project` or in none.
pub(crate) async fn published_review(
    pg: &support::Pg,
    seeded: &support::Seeded,
    category: &str,
    project: Option<Uuid>,
    author: Option<Uuid>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document
             (tenant_id, project_id, title, category, body, created_by, published_at, published_by)
         VALUES ($1, $2, 'The review', $3, 'The review.', $4, now(), $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(category)
    .bind(author)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the review")
}

/// Change one review document with this assignment.
async fn change_the_review(pg: &support::Pg, review: Uuid, assignment: &str) {
    let changed = sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE document SET {assignment} WHERE id = $1"
    )))
    .bind(review)
    .execute(&pg.super_pool)
    .await
    .expect("change the review");
    assert_eq!(changed.rows_affected(), 1, "{assignment}");
}

/// What a `tranches.review` gate holds: the tranche it is about, and the input of the call it
/// authorises, which names the review document.
fn tranche_review_meta(tranche: Uuid, review: Option<Uuid>) -> Value {
    let mut meta = json!({"target": format!("tranche/{tranche}/review")});
    if let Some(review) = review {
        meta["proposed_input"] = json!({"id": tranche, "document_id": review});
    }
    meta
}

/// An agent as the executor runs it: the account it acts with, and its configuration.
pub(crate) struct RunAgent {
    pub(crate) account: Uuid,
    capability: Uuid,
    configured: Uuid,
}

/// Configure an agent that runs execute as. Its account signs in with no token of these tests: its
/// decision goes to the action directly.
pub(crate) async fn run_agent(pg: &support::Pg, seeded: &support::Seeded, key: &str) -> RunAgent {
    let account: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ($1, $2, $3, 'agent') RETURNING id",
    )
    .bind(store::identity::agent_subject(seeded.tenant, key))
    .bind(format!("{key}@dev.invalid"))
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the run agent's account");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(seeded.tenant_id)
        .bind(account)
        .execute(&pg.super_pool)
        .await
        .expect("insert the run agent's membership");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Autonomy', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("{key}.work"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the capability");
    let configured: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent (tenant_id, capability_id, key, role, status, model_ref)
         VALUES ($1, $2, $3, 'tool_agent', 'active', 'local-llm') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the capability agent");
    RunAgent {
        account,
        capability,
        configured,
    }
}

/// A finished run: a project has one live run without a card at a time. `starter` started it, when
/// one is given.
async fn finished_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: store::run::NewRun,
    starter: Option<Uuid>,
) {
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the run");
    let run = store::run::insert_run_tx(&mut tx, seeded.tenant, &run)
        .await
        .expect("insert the run");
    if let Some(starter) = starter {
        store::run::set_run_started_by_tx(&mut tx, seeded.tenant, run.id, starter)
            .await
            .expect("record the run's starter");
    }
    for status in [RunStatus::Running, RunStatus::Succeeded] {
        store::run::transition_run_tx(&mut tx, seeded.tenant, run.id, status)
            .await
            .expect("the run runs and succeeds");
    }
    tx.commit().await.expect("commit the run");
}

/// A run on `project` that executed as `agent`.
pub(crate) async fn run_executed_by(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    agent: &RunAgent,
) {
    let run = store::run::NewRun {
        capability_id: Some(agent.capability),
        capability_agent_id: Some(agent.configured),
        ..store::run::NewRun::new(project, None)
    };
    finished_run(pg, seeded, run, None).await;
}

/// A run on `project` that `starter` started.
pub(crate) async fn run_started_by(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    starter: Uuid,
) {
    let run = store::run::NewRun::new(project, None);
    finished_run(pg, seeded, run, Some(starter)).await;
}

/// The gate cannot tell an agent from the maker, so it stays pending for a person.
pub(crate) async fn names_no_maker(
    running: &support::Running,
    pg: &support::Pg,
    agent: &str,
    gate: Uuid,
    what: &str,
) {
    let (status, body) = decide(running, agent, gate, None).await;
    assert_eq!(status, 403, "{what}: {body}");
    assert_eq!(body["type"], "human_only_gate", "{what}: {body}");
    assert!(
        body.to_string().contains("names no maker of the work"),
        "{what}: {body}"
    );
    still_pending(pg, gate, what).await;
}

/// A pending closing gate asked for by `seeded`, on a project or a tranche of its own. Its review
/// is written by `author`, and a tranche's gate names it; without one there is no review, and the
/// record names no maker.
pub(crate) async fn closing_gate(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    author: Option<Uuid>,
) -> Uuid {
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(seeded.tenant_id)
            .bind(format!("Closing {}", Uuid::now_v7().simple()))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the programme");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, 1) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tranche");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Closing work', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CLOSING-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let category = if gate == "tranches.review" {
        "tranche-review"
    } else {
        "closure-review"
    };
    let review = match author {
        Some(author) => {
            Some(published_review(pg, seeded, category, Some(project), Some(author)).await)
        }
        None => None,
    };
    if gate == "tranches.review" {
        return gate_about(
            pg,
            seeded,
            gate,
            None,
            &tranche_review_meta(tranche, review),
        )
        .await;
    }
    let meta = json!({"target": format!("project/{project}/close")});
    gate_about(pg, seeded, gate, Some(project), &meta).await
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
    card_on(pg, seeded, project, assignee, creator).await
}

/// A card with these recorded makers, on a board of its own in `project`.
pub(crate) async fn card_on(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    assignee: Option<Uuid>,
    creator: Option<Uuid>,
) -> Uuid {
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

/// Let a `baseline` gate judge a baseline that an account of its own took, so that the record names
/// the maker of what the gate is about.
pub(crate) async fn judges_a_baseline(pg: &support::Pg, seeded: &support::Seeded, gate: Uuid) {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Autonomy baseline') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("AUTO-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the baseline's project");
    let named = sqlx::query(
        "WITH taken AS (
             INSERT INTO project_baseline (tenant_id, project_id, kind, snapshot, taken_by)
             VALUES ($2, $3, 'scope', '{}'::jsonb, $4) RETURNING id)
         UPDATE approval
            SET meta = approval.meta || jsonb_build_object('baseline_id', taken.id)
           FROM taken
          WHERE approval.id = $1 AND approval.gate = 'baseline'",
    )
    .bind(gate)
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(review_author(pg).await)
    .execute(&pg.super_pool)
    .await
    .expect("name the baseline the gate judges");
    assert_eq!(named.rows_affected(), 1, "one baseline gate");
}

/// Grant the tenant's agents these actions over HTTP, so that what refuses them is the rule under
/// test and not a missing grant.
pub(crate) async fn grant_agents(pg: &support::Pg, seeded: &support::Seeded, actions: &[&str]) {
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
    // Named here, because the loop follows the product's own list.
    assert_eq!(
        store::approval::CLOSURE_GATES,
        ["closure", "projects.close", "pm.close", "tranches.review"]
    );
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

    let approval = closing_gate(&pg, &seeded, "closure", Some(review_author(&pg).await)).await;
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
        reviewed_by_another(&pg, &project).await;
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
    for gate in ["baseline", "closure"] {
        role_chosen(&pg, &seeded, gate, "quality").await;
    }

    let own = gate_for(&pg, &seeded, "baseline", maker_id, None).await;
    let (status, body) = decide(&running, &maker, own, None).await;
    assert_eq!(status, 409, "the requester: {body}");
    still_pending(&pg, own, "the requester").await;

    // The card the gate judges names its maker: who it is assigned to, or who created it.
    for (what, assignee, creator) in [
        ("the assignee", Some(maker_id), Some(seeded.user_id)),
        ("the creator", None, Some(maker_id)),
    ] {
        let card = card_made_by(&pg, &seeded, assignee, creator).await;
        let gate = gate_for(&pg, &seeded, "baseline", seeded.user_id, Some(card)).await;
        judges_a_baseline(&pg, &seeded, gate).await;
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
    let author = review_author(&pg).await;
    for role in ROLES {
        role_chosen(&pg, &seeded, "tranches.review", role).await;
        for (delegation, kind) in [(None, "agent"), (Some(delegation.as_str()), "rule")] {
            let gate = closing_gate(&pg, &seeded, "tranches.review", Some(author)).await;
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
    let gate = closing_gate(&pg, &seeded, "closure", Some(review_author(&pg).await)).await;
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
    role_chosen(&pg, &seeded, "baseline", "release").await;
    register(&pg, REVIEWER, "human").await;

    for delegation in [None, Some(delegation.as_str())] {
        // Recorded as the requester; somebody else started the run.
        let gate = gate_on_a_run(&pg, &seeded, "baseline", seeded.user_id, agent_id).await;
        let (status, body) = decide(&running, &agent, gate, delegation).await;
        assert_eq!(status, 409, "the requester: {body}");
        still_pending(&pg, gate, "the requester").await;

        // The starter of the run; the engine's own account is recorded as the requester.
        let gate = gate_on_a_run(&pg, &seeded, "baseline", agent_id, engine_id).await;
        let (status, body) = decide(&running, &agent, gate, delegation).await;
        assert_eq!(status, 403, "the starter of the run: {body}");
        assert_eq!(body["type"], "gate_decider_is_starter", "{body}");
        still_pending(&pg, gate, "the starter of the run").await;
    }
}

/// A publication carries the same choice: a person gives it to an agent role through
/// `approval_policies.set`, the agent's approval then publishes, and an approval of an agent no
/// longer publishes once the person takes the gate back or gives it to another role, or the
/// setting reaches its end date.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_publication_given_to_an_agent_role_is_published_on_its_decision() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let person = Some(seeded.user_id);
    for (key, then, expected) in [
        ("agent-publish", "nothing", 200),
        ("agent-publish-given-back", "given back", 403),
        ("agent-publish-another-role", "another role", 403),
        ("agent-publish-ended", "ended", 403),
    ] {
        let (status, body) = ask_for_the_setting(&running, "procedures.publish").await;
        assert_eq!(status, 200, "{body}");

        let procedure = derived_procedure(&pg, &running, &seeded, key, person, person).await;
        let gate = publication_gate(&running, procedure).await;
        let (status, body) = decide(&running, &agent, gate, None).await;
        assert_eq!(status, 200, "{body}");
        if then == "given back" {
            let (status, body) = running
                .invoke(
                    "approval_policies.set",
                    TOKEN,
                    json!({
                        "action": "procedures.publish", "approval": "required",
                        "self_approval": "forbidden", "approver_kind": "human",
                    }),
                    None,
                    None,
                    None,
                )
                .await;
            assert_eq!(status, 200, "{body}");
        }
        if then == "another role" {
            role_chosen(&pg, &seeded, "procedures.publish", "operations").await;
        }
        if then == "ended" {
            let_the_policy_end(&pg, &seeded, "procedures.publish").await;
        }

        let (status, body) = running
            .invoke_approved(
                "procedures.publish",
                TOKEN,
                json!({"procedure_id": procedure}),
                None,
                gate,
            )
            .await;
        assert_eq!(status, expected, "{key}: {body}");
        if expected == 403 {
            assert_eq!(body["type"], "human_decision_required", "{body}");
        }
    }
}

/// Publishing a derived procedure or process does not rely on an approval that was given through an
/// agent-operated account, also when it is stored as a person's. The same approval by a person
/// publishes it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_operated_accounts_approval_publishes_no_procedure_and_no_process() {
    let (pg, running, seeded) = fixture().await;
    let person = support::reviewer_id(&pg).await;
    let (operated, _) = agent_operated_approver(&pg, &seeded).await;
    let owner = Some(seeded.user_id);
    let procedure = derived_procedure(&pg, &running, &seeded, "operated", owner, owner).await;
    let process = derived_process(&pg, &running, &seeded, "operated").await;

    for (action, subject, input) in [
        (
            "procedures.publish",
            procedure,
            json!({"procedure_id": procedure}),
        ),
        ("processes.publish", process, json!({"process_id": process})),
    ] {
        let gate = publication_gate_of(&running, action, subject).await;
        let (status, body) = decide(&running, REVIEWER, gate, None).await;
        assert_eq!(status, 200, "{action}: {body}");
        let publish = || running.invoke_approved(action, TOKEN, input.clone(), None, gate);

        given_through(&pg, gate, person, operated).await;
        let (status, body) = publish().await;
        assert_eq!(status, 403, "{action}: {body}");
        assert_eq!(body["type"], "human_decision_required", "{action}: {body}");

        given_through(&pg, gate, operated, person).await;
        let (status, body) = publish().await;
        assert_eq!(status, 200, "{action}, a person's approval: {body}");
    }
}

/// Why a gate stays with a person: the phrase that covers it, from the approved change or from the
/// list of fixed gates in the issue of the same unit (#4717), or the earlier unit that already
/// left the decision to a person.
const PAYMENT: &str = "gates for real payments";
const ERASURE: &str = "gates for erasing for good";
const SETTING: &str = "only a person of the tenant can change this setting";
/// From the issue: "personal-data erasure" and "first-time external visibility". A gate does not
/// say whether it is the first time, so every one of these stays with a person.
const PERSONAL_DATA: &str = "personal-data erasure";
const VISIBLE: &str = "first-time external visibility";
/// From conveyor#3326, and on the issue's list of fixed gates.
const GATE_SET: &str = "a repository's gate set is changed by a person (#3326)";
/// From #2779, part P3.
const STRATEGY: &str = "strategy claims and the brand identity are approved by a person (#2779)";
/// From conveyor#3423: a machine proposes, a person accepts.
const RESEARCH: &str = "research acts are accepted by a person (#3423)";

/// Every gate that stays with a person, with the phrase that covers it.
const FIXED_GATES: [(&str, &str); 61] = [
    ("erp.payment_cancel", PAYMENT),
    ("erp.payment_capture", PAYMENT),
    ("erp.payment_create", PAYMENT),
    ("erp.payment_get", PAYMENT),
    ("erp.payment_list", PAYMENT),
    ("erp.payment_refund", PAYMENT),
    ("erp.payment_update", PAYMENT),
    ("architecture.artifacts_delete", ERASURE),
    ("architecture.assessments_remove", ERASURE),
    ("benefits.delete", ERASURE),
    ("cadences.delete", ERASURE),
    ("comments.delete", ERASURE),
    ("custom_fields.clear_value", ERASURE),
    ("custom_fields.delete", ERASURE),
    ("documents.delete", ERASURE),
    ("eval_cases.delete", ERASURE),
    ("eval_metrics.delete", ERASURE),
    ("labels.delete", ERASURE),
    ("model_elements.delete", ERASURE),
    ("model_relationships.delete", ERASURE),
    ("model_views.delete", ERASURE),
    ("models.delete", ERASURE),
    ("project_dependencies.delete", ERASURE),
    ("projects.deliverable_delete", ERASURE),
    ("prompt_recipes.discard", ERASURE),
    ("registers.delete", ERASURE),
    ("repositories.delete", ERASURE),
    ("secrets.delete", ERASURE),
    // A rotation overwrites the old value, and nothing keeps it.
    ("secrets.rotate", ERASURE),
    ("stakeholders.delete", ERASURE),
    ("stakeholders.profile_delete", ERASURE),
    ("task_lists.delete", ERASURE),
    ("tasks.delete", ERASURE),
    ("trace_links.delete", ERASURE),
    ("tranches.delete", ERASURE),
    ("view_connections.delete", ERASURE),
    ("view_objects.delete", ERASURE),
    ("wbs.delete", ERASURE),
    ("webhooks.delete", ERASURE),
    ("members.remove", PERSONAL_DATA),
    ("site.publish_page", VISIBLE),
    ("content.page_open_pr", VISIBLE),
    ("content.page_merge", VISIBLE),
    ("content.newsletter_send", VISIBLE),
    ("development_projects.deploy_gate", VISIBLE),
    ("approval_policies.set", SETTING),
    ("dev.gate_set_set", GATE_SET),
    ("strategy.claim.approve", STRATEGY),
    ("strategy.brand_identity.approve", STRATEGY),
    ("research.protocol.lock", RESEARCH),
    ("research.observation.accept", RESEARCH),
    ("research.observation.supersede", RESEARCH),
    ("research.claim.accept", RESEARCH),
    ("research.claim.supersede", RESEARCH),
    ("research.screening.complete", RESEARCH),
    ("research.output.publish", RESEARCH),
    ("research.output.signoff", RESEARCH),
    ("research.extraction.accept", RESEARCH),
    ("research.appraisal.judge", RESEARCH),
    ("storyboards.asset_delete", ERASURE),
    ("storyboards.snapshot_delete", ERASURE),
];

/// Deletions by name that open no gate of their own: each has the effect `write` and names no
/// approval target. The rule on names covers them, so that a deletion added later stays with a
/// person until somebody decides otherwise. It has a consequence only where the scope's autonomy
/// ceiling asks for an approval of every write: that approval is a person's.
const DELETIONS_WITHOUT_A_GATE: [&str; 4] = [
    // Removes a working copy in the coding service for good, with what was not pushed from it.
    // The coding agents hold it, and only the tool broker reaches it.
    "coding_workspaces.delete",
    // Removes a branch on GitHub; the coding service refuses the default and protected branches.
    "github.branches_delete",
    // Retires a track; the row stays.
    "music.delete",
    // Removes the registration of a service and its stored token.
    "service_endpoint.delete",
];

/// The gates a person can give to an agent role: all of them, and no other.
const CAN_BE_GIVEN: [&str; 15] = [
    "charter",
    "baseline",
    "closure",
    "compliance_exception",
    "projects.close",
    "pm.close",
    "tranches.review",
    "procedures.publish",
    "processes.publish",
    "tools.publish",
    "cards.archive",
    "evals.retire",
    "coach.ask",
    "development_projects.review",
    "development_projects.merge_gate",
];

/// Gates outside the fixed list: a decision under an owner's delegation is accepted as a rule's,
/// as before the setting existed.
const DELEGATED_AS_BEFORE: [&str; 6] = [
    "charter",
    "baseline",
    "change",
    "cards.archive",
    "benefits.unlink",
    "ops.k8s_scale",
];

/// A person asks for the setting that gives `action` to an agent role.
async fn ask_for_the_setting(running: &support::Running, action: &str) -> (u16, Value) {
    running
        .invoke(
            "approval_policies.set",
            TOKEN,
            json!({
                "action": action,
                "approval": "required",
                "self_approval": "forbidden",
                "approver_kind": "agent",
                "conditions": {"agent_role": "quality"},
            }),
            None,
            None,
            None,
        )
        .await
}

/// The setting is refused on `approver_kind`, nothing is stored, and a row that is stored anyway
/// leaves the decision with a person.
async fn the_setting_is_refused(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    agent: &str,
    gate: &str,
) {
    let (status, body) = ask_for_the_setting(running, gate).await;
    assert_eq!(status, 422, "{gate}: {body}");
    assert_eq!(
        body["errors"][0]["field"], "approver_kind",
        "{gate}: {body}"
    );
    assert!(
        body["errors"][0]["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains(gate) && detail.contains("person")),
        "the refusal names the gate and who decides it: {body}"
    );
    assert_eq!(stored_policy(pg, seeded, gate).await, None, "{gate}");

    role_chosen(pg, seeded, gate, "quality").await;
    a_person_decides_and_the_agent_does_not(
        pg,
        running,
        seeded,
        agent,
        gate,
        "with a row for a gate that is not given away",
    )
    .await;
}

/// A governed asset of `kind`, owned by `owner` and written by `author`.
async fn asset(
    pg: &support::Pg,
    seeded: &support::Seeded,
    kind: &str,
    status: &str,
    project: Option<Uuid>,
    owner: Option<Uuid>,
    author: Option<Uuid>,
) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset
             (tenant_id, kind, key, title, body, status, project_id, owner_user_id)
         VALUES ($1, $2, $3, 'An asset', 'The text.', $4, $5, $6) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(kind)
    .bind(format!("asset-{}", Uuid::now_v7().simple()))
    .bind(status)
    .bind(project)
    .bind(owner)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the asset");
    sqlx::query(
        "INSERT INTO revision
             (tenant_id, entity_type, entity_id, seq, label, content_hash, author_id)
         VALUES ($1, 'governed_asset', $2, 1, 'created', $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(id)
    .bind("0".repeat(64))
    .bind(author)
    .execute(&pg.super_pool)
    .await
    .expect("insert the asset's first revision");
    id
}

/// A draft procedure derived from an approved source with this owner and author, so that its
/// publication needs an approval.
async fn derived_procedure(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    key: &str,
    owner: Option<Uuid>,
    author: Option<Uuid>,
) -> Uuid {
    let (status, body) = running
        .invoke(
            "procedures.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("Procedure {key}"),
                "acceptance_criteria": ["the step's output is complete"],
                "inspection": {"kind": "checker", "rule": "non_empty", "max_rejects": 3},
                "outputs": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let procedure: Uuid = text(output(&body), "id").parse().expect("the id");
    let source = asset(pg, seeded, "sop_source", "approved", None, owner, author).await;
    sqlx::query("UPDATE procedure SET source_asset_id = $2 WHERE id = $1")
        .bind(procedure)
        .bind(source)
        .execute(&pg.super_pool)
        .await
        .expect("name the procedure's source");
    procedure
}

/// A draft process derived from an approved source, so that its publication needs an approval.
async fn derived_process(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    key: &str,
) -> Uuid {
    let sop = support::publish_sop(running, &format!("{key}-sop")).await;
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("Process {key}"),
                "steps": [{
                    "action": "cards.comment",
                    "procedure_id": sop,
                    "input_template": {"id": "{{card.id}}",
                                       "body": "Summarise the ticket for the on-call engineer."},
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let process: Uuid = text(output(&body), "id").parse().expect("the id");
    let person = Some(seeded.user_id);
    let source = asset(pg, seeded, "sop_source", "approved", None, person, person).await;
    sqlx::query("UPDATE process SET source_asset_id = $2 WHERE id = $1")
        .bind(process)
        .bind(source)
        .execute(&pg.super_pool)
        .await
        .expect("name the process's source");
    process
}

/// The publication gate of a procedure, requested by a person.
async fn publication_gate(running: &support::Running, procedure: Uuid) -> Uuid {
    publication_gate_of(running, "procedures.publish", procedure).await
}

/// The gate `gate` on the publication of `subject`, requested by a person.
async fn publication_gate_of(running: &support::Running, gate: &str, subject: Uuid) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({"gate": gate, "kind": "human_approval",
                   "target": subject, "description": "publish it"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    text(output(&body), "id").parse().expect("the gate's id")
}

/// A pending gate that names its subject in `meta`, requested by a person.
pub(crate) async fn gate_about(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    project: Option<Uuid>,
    meta: &Value,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, requested_by, project_id, meta)
         VALUES ($1, $2, 'gate', 'pending', $3, $4, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .bind(seeded.user_id)
    .bind(project)
    .bind(meta)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the gate")
}

/// The recorded maker is refused on `gate`, and an agent the record does not name decides it.
async fn the_maker_does_not_decide_and_another_agent_does(
    pg: &support::Pg,
    running: &support::Running,
    maker: &str,
    judge: &str,
    gate: Uuid,
    what: &str,
) {
    let (status, body) = decide(running, maker, gate, None).await;
    assert_eq!(status, 403, "{what}: {body}");
    assert_eq!(body["type"], "implementer_cannot_decide", "{what}: {body}");
    still_pending(pg, gate, what).await;
    let (status, body) = decide(running, judge, gate, None).await;
    assert_eq!(status, 200, "an independent agent after {what}: {body}");
}

/// Move the end date of a stored policy into the past. `approval_policies.set` refuses a past
/// date, so a test creates a valid row first and lets it age here.
pub(crate) async fn let_the_policy_end(pg: &support::Pg, seeded: &support::Seeded, gate: &str) {
    let aged = sqlx::query(
        "UPDATE approval_policy SET expires_at = now() - interval '1 hour'
          WHERE tenant_id = $1 AND action = $2",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .execute(&pg.super_pool)
    .await
    .expect("let the policy end");
    assert_eq!(aged.rows_affected(), 1, "one policy for {gate}");
}

/// Store a policy with an `auto` approver that is in force until tomorrow.
pub(crate) async fn auto_policy(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    approval: ApprovalRequirement,
    self_approval: SelfApproval,
) {
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the policy");
    store::approval_policy::set(
        &mut tx,
        seeded.tenant,
        &ApprovalPolicy {
            action: gate.to_owned(),
            approval,
            self_approval,
            approver_kind: ApproverKind::Auto,
            conditions: json!({"max_reverts": 0}),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::days(1)),
            required_decisions: 1,
        },
        Some(seeded.user_id),
    )
    .await
    .expect("store the policy");
    tx.commit().await.expect("commit the policy");
}

/// The owner and the author of the source a procedure was derived from do not decide its
/// publication when somebody else asked for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_owner_of_a_procedure_does_not_decide_its_publication() {
    let (pg, running, seeded) = fixture().await;
    let (maker_id, maker) = agent_account(&pg, &seeded, "maker-agent").await;
    let (_, judge) = agent_account(&pg, &seeded, "judge-agent").await;
    let (status, body) = ask_for_the_setting(&running, "procedures.publish").await;
    assert_eq!(status, 200, "{body}");
    let person = Some(seeded.user_id);
    for (key, what, owner, author) in [
        ("owned", "the owner of the source", Some(maker_id), person),
        (
            "authored",
            "the author of the source",
            person,
            Some(maker_id),
        ),
    ] {
        let procedure = derived_procedure(&pg, &running, &seeded, key, owner, author).await;
        let gate = publication_gate(&running, procedure).await;
        the_maker_does_not_decide_and_another_agent_does(&pg, &running, &maker, &judge, gate, what)
            .await;
    }

    // A source without an owner and an author names no maker, so a person decides.
    let procedure = derived_procedure(&pg, &running, &seeded, "nobody", None, None).await;
    let gate = publication_gate(&running, procedure).await;
    let (status, body) = decide(&running, &judge, gate, None).await;
    assert_eq!(status, 403, "no recorded maker: {body}");
    assert_eq!(body["type"], "human_only_gate", "{body}");
    still_pending(&pg, gate, "no recorded maker").await;
    let (status, body) = decide(&running, REVIEWER, gate, None).await;
    assert_eq!(status, 200, "a person decides it: {body}");
}

/// On every other gate kind that can be given to an agent role, the record of the gate's own
/// subject names its maker, and that agent does not decide.
/// @verify=AUTONOMY.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_recorded_maker_of_a_gates_subject_does_not_decide() {
    let (pg, running, seeded) = fixture().await;
    let (maker_id, maker) = agent_account(&pg, &seeded, "maker-agent").await;
    let (_, judge) = agent_account(&pg, &seeded, "judge-agent").await;
    let person = Some(seeded.user_id);
    let made = Some(maker_id);

    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Autonomy programme') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, 1) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tranche");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'AUTO-MAKERS', 'Autonomy makers', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let review = published_review(&pg, &seeded, "tranche-review", Some(project), made).await;
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title, owner_user_id)
         VALUES ($1, 'autonomy-process', 'Autonomy process', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(maker_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the process");
    let baseline: Uuid = sqlx::query_scalar(
        "INSERT INTO project_baseline (tenant_id, project_id, kind, snapshot, taken_by)
         VALUES ($1, $2, 'scope', '{}'::jsonb, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(maker_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the baseline");
    let exception: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_exception
             (tenant_id, accepting_owner_user_id, requested_by, reason, compensating_control,
              risk_level, expires_on)
         VALUES ($1, $2, $3, 'a deviation', 'a weekly review', 'low', CURRENT_DATE + 20)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(maker_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the exception");
    let eval: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action, created_by)
         VALUES ($1, 'autonomy eval', 'completions', 'completions.create', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(maker_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the eval");
    let charter = asset(
        &pg,
        &seeded,
        "charter",
        "draft",
        Some(project),
        made,
        person,
    )
    .await;
    let draft = asset(&pg, &seeded, "tool_draft", "draft", None, None, made).await;
    let card = card_made_by(&pg, &seeded, made, person).await;

    for (gate, project, meta) in [
        ("processes.publish", None, json!({"target": process})),
        (
            "tools.publish",
            None,
            json!({"target": draft, "draft_id": draft}),
        ),
        (
            "cards.archive",
            None,
            json!({"target": format!("card/{card}/archive")}),
        ),
        (
            "evals.retire",
            None,
            json!({"target": format!("eval/{eval}/retire")}),
        ),
        (
            "charter",
            Some(project),
            json!({"charter_asset_id": charter}),
        ),
        ("baseline", Some(project), json!({"baseline_id": baseline})),
        (
            "compliance_exception",
            None,
            json!({"subject_kind": "compliance_exception", "subject_id": exception}),
        ),
        (
            "tranches.review",
            None,
            tranche_review_meta(tranche, Some(review)),
        ),
    ] {
        let (status, body) = ask_for_the_setting(&running, gate).await;
        assert_eq!(status, 200, "{gate} can be given to an agent role: {body}");
        let approval = gate_about(&pg, &seeded, gate, project, &meta).await;
        the_maker_does_not_decide_and_another_agent_does(
            &pg, &running, &maker, &judge, approval, gate,
        )
        .await;

        // A gate whose record names no maker leaves the decision with a person.
        a_person_decides_and_the_agent_does_not(
            &pg,
            &running,
            &seeded,
            &judge,
            gate,
            "without a recorded maker",
        )
        .await;
    }
}

/// The record of these gate kinds names nobody as the maker of what they judge, so the engine
/// could not keep the maker from deciding: the setting is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_kind_without_a_recorded_maker_is_not_given_to_an_agent_role() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for gate in [
        "change",
        "design",
        "capabilities.publish",
        "decks.render",
        "produce.deck",
        "ops.k8s_scale",
        "benefits.unlink",
        "repositories.unlink",
        "channels.unbind",
        "authority.autonomy_set",
        "authority.halt_set",
    ] {
        the_setting_is_refused(&pg, &running, &seeded, &agent, gate).await;
    }
}

/// The setting exists for a fixed list of gates. For a benefit profile, a gate somebody made up, a
/// question and the review of a source it is not saved, and a row that is stored anyway gives an
/// agent nothing: a person decides, also where the record names who made the work.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_outside_the_list_is_not_given_to_an_agent_role() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let author = Some(review_author(&pg).await);
    let source = asset(&pg, &seeded, "sop_source", "draft", None, author, author).await;
    for (gate, meta) in [
        ("benefit_profile", json!({})),
        ("work_accepted", json!({})),
        ("design_choice", json!({})),
        ("procedures.review_source", json!({"draft_id": source})),
    ] {
        let (status, body) = ask_for_the_setting(&running, gate).await;
        assert_eq!(status, 422, "{gate}: {body}");
        assert_eq!(stored_policy(&pg, &seeded, gate).await, None, "{gate}");

        role_chosen(&pg, &seeded, gate, "quality").await;
        let card = card_made_by(&pg, &seeded, author, author).await;
        let approval = gate_about(&pg, &seeded, gate, None, &meta).await;
        sqlx::query("UPDATE approval SET card_id = $2 WHERE id = $1")
            .bind(approval)
            .bind(card)
            .execute(&pg.super_pool)
            .await
            .expect("put the gate on a card");
        let (status, body) = decide(&running, &agent, approval, None).await;
        assert_eq!(status, 403, "{gate}: {body}");
        assert_eq!(body["type"], "human_only_gate", "{gate}: {body}");
        still_pending(&pg, approval, gate).await;
        let (status, body) = decide(&running, REVIEWER, approval, None).await;
        assert_eq!(status, 200, "a person on {gate}: {body}");
    }
}

/// The engine and `approval_policies.set` know the same gates: each one on the list is accepted by
/// the action, and the engine refuses every other action of the registry and every other name.
/// @verify=AUTONOMY.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_engine_and_the_action_give_away_the_same_gates() {
    let (pg, running, seeded) = fixture().await;
    for gate in CAN_BE_GIVEN {
        let (status, body) = ask_for_the_setting(&running, gate).await;
        assert_eq!(status, 200, "{gate}: {body}");
        let stored = stored_policy(&pg, &seeded, gate).await;
        assert_eq!(stored.map(|row| row.0).as_deref(), Some("agent"), "{gate}");
    }
    let names = registry().names().into_iter();
    let differences: Vec<&str> = names
        .chain(CAN_BE_GIVEN)
        .chain([
            "change",
            "design",
            "card_done",
            "benefit_profile",
            "work_accepted",
            "design_choice",
            "eval_inputs",
            "no.such_gate",
            "",
        ])
        .filter(|name| {
            let given = store::approval_policy::agent_role_refusal(name).is_none();
            given != CAN_BE_GIVEN.contains(name)
        })
        .collect();
    assert!(differences.is_empty(), "{differences:?}");
}

/// Two of these gates have no record that shows the checks of the commit they judge, and what reads
/// the third counts a person's decision only: the setting is refused, and says why.
/// @verify=AUTONOMY.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_setting_that_its_gate_would_ignore_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for (gate, reason) in [
        ("card_done", "its evidence names no commit"),
        (
            "development_projects.deploy_gate",
            "no record says from which commit the image to deploy was built",
        ),
        ("kata.adopt", "counts a person's decision only"),
    ] {
        let (_, body) = ask_for_the_setting(&running, gate).await;
        assert!(
            body["errors"][0]["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains(reason)),
            "{gate}: {body}"
        );
        the_setting_is_refused(&pg, &running, &seeded, &agent, gate).await;
    }
}

/// A waiver does not take the place of a person's decision on a gate that stays with a person:
/// it is not saved, and one that is stored admits nothing.
/// @verify=AUTONOMY.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waiver_does_not_replace_a_persons_decision() {
    let (pg, running, seeded) = fixture().await;
    for (action, input) in [
        (
            "custom_fields.clear_value",
            json!({"card_id": Uuid::now_v7(), "custom_field_id": Uuid::now_v7()}),
        ),
        ("documents.delete", json!({"id": Uuid::now_v7()})),
    ] {
        let (status, body) = running
            .invoke(
                "approval_policies.set",
                TOKEN,
                json!({
                    "action": action,
                    "approval": "waived",
                    "self_approval": "forbidden",
                    "approver_kind": "auto",
                    "conditions": {"max_reverts": 0},
                    "expires_at": chrono::Utc::now() + chrono::Duration::days(1),
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{action}: {body}");
        assert_eq!(stored_policy(&pg, &seeded, action).await, None, "{action}");

        auto_policy(
            &pg,
            &seeded,
            action,
            ApprovalRequirement::Waived,
            SelfApproval::Forbidden,
        )
        .await;
        let (status, body) = running.invoke(action, TOKEN, input, None, None, None).await;
        assert_eq!(status, 403, "{action} with a stored waiver: {body}");
        assert_eq!(body["type"], "approval_required", "{action}: {body}");
    }
}

/// A person's waiver of a rule on such a gate is not the decision on it: the action that names it as
/// its approval is refused.
/// @verify=AUTONOMY.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_persons_waived_rule_does_not_replace_the_decision_on_the_gate() {
    let (_pg, running, _seeded) = fixture().await;
    for (action, input) in [
        (
            "custom_fields.clear_value",
            json!({"card_id": Uuid::now_v7(), "custom_field_id": Uuid::now_v7()}),
        ),
        ("documents.delete", json!({"id": Uuid::now_v7()})),
    ] {
        let (status, body) = waive(&running, REVIEWER, action, None).await;
        assert!(matches!(status, 200 | 201), "{action}: {status} {body}");
        let waived: Uuid = text(output(&body), "approval_id").parse().expect("a uuid");
        let (status, body) = running
            .invoke_approved(action, TOKEN, input, None, waived)
            .await;
        assert_eq!(status, 403, "{action} on the waived rule: {body}");
        assert_eq!(body["type"], "approval_wrong_target", "{action}: {body}");
    }
}

/// The same holds for a call through the tool broker, whose waiver is one for all destructive
/// tools: it does not cover a tool whose own action stays with a person.
/// @verify=AUTONOMY.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tool_waiver_does_not_replace_a_persons_decision() {
    let (pg, running, seeded) = fixture().await;
    let (status, body) = running
        .invoke("toolkits.publish", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, 'AUTO-TOOLS', 'Autonomy tools') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the run");
    let toolkit: Uuid =
        sqlx::query_scalar("SELECT id FROM toolkit WHERE tenant_id = $1 AND key = 'erp'")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the published erp toolkit");
    // The shipped tool is of the class `spend`; the broker asks for its approval on the class
    // `destructive`, which a toolkit's author chooses.
    sqlx::query(
        "UPDATE tool SET effect = 'destructive'
          WHERE tenant_id = $1 AND toolkit_id = $2 AND key = 'payment_refund'",
    )
    .bind(seeded.tenant_id)
    .bind(toolkit)
    .execute(&pg.super_pool)
    .await
    .expect("class the tool as destructive");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
         VALUES ($1, $2, $3, 'destructive', true)",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .bind(toolkit)
    .execute(&pg.super_pool)
    .await
    .expect("bind the toolkit to the run");
    auto_policy(
        &pg,
        &seeded,
        "tools.call",
        ApprovalRequirement::Waived,
        SelfApproval::Forbidden,
    )
    .await;

    let (status, body) = running
        .invoke(
            "tools.call",
            TOKEN,
            json!({
                "run_id": run,
                "tool": "erp.payment_refund",
                "input": {"payment_id": Uuid::now_v7(), "amount_minor": 100, "run_id": run},
            }),
            None,
            Some("autonomy-tool-waiver"),
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "approval_required", "{body}");
}

/// The makers that a run and a project name: the agent the run executes as, the owner of the
/// closure asset, and the assignee of a card of the project that closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_makers_a_run_and_a_project_name_do_not_decide() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (maker_id, maker) = agent_account(&pg, &seeded, "maker-agent").await;
    let (judge_id, judge) = agent_account(&pg, &seeded, "judge-agent").await;
    for gate in ["baseline", "closure"] {
        role_chosen(&pg, &seeded, gate, "quality").await;
    }

    let builder = run_agent(&pg, &seeded, "autonomy.builder").await;
    let gate = gate_on_a_run(&pg, &seeded, "baseline", seeded.user_id, seeded.user_id).await;
    judges_a_baseline(&pg, &seeded, gate).await;
    sqlx::query(
        "UPDATE run SET capability_agent_id = $2, capability_id = $3
          WHERE id = (SELECT run_id FROM approval WHERE id = $1)",
    )
    .bind(gate)
    .bind(builder.configured)
    .bind(builder.capability)
    .execute(&pg.super_pool)
    .await
    .expect("the run executes as the agent");
    let refused = decide_as_agent(&pg, &seeded, builder.account, gate)
        .await
        .expect_err("the agent the run executes as does not decide");
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "implementer_cannot_decide");
    still_pending(&pg, gate, "the run's agent").await;
    decide_as_agent(&pg, &seeded, judge_id, gate)
        .await
        .expect("an agent the run does not name decides");

    // The owner of the closure asset.
    let gate = reopen_closure_gate(&pg, &project).await;
    let owned = sqlx::query(
        "UPDATE governed_asset SET owner_user_id = $2
          WHERE id = (SELECT (meta->>'closure_asset_id')::uuid FROM approval WHERE id = $1)",
    )
    .bind(gate)
    .bind(maker_id)
    .execute(&pg.super_pool)
    .await
    .expect("name the asset's owner");
    assert_eq!(owned.rows_affected(), 1, "the gate names its closure asset");
    let (status, body) = decide(&running, &maker, gate, None).await;
    assert_eq!(status, 403, "the owner of the closure asset: {body}");
    assert_eq!(body["type"], "implementer_cannot_decide", "{body}");
    still_pending(&pg, gate, "the owner of the closure asset").await;

    // The assignee of a card of the project, and nothing else on the record.
    sqlx::query(
        "UPDATE governed_asset SET owner_user_id = $2
          WHERE id = (SELECT (meta->>'closure_asset_id')::uuid FROM approval WHERE id = $1)",
    )
    .bind(gate)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("give the asset back");
    let project_id: Uuid = project.parse().expect("the project's id");
    card_on(&pg, &seeded, project_id, Some(maker_id), None).await;
    let (status, body) = decide(&running, &maker, gate, None).await;
    assert_eq!(status, 403, "the assignee of a card of the project: {body}");
    assert_eq!(body["type"], "implementer_cannot_decide", "{body}");
    still_pending(&pg, gate, "the assignee of a card of the project").await;

    // The agent that another run on the project executed as.
    run_executed_by(&pg, &seeded, project_id, &builder).await;
    let refused = decide_as_agent(&pg, &seeded, builder.account, gate)
        .await
        .expect_err("the agent of a run on the project does not decide its closure");
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "implementer_cannot_decide");
    still_pending(&pg, gate, "the agent of a run on the project").await;

    let (status, body) = decide(&running, &judge, gate, None).await;
    assert_eq!(status, 200, "an independent agent: {body}");
}

/// An agent role decides a tranche review only when its gate names the published review document of
/// that tranche, written by an account on the record that neither asks for the gate nor decides it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tranche_review_is_decided_by_an_agent_only_on_the_review_its_gate_names() {
    let (pg, running, seeded) = fixture().await;
    let gate_name = "tranches.review";
    role_chosen(&pg, &seeded, gate_name, "quality").await;
    let (maker_id, maker) = agent_account(&pg, &seeded, "maker-agent").await;
    let (judge_id, judge) = agent_account(&pg, &seeded, "judge-agent").await;
    let author = Some(review_author(&pg).await);
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Two tranches') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme");
    let mut tranches: Vec<(Uuid, Uuid)> = Vec::new();
    for number in [1, 2] {
        let tranche: Uuid = sqlx::query_scalar(
            "INSERT INTO programme_tranche (tenant_id, programme_id, number)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(programme)
        .bind(number)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the tranche");
        let project: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id, tranche_id)
             VALUES ($1, $2, 'The work of a tranche', $3, $4) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("TRANCHE-WORK-{number}"))
        .bind(programme)
        .bind(tranche)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the project");
        tranches.push((tranche, project));
    }
    let [(earlier, earlier_project), (tranche, project)] = tranches[..] else {
        panic!("two tranches");
    };
    let recorded = published_review(&pg, &seeded, "tranche-review", None, author).await;
    sqlx::query(
        "INSERT INTO programme_tranche_review
             (tenant_id, tranche_id, decision, evidence, reviewed_by, document_id)
         VALUES ($1, $2, 'continue', '{\"note\": \"the earlier tranche\"}', $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(earlier)
    .bind(seeded.user_id)
    .bind(recorded)
    .execute(&pg.super_pool)
    .await
    .expect("record the review of the earlier tranche");
    let of_the_earlier = published_review(
        &pg,
        &seeded,
        "tranche-review",
        Some(earlier_project),
        author,
    )
    .await;
    let labelled = published_review(&pg, &seeded, "tranche-review", None, author).await;
    change_the_review(&pg, labelled, "unit = 'tranche-1'").await;
    let draft = published_review(&pg, &seeded, "tranche-review", Some(project), author).await;
    change_the_review(&pg, draft, "published_at = NULL, published_by = NULL").await;
    let anonymous = published_review(&pg, &seeded, "tranche-review", Some(project), None).await;
    let other = published_review(&pg, &seeded, "closure-review", Some(project), author).await;
    let by_another = published_review(&pg, &seeded, "tranche-review", None, author).await;
    let mut another_call = tranche_review_meta(tranche, Some(by_another));
    another_call["proposed_input"]["id"] = json!(earlier);

    for (what, meta) in [
        ("no document", tranche_review_meta(tranche, None)),
        (
            "the recorded review of an earlier tranche",
            tranche_review_meta(tranche, Some(recorded)),
        ),
        (
            "a review from the project of an earlier tranche",
            tranche_review_meta(tranche, Some(of_the_earlier)),
        ),
        (
            "a review of another tranche by its unit",
            tranche_review_meta(tranche, Some(labelled)),
        ),
        ("a draft", tranche_review_meta(tranche, Some(draft))),
        (
            "a review without an author on the record",
            tranche_review_meta(tranche, Some(anonymous)),
        ),
        (
            "a document of another category",
            tranche_review_meta(tranche, Some(other)),
        ),
        ("the input of another tranche", another_call),
    ] {
        let what = format!("the gate names {what}");
        // A card with a maker of its own does not stand in for the review.
        let card = card_made_by(&pg, &seeded, author, None).await;
        let gate = gate_about(&pg, &seeded, gate_name, None, &meta).await;
        sqlx::query("UPDATE approval SET card_id = $2 WHERE id = $1")
            .bind(gate)
            .bind(card)
            .execute(&pg.super_pool)
            .await
            .expect("put the gate on a card");
        names_no_maker(&running, &pg, &judge, gate, &what).await;
        let (status, body) = decide(&running, REVIEWER, gate, None).await;
        assert_eq!(status, 200, "a person, {what}: {body}");
    }

    // A review without a project has an author as well.
    let own = published_review(&pg, &seeded, "tranche-review", None, Some(maker_id)).await;
    let gate = gate_about(
        &pg,
        &seeded,
        gate_name,
        None,
        &tranche_review_meta(tranche, Some(own)),
    )
    .await;
    the_maker_does_not_decide_and_another_agent_does(
        &pg,
        &running,
        &maker,
        &judge,
        gate,
        "the author of a review without a project",
    )
    .await;
    let rows = decision_rows(&pg, gate).await;
    assert_eq!(rows[0]["approver_id"], judge_id.to_string(), "{rows:?}");
    assert_eq!(
        rows[0]["via"]["review_document"]["id"],
        own.to_string(),
        "the decision keeps the review it judged: {rows:?}"
    );

    // Nor does the agent that a run on a project of the tranche executed as.
    let builder = run_agent(&pg, &seeded, "autonomy.builder").await;
    run_executed_by(&pg, &seeded, project, &builder).await;
    let meta = tranche_review_meta(tranche, Some(by_another));
    let gate = gate_about(&pg, &seeded, gate_name, None, &meta).await;
    let refused = decide_as_agent(&pg, &seeded, builder.account, gate)
        .await
        .expect_err("the agent of a run on the tranche's project does not decide");
    assert_eq!(refused.code, "implementer_cannot_decide");
    still_pending(&pg, gate, "the agent of a run in the tranche").await;
}

/// The maker of a closure is known by the project's own current review: not by a review of another
/// project, one that is withdrawn, unpublished or replaced, a card elsewhere, or a run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_is_decided_by_an_agent_only_on_the_projects_current_review() {
    let (pg, running, seeded) = fixture().await;
    let (_, judge) = agent_account(&pg, &seeded, "judge-agent").await;
    let author = Some(review_author(&pg).await);
    let builder = run_agent(&pg, &seeded, "autonomy.builder").await;
    let category = "closure-review";
    for gate_name in ["closure", "projects.close", "pm.close"] {
        role_chosen(&pg, &seeded, gate_name, "quality").await;
        for what in [
            "a review of another project",
            "a gate of another project",
            "a withdrawn review",
            "a draft",
            "a review that the requester replaced",
            "a card of another project",
            "a run",
        ] {
            let gate = closing_gate(&pg, &seeded, gate_name, None).await;
            let project: Uuid = sqlx::query_scalar("SELECT project_id FROM approval WHERE id = $1")
                .bind(gate)
                .fetch_one(&pg.super_pool)
                .await
                .expect("the gate's project");
            let elsewhere = card_made_by(&pg, &seeded, author, author).await;
            let other: Uuid = sqlx::query_scalar(
                "SELECT b.project_id FROM card c JOIN board b ON b.id = c.board_id
                  WHERE c.id = $1",
            )
            .bind(elsewhere)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the other project");
            match what {
                "a review of another project" => {
                    published_review(&pg, &seeded, category, Some(other), author).await;
                }
                "a gate of another project" => {
                    published_review(&pg, &seeded, category, Some(other), author).await;
                    sqlx::query("UPDATE approval SET project_id = $2 WHERE id = $1")
                        .bind(gate)
                        .bind(other)
                        .execute(&pg.super_pool)
                        .await
                        .expect("file the gate under the other project");
                }
                "a withdrawn review" => {
                    let review =
                        published_review(&pg, &seeded, category, Some(project), author).await;
                    change_the_review(&pg, review, "status = 'deleted'").await;
                }
                "a draft" => {
                    let review =
                        published_review(&pg, &seeded, category, Some(project), author).await;
                    change_the_review(&pg, review, "published_at = NULL, published_by = NULL")
                        .await;
                }
                "a review that the requester replaced" => {
                    published_review(&pg, &seeded, category, Some(project), author).await;
                    let asked = Some(seeded.user_id);
                    published_review(&pg, &seeded, category, Some(project), asked).await;
                }
                "a card of another project" => {
                    sqlx::query("UPDATE approval SET card_id = $2 WHERE id = $1")
                        .bind(gate)
                        .bind(elsewhere)
                        .execute(&pg.super_pool)
                        .await
                        .expect("put the gate on the card");
                }
                _ => run_executed_by(&pg, &seeded, project, &builder).await,
            }
            let what = format!("{gate_name}, the record has only {what}");
            names_no_maker(&running, &pg, &judge, gate, &what).await;
            let (status, body) = decide(&running, REVIEWER, gate, None).await;
            assert_eq!(status, 200, "a person, {what}: {body}");
        }
    }
}

/// The project that a gate of [`closing_gate`] is about, as work of the tranche it reviews.
pub(crate) async fn work_of_the_gate(pg: &support::Pg, gate: Uuid) -> Uuid {
    sqlx::query_scalar(
        "UPDATE project p SET tranche_id = t.id
           FROM approval a, programme_tranche t
          WHERE a.id = $1 AND t.programme_id = p.programme_id
            AND (p.id = a.project_id OR a.meta->>'target' = 'tranche/' || t.id || '/review')
         RETURNING p.id",
    )
    .bind(gate)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the gate's project")
}

/// An agent that started a run on the work a closing gate judges does not decide it. The starter of
/// a run does not make the maker known, and a person who started one decides as before.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_that_started_a_run_on_the_work_does_not_decide_its_closing() {
    let (pg, running, seeded) = fixture().await;
    let (starter_id, starter) = agent_account(&pg, &seeded, "starter-agent").await;
    let (_, judge) = agent_account(&pg, &seeded, "judge-agent").await;
    let person = support::reviewer_id(&pg).await;
    let author = review_author(&pg).await;
    for gate_name in store::approval::CLOSURE_GATES {
        role_chosen(&pg, &seeded, gate_name, "quality").await;

        let gate = closing_gate(&pg, &seeded, gate_name, None).await;
        let project = work_of_the_gate(&pg, gate).await;
        for who in [starter_id, person] {
            run_started_by(&pg, &seeded, project, who).await;
        }
        let what = format!("{gate_name}, the record has only who started a run");
        names_no_maker(&running, &pg, &judge, gate, &what).await;
        let (status, body) = decide(&running, REVIEWER, gate, None).await;
        assert_eq!(
            status, 200,
            "{gate_name}, a person who started a run: {body}"
        );

        let gate = closing_gate(&pg, &seeded, gate_name, Some(author)).await;
        let project = work_of_the_gate(&pg, gate).await;
        run_started_by(&pg, &seeded, project, starter_id).await;
        the_maker_does_not_decide_and_another_agent_does(
            &pg,
            &running,
            &starter,
            &judge,
            gate,
            &format!("{gate_name}, who started a run"),
        )
        .await;
    }
}

/// An agent whose own run is on another project judges the work: the record keeps an agent from
/// deciding by the project of its runs, and says nothing about what a run was for.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_that_runs_on_another_project_decides() {
    let (pg, _running, seeded) = fixture().await;
    let judge = run_agent(&pg, &seeded, "autonomy.judge").await;
    let builder = run_agent(&pg, &seeded, "autonomy.builder").await;
    let author = review_author(&pg).await;
    let elsewhere: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, 'QUALITY-OFFICE', 'The quality office') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the judging project");
    run_executed_by(&pg, &seeded, elsewhere, &judge).await;
    for gate_name in store::approval::CLOSURE_GATES {
        role_chosen(&pg, &seeded, gate_name, "quality").await;
        let gate = closing_gate(&pg, &seeded, gate_name, Some(author)).await;
        let project = work_of_the_gate(&pg, gate).await;
        run_executed_by(&pg, &seeded, project, &builder).await;
        let refused = decide_as_agent(&pg, &seeded, builder.account, gate)
            .await
            .expect_err("the agent of a run on the work does not decide");
        assert_eq!(refused.code, "implementer_cannot_decide", "{gate_name}");
        still_pending(&pg, gate, gate_name).await;
        decide_as_agent(&pg, &seeded, judge.account, gate)
            .await
            .unwrap_or_else(|error| panic!("{gate_name}: {} — {}", error.code, error.detail));
    }
}

/// An agent's decision on a closure is about the review that was current then. A review published
/// or changed since needs a new decision; a person's decision keeps its own rule.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_close_relies_on_an_agents_decision_while_its_review_is_current() {
    for gate_name in ["closure", "projects.close"] {
        let (pg, running, seeded) = fixture().await;
        let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
        let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
        role_chosen(&pg, &seeded, gate_name, "quality").await;
        reviewed_by_another(&pg, &project).await;
        let of_the_close = || async {
            let input = json!({
                "gate": "projects.close", "kind": "action", "action": "projects.close",
                "input": {"id": project},
                "evidence_waiver_reason": "the subject is the target",
            });
            let (status, body) = running
                .invoke("approvals.request", TOKEN, input, None, None, None)
                .await;
            assert_eq!(status, 200, "ask for the close: {body}");
            let gate: Uuid = text(output(&body), "id").parse().expect("the gate's id");
            gate
        };
        let (judged, approval) = if gate_name == "closure" {
            let approval = close_approval(&pg, &running, &seeded, &project).await;
            (reopen_closure_gate(&pg, &project).await, approval)
        } else {
            let gate = of_the_close().await;
            (gate, gate)
        };
        let (status, body) = decide(&running, &agent, judged, None).await;
        assert_eq!(status, 200, "{gate_name}: {body}");

        let newer = sqlx::query(
            "INSERT INTO document (tenant_id, project_id, title, category, body, content_hash,
                                   created_by, published_at, published_by)
             SELECT tenant_id, project_id, title, category, body, content_hash,
                    created_by, now(), published_by
               FROM document
              WHERE project_id = $1::uuid AND category = 'closure-review'",
        )
        .bind(&project)
        .execute(&pg.super_pool)
        .await
        .expect("publish a newer closure review");
        assert_eq!(newer.rows_affected(), 1);
        let (status, body) = close_with(&running, &project, approval).await;
        assert_eq!(status, 409, "{gate_name}, a newer review: {body}");
        assert_eq!(
            body["type"], "closure_document_stale",
            "{gate_name}: {body}"
        );
        assert_eq!(project_status(&running, &project).await, "active");

        // A new decision on the newer review carries the close.
        let (judged, approval) = if gate_name == "closure" {
            let gate = close_request(&running, &project, &delegation).await;
            (gate.parse().expect("the new closure gate"), approval)
        } else {
            let gate = of_the_close().await;
            (gate, gate)
        };
        let (status, body) = decide(&running, &agent, judged, None).await;
        assert_eq!(status, 200, "{gate_name}, the newer review: {body}");
        let (status, body) = close_with(&running, &project, approval).await;
        assert_eq!(status, 200, "{gate_name}, decided again: {body}");
        assert_eq!(project_status(&running, &project).await, "closed");
    }
}

/// `approvals.decide` by an account of the kind agent, called on the registry itself.
pub(crate) async fn decide_as_agent(
    pg: &support::Pg,
    seeded: &support::Seeded,
    agent: Uuid,
    approval: Uuid,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: "approvals.decide".to_owned(),
            input: json!({"approval_id": approval, "decision": "approve"}),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: agent,
            actor_kind: "agent".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some("rid-agent-autonomy".to_owned()),
            trace_id: Some("trace-agent-autonomy".to_owned()),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None::<UsageContext>,
        },
    )
    .await
}

/// The gates that stay with a person are exactly the ones the approved change covers: each has
/// its phrase, no action of the registry is on the list without one, and an agent decides none
/// of them, also not under a delegation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_gate_that_stays_with_a_person_is_covered_by_the_change() {
    let always_person = store::approval_policy::always_person;
    for (gate, phrase) in FIXED_GATES {
        assert!(always_person(gate), "{gate} stays with a person: {phrase}");
    }
    // Every difference is reported at once, in both directions.
    let differences: Vec<&str> = registry()
        .names()
        .into_iter()
        .filter(|name| {
            let covered = FIXED_GATES.iter().any(|(gate, _)| gate == name)
                || DELETIONS_WITHOUT_A_GATE.contains(name);
            always_person(name) != covered
        })
        .collect();
    assert!(differences.is_empty(), "{differences:?}");

    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for (gate, phrase) in FIXED_GATES {
        role_chosen(&pg, &seeded, gate, "governance").await;
        let approval = gate_for(&pg, &seeded, gate, seeded.user_id, None).await;
        for delegation in [None, Some(delegation.as_str())] {
            let (status, body) = decide(&running, &agent, approval, delegation).await;
            assert_eq!(status, 403, "{gate}, {phrase}: {body}");
            assert_eq!(body["type"], "human_only_gate", "{gate}: {body}");
            still_pending(&pg, approval, gate).await;
        }
    }
}

/// The change leaves other gates as they were in a tenant that chose nothing: a decision under an
/// owner's delegation is a rule's and is accepted, and an agent without one is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delegated_decision_outside_the_fixed_gates_is_accepted_as_before() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for gate in DELEGATED_AS_BEFORE {
        assert_eq!(stored_policy(&pg, &seeded, gate).await, None, "{gate}");
        a_person_decides_and_the_agent_does_not(
            &pg,
            &running,
            &seeded,
            &agent,
            gate,
            "without a delegation",
        )
        .await;
        let approval = gate_for(&pg, &seeded, gate, seeded.user_id, None).await;
        let (status, body) = decide(&running, &agent, approval, Some(&delegation)).await;
        assert_eq!(status, 200, "{gate} under a delegation: {body}");
        let rows = decision_rows(&pg, approval).await;
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0]["decided_by_kind"], "rule", "{gate}: {rows:?}");
        assert_eq!(
            rows[0]["via"]["agent_role"],
            Value::Null,
            "{gate}: {rows:?}"
        );
    }
}

/// A setting applies until its end date: a policy with an `auto` approver admits a rule's
/// decision while it is in force, and from its end date a person decides.
///
/// `approvals.decide` records a rule's decision only under a delegation, which does not need the
/// policy, so this one goes to the one decision writer behind every action.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rule_decides_until_the_end_date_of_the_setting() {
    let (pg, running, seeded) = fixture().await;
    let gate = "development_projects.merge_gate";
    let rule = support::reviewer_id(&pg).await;
    auto_policy(
        &pg,
        &seeded,
        gate,
        ApprovalRequirement::Required,
        SelfApproval::Forbidden,
    )
    .await;
    for ended in [false, true] {
        if ended {
            let_the_policy_end(&pg, &seeded, gate).await;
        }
        let approval = gate_for(&pg, &seeded, gate, seeded.user_id, None).await;
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the decision");
        let decided = store::approval::record_decision_tx(
            &mut tx,
            seeded.tenant,
            approval,
            &Decision {
                approver_id: rule,
                kind: DecisionKind::Approve,
                note: "the conditions are met".to_owned(),
                decided_by_kind: DeciderKind::Rule,
                via: None,
                item_decisions: None,
            },
            false,
        )
        .await;
        if ended {
            assert!(
                matches!(
                    decided,
                    Err(store::ApprovalStoreError::HumanOnlyGate { .. })
                ),
                "after the end date a person decides: {decided:?}"
            );
            tx.rollback().await.expect("roll back");
            still_pending(&pg, approval, "after the end date").await;
            let (status, body) = decide(&running, REVIEWER, approval, None).await;
            assert_eq!(status, 200, "a person: {body}");
        } else {
            decided.expect("the setting is in force");
            tx.commit().await.expect("commit the decision");
            assert_eq!(gate_status(&pg, approval).await, "approved");
        }
    }
}

/// A setting applies until its end date: from then on an agent role no longer decides, and a
/// person does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_role_decides_until_the_end_date_of_the_setting() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let (status, body) = ask_for_the_setting(&running, "closure").await;
    assert_eq!(status, 200, "{body}");
    let gate = closing_gate(&pg, &seeded, "closure", Some(review_author(&pg).await)).await;
    let (status, body) = decide(&running, &agent, gate, None).await;
    assert_eq!(status, 200, "the setting stands: {body}");

    // The action saves an agent's setting without an end date; the reader is strict on a row
    // that has one.
    let_the_policy_end(&pg, &seeded, "closure").await;
    a_person_decides_and_the_agent_does_not(
        &pg,
        &running,
        &seeded,
        &agent,
        "closure",
        "after the end date",
    )
    .await;
}

/// A setting applies until its end date: the only person of a tenant decides a gate they asked
/// for while the policy that allows it is in force, and not after.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_requester_decides_until_the_end_date_of_the_setting() {
    let (pg, running, seeded) = fixture().await;
    sqlx::query("DELETE FROM membership WHERE tenant_id = $1 AND user_id <> $2")
        .bind(seeded.tenant_id)
        .bind(seeded.user_id)
        .execute(&pg.super_pool)
        .await
        .expect("leave one person in the tenant");
    let gate = "development_projects.merge_gate";
    auto_policy(
        &pg,
        &seeded,
        gate,
        ApprovalRequirement::Required,
        SelfApproval::Allowed,
    )
    .await;
    let approval = gate_for(&pg, &seeded, gate, seeded.user_id, None).await;
    let (status, body) = decide(&running, TOKEN, approval, None).await;
    assert_eq!(status, 200, "the setting is in force: {body}");

    let_the_policy_end(&pg, &seeded, gate).await;
    let approval = gate_for(&pg, &seeded, gate, seeded.user_id, None).await;
    let (status, body) = decide(&running, TOKEN, approval, None).await;
    assert_eq!(status, 409, "after the end date: {body}");
    still_pending(&pg, approval, "after the end date").await;
}

/// What can happen to a setting that gave a gate to the quality role, after an agent decided.
pub(crate) const CHANGES_TO_THE_SETTING: [&str; 4] = [
    "the gate is a person's again",
    "the row is gone",
    "the end date has passed",
    "the gate was given to another role",
];

/// Replace the tenant's setting for `gate` by what `change` names ([`CHANGES_TO_THE_SETTING`]).
pub(crate) async fn change_the_setting(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    change: &str,
) {
    no_setting(pg, seeded, gate).await;
    match change {
        "the gate is a person's again" => policy_names(pg, seeded, gate, "human").await,
        "the row is gone" => {}
        "the end date has passed" => {
            role_chosen(pg, seeded, gate, "quality").await;
            let_the_policy_end(pg, seeded, gate).await;
        }
        "the gate was given to another role" => role_chosen(pg, seeded, gate, "release").await,
        other => panic!("no such change: {other}"),
    }
}

/// Give `gate` to the quality role, in a row without the traces of an earlier one.
pub(crate) async fn restore_the_setting(pg: &support::Pg, seeded: &support::Seeded, gate: &str) {
    no_setting(pg, seeded, gate).await;
    role_chosen(pg, seeded, gate, "quality").await;
}

async fn no_setting(pg: &support::Pg, seeded: &support::Seeded, gate: &str) {
    sqlx::query("DELETE FROM approval_policy WHERE tenant_id = $1 AND action = $2")
        .bind(seeded.tenant_id)
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("remove the setting");
}

/// Each closing gate that the tenant gave to an agent role is approved and rejected by an agent,
/// in its own name or as a rule under its delegation. Without the setting neither is accepted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closing_gate_given_to_an_agent_role_is_approved_and_rejected_by_it() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (agent_id, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let author = review_author(&pg).await;
    for gate_name in store::approval::CLOSURE_GATES {
        for given in [false, true] {
            if given {
                role_chosen(&pg, &seeded, gate_name, "quality").await;
            }
            for (delegated, kind) in [(false, "agent"), (true, "rule")] {
                for (decision, outcome) in [("approve", "approved"), ("reject", "rejected")] {
                    let what = format!("{decision} {gate_name} as {kind}, given: {given}");
                    let gate = closing_gate(&pg, &seeded, gate_name, Some(author)).await;
                    let mut input = json!({
                        "approval_id": gate, "decision": decision, "note": "the evidence was read",
                    });
                    if delegated {
                        input["delegation_ref"] = json!(delegation);
                    }
                    let (status, body) = running
                        .invoke("approvals.decide", &agent, input, None, None, None)
                        .await;
                    if !given {
                        assert_eq!(status, 403, "{what}: {body}");
                        assert_eq!(body["type"], "human_only_gate", "{what}: {body}");
                        still_pending(&pg, gate, &what).await;
                        continue;
                    }
                    assert_eq!(status, 200, "{what}: {body}");
                    assert_eq!(gate_status(&pg, gate).await, outcome, "{what}");
                    let rows = decision_rows(&pg, gate).await;
                    assert_eq!(rows.len(), 1, "{what}: {rows:?}");
                    assert_eq!(rows[0]["approver_id"], agent_id.to_string(), "{what}");
                    assert_eq!(rows[0]["decided_by_kind"], kind, "{what}");
                    assert_eq!(rows[0]["via"]["agent_role"], "quality", "{what}");
                }
            }
        }
    }
}

/// An agent role decides a closing gate only when the record names a maker of the work besides who
/// asked for it and who owns the closure asset. The refusal says that, and a person decides.
/// @verify=AUTONOMY.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closing_gate_whose_record_names_no_maker_is_a_persons() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (agent_id, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let owner = review_author(&pg).await;
    for gate_name in store::approval::CLOSURE_GATES {
        role_chosen(&pg, &seeded, gate_name, "quality").await;
        for (what, author, owner) in [
            ("nobody", None, None),
            ("only the requester", Some(seeded.user_id), None),
            ("only the owner of the closure asset", None, Some(owner)),
        ] {
            let what = format!("{gate_name}, the record names {what}");
            let gate = closing_gate(&pg, &seeded, gate_name, author).await;
            if owner.is_some() {
                let closure = asset(&pg, &seeded, "closure", "draft", None, owner, None).await;
                sqlx::query(
                    "UPDATE approval
                        SET meta = meta || jsonb_build_object('closure_asset_id', $2::text)
                      WHERE id = $1",
                )
                .bind(gate)
                .bind(closure.to_string())
                .execute(&pg.super_pool)
                .await
                .expect("name the closure asset");
            }
            for decision in ["approve", "reject"] {
                for delegated in [false, true] {
                    let mut input = json!({
                        "approval_id": gate, "decision": decision, "note": "the evidence was read",
                    });
                    if delegated {
                        input["delegation_ref"] = json!(delegation);
                    }
                    let (status, body) = running
                        .invoke("approvals.decide", &agent, input, None, None, None)
                        .await;
                    assert_eq!(status, 403, "{what}, {decision}: {body}");
                    assert_eq!(body["type"], "human_only_gate", "{what}: {body}");
                    assert!(
                        body.to_string().contains("names no maker of the work"),
                        "{what}: {body}"
                    );
                    still_pending(&pg, gate, &what).await;
                }
            }
            let (status, body) = decide(&running, REVIEWER, gate, None).await;
            assert_eq!(status, 200, "a person, {what}: {body}");
            let rows = decision_rows(&pg, gate).await;
            assert_eq!(rows.len(), 1, "{what}: {rows:?}");
            assert_eq!(rows[0]["decided_by_kind"], "human", "{what}: {rows:?}");
        }

        // The same gate with a review by another account.
        let gate = closing_gate(&pg, &seeded, gate_name, Some(owner)).await;
        let (status, body) = decide(&running, &agent, gate, None).await;
        assert_eq!(status, 200, "{gate_name}, a review by another: {body}");
        let rows = decision_rows(&pg, gate).await;
        assert_eq!(rows[0]["approver_id"], agent_id.to_string(), "{rows:?}");
        assert_eq!(rows[0]["decided_by_kind"], "agent", "{rows:?}");
    }
}

/// A standalone project closes on the `projects.close` approval alone. Without a closure review a
/// person gives it; with a review by another account the agent role the tenant chose may.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_standalone_close_needs_a_review_before_an_agent_role_may_decide_it() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    role_chosen(&pg, &seeded, "projects.close", "quality").await;
    for reviewed in [false, true] {
        let (status, body) = running
            .invoke(
                "projects.create",
                TOKEN,
                json!({"title": "Standalone", "project_type_code": "delivery"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        let project = text(output(&body), "id");
        if reviewed {
            publish_closure_review(&pg, seeded.tenant, &running, &project, "None.").await;
            reviewed_by_another(&pg, &project).await;
        }
        let (status, body) = running
            .invoke(
                "approvals.request",
                TOKEN,
                json!({
                    "gate": "projects.close",
                    "kind": "action",
                    "action": "projects.close",
                    "input": {"id": project},
                    "evidence_waiver_reason": "the subject is the target",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "ask for the close: {body}");
        let gate: Uuid = text(output(&body), "id").parse().expect("the gate's id");

        let (status, body) = decide(&running, &agent, gate, None).await;
        if reviewed {
            assert_eq!(status, 200, "a review by another account: {body}");
        } else {
            assert_eq!(status, 403, "without a review: {body}");
            assert_eq!(body["type"], "human_only_gate", "{body}");
            assert!(
                body.to_string().contains("names no maker of the work"),
                "{body}"
            );
            still_pending(&pg, gate, "without a review").await;
            let (status, body) = decide(&running, REVIEWER, gate, None).await;
            assert_eq!(status, 200, "a person: {body}");
        }
        let (status, body) = close_with(&running, &project, gate).await;
        assert_eq!(status, 200, "reviewed: {reviewed}: {body}");
        assert_eq!(project_status(&running, &project).await, "closed");
    }
}

/// A decision keeps the setting it relied on: the gate, the role, who set it, when, and whether and
/// when it ends. A later change or withdrawal does not touch it, and a caller cannot supply it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_decision_keeps_the_setting_it_relied_on() {
    let (pg, running, seeded) = fixture().await;
    let (agent_id, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let author = review_author(&pg).await;
    for dated in [false, true] {
        restore_the_setting(&pg, &seeded, "closure").await;
        if dated {
            sqlx::query(
                "UPDATE approval_policy SET expires_at = now() + interval '1 day'
                  WHERE tenant_id = $1 AND action = 'closure'",
            )
            .bind(seeded.tenant_id)
            .execute(&pg.super_pool)
            .await
            .expect("give the setting an end date");
        }
        let (set_at, ends): (
            chrono::DateTime<chrono::Utc>,
            Option<chrono::DateTime<chrono::Utc>>,
        ) = sqlx::query_as(
            "SELECT updated_at, expires_at FROM approval_policy
              WHERE tenant_id = $1 AND action = 'closure'",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the setting");
        let time = |at: chrono::DateTime<chrono::Utc>| {
            at.to_rfc3339_opts(chrono::SecondsFormat::Micros, true)
        };
        let mut expected = json!({
            "gate": "closure",
            "role": "quality",
            "set_by": seeded.user_id,
            "set_by_person": "yes",
            "set_at": time(set_at),
            "expires": "never",
        });
        if let Some(ends) = ends {
            expected["expires"] = json!("on_date");
            expected["expires_at"] = json!(time(ends));
        }

        let gate = closing_gate(&pg, &seeded, "closure", Some(author)).await;
        let (status, body) = decide(&running, &agent, gate, None).await;
        assert_eq!(status, 200, "{body}");
        for change in CHANGES_TO_THE_SETTING {
            let rows = decision_rows(&pg, gate).await;
            assert_eq!(rows[0]["via"]["agent_setting"], expected, "before {change}");
            change_the_setting(&pg, &seeded, "closure", change).await;
        }
        let rows = decision_rows(&pg, gate).await;
        assert_eq!(
            rows[0]["via"]["agent_setting"], expected,
            "after the changes"
        );
    }

    // What the caller puts in the decision's own surface document is not the setting: the writer
    // replaces it for an agent and drops it for a person.
    restore_the_setting(&pg, &seeded, "closure").await;
    let claimed = json!({
        "channel": "web", "agent_role": "release", "agent_setting": {"role": "release"},
        "review_document": {"id": "claimed"},
    });
    for (approver, kind) in [
        (agent_id, DeciderKind::Agent),
        (support::reviewer_id(&pg).await, DeciderKind::Human),
    ] {
        let gate = closing_gate(&pg, &seeded, "closure", Some(author)).await;
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the decision");
        store::approval::record_decision_tx(
            &mut tx,
            seeded.tenant,
            gate,
            &Decision {
                approver_id: approver,
                kind: DecisionKind::Approve,
                note: "the evidence was read".to_owned(),
                decided_by_kind: kind,
                via: Some(claimed.clone()),
                item_decisions: None,
            },
            false,
        )
        .await
        .expect("the decision is accepted");
        tx.commit().await.expect("commit the decision");
        let via = decision_rows(&pg, gate).await[0]["via"].clone();
        if kind == DeciderKind::Agent {
            assert_eq!(via["agent_role"], "quality", "{via}");
            assert_eq!(via["agent_setting"]["role"], "quality", "{via}");
            let judged = via["review_document"]["id"].as_str();
            assert!(
                judged.is_some_and(|id| id.parse::<Uuid>().is_ok()),
                "the review on the record: {via}"
            );
            assert_eq!(
                via["agent_setting"]["set_by"],
                seeded.user_id.to_string(),
                "{via}"
            );
        } else {
            assert_eq!(via, json!({"channel": "web"}), "a person's decision");
        }
    }
}

/// What relies on the setting and a change of the setting do not pass each other: while a
/// transaction that read it is open, the change waits, and it goes through afterwards.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_setting_does_not_change_while_a_decision_relies_on_it() {
    let (pg, _running, seeded) = fixture().await;
    role_chosen(&pg, &seeded, "closure", "quality").await;
    let withdraw = async || {
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the change");
        sqlx::query("SET LOCAL lock_timeout = '500ms'")
            .execute(&mut *tx)
            .await
            .expect("bound the wait");
        let changed = sqlx::query(
            "UPDATE approval_policy SET approver_kind = 'human', conditions = '{}'
              WHERE tenant_id = $1 AND action = 'closure'",
        )
        .bind(seeded.tenant_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok::<u64, sqlx::Error>(changed.rows_affected())
    };

    let mut relying = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the reader");
    let role = store::approval_policy::agent_role_for(&mut relying, seeded.tenant, "closure")
        .await
        .expect("read the setting");
    assert!(role.is_some(), "the setting stands");
    let waited = withdraw().await.expect_err("the change waits");
    assert_eq!(
        waited
            .as_database_error()
            .and_then(|error| error.code())
            .as_deref(),
        Some("55P03"),
        "it waited for the lock: {waited}"
    );

    relying.commit().await.expect("end the reader");
    assert_eq!(withdraw().await.expect("the change goes through"), 1);
}

/// An agent's decision on the closure gate, or on the approval the close names, carries the close
/// only while the tenant gives that gate to the role the agent judged as.
/// @verify=AUTONOMY.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_close_relies_on_an_agents_decision_while_its_setting_stands() {
    for (gate_name, refused, code) in [
        ("closure", 409, "closure_human_decision_required"),
        ("projects.close", 403, "closure_person_required"),
    ] {
        let (pg, running, seeded) = fixture().await;
        let project = closable_project(&pg, &running, &seeded).await;
        let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
        role_chosen(&pg, &seeded, gate_name, "quality").await;
        reviewed_by_another(&pg, &project).await;
        let (judged, approval) = if gate_name == "closure" {
            let approval = close_approval(&pg, &running, &seeded, &project).await;
            (reopen_closure_gate(&pg, &project).await, approval)
        } else {
            let (status, body) = running
                .invoke(
                    "approvals.request",
                    TOKEN,
                    json!({
                        "gate": "projects.close",
                        "kind": "action",
                        "action": "projects.close",
                        "input": {"id": project},
                        "evidence_waiver_reason": "the subject is the target",
                    }),
                    None,
                    None,
                    None,
                )
                .await;
            assert_eq!(status, 200, "ask for the close: {body}");
            let gate: Uuid = text(output(&body), "id").parse().expect("the gate's id");
            (gate, gate)
        };
        let (status, body) = decide(&running, &agent, judged, None).await;
        assert_eq!(status, 200, "{gate_name}: {body}");
        let rows = decision_rows(&pg, judged).await;

        for change in CHANGES_TO_THE_SETTING {
            change_the_setting(&pg, &seeded, gate_name, change).await;
            let (status, body) = close_with(&running, &project, approval).await;
            assert_eq!(status, refused, "{gate_name}, {change}: {body}");
            assert_eq!(body["type"], code, "{gate_name}, {change}: {body}");
            assert_eq!(project_status(&running, &project).await, "active");
            assert_eq!(decision_rows(&pg, judged).await, rows, "the record stays");
        }

        // A decision that names no role was not taken under the setting.
        restore_the_setting(&pg, &seeded, gate_name).await;
        let via = |role: Value| {
            sqlx::query(
                "UPDATE approval_decision SET via = COALESCE(via, '{}') || $2
                  WHERE approval_id = $1",
            )
            .bind(judged)
            .bind(json!({"agent_role": role}))
            .execute(&pg.super_pool)
        };
        via(Value::Null).await.expect("store it without a role");
        let (status, body) = close_with(&running, &project, approval).await;
        assert_eq!(status, refused, "{gate_name}, no role: {body}");
        assert_eq!(body["type"], code, "{gate_name}, no role: {body}");

        via(json!("quality")).await.expect("store the role again");
        let (status, body) = close_with(&running, &project, approval).await;
        assert_eq!(status, 200, "{gate_name}, the setting stands: {body}");
        assert_eq!(project_status(&running, &project).await, "closed");
    }
}

/// What an approval of a destructive action did when it was used.
struct Used {
    status: u16,
    body: Value,
}

impl Used {
    /// The approval does not carry the action: a person, or an agent role that holds the gate now,
    /// has to decide.
    fn needs_a_new_decision(&self, what: &str) {
        assert_eq!(self.status, 403, "{what}: {}", self.body);
        assert_eq!(
            self.body["type"], "human_decision_required",
            "{what}: {}",
            self.body
        );
    }
}

/// A card made by a person on a board with an archive lane, and the pending gate of its archiving.
async fn card_to_archive(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let card = card_made_by(pg, seeded, None, Some(seeded.user_id)).await;
    sqlx::query(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         SELECT tenant_id, board_id, 'Archive', 2048, 'archive' FROM card WHERE id = $1",
    )
    .bind(card)
    .execute(&pg.super_pool)
    .await
    .expect("insert the archive lane");
    let meta = json!({"target": format!("card/{card}/archive")});
    let gate = gate_about(pg, seeded, "cards.archive", None, &meta).await;
    (card, gate)
}

async fn archive(running: &support::Running, card: Uuid, gate: Uuid) -> Used {
    let (status, body) = running
        .invoke_approved(
            "cards.archive",
            TOKEN,
            json!({"id": card}),
            Some("\"1\""),
            gate,
        )
        .await;
    Used { status, body }
}

async fn is_archived(pg: &support::Pg, card: Uuid) -> bool {
    sqlx::query_scalar("SELECT archived_at IS NOT NULL FROM card WHERE id = $1")
        .bind(card)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the card")
}

/// An eval made by a person, and the pending gate of its retirement.
async fn eval_to_retire(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let eval: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action, created_by)
         VALUES ($1, $2, 'completions', 'completions.create', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("autonomy eval {}", Uuid::now_v7().simple()))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the eval");
    let meta = json!({"target": format!("eval/{eval}/retire")});
    let gate = gate_about(pg, seeded, "evals.retire", None, &meta).await;
    (eval, gate)
}

async fn retire(running: &support::Running, eval: Uuid, gate: Uuid) -> Used {
    let (status, body) = running
        .invoke_approved("evals.retire", TOKEN, json!({"id": eval}), None, gate)
        .await;
    Used { status, body }
}

async fn eval_status(pg: &support::Pg, eval: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM eval WHERE id = $1")
        .bind(eval)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the eval")
}

/// A card is archived on an agent's decision only while the tenant gives that gate to the role the
/// agent judged as.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archiving_a_card_relies_on_an_agents_decision_while_its_setting_stands() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    role_chosen(&pg, &seeded, "cards.archive", "quality").await;
    let (card, gate) = card_to_archive(&pg, &seeded).await;
    let (status, body) = decide(&running, &agent, gate, None).await;
    assert_eq!(status, 200, "{body}");
    let rows = decision_rows(&pg, gate).await;

    for change in CHANGES_TO_THE_SETTING {
        change_the_setting(&pg, &seeded, "cards.archive", change).await;
        archive(&running, card, gate)
            .await
            .needs_a_new_decision(change);
        assert!(!is_archived(&pg, card).await, "{change}");
        assert_eq!(decision_rows(&pg, gate).await, rows, "the record stays");
    }

    restore_the_setting(&pg, &seeded, "cards.archive").await;
    let used = archive(&running, card, gate).await;
    assert_eq!(used.status, 204, "the setting stands: {}", used.body);
    assert!(is_archived(&pg, card).await);
}

/// An eval is retired on an agent's decision only while the tenant gives that gate to the role the
/// agent judged as.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retiring_an_eval_relies_on_an_agents_decision_while_its_setting_stands() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    role_chosen(&pg, &seeded, "evals.retire", "quality").await;
    let (eval, gate) = eval_to_retire(&pg, &seeded).await;
    let (status, body) = decide(&running, &agent, gate, None).await;
    assert_eq!(status, 200, "{body}");
    let rows = decision_rows(&pg, gate).await;

    for change in CHANGES_TO_THE_SETTING {
        change_the_setting(&pg, &seeded, "evals.retire", change).await;
        retire(&running, eval, gate)
            .await
            .needs_a_new_decision(change);
        assert_eq!(eval_status(&pg, eval).await, "draft", "{change}");
        assert_eq!(decision_rows(&pg, gate).await, rows, "the record stays");
    }

    restore_the_setting(&pg, &seeded, "evals.retire").await;
    let used = retire(&running, eval, gate).await;
    assert_eq!(used.status, 200, "the setting stands: {}", used.body);
    assert_eq!(eval_status(&pg, eval).await, "retired");
}

/// Of the two decisions an approval needs, the agent's counts while its setting stands and the
/// person's always does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_that_needs_two_decisions_counts_an_agents_while_its_setting_stands() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    role_chosen(&pg, &seeded, "cards.archive", "quality").await;
    let (card, gate) = card_to_archive(&pg, &seeded).await;
    sqlx::query("UPDATE approval SET required_decisions = 2 WHERE id = $1")
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("ask for two decisions");
    for (login, then) in [(agent.as_str(), "pending"), (REVIEWER, "approved")] {
        let (status, body) = decide(&running, login, gate, None).await;
        assert_eq!(status, 200, "{login}: {body}");
        assert_eq!(gate_status(&pg, gate).await, then, "{login}");
    }

    change_the_setting(&pg, &seeded, "cards.archive", "the row is gone").await;
    archive(&running, card, gate)
        .await
        .needs_a_new_decision("one of two counts");
    assert!(!is_archived(&pg, card).await);

    restore_the_setting(&pg, &seeded, "cards.archive").await;
    let used = archive(&running, card, gate).await;
    assert_eq!(used.status, 204, "both count: {}", used.body);
}

/// A person's decision, and one under an owner's delegation, carry the action whatever becomes of
/// a setting they did not rely on.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decisions_that_relied_on_no_setting_carry_the_action_after_every_change() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for (login, delegated, kind) in [
        (REVIEWER, None, "human"),
        (agent.as_str(), Some(delegation.as_str()), "rule"),
    ] {
        for change in CHANGES_TO_THE_SETTING {
            let what = format!("{kind}, {change}");
            for gate_name in ["cards.archive", "evals.retire"] {
                no_setting(&pg, &seeded, gate_name).await;
            }
            let (card, archiving) = card_to_archive(&pg, &seeded).await;
            let (eval, retiring) = eval_to_retire(&pg, &seeded).await;
            for gate in [archiving, retiring] {
                let (status, body) = decide(&running, login, gate, delegated).await;
                assert_eq!(status, 200, "{what}: {body}");
                let rows = decision_rows(&pg, gate).await;
                assert_eq!(rows[0]["decided_by_kind"], kind, "{what}: {rows:?}");
                assert_eq!(rows[0]["via"]["agent_role"], Value::Null, "{what}");
            }
            for gate_name in ["cards.archive", "evals.retire"] {
                change_the_setting(&pg, &seeded, gate_name, change).await;
            }
            let used = archive(&running, card, archiving).await;
            assert_eq!(used.status, 204, "{what}: {}", used.body);
            let used = retire(&running, eval, retiring).await;
            assert_eq!(used.status, 200, "{what}: {}", used.body);
        }
    }
}

/// Where the scope's autonomy ceiling asks for an approval of every write, an agent's decision is
/// that approval only while its setting stands.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_write_under_the_ceiling_relies_on_an_agents_decision_while_its_setting_stands() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, autonomy_ceiling)
         VALUES ($1, 'AUTO-CEILING', 'Autonomy ceiling', 'assist') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the run");
    let new = store::run::NewRun::new(project, None);
    let run = store::run::insert_run_tx(&mut tx, seeded.tenant, &new)
        .await
        .expect("insert the run");
    tx.commit().await.expect("commit the run");

    role_chosen(&pg, &seeded, "tools.publish", "quality").await;
    let person = Some(seeded.user_id);
    let draft = asset(&pg, &seeded, "tool_draft", "draft", None, person, person).await;
    let meta = json!({"target": draft, "draft_id": draft});
    let gate = gate_about(&pg, &seeded, "tools.publish", None, &meta).await;
    let (status, body) = decide(&running, &agent, gate, None).await;
    assert_eq!(status, 200, "{body}");

    // The call names a draft that does not exist, so what answers tells how far it came: the
    // ceiling refuses with 403, and the action behind it answers 404.
    let publish = || {
        invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            InvokeRequest {
                credential_alias: None,
                action: "tools.publish".to_owned(),
                input: json!({"draft_id": Uuid::now_v7()}),
                precondition: None,
                idempotency_key: None,
                approval_id: Some(gate),
                actor_id: seeded.user_id,
                actor_kind: "user".to_owned(),
                role: Role::Admin,
                policy: Default::default(),
                authority: Authority::Role,
                request_id: Some("rid-autonomy-ceiling".to_owned()),
                trace_id: None,
                depth: 0,
                app_key: "conveyor-test".to_owned(),
                usage: Some(UsageContext {
                    caller_kind: CallerKind::AgentRun,
                    run_id: Some(run.id),
                    run_step_id: None,
                    conversation_turn_id: None,
                    eval_run_id: None,
                    prompt_ref: None,
                    prompt_version: None,
                    prompt_sha256: None,
                    call_role: None,
                    correlation_id: None,
                    benchmark_case_id: None,
                }),
            },
        )
    };
    let passed = publish().await.expect_err("the draft does not exist");
    assert_eq!(passed.status, 404, "the setting stands: {passed:?}");
    for change in CHANGES_TO_THE_SETTING {
        change_the_setting(&pg, &seeded, "tools.publish", change).await;
        let refused = publish().await.expect_err("the draft does not exist");
        assert_eq!(refused.status, 403, "{change}: {refused:?}");
        assert_eq!(refused.code, "human_decision_required", "{change}");
    }
    restore_the_setting(&pg, &seeded, "tools.publish").await;
    let passed = publish().await.expect_err("the draft does not exist");
    assert_eq!(passed.status, 404, "the setting stands again: {passed:?}");
}

async fn scope_baseline(running: &support::Running, project: &str) -> (u16, Value) {
    running
        .invoke(
            "projects.baseline",
            TOKEN,
            json!({"project_id": project, "baseline_kind": "scope", "wbs": [{
                "kind": "deliverable", "title": "Deliver the project", "business_value": 1,
                "time_criticality": 1, "risk_reduction": 1, "job_size": 1,
            }]}),
            None,
            None,
            None,
        )
        .await
}

/// A project with a draft charter written by a person, and its charter gate, which an agent of the
/// quality role approved. The gate names the charter, or only the project.
async fn charter_approved_by_an_agent(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    agent: &str,
    names_the_charter: bool,
) -> (String, Uuid) {
    let project = programme_project(pg, running, seeded).await;
    let id: Uuid = project.parse().expect("the project's id");
    let person = Some(seeded.user_id);
    let charter = asset(pg, seeded, "charter", "draft", Some(id), person, person).await;
    role_chosen(pg, seeded, "charter", "quality").await;
    let meta = if names_the_charter {
        json!({"charter_asset_id": charter})
    } else {
        json!({})
    };
    let gate = gate_about(pg, seeded, "charter", Some(id), &meta).await;
    let (status, body) = decide(running, agent, gate, None).await;
    assert_eq!(status, 200, "{body}");
    (project, charter)
}

/// A charter gate that names no charter has its first effect when the project is planned, so an
/// agent's decision on it counts there only while its setting stands.
/// @verify=AUTONOMY.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn planning_relies_on_an_agents_charter_decision_while_its_setting_stands() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let (project, _) = charter_approved_by_an_agent(&pg, &running, &seeded, &agent, false).await;

    for change in CHANGES_TO_THE_SETTING {
        change_the_setting(&pg, &seeded, "charter", change).await;
        let (status, body) = scope_baseline(&running, &project).await;
        assert_eq!(status, 409, "{change}: {body}");
        assert_eq!(body["type"], "charter_not_approved", "{change}: {body}");
    }
    restore_the_setting(&pg, &seeded, "charter").await;
    let (status, body) = scope_baseline(&running, &project).await;
    assert_eq!(status, 201, "the setting stands: {body}");
}

/// The same where a programme project closes: its charter gate carries the closing while the
/// decision on it counts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_close_relies_on_an_agents_charter_decision_while_its_setting_stands() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    role_chosen(&pg, &seeded, "charter", "quality").await;
    // The project's one charter gate names only the project, and the agent role decides it.
    let gate: Uuid = sqlx::query_scalar(
        "UPDATE approval SET status = 'pending', meta = '{}'
          WHERE project_id = $1::uuid AND gate = 'charter' RETURNING id",
    )
    .bind(&project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("reopen the charter gate");
    sqlx::query("DELETE FROM approval_decision WHERE approval_id = $1")
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("clear the fixture's charter decision");
    let (status, body) = decide(&running, &agent, gate, None).await;
    assert_eq!(status, 200, "{body}");
    let approval = close_approval(&pg, &running, &seeded, &project).await;

    for change in CHANGES_TO_THE_SETTING {
        change_the_setting(&pg, &seeded, "charter", change).await;
        let (status, body) = close_with(&running, &project, approval).await;
        assert_eq!(status, 409, "{change}: {body}");
        assert_eq!(body["type"], "closure_charter_missing", "{change}: {body}");
        assert_eq!(project_status(&running, &project).await, "active");
    }
    restore_the_setting(&pg, &seeded, "charter").await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "the setting stands: {body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// Where the charter decision no longer counts, a new charter can be asked for; where it does, the
/// project has its charter.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_charter_can_be_asked_for_when_the_decision_no_longer_counts() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let (project, _) = charter_approved_by_an_agent(&pg, &running, &seeded, &agent, false).await;
    let ask = || {
        running.invoke(
            "projects.charter",
            TOKEN,
            json!({"project_id": project, "charter": "The project's mandate and scope."}),
            None,
            None,
            None,
        )
    };
    let (status, body) = ask().await;
    assert_eq!(status, 409, "the setting stands: {body}");
    assert_eq!(body["type"], "charter_approved", "{body}");
    change_the_setting(&pg, &seeded, "charter", "the row is gone").await;
    let (status, body) = ask().await;
    assert_eq!(status, 201, "the decision does not count: {body}");
}

/// The approval of a charter, a baseline and a compliance exception takes effect at the decision.
/// What it approved stays approved after every change of the setting.
/// @verify=AUTONOMY.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_took_effect_at_the_decision_stays_after_every_change() {
    let (pg, running, seeded) = fixture().await;
    let (agent_id, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let (project, charter) =
        charter_approved_by_an_agent(&pg, &running, &seeded, &agent, true).await;
    change_the_setting(&pg, &seeded, "charter", "the row is gone").await;
    role_chosen(&pg, &seeded, "baseline", "quality").await;
    let (status, body) = scope_baseline(&running, &project).await;
    assert_eq!(status, 201, "planned under the charter: {body}");
    let gate: Uuid = text(output(&body), "approval_id").parse().expect("a gate");
    let (status, body) = decide(&running, &agent, gate, None).await;
    assert_eq!(status, 200, "{body}");
    let exception: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_exception
             (tenant_id, accepting_owner_user_id, requested_by, reason, compensating_control,
              risk_level, expires_on)
         VALUES ($1, $2, $2, 'a deviation', 'a weekly review', 'low', CURRENT_DATE + 90)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the exception");
    role_chosen(&pg, &seeded, "compliance_exception", "quality").await;
    let meta = json!({"subject_kind": "compliance_exception", "subject_id": exception});
    let gate = gate_about(&pg, &seeded, "compliance_exception", None, &meta).await;
    sqlx::query("UPDATE compliance_exception SET approval_id = $2 WHERE id = $1")
        .bind(exception)
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("name the exception's gate");
    let (status, body) = decide(&running, &agent, gate, None).await;
    assert_eq!(status, 200, "{body}");

    for change in CHANGES_TO_THE_SETTING {
        for gate_name in ["charter", "baseline", "compliance_exception"] {
            change_the_setting(&pg, &seeded, gate_name, change).await;
        }
        let charter: String = sqlx::query_scalar("SELECT status FROM governed_asset WHERE id = $1")
            .bind(charter)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the charter");
        assert_eq!(charter, "approved", "{change}");
        let baselines: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM project_baseline WHERE project_id = $1::uuid AND approved_by = $2",
        )
        .bind(&project)
        .bind(agent_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the approved baselines");
        assert_eq!(baselines, 1, "{change}");
        let (status, body) = running
            .invoke(
                "compliance.exceptions_get",
                TOKEN,
                json!({"id": exception}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{change}: {body}");
        assert_eq!(output(&body)["status"], "active", "{change}: {body}");
    }
}

/// Recording a review of the policy does not change who set it or when.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_of_the_policy_keeps_the_time_the_setting_was_made() {
    let (pg, running, seeded) = fixture().await;
    role_chosen(&pg, &seeded, "closure", "quality").await;
    let read = || async {
        let row: (chrono::DateTime<chrono::Utc>, Option<Uuid>, i64) = sqlx::query_as(
            "SELECT updated_at, updated_by, version FROM approval_policy
              WHERE tenant_id = $1 AND action = 'closure'",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the policy");
        row
    };
    let (set_at, set_by, version) = read().await;
    let (status, body) = running
        .invoke(
            "governance.policies_set_review",
            TOKEN,
            json!({"kind": "approval_policy", "key": "closure", "review_at": "2099-01-01"}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["review_at"], "2099-01-01", "{body}");
    assert_eq!(read().await, (set_at, set_by, version + 1));
}

/// A publication that needs two decisions counts the agent's while its setting stands, beside the
/// person's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_publication_that_needs_two_decisions_counts_an_agents_while_its_setting_stands() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    role_chosen(&pg, &seeded, "procedures.publish", "quality").await;
    let person = Some(seeded.user_id);
    let procedure = derived_procedure(&pg, &running, &seeded, "two-decide", person, person).await;
    let gate = publication_gate(&running, procedure).await;
    sqlx::query("UPDATE approval SET required_decisions = 2 WHERE id = $1")
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("ask for two decisions");
    for (login, then) in [(agent.as_str(), "pending"), (REVIEWER, "approved")] {
        let (status, body) = decide(&running, login, gate, None).await;
        assert_eq!(status, 200, "{login}: {body}");
        assert_eq!(gate_status(&pg, gate).await, then, "{login}");
    }
    let publish = || {
        running.invoke_approved(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": procedure}),
            None,
            gate,
        )
    };

    change_the_setting(&pg, &seeded, "procedures.publish", "the row is gone").await;
    let (status, body) = publish().await;
    assert_eq!(status, 403, "one of two counts: {body}");
    assert_eq!(body["type"], "human_decision_required", "{body}");

    restore_the_setting(&pg, &seeded, "procedures.publish").await;
    let (status, body) = publish().await;
    assert_eq!(status, 200, "both count: {body}");
}

/// Governed gates of every class that a review outcome can be recorded on: the names a gate policy
/// can carry, the gates a person can give to an agent role, and actions of the registry. The
/// closing gates take no review outcome at all (`closure_routes`).
const WAIVED_BY_A_PERSON: [&str; 18] = [
    "charter",
    "baseline",
    "design",
    "change",
    "card_done",
    "compliance_exception",
    "development_projects.review",
    "development_projects.merge_gate",
    "procedures.publish",
    "processes.publish",
    "tools.publish",
    "cards.archive",
    "evals.retire",
    "ops.k8s_scale",
    "tranches.resume",
    "cadences.approve_plan",
    "architecture.phases_advance",
    "projects.update",
];

/// How many approvals and decisions are stored.
async fn stored_outcomes(pg: &support::Pg) -> (i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM approval), (SELECT count(*) FROM approval_decision)",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("count what is stored")
}

/// Waive the rule `C1` on `gate`, on a run when one is given.
async fn waive(
    running: &support::Running,
    login: &str,
    gate: &str,
    run: Option<Uuid>,
) -> (u16, Value) {
    let mut input = json!({"gate": gate, "waived_rule": "C1", "reason": "read"});
    if let Some(run) = run {
        input["run_id"] = json!(run);
    }
    running
        .invoke("review.waive", login, input, None, None, None)
        .await
}

/// The waiver is refused as an act of a person, the refusal names where the gate is decided, and
/// nothing is stored.
async fn waiver_is_a_persons(
    pg: &support::Pg,
    running: &support::Running,
    login: &str,
    gate: &str,
    run: Option<Uuid>,
) {
    let before = stored_outcomes(pg).await;
    let (status, body) = waive(running, login, gate, run).await;
    assert_eq!(status, 403, "{gate:?} by {login}: {body}");
    assert_eq!(body["type"], "human_only_gate", "{gate:?} by {login}");
    assert!(
        text(&body, "detail").contains("approvals.decide"),
        "{gate:?} by {login}: {body}"
    );
    assert_eq!(stored_outcomes(pg).await, before, "{gate:?} by {login}");
}

/// The waiver is recorded as an approved outcome of this account and this kind of decider, under the
/// name given.
async fn waiver_is_recorded(
    pg: &support::Pg,
    running: &support::Running,
    login: &str,
    gate: &str,
    run: Option<Uuid>,
    kind: &str,
) {
    let (status, body) = waive(running, login, gate, run).await;
    assert!(
        matches!(status, 200 | 201),
        "{gate:?} by {login}: {status} {body}"
    );
    assert_eq!(output(&body)["gate"], gate, "{body}");
    let approval: Uuid = text(output(&body), "approval_id").parse().expect("a uuid");
    assert_eq!(gate_status(pg, approval).await, "approved", "{gate:?}");
    let rows = decision_rows(pg, approval).await;
    assert_eq!(rows.len(), 1, "{gate:?} by {login}: {rows:?}");
    assert_eq!(rows[0]["decided_by_kind"], kind, "{gate:?} by {login}");
    let account: Uuid = sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = $1")
        .bind(login)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the account that waived the rule");
    assert_eq!(
        rows[0]["approver_id"],
        account.to_string(),
        "{gate:?} by {login}"
    );
}

/// A machine of the engine, such as a job or the agent of a run, waives the rule `C1` on `gate`.
async fn waive_as_a_machine(
    pg: &support::Pg,
    seeded: &support::Seeded,
    actor: Uuid,
    actor_kind: &str,
    gate: &str,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: "review.waive".to_owned(),
            input: json!({"gate": gate, "waived_rule": "C1", "reason": "read"}),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: actor,
            actor_kind: actor_kind.to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some("rid-agent-autonomy-waive".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None::<UsageContext>,
        },
    )
    .await
}

/// A waiver on a governed gate is a person's: an agent, a service and an account that an agent
/// operates are referred to `approvals.decide`, and a person's waiver is recorded.
/// @verify=AUTONOMY.17
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_waives_a_rule_of_a_governed_gate() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["review.waive"]).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let (_, operated) = agent_operated_approver(&pg, &seeded).await;
    register(&pg, REVIEWER, "service").await;
    for gate in WAIVED_BY_A_PERSON {
        for login in [agent.as_str(), operated, REVIEWER] {
            waiver_is_a_persons(&pg, &running, login, gate, None).await;
        }
        waiver_is_recorded(&pg, &running, TOKEN, gate, None, "human").await;
    }
}

/// The gates of the boards are governed by the same rule.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_waives_a_rule_of_a_boards_gate() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["review.waive"]).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let (_, operated) = agent_operated_approver(&pg, &seeded).await;
    register(&pg, REVIEWER, "service").await;
    for gate in ["architecture_board", "design_board", "board"] {
        for login in [agent.as_str(), operated, REVIEWER] {
            waiver_is_a_persons(&pg, &running, login, gate, None).await;
        }
        waiver_is_recorded(&pg, &running, TOKEN, gate, None, "human").await;
    }
}

/// Gates that a reader knows by name and that are not governed names, because the name alone
/// authorises nothing there: the reader takes the approval of its own subject or its own request,
/// asks for a person's decision, or only reports.
const READ_FOR_THEIR_OWN_SUBJECT: [&str; 18] = [
    "authoring.question",
    "benefit_profile",
    "campaign.budget",
    "coach.escalation",
    "coach.kata",
    "contract.approve",
    "deploy",
    "eval_climb_plan",
    "eval_round",
    "gate.draft_apply",
    "gate.precheck",
    "merge",
    "project_request.clarify",
    "proposal.approve",
    "refinement.publish",
    "review",
    "tranche.reopen",
    "tranche.resume",
];

/// The gate names that the sources of the actions and of the store compare a stored gate with.
fn gate_names_in_the_sources() -> std::collections::BTreeSet<String> {
    let pattern = |text: &str| regex::Regex::new(text).expect("a valid pattern");
    let compared = [
        pattern(r"\bgate\s*(?:=|<>|!=)\s*'([^']+)'"),
        pattern(r#"\bgate(?:\.as_str\(\))?\s*(?:==|!=)\s*"([^"]+)""#),
    ];
    let listed = pattern(r"\bgate\s+(?:NOT\s+)?IN\s*\(([^)]*)\)");
    let constant = pattern(r"const\s+([A-Z_]+)\s*:\s*(?:&str|\[&str;\s*\d+\])\s*=\s*([^;]*);");
    // `X_GATE`, `X_GATES` and `GATE_X` hold names; `GATE_KIND` holds an approval's kind.
    let holds_names = pattern(r"^(?:GATE_.*|(?:.*_)?GATES?)$");
    let quoted = pattern(r#"['"]([^'"]+)['"]"#);
    let a_name = pattern(r"^[a-z][a-z0-9_]*(?:\.[a-z0-9_]+)*$");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names = std::collections::BTreeSet::new();
    let mut open = vec![root.join("src"), root.join("../store/src")];
    while let Some(directory) = open.pop() {
        for entry in std::fs::read_dir(&directory).expect("read a source directory") {
            let path = entry.expect("read a directory entry").path();
            if path.is_dir() {
                open.push(path);
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("read a source file");
            for found in compared.iter().flat_map(|p| p.captures_iter(&source)) {
                names.insert(found[1].to_owned());
            }
            let constants = constant
                .captures_iter(&source)
                .filter(|found| holds_names.is_match(&found[1]) && !found[1].ends_with("KIND"));
            let lists = listed
                .captures_iter(&source)
                .map(|found| found[1].to_owned())
                .chain(constants.map(|found| found[2].to_owned()));
            for list in lists {
                for found in quoted.captures_iter(&list) {
                    names.insert(found[1].to_owned());
                }
            }
        }
    }
    names.retain(|name| a_name.is_match(name));
    names
}

/// A gate name that the code reads is a governed name, unless the name alone authorises nothing
/// ([`READ_FOR_THEIR_OWN_SUBJECT`]). A name that is new in the code belongs to one of the two.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_that_is_read_by_name_is_governed() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["review.waive"]).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let names = gate_names_in_the_sources();
    for known in [
        "charter",
        "card_done",
        "tranches.review",
        "architecture_board",
    ] {
        assert!(names.contains(known), "{known} is found: {names:?}");
    }
    let mut open_to_an_agent = Vec::new();
    for name in &names {
        let (status, body) = waive(&running, &agent, name, None).await;
        assert!(status < 500, "{name}: {body}");
        if matches!(status, 200 | 201) {
            open_to_an_agent.push(name.as_str());
        }
    }
    // Over the agents' lane two of them are closed as well: returning or resuming a tranche is a
    // decision of a person (conveyor#4629).
    let expected: Vec<&str> = READ_FOR_THEIR_OWN_SUBJECT
        .into_iter()
        .filter(|name| !matches!(*name, "tranche.reopen" | "tranche.resume"))
        .collect();
    assert_eq!(open_to_an_agent, expected);
}

/// The transport counts too: a job or the agent of a run waives no rule of a governed gate, also
/// when it acts for a person's account.
/// @verify=AUTONOMY.17
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_or_a_run_waives_no_rule_of_a_governed_gate() {
    let (pg, _running, seeded) = fixture().await;
    for actor_kind in ["service", "agent"] {
        for gate in ["charter", "cards.archive"] {
            let before = stored_outcomes(&pg).await;
            let refused = waive_as_a_machine(&pg, &seeded, seeded.user_id, actor_kind, gate)
                .await
                .expect_err("a machine does not waive it");
            assert_eq!(refused.status, 403, "{gate} by {actor_kind}: {refused:?}");
            assert_eq!(refused.code, "human_only_gate", "{gate} by {actor_kind}");
            assert_eq!(stored_outcomes(&pg).await, before, "{gate} by {actor_kind}");
        }
        waive_as_a_machine(&pg, &seeded, seeded.user_id, actor_kind, "blog.review")
            .await
            .expect("a review gate that nothing governs");
    }
}

/// A governed name is recognised with spaces around it and in other letter case, and a person's
/// waiver keeps the name as it was given.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_governed_gate_is_recognised_in_another_spelling() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["review.waive"]).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for gate in [" charter", "charter\n", "Charter", "CARDS.ARCHIVE "] {
        waiver_is_a_persons(&pg, &running, &agent, gate, None).await;
        waiver_is_recorded(&pg, &running, TOKEN, gate, None, "human").await;
    }
}

/// A gate becomes governed when the tenant stores a policy for it, or approves an imported action
/// of that name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_with_a_policy_or_an_imported_action_of_the_tenant_is_governed() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["review.waive"]).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for gate in ["supplier.onboarding", "widgets.publish"] {
        waiver_is_recorded(&pg, &running, &agent, gate, None, "agent").await;
    }
    policy_names(&pg, &seeded, "supplier.onboarding", "human").await;
    sqlx::query(
        "INSERT INTO action_registry
             (tenant_id, name, spec_version, kind, service, spec, schema_hash, timeout_ms,
              idempotent, approved_at)
         VALUES ($1, 'widgets.publish', 1, 'external', 'widgets', $2::jsonb, 'h', 30000, false,
                 now())",
    )
    .bind(seeded.tenant_id)
    .bind(json!({"method": "POST", "path": "/publish"}).to_string())
    .execute(&pg.super_pool)
    .await
    .expect("insert the approved imported action");
    for gate in ["supplier.onboarding", "widgets.publish"] {
        waiver_is_a_persons(&pg, &running, &agent, gate, None).await;
        waiver_is_recorded(&pg, &running, TOKEN, gate, None, "human").await;
    }
}

/// The rule is the same while a gate of that name waits on the run, and a recorded waiver leaves
/// the waiting gate to its own decision.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waiver_does_not_decide_the_gate_that_waits_on_the_run() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["review.waive"]).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    for gate in ["blog.review", "charter"] {
        let waiting = gate_on_a_run(&pg, &seeded, gate, seeded.user_id, seeded.user_id).await;
        let run: Uuid = sqlx::query_scalar("SELECT run_id FROM approval WHERE id = $1")
            .bind(waiting)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the gate's run");
        if gate == "charter" {
            waiver_is_a_persons(&pg, &running, &agent, gate, Some(run)).await;
        } else {
            waiver_is_recorded(&pg, &running, &agent, gate, Some(run), "agent").await;
        }
        still_pending(&pg, waiting, gate).await;
        waiver_is_recorded(&pg, &running, TOKEN, gate, Some(run), "human").await;
        still_pending(&pg, waiting, gate).await;
    }
}

/// A review gate that nothing governs is waived by everybody, and a rejection is recorded on a
/// governed gate too: it approves nothing. A waiver takes no delegation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_outcomes_outside_the_governed_waivers_are_recorded_for_everybody() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    grant_agents(&pg, &seeded, &["review.waive", "review.reject"]).await;
    let (_, agent) = agent_account(&pg, &seeded, "role-agent").await;
    let (_, operated) = agent_operated_approver(&pg, &seeded).await;
    register(&pg, REVIEWER, "service").await;
    for (login, kind) in [
        (agent.as_str(), "agent"),
        (operated, "agent"),
        (REVIEWER, "rule"),
        (TOKEN, "human"),
    ] {
        for gate in ["blog.review", "blog-review"] {
            waiver_is_recorded(&pg, &running, login, gate, None, kind).await;
        }
        let (status, body) = running
            .invoke(
                "review.reject",
                login,
                json!({"gate": "charter", "checklist_row": "C1", "reason": "read"}),
                None,
                None,
                None,
            )
            .await;
        assert!(matches!(status, 200 | 201), "{login}: {status} {body}");
        let approval: Uuid = text(output(&body), "approval_id").parse().expect("a uuid");
        assert_eq!(gate_status(&pg, approval).await, "rejected", "{login}");
        let rows = decision_rows(&pg, approval).await;
        assert_eq!(rows.len(), 1, "{login}: {rows:?}");
        assert_eq!(rows[0]["decided_by_kind"], kind, "{login}: {rows:?}");
    }

    let before = stored_outcomes(&pg).await;
    let (status, body) = running
        .invoke(
            "review.waive",
            &agent,
            json!({"gate": "charter", "waived_rule": "C1", "reason": "read",
                   "delegation_ref": delegation}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a waiver names no delegation: {body}");
    assert_eq!(stored_outcomes(&pg).await, before);
}
