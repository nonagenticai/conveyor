//! conveyor#4616 — honest decisions: the account behind a decision decides who it is.
//!
//! The registered kind of the account decides whether a decision is a person's, on every surface.
//! An account registered as agent-operated (`seed/agent_operated_accounts.json`) is never a
//! person. By default a person decides every project and tranche closure, and a close relies on
//! that person's decision; the tenant's setting that gives a kind of gate to an agent role is
//! `agent_autonomy.rs` (#4717).

use crate::agent_autonomy::{closing_gate, judges_a_baseline, review_author, reviewed_by_another};
use crate::arch;
use crate::support;

use serde_json::{Value, json};
use support::close::*;
use uuid::Uuid;

/// Register the account behind `subject` as `kind`.
pub(crate) async fn register(pg: &support::Pg, subject: &str, kind: &str) {
    let updated = sqlx::query("UPDATE app_user SET kind = $2 WHERE oidc_subject = $1")
        .bind(subject)
        .bind(kind)
        .execute(&pg.super_pool)
        .await
        .expect("register the account's kind");
    assert_eq!(updated.rows_affected(), 1, "one account {subject}");
}

/// Grant the tenant's agents these actions: an account registered as an agent acts through the
/// `mcp` grant set, over HTTP too, and none of these is in the compiled default.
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

/// A pending gate requested by `alice`, so `dev:reviewer` may decide it.
async fn pending_gate(pg: &support::Pg, seeded: &support::Seeded, gate: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, requested_by)
         VALUES ($1, $2, 'action', 'pending', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a pending gate")
}

/// The registered agent-operated account (conveyor-approver).
const AGENT_OPERATED_APPROVER: &str = "01a1e8a7-8b23-76a9-9114-aafb95f7a545";

async fn decide_as(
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

async fn decide(
    running: &support::Running,
    approval: Uuid,
    delegation: Option<&str>,
) -> (u16, Value) {
    decide_as(running, support::REVIEWER, approval, delegation).await
}

/// Insert the registered agent-operated account as an active admin of `seeded`'s tenant, with
/// the stored kind `human` (the registration alone makes it a machine).
pub(crate) async fn agent_operated_approver(
    pg: &support::Pg,
    seeded: &support::Seeded,
) -> (Uuid, &'static str) {
    let id: Uuid = AGENT_OPERATED_APPROVER
        .parse()
        .expect("the registered account id");
    sqlx::query(
        "INSERT INTO app_user (id, oidc_subject, email, display_name, kind)
         VALUES ($1, 'dev:conveyor-approver', 'conveyor-approver@dev.invalid',
                 'conveyor-approver', 'human')",
    )
    .bind(id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the registered agent-operated account");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(seeded.tenant_id)
        .bind(id)
        .execute(&pg.super_pool)
        .await
        .expect("insert the registered account's membership");
    (id, "dev:conveyor-approver")
}

/// The gate's status and the kinds its decisions are stored with.
async fn gate_state(pg: &support::Pg, approval: Uuid) -> (String, Vec<String>) {
    sqlx::query_as(
        "SELECT a.status,
                COALESCE(array_agg(d.decided_by_kind) FILTER (WHERE d.id IS NOT NULL), '{}')
           FROM approval a LEFT JOIN approval_decision d ON d.approval_id = a.id
          WHERE a.id = $1 GROUP BY a.status",
    )
    .bind(approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the gate")
}

/// Let `gate` have been decided by an account of its own instead of `dev:reviewer`, and register
/// that account as an agent afterwards. The decision keeps the label it was stored with.
async fn decided_by_a_later_agent(pg: &support::Pg, gate: Uuid) {
    let account: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name)
         VALUES ($1, 'Recorded approver') RETURNING id",
    )
    .bind(format!("dev:recorded-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the recorded approver");
    let moved = sqlx::query(
        "UPDATE approval_decision SET approver_id = $2 WHERE approval_id = $1 AND approver_id = $3",
    )
    .bind(gate)
    .bind(account)
    .bind(support::reviewer_id(pg).await)
    .execute(&pg.super_pool)
    .await
    .expect("record the decision under that account");
    assert_eq!(moved.rows_affected(), 1, "one decision moved");
    sqlx::query("UPDATE app_user SET kind = 'agent' WHERE id = $1")
        .bind(account)
        .execute(&pg.super_pool)
        .await
        .expect("register the account as an agent");
}

/// Let the decision on `gate` have been given through the account `to` instead of `from`. It stays
/// stored as a person's.
pub(crate) async fn given_through(pg: &support::Pg, gate: Uuid, from: Uuid, to: Uuid) {
    let moved: Vec<String> = sqlx::query_scalar(
        "UPDATE approval_decision SET approver_id = $3
          WHERE approval_id = $1 AND approver_id = $2 RETURNING decided_by_kind",
    )
    .bind(gate)
    .bind(from)
    .bind(to)
    .fetch_all(&pg.super_pool)
    .await
    .expect("record the decision under that account");
    assert_eq!(moved, ["human"], "one decision, stored as a person's");
}

/// The tenant's policy row waives the approval of `action`.
pub(crate) async fn approval_waived(pg: &support::Pg, seeded: &support::Seeded, action: &str) {
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions, expires_at)
         VALUES ($1, $2, 'waived', 'forbidden', 'auto',
                 '{\"max_reverts\": 0}'::jsonb, now() + interval '1 day')
         ON CONFLICT (tenant_id, action) DO UPDATE
            SET approval = 'waived', approver_kind = 'auto',
                conditions = excluded.conditions, expires_at = excluded.expires_at",
    )
    .bind(seeded.tenant_id)
    .bind(action)
    .execute(&pg.super_pool)
    .await
    .expect("waive the approval");
}

/// Let `gate` wait for its decision again.
async fn undecided(pg: &support::Pg, gate: Uuid) {
    sqlx::query("DELETE FROM approval_decision WHERE approval_id = $1")
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("clear the decision");
    sqlx::query("UPDATE approval SET status = 'pending' WHERE id = $1")
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("reopen the gate");
}

/// The tenant's policy row for `action` names `approver` as the kind that decides, and nothing
/// else: for an agent that is not the tenant's setting, which names a role.
pub(crate) async fn policy_names(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    approver: &str,
) {
    policy_row(pg, seeded, action, approver, &json!({})).await;
}

/// The tenant's setting: a person gave this kind of gate to an agent role (#4717).
async fn role_given(pg: &support::Pg, seeded: &support::Seeded, action: &str) {
    policy_row(
        pg,
        seeded,
        action,
        "agent",
        &json!({"agent_role": "governance"}),
    )
    .await;
}

async fn policy_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    approver: &str,
    conditions: &Value,
) {
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions, updated_by)
         VALUES ($1, $2, 'required', 'forbidden', $3, $4, $5)
         ON CONFLICT (tenant_id, action) DO UPDATE
            SET approver_kind = excluded.approver_kind, conditions = excluded.conditions,
                updated_by = excluded.updated_by",
    )
    .bind(seeded.tenant_id)
    .bind(action)
    .bind(approver)
    .bind(conditions)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("a policy that names the approver");
}

/// Every decision row of a gate, whole.
pub(crate) async fn decision_rows(pg: &support::Pg, gate: Uuid) -> Vec<Value> {
    sqlx::query_scalar(
        "SELECT to_jsonb(d) FROM approval_decision d WHERE d.approval_id = $1 ORDER BY d.id",
    )
    .bind(gate)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the decision rows")
}

/// Every decision row of the tenant, whole.
async fn tenant_decisions(pg: &support::Pg, seeded: &support::Seeded) -> Vec<Value> {
    sqlx::query_scalar(
        "SELECT to_jsonb(d) FROM approval_decision d WHERE d.tenant_id = $1 ORDER BY d.id",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the tenant's decision rows")
}

/// The project row, whole.
async fn project_row(pg: &support::Pg, project: &str) -> Value {
    sqlx::query_scalar("SELECT to_jsonb(p) FROM project p WHERE p.id = $1::uuid")
        .bind(project)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the project row")
}

pub(crate) async fn closure_gate(pg: &support::Pg, project: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM approval WHERE project_id = $1::uuid AND gate = 'closure'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the closure gate")
}

pub(crate) async fn close_approval(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) -> Uuid {
    support::approved_gate(
        pg,
        seeded.tenant,
        running,
        TOKEN,
        "projects.close",
        &json!({"id": project}),
    )
    .await
}

pub(crate) async fn close_with(
    running: &support::Running,
    project: &str,
    approval: Uuid,
) -> (u16, Value) {
    running
        .invoke_approved(
            "projects.close",
            TOKEN,
            json!({"id": project}),
            None,
            approval,
        )
        .await
}

/// A person signs in and a machine signs in through the same door; the registered kind tells
/// them apart. Without a delegation the machine is refused, never stored under another label.
/// @verify=PERSON.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_registered_kind_of_the_account_is_used() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;

    for kind in ["agent", "service"] {
        register(&pg, support::REVIEWER, kind).await;
        let gate = pending_gate(&pg, &seeded, "ordinary_choice").await;
        let (status, body) = decide(&running, gate, None).await;
        assert_eq!(status, 403, "{kind} without a delegation: {body}");
        assert_eq!(body["type"], "human_only_gate", "{body}");
        assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));

        let (status, body) = decide(&running, gate, Some(&delegation)).await;
        assert_eq!(status, 200, "{kind} under a delegation: {body}");
        assert_eq!(
            gate_state(&pg, gate).await,
            ("approved".to_owned(), vec!["rule".to_owned()])
        );
    }

    register(&pg, support::REVIEWER, "human").await;
    let gate = pending_gate(&pg, &seeded, "ordinary_choice").await;
    let (status, body) = decide(&running, gate, None).await;
    assert_eq!(status, 200, "a person: {body}");
    assert_eq!(
        gate_state(&pg, gate).await,
        ("approved".to_owned(), vec!["human".to_owned()])
    );
}

/// By default a person decides a closure: no delegation and no policy row that only names a kind
/// lets a machine approve or reject it. The tenant's setting gives a closure to an agent role
/// (#4717), and that decision is stored as the agent's, never human.
/// @verify=PERSON.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_is_decided_by_a_person() {
    // The gates are named here: the loops below follow the product's own list, so a gate that
    // leaves the list would leave the test with it.
    assert_eq!(
        conveyor_store::approval::CLOSURE_GATES,
        ["closure", "projects.close", "pm.close", "tranches.review"]
    );
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    for gate_name in conveyor_store::approval::CLOSURE_GATES {
        for policy in [None, Some("agent"), Some("service"), Some("rule")] {
            if let Some(policy) = policy {
                policy_names(&pg, &seeded, gate_name, policy).await;
            }
            let gate = pending_gate(&pg, &seeded, gate_name).await;
            for kind in ["agent", "service"] {
                register(&pg, support::REVIEWER, kind).await;
                for reference in [None, Some(delegation.as_str())] {
                    let (status, body) = decide(&running, gate, reference).await;
                    assert_eq!(
                        status, 403,
                        "{gate_name} by {kind}, policy {policy:?}, {reference:?}: {body}"
                    );
                    assert_eq!(body["type"], "human_only_gate", "{body}");
                    assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));
                }
                let (status, body) = running
                    .invoke(
                        "approvals.decide",
                        support::REVIEWER,
                        json!({"approval_id": gate, "decision": "reject", "note": "not yet",
                               "delegation_ref": delegation}),
                        None,
                        None,
                        None,
                    )
                    .await;
                assert_eq!(status, 403, "{gate_name} rejected by {kind}: {body}");
                assert_eq!(body["type"], "human_only_gate", "{body}");
                assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));
            }
        }
        register(&pg, support::REVIEWER, "human").await;
        // A person's decision under a delegation is a rule's decision, so it is refused too.
        let gate = pending_gate(&pg, &seeded, gate_name).await;
        let (status, body) = decide(&running, gate, Some(&delegation)).await;
        assert_eq!(status, 403, "{gate_name} as a rule: {body}");
        assert_eq!(body["type"], "human_only_gate", "{body}");
        assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));
    }

    // A person decides them, also while the policy row names a rule.
    for gate_name in conveyor_store::approval::CLOSURE_GATES {
        let gate = pending_gate(&pg, &seeded, gate_name).await;
        let (status, body) = decide(&running, gate, None).await;
        assert_eq!(status, 200, "{gate_name} by a person: {body}");
        assert_eq!(
            gate_state(&pg, gate).await,
            ("approved".to_owned(), vec!["human".to_owned()])
        );

        // The tenant gives the gate to an agent role: the agent's decision is stored as such.
        role_given(&pg, &seeded, gate_name).await;
        register(&pg, support::REVIEWER, "agent").await;
        let author = review_author(&pg).await;
        let gate = closing_gate(&pg, &seeded, gate_name, Some(author)).await;
        let (status, body) = decide(&running, gate, None).await;
        assert_eq!(status, 200, "{gate_name} given to an agent role: {body}");
        assert_eq!(
            gate_state(&pg, gate).await,
            ("approved".to_owned(), vec!["agent".to_owned()])
        );
        register(&pg, support::REVIEWER, "human").await;
    }
}

/// The closure gate was approved under an account that is registered as an agent now; the named
/// approval is by persons. The close is refused, the stored decision stays as it is, and a new
/// closure request is possible.
/// @verify=PERSON.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_earlier_closure_decision_by_an_agent_account_does_not_close() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    decided_by_a_later_agent(&pg, gate).await;
    let before = decision_rows(&pg, gate).await;

    let approval = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_human_decision_required", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");
    assert_eq!(decision_rows(&pg, gate).await, before);

    let next = close_request(&running, &project, &delegation).await;
    approve(&running, &next).await;
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "a person's decision closes: {body}");
    assert_eq!(decision_rows(&pg, gate).await, before);
}

/// A project closes on persons' decisions, and not while one approval it relies on is not a
/// person's: the closure gate, the named approval, or either under a rule's label.
/// @verify=PERSON.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closing_relies_on_a_persons_decision() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let closure = closure_gate(&pg, &project).await;
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    let label = |gate: Uuid, kind: &'static str| {
        sqlx::query("UPDATE approval_decision SET decided_by_kind = $2 WHERE approval_id = $1")
            .bind(gate)
            .bind(kind)
            .execute(&pg.super_pool)
    };
    for (gate, refused, code) in [
        (closure, 409, "closure_human_decision_required"),
        (approval, 403, "closure_person_required"),
    ] {
        for kind in ["rule", "agent", "service"] {
            label(gate, kind).await.expect("label the decision");
            let (status, body) = close_with(&running, &project, approval).await;
            assert_eq!(status, refused, "{kind}: {body}");
            assert_eq!(body["type"], code, "{kind}: {body}");
            assert_eq!(project_status(&running, &project).await, "active");
        }
        label(gate, "human").await.expect("restore the label");
    }
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "persons' decisions close: {body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// The closure gate is a person's; the named `projects.close` approval is not, wholly or in part.
/// @verify=PERSON.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_earlier_close_approval_by_an_agent_account_does_not_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    // Two approvals are required; one of the two accounts is registered as an agent now.
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    decided_by_a_later_agent(&pg, approval).await;
    let before = decision_rows(&pg, approval).await;

    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "closure_person_required", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");
    assert_eq!(decision_rows(&pg, approval).await, before);

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "persons' approvals close: {body}");
}

/// Both decisions were made under such an account.
/// @verify=PERSON.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_and_an_approval_by_agent_accounts_do_not_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    decided_by_a_later_agent(&pg, gate).await;
    decided_by_a_later_agent(&pg, approval).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "closure_person_required", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");
}

/// A standalone project has no closure gate. Its close rests on the named approval alone, so that
/// approval is a person's.
/// @verify=PERSON.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_standalone_project_closes_on_a_persons_approval() {
    let (pg, running, seeded) = fixture().await;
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
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    decided_by_a_later_agent(&pg, approval).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "closure_person_required", "{body}");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
}

/// Policy rows that name a rule or an agent for the closure do not stop a person from closing.
/// @verify=PERSON.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_closes_whatever_kind_the_policy_names() {
    for policy in ["rule", "agent"] {
        let (pg, running, seeded) = fixture().await;
        for action in ["closure", "projects.close"] {
            policy_names(&pg, &seeded, action, policy).await;
        }
        let project = closable_project(&pg, &running, &seeded).await;
        let (status, body) = close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 200, "policy {policy}: {body}");
    }
    // Nor does the tenant's setting: it lets an agent role decide too.
    let (pg, running, seeded) = fixture().await;
    for action in ["closure", "projects.close"] {
        role_given(&pg, &seeded, action).await;
    }
    let project = closable_project(&pg, &running, &seeded).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "given to an agent role: {body}");
}

/// A policy row that waives the approval waives it for a person, not for a machine.
/// @verify=PERSON.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waived_approval_does_not_let_a_machine_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    approval_waived(&pg, &seeded, "projects.close").await;
    let attempt = || {
        running.invoke(
            "projects.close",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
    };

    grant_agents(&pg, &seeded, &["projects.close"]).await;
    // The closure itself is given to an agent role: that is who decides, not who needs no approval.
    role_given(&pg, &seeded, "closure").await;
    register(&pg, TOKEN, "agent").await;
    let (status, body) = attempt().await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "approval_required", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");

    register(&pg, TOKEN, "human").await;
    let (status, body) = attempt().await;
    assert_eq!(status, 200, "{body}");
}

/// A policy row that waives the approval of a close leaves the closure decision needed: a person
/// closes without that approval once a person decided the closure.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waived_approval_leaves_the_closure_decision_needed() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    undecided(&pg, gate).await;
    approval_waived(&pg, &seeded, "projects.close").await;
    let attempt = || {
        running.invoke(
            "projects.close",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
    };

    let (status, body) = attempt().await;
    assert_eq!(status, 409, "the closure is undecided: {body}");
    assert_eq!(body["type"], "closure_gate_pending", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");

    let (status, body) = decide(&running, gate, None).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = attempt().await;
    assert_eq!(status, 200, "a person decided the closure: {body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// A person decides a closing gate in their own name: the decision is refused while it names a
/// delegation, the gate keeps waiting, and the same person then decides it without one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_decides_a_closing_gate_in_their_own_name() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    for gate_name in conveyor_store::approval::CLOSURE_GATES {
        let gate = pending_gate(&pg, &seeded, gate_name).await;
        let (status, body) = decide(&running, gate, Some(&delegation)).await;
        assert_eq!(status, 403, "{gate_name} under a delegation: {body}");
        assert_eq!(body["type"], "human_only_gate", "{gate_name}: {body}");
        assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));

        let (status, body) = decide(&running, gate, None).await;
        assert_eq!(status, 200, "{gate_name} without a delegation: {body}");
        assert_eq!(
            gate_state(&pg, gate).await,
            ("approved".to_owned(), vec!["human".to_owned()])
        );
    }
}

/// The person who owns the closure document does not carry the close with their own approval, also
/// when somebody else requested the gate. With another owner the same closure closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_owner_of_a_closure_does_not_close_on_their_own_approval() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    let approver = support::reviewer_id(&pg).await;
    let (requester, decided_by): (Uuid, Uuid) = sqlx::query_as(
        "SELECT a.requested_by, d.approver_id
           FROM approval a JOIN approval_decision d ON d.approval_id = a.id
          WHERE a.id = $1",
    )
    .bind(gate)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read who requested and who decided");
    assert_eq!(decided_by, approver);
    assert_ne!(requester, approver, "somebody else requested the closure");
    let owned_by = async |owner: Uuid| {
        let owned = sqlx::query(
            "UPDATE governed_asset SET owner_user_id = $2
              WHERE id = (SELECT (meta ->> 'closure_asset_id')::uuid FROM approval WHERE id = $1)",
        )
        .bind(gate)
        .bind(owner)
        .execute(&pg.super_pool)
        .await
        .expect("name the owner of the closure");
        assert_eq!(owned.rows_affected(), 1, "one closure document");
    };
    let approval = close_approval(&pg, &running, &seeded, &project).await;

    owned_by(approver).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_self_approved", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");

    owned_by(requester).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "another owner: {body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// A project that is closed stays closed, and its decisions stay as they were stored, when the
/// service is migrated, seeded and started again and the account that decided is an agent's now.
/// @verify=PERSON.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closed_projects_and_stored_decisions_are_unchanged() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    let project_before = project_row(&pg, &project).await;
    assert_eq!(project_before["status"], "closed", "{project_before}");
    let closure_before = decision_rows(&pg, gate).await;
    assert!(!closure_before.is_empty(), "the closure was decided");
    let decisions_before = tenant_decisions(&pg, &seeded).await;
    assert!(
        decisions_before.len() > closure_before.len(),
        "more decisions than the closure's own are stored"
    );

    register(&pg, support::REVIEWER, "agent").await;
    conveyor_store::migrate(&pg.owner)
        .await
        .expect("migrate again");
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("seed the catalogue again");
    let restarted = support::Running::start(&pg).await;

    assert_eq!(project_status(&restarted, &project).await, "closed");
    assert_eq!(project_row(&pg, &project).await, project_before);
    assert_eq!(decision_rows(&pg, gate).await, closure_before);
    assert_eq!(tenant_decisions(&pg, &seeded).await, decisions_before);
}

/// What an account approved before it was registered as an agent stays approved: the charter, the
/// baselines and the contract still carry a close that a person decides.
/// @verify=PERSON.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn earlier_baselines_and_contracts_still_carry_a_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let gates: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE project_id = $1::uuid AND gate IN ('charter', 'baseline') AND status = 'approved'",
    )
    .bind(&project)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the charter and baseline gates");
    assert_eq!(gates.len(), 4, "a charter and three baselines");
    for gate in &gates {
        decided_by_a_later_agent(&pg, *gate).await;
    }
    let agent: Uuid =
        sqlx::query_scalar("SELECT approver_id FROM approval_decision WHERE approval_id = $1")
            .bind(gates[0])
            .fetch_one(&pg.super_pool)
            .await
            .expect("the account that decided");
    for sql in [
        "UPDATE project_baseline SET approved_by = $2 WHERE project_id = $1::uuid",
        "UPDATE architecture_contract SET approved_by = $2
          WHERE project_id = $1::uuid AND status = 'live'",
        // The board decided the contract as a rule under the delegation it cites.
        "UPDATE approval_decision SET approver_id = $2, decided_by_kind = 'rule'
          WHERE approval_id IN (SELECT approval_id FROM architecture_contract
                                 WHERE project_id = $1::uuid AND status = 'live')",
    ] {
        let done = sqlx::query(sql)
            .bind(&project)
            .bind(agent)
            .execute(&pg.super_pool)
            .await
            .expect("record the approvals under that account");
        assert!(done.rows_affected() > 0, "{sql}");
    }
    let mut before = Vec::new();
    for gate in &gates {
        before.push(decision_rows(&pg, *gate).await);
    }

    // The closure was decided by a person, about the same baselines.
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    for (gate, rows) in gates.iter().zip(&before) {
        assert_eq!(&decision_rows(&pg, *gate).await, rows);
    }
}

/// An account registered as an agent approves a scope baseline and a change request under the
/// published delegation, and the work goes on under them.
/// @verify=PERSON.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_account_approves_a_baseline_and_a_change_under_a_delegation() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    register(&pg, support::REVIEWER, "agent").await;

    let (status, body) = running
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
        .await;
    assert_eq!(status, 201, "{body}");
    let gate: Uuid = text(output(&body), "approval_id").parse().expect("a gate");
    let (status, body) = decide(&running, gate, None).await;
    assert_eq!(status, 403, "no delegation is named: {body}");
    let (status, body) = decide(&running, gate, Some(&delegation)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        gate_state(&pg, gate).await,
        ("approved".to_owned(), vec!["rule".to_owned()])
    );
    let baseline: Uuid = sqlx::query_scalar(
        "SELECT id FROM project_baseline
          WHERE project_id = $1::uuid AND kind = 'scope' AND approved_by = $2",
    )
    .bind(&project)
    .bind(support::reviewer_id(&pg).await)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the scope baseline is approved");

    let (status, body) = running
        .invoke(
            "changes.request",
            TOKEN,
            json!({"project_id": project, "baseline_id": baseline, "title": "Move the scope",
                   "body": "a deliverable is added", "impact": {"scope": "one more deliverable"}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let change = text(output(&body), "change_id");
    let gate: Uuid = text(output(&body), "approval_id").parse().expect("a gate");
    let (status, body) = decide(&running, gate, Some(&delegation)).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "wbs.create",
            TOKEN,
            json!({"project_id": project, "kind": "deliverable", "title": "Under the change",
                   "change_id": change}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
}

/// The same route for a contract: the requester cannot approve it, and an account registered as an
/// agent decides and approves it under the delegation it names.
/// @verify=PERSON.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_account_approves_a_contract_under_a_delegation() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    register(&pg, support::REVIEWER, "agent").await;
    grant_agents(
        &pg,
        &seeded,
        &[
            "architecture.board_decide",
            "architecture.contracts_approve",
        ],
    )
    .await;

    let (status, body) = running
        .invoke(
            "architecture.contracts_request",
            TOKEN,
            json!({
                "project_id": project, "kind": "delivery_contract", "phase_code": "f",
                "title": "Delivery contract", "purpose": "govern the delivery",
                "scope": "the phase's acceptance",
                "review_date": chrono::Utc::now().date_naive() + chrono::Duration::days(30),
                "body": {"compliance": "the acceptance manifest at the published SHA",
                         "enacting_actions": ["architecture.contracts_approve"]},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let contract = text(output(&body), "id");
    let version = format!("\"{}\"", output(&body)["version"]);
    let mut decision = json!({
        "body_id": board(&pg, seeded.tenant_id).await, "decision": "approved",
        "subject_kind": "contract", "subject_id": contract,
    });
    let (status, body) = running
        .invoke(
            "architecture.board_decide",
            support::REVIEWER,
            decision.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "no delegation is named: {body}");
    decision["delegation_ref"] = json!(delegation);
    let (status, body) = running
        .invoke(
            "architecture.board_decide",
            support::REVIEWER,
            decision,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let approval = text(output(&body), "approval_id");
    let rows = decision_rows(&pg, approval.parse().expect("an approval")).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_ne!(rows[0]["decided_by_kind"], "human", "{rows:?}");
    assert_eq!(rows[0]["via"]["delegation_ref"], json!(delegation));

    let input = json!({"id": contract, "approval_id": approval, "delegation_ref": delegation});
    for (caller, expected) in [(TOKEN, 409), (support::REVIEWER, 200)] {
        let (status, body) = running
            .invoke(
                "architecture.contracts_approve",
                caller,
                input.clone(),
                Some(&version),
                None,
                None,
            )
            .await;
        assert_eq!(status, expected, "{caller}: {body}");
        if status == 409 {
            assert_eq!(body["type"], "requester_is_approver", "{body}");
        }
    }
}

/// One stored closure, as `fixtures/closure_decision_cases.json` describes it.
#[derive(serde::Deserialize)]
struct ClosureCase {
    case: String,
    required: i32,
    status: String,
    event: Option<String>,
    decisions: Vec<CaseDecision>,
    closes: bool,
    /// The refusal, when it does not close.
    engine: Option<String>,
}

#[derive(serde::Deserialize)]
struct CaseDecision {
    account: String,
    label: String,
    decision: String,
    delegation: bool,
}

/// Store `case` on the project's closure gate. A case about something that happened since is
/// stored as if it were two days old.
async fn record_closure(pg: &support::Pg, project: &str, gate: Uuid, case: &ClosureCase) {
    let event = case.event.as_deref().unwrap_or_default();
    let age = if matches!(event, "later_baseline" | "reopened") {
        2
    } else {
        0
    };
    // Undo the case before this one.
    for sql in [
        "DELETE FROM approval_decision WHERE approval_id = $1",
        "DELETE FROM approval WHERE meta->>'newer_than' = $1::uuid::text",
        "UPDATE project SET meta = meta - 'reopened_at'
          WHERE id = (SELECT project_id FROM approval WHERE id = $1)",
    ] {
        sqlx::query(sql)
            .bind(gate)
            .execute(&pg.super_pool)
            .await
            .unwrap_or_else(|error| panic!("{}: {error}: {sql}", case.case));
    }
    sqlx::query(
        "UPDATE approval SET required_decisions = $2, status = $3,
                created_at = now() - make_interval(days => $4) WHERE id = $1",
    )
    .bind(gate)
    .bind(case.required)
    .bind(&case.status)
    .bind(age)
    .execute(&pg.super_pool)
    .await
    .expect("set the closure gate");
    for decision in &case.decisions {
        let account: Uuid = if decision.account == "requester" {
            sqlx::query_scalar("SELECT requested_by FROM approval WHERE id = $1")
                .bind(gate)
                .fetch_one(&pg.super_pool)
                .await
                .expect("the requester")
        } else {
            sqlx::query_scalar(
                "INSERT INTO app_user (display_name, kind) VALUES ('Recorded approver', $1)
                 RETURNING id",
            )
            .bind(&decision.account)
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the account")
        };
        #[derive(sqlx::FromRow)]
        struct ClosureReviewRow {
            id: Uuid,
            version: i64,
            content_hash: Option<String>,
            published_at: chrono::DateTime<chrono::Utc>,
            updated_at: chrono::DateTime<chrono::Utc>,
        }
        let document: ClosureReviewRow = sqlx::query_as(
            "SELECT d.id, d.version, d.content_hash, d.published_at, d.updated_at
               FROM document d
              WHERE d.tenant_id = (SELECT tenant_id FROM approval WHERE id = $1)
                AND d.project_id = (SELECT project_id FROM approval WHERE id = $1)
                AND d.category = 'closure-review'
                AND d.published_at IS NOT NULL AND d.status = 'active'
              ORDER BY d.updated_at DESC, d.id DESC LIMIT 1",
        )
        .bind(gate)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the project's published closure review");
        let closure_document = json!({
            "id": document.id.to_string(),
            "revision": document.version,
            "content_hash": document.content_hash.unwrap_or_default(),
            "published_at": document.published_at.to_rfc3339(),
            "updated_at": document.updated_at.to_rfc3339(),
        });
        let via = if decision.delegation {
            json!({"channel": "internal", "delegation_ref": Uuid::now_v7(),
                   "closure_document": closure_document})
        } else {
            json!({"channel": "web", "closure_document": closure_document})
        };
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind, via, created_at)
             SELECT tenant_id, id, $2, $3, $4, $5, now() - make_interval(days => $6)
               FROM approval WHERE id = $1",
        )
        .bind(gate)
        .bind(account)
        .bind(&decision.decision)
        .bind(&decision.label)
        .bind(via)
        .bind(age)
        .execute(&pg.super_pool)
        .await
        .expect("store the decision");
    }
    match event {
        // The fixture approved the scope baseline today; the decision is two days old.
        "" | "later_baseline" => {}
        "reopened" => {
            let reopened = sqlx::query(
                "UPDATE project SET meta = meta || jsonb_build_object(
                     'reopened_at', now() - interval '1 day') WHERE id = $1::uuid",
            )
            .bind(project)
            .execute(&pg.super_pool)
            .await
            .expect("reopen the project");
            assert_eq!(reopened.rows_affected(), 1);
        }
        "newer_gate_rejected" | "newer_gate_pending" => {
            sqlx::query(
                "INSERT INTO approval
                     (tenant_id, project_id, gate, kind, status, requested_by, meta, created_at)
                 SELECT tenant_id, project_id, gate, kind, $2, requested_by,
                        meta || jsonb_build_object('newer_than', id), now()
                   FROM approval WHERE id = $1",
            )
            .bind(gate)
            .bind(event.trim_start_matches("newer_gate_"))
            .execute(&pg.super_pool)
            .await
            .expect("a newer closure gate");
        }
        // A closure gate as `approvals.request` could store it before it was refused there.
        "newer_stray_gate" | "newer_stray_gate_rejected" | "newer_empty_asset_gate" => {
            let (status, asset) = match event {
                "newer_stray_gate" => ("pending", json!({})),
                "newer_stray_gate_rejected" => ("rejected", json!({})),
                _ => ("pending", json!({"closure_asset_id": ""})),
            };
            sqlx::query(
                "INSERT INTO approval
                     (tenant_id, project_id, gate, kind, status, requested_by, meta, created_at)
                 SELECT tenant_id, project_id, gate, kind, $2, requested_by,
                        $3::jsonb || jsonb_build_object('newer_than', id), now()
                   FROM approval WHERE id = $1",
            )
            .bind(gate)
            .bind(status)
            .bind(asset)
            .execute(&pg.super_pool)
            .await
            .expect("a newer closure gate without an asset");
        }
        other => panic!("{}: unknown event {other}", case.case),
    }
}

/// The engine and the nine-gate evaluator answer the same stored closures the same way: both read
/// `fixtures/closure_decision_cases.json` (`scripts/ci/tests/nine_gate_evaluator.sh` NINEGATE.7).
/// Also proves PERSON.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_engine_answers_the_shared_closure_cases() {
    #[derive(serde::Deserialize)]
    struct Shared {
        cases: Vec<ClosureCase>,
    }
    let shared: Shared = serde_json::from_str(include_str!("fixtures/closure_decision_cases.json"))
        .expect("the shared cases");
    let (closing, refused): (Vec<_>, Vec<_>) = shared.cases.iter().partition(|case| case.closes);
    assert!(
        closing.len() >= 2 && refused.len() >= 14,
        "the shared cases"
    );

    // One project per closing case. The refused cases run first on the first project, so its close
    // afterwards shows that nothing but the stored closure stood in the way.
    for (index, last) in closing.iter().enumerate() {
        let (pg, running, seeded) = fixture().await;
        let project = closable_project(&pg, &running, &seeded).await;
        let gate = closure_gate(&pg, &project).await;
        let approval = close_approval(&pg, &running, &seeded, &project).await;
        for case in refused.iter().filter(|_| index == 0) {
            record_closure(&pg, &project, gate, case).await;
            let (status, body) = close_with(&running, &project, approval).await;
            assert_eq!(status, 409, "{}: {body}", case.case);
            assert_eq!(
                body["type"].as_str(),
                case.engine.as_deref(),
                "{}: {body}",
                case.case
            );
            assert_eq!(project_status(&running, &project).await, "active");
        }
        record_closure(&pg, &project, gate, last).await;
        let (status, body) = close_with(&running, &project, approval).await;
        assert_eq!(status, 200, "{}: {body}", last.case);
        assert_eq!(project_status(&running, &project).await, "closed");
    }
}

/// An approved governed asset names its approver, the time and the kind.
/// @verify=PERSON.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_governed_asset_approval_records_its_decider() {
    let (pg, running, seeded) = fixture().await;
    let reviewer = support::reviewer_id(&pg).await;
    grant_agents(&pg, &seeded, &["governed_assets.approve"]).await;
    for kind in ["human", "agent"] {
        register(&pg, support::REVIEWER, kind).await;
        let asset: Uuid = sqlx::query_scalar(
            "INSERT INTO governed_asset
                 (tenant_id, kind, key, title, body, status, owner_user_id, meta)
             VALUES ($1, 'mandate', $2, 'An asset', 'Its body.', 'in_review', $3,
                     '{\"kept\": true}'::jsonb)
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("asset-{}", Uuid::now_v7().simple()))
        .bind(seeded.user_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert an asset in review");
        let (status, body) = running
            .invoke(
                "governed_assets.approve",
                support::REVIEWER,
                json!({"id": asset}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        let meta: Value = sqlx::query_scalar("SELECT meta FROM governed_asset WHERE id = $1")
            .bind(asset)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the asset");
        assert_recorded(&meta, reviewer, kind);
        assert_eq!(meta["kept"], true, "{meta}");
    }
}

/// The approval through a family's own `transition` is recorded too. The record is the server's:
/// a caller cannot write it on a draft, and an edit after the approval keeps it.
/// @verify=PERSON.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_transition_records_the_approver_and_an_edit_keeps_it() {
    let (pg, running, seeded) = fixture().await;
    let reviewer = support::reviewer_id(&pg).await;
    let claimed = json!({"approval": {"approver_id": "someone", "decided_by_kind": "human"}});
    for (family, kind) in [
        ("requirements", "human"),
        ("principles", "agent"),
        ("decisions", "human"),
    ] {
        register(&pg, support::REVIEWER, kind).await;
        grant_agents(&pg, &seeded, &[&format!("{family}.transition")]).await;
        let mut meta = claimed.clone();
        meta["note"] = json!("first");
        let (status, body) = running
            .invoke(
                &format!("{family}.create"),
                TOKEN,
                json!({"title": format!("Recorded {family}"), "body": "Its body.", "meta": meta}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{family}: {body}");
        assert_eq!(
            output(&body)["meta"],
            json!({"note": "first"}),
            "{family}: a draft carries no approval"
        );
        let id = text(output(&body), "id");
        for (subject, to) in [(TOKEN, "in_review"), (support::REVIEWER, "approved")] {
            let (status, body) = running
                .invoke(
                    &format!("{family}.transition"),
                    subject,
                    json!({"id": id, "to": to}),
                    None,
                    None,
                    None,
                )
                .await;
            assert_eq!(status, 200, "{family} to {to}: {body}");
        }
        let read = || async {
            sqlx::query_as::<_, (Value, i64)>(
                "SELECT meta, version::bigint FROM governed_asset WHERE id = $1::uuid",
            )
            .bind(&id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the asset")
        };
        let (approved, version) = read().await;
        assert_recorded(&approved, reviewer, kind);

        let mut meta = claimed.clone();
        meta["note"] = json!("second");
        let (status, body) = running
            .invoke(
                &format!("{family}.update"),
                TOKEN,
                json!({"id": id, "meta": meta}),
                Some(&format!("\"{version}\"")),
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{family}: {body}");
        let (edited, _) = read().await;
        assert_eq!(edited["note"], "second", "{family}: {edited}");
        assert_eq!(edited["approval"], approved["approval"], "{family}");
    }
}

fn assert_recorded(meta: &Value, approver: Uuid, kind: &str) {
    let approval = &meta["approval"];
    assert_eq!(approval["approver_id"], approver.to_string(), "{meta}");
    assert_eq!(approval["decided_by_kind"], kind, "{meta}");
    assert!(approval["approved_at"].is_string(), "{meta}");
}

/// An approved architecture artefact names its approver, the time and the kind; the draft that
/// supersedes it starts without them.
/// @verify=PERSON.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_artefact_approval_records_its_decider() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let artifact_type_id = arch::type_id(&f.running, "compliance_review").await;
    let created = arch::artifact(
        &f.running,
        "g",
        "hld",
        "catalog",
        "compliance_review",
        arch::artifact_extra(
            &f,
            &project,
            "compliance_review",
            "catalog",
            artifact_type_id,
        )
        .await,
    )
    .await;
    let id: Uuid = arch::id_of(&created).parse().expect("the artefact id");
    register(&f.pg, support::REVIEWER, "agent").await;
    grant_agents(&f.pg, &f.seeded, &["architecture.artifacts_approve"]).await;
    let version = created["version"].as_i64().unwrap_or(1);
    let (status, body) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({"id": id}),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let meta: Value = sqlx::query_scalar("SELECT meta FROM architecture_artifact WHERE id = $1")
        .bind(id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("read the artefact");
    let reviewer = support::reviewer_id(&f.pg).await;
    assert_recorded(&meta, reviewer, "agent");

    let mut copied = meta.clone();
    copied
        .as_object_mut()
        .expect("the metadata")
        .remove("approval");
    let version = body["version"].as_i64().expect("the approved version");
    let (status, body) = arch::call(
        &f.running,
        "architecture.artifacts_supersede",
        json!({"id": id}),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert!(matches!(status, 200 | 201), "{status}: {body}");
    let successor: Value =
        sqlx::query_scalar("SELECT meta FROM architecture_artifact WHERE supersedes_id = $1")
            .bind(id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("read the successor");
    assert_eq!(successor, copied, "a new draft carries no approval");
}

/// Publishing a capability takes a person's approval: an account registered as an agent cannot give
/// it, and what such an account approved earlier no longer carries a release.
/// Also proves PERSON.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_accounts_approval_does_not_publish_a_capability() {
    let (pg, running, _) = fixture().await;
    let (status, body) = running
        .invoke(
            "capabilities.design",
            TOKEN,
            json!({"code": "person_publish", "label": "A capability"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let capability = text(output(&body), "id");
    let version = format!("\"{}\"", output(&body)["version"]);

    for (case, expected) in [
        ("a person, registered as an agent later", 403),
        ("a person", 200),
    ] {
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
        let gate: Uuid = text(output(&body), "id").parse().expect("a gate");

        register(&pg, support::REVIEWER, "agent").await;
        let (status, body) = decide(&running, gate, None).await;
        assert_eq!(
            status, 403,
            "an agent account approves nothing itself: {body}"
        );
        register(&pg, support::REVIEWER, "human").await;
        let (status, body) = decide(&running, gate, None).await;
        assert_eq!(status, 200, "{body}");
        if expected == 403 {
            decided_by_a_later_agent(&pg, gate).await;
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
        assert_eq!(status, expected, "{case}: {body}");
        if expected == 403 {
            assert_eq!(body["type"], "human_decision_required", "{body}");
        }
    }
}

/// A closure decision is tied to the closure-review document's revision and content hash it
/// saw: an approved and unchanged document closes, and an edit after the approval is stale.
/// @verify=PERSON.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_decision_is_tied_to_the_closure_review_revision() {
    let (pg, running, seeded) = fixture().await;
    // Approved and unchanged: the decision records the document revision and the close succeeds.
    let project = closable_project(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    let rows = decision_rows(&pg, gate).await;
    let document = &rows[0]["via"]["closure_document"];
    assert!(document["id"].is_string(), "{rows:?}");
    assert!(document["revision"].is_i64(), "{rows:?}");
    assert!(document["content_hash"].is_string(), "{rows:?}");
    let document_id: Uuid = document["id"]
        .as_str()
        .expect("a document id")
        .parse()
        .expect("a uuid");
    let (version, content_hash): (i64, Option<String>) =
        sqlx::query_as("SELECT version, content_hash FROM document WHERE id = $1")
            .bind(document_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the closure-review document");
    assert_eq!(Some(version), document["revision"].as_i64(), "{rows:?}");
    assert_eq!(
        content_hash.as_deref(),
        document["content_hash"].as_str(),
        "{rows:?}"
    );
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "approved and unchanged closes: {body}");

    // An edit after the approval changes the document's revision/content hash: the close refuses.
    // A second fixture has its own tenant database (delegation_ref creates the P0 project once).
    let (edit_pg, edit_running, edit_seeded) = fixture().await;
    let (edited, delegation) =
        closable_project_with_delegation(&edit_pg, &edit_running, &edit_seeded).await;
    let edited_gate = closure_gate(&edit_pg, &edited).await;
    let (document_id, version): (Uuid, i64) = sqlx::query_as(
        "SELECT id, version FROM document
          WHERE tenant_id = $1 AND project_id = $2::uuid AND category = 'closure-review'
            AND published_at IS NOT NULL AND status = 'active'
          ORDER BY updated_at DESC, id DESC LIMIT 1",
    )
    .bind(edit_seeded.tenant_id)
    .bind(&edited)
    .fetch_one(&edit_pg.super_pool)
    .await
    .expect("the project's published closure review");
    let (status, body) = edit_running
        .invoke(
            "documents.update",
            TOKEN,
            json!({
                "id": document_id,
                "body": "# Closure review\n\n## Outcome vs acceptance\n\nMet after an edit.\n\n\
                         ## Evidence\n\nThe edited review.\n\n## Open items\n\nNone.\n\n\
                         ## Decision\n\nClose.\n",
            }),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "edit the closure review: {body}");
    let before = decision_rows(&edit_pg, edited_gate).await;
    let (status, body) = close(&edit_pg, &edit_running, &edit_seeded, &edited).await;
    assert_eq!(
        status, 409,
        "an edited closure review makes the decision stale: {body}"
    );
    assert_eq!(body["type"], "closure_document_stale", "{body}");
    assert_eq!(project_status(&edit_running, &edited).await, "active");
    assert_eq!(
        decision_rows(&edit_pg, edited_gate).await,
        before,
        "the stored decision stays as it was"
    );

    // The refusal has a way forward: a new closure is requested, a person decides it on the
    // review as it is now, and the project closes. A decision that still holds is not replaced.
    let next = close_request(&edit_running, &edited, &delegation).await;
    assert_ne!(next, edited_gate.to_string());
    approve(&edit_running, &next).await;
    let (status, body) = edit_running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({"id": edited, "closure": "Again.", "delegation_ref": delegation,
                   "evidence": {"manifest": "acceptance/programme/T.toml"}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_already_requested", "{body}");
    let approval = close_approval(&edit_pg, &edit_running, &edit_seeded, &edited).await;
    let (status, body) = close_with(&edit_running, &edited, approval).await;
    assert_eq!(status, 200, "the new decision closes: {body}");
    assert_eq!(decision_rows(&edit_pg, edited_gate).await, before);
}

/// A closure decision that names its closure review names the project's published review as it is
/// now, with its id, revision and content hash together. Any other or partial name is refused and
/// stores nothing; the right three are accepted and recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_decision_names_its_review_rightly_or_not_at_all() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    let review = decision_rows(&pg, gate).await[0]["via"]["closure_document"].clone();
    undecided(&pg, gate).await;
    let (id, hash) = (&review["id"], &review["content_hash"]);
    let revision = review["revision"].as_i64().expect("the review's revision");
    let decide_naming = async |named: &[(&str, Value)]| {
        let mut input = json!({
            "approval_id": gate, "decision": "approve", "note": "the evidence was read",
        });
        for (field, value) in named {
            input[format!("closure_document_{field}")] = value.clone();
        }
        running
            .invoke(
                "approvals.decide",
                support::REVIEWER,
                input,
                None,
                None,
                None,
            )
            .await
    };
    let three = |id: &Value, revision: i64, hash: &Value| {
        [
            ("id", id.clone()),
            ("revision", json!(revision)),
            ("content_hash", hash.clone()),
        ]
    };

    for (what, named) in [
        (
            "a document that does not exist",
            three(&json!(Uuid::now_v7()), revision, hash),
        ),
        (
            "a document that is no closure review",
            three(&json!(delegation), revision, hash),
        ),
        ("an earlier revision", three(id, revision - 1, hash)),
        (
            "another content hash",
            three(id, revision, &json!("0".repeat(64))),
        ),
    ] {
        let (status, body) = decide_naming(named.as_slice()).await;
        assert_eq!(status, 409, "{what}: {body}");
        assert_eq!(body["type"], "closure_document_stale", "{what}: {body}");
        assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));
    }
    let right = three(id, revision, hash);
    for left_out in 0..right.len() {
        let mut part = right.to_vec();
        part.remove(left_out);
        for named in [part.as_slice(), &right[left_out..=left_out]] {
            let (status, body) = decide_naming(named).await;
            assert_eq!(status, 422, "{named:?}: {body}");
            assert_eq!(body["errors"][0]["field"], "closure_document_id", "{body}");
            assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));
        }
    }

    let (status, body) = decide_naming(right.as_slice()).await;
    assert_eq!(status, 200, "the review as it is now: {body}");
    let rows = decision_rows(&pg, gate).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["via"]["closure_document"], review, "{rows:?}");
}

/// A review outcome is stored with the kind of the account that recorded it: a registered
/// agent-operated account is an agent although its row says human, and a person is a person.
/// @verify=PERSON.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_outcome_records_the_registered_kind_of_its_decider() {
    let (pg, running, seeded) = fixture().await;
    let (_, agent_login) = agent_operated_approver(&pg, &seeded).await;
    for (login, kind) in [(agent_login, "agent"), (support::REVIEWER, "human")] {
        for (action, input, outcome) in [
            (
                "review.waive",
                json!({"gate": "blog.review", "waived_rule": "C1", "reason": "read"}),
                "approved",
            ),
            (
                "review.reject",
                json!({"gate": "blog.review", "checklist_row": "C1", "reason": "read"}),
                "rejected",
            ),
        ] {
            let (status, body) = running.invoke(action, login, input, None, None, None).await;
            assert!(matches!(status, 200 | 201), "{action} by {login}: {body}");
            let approval: Uuid = text(output(&body), "approval_id").parse().expect("a uuid");
            assert_eq!(
                gate_state(&pg, approval).await,
                (outcome.to_owned(), vec![kind.to_owned()]),
                "{action} by {login}"
            );
        }
    }
}

/// An outcome that only a person may record is refused to an agent as exactly that, and an outcome
/// about a card that is not there as a missing one. Neither is an internal error and neither leaves
/// a gate, a decision or the action's own refusal row.
async fn a_refused_review_outcome_names_its_reason(action: &str, input: Value) {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &[action]).await;
    let stored = || {
        sqlx::query_as::<_, (i64, i64, i64)>(
            "SELECT (SELECT count(*) FROM approval), (SELECT count(*) FROM approval_decision),
                    (SELECT count(*) FROM gate_refusal WHERE reason = 'read')",
        )
        .fetch_one(&pg.super_pool)
    };
    let before = stored().await.expect("count what is stored");
    let call = |gate: &str, card: Option<Uuid>| {
        let mut input = input.clone();
        input["gate"] = json!(gate);
        if let Some(card) = card {
            input["card_id"] = json!(card);
        }
        running.invoke(action, support::REVIEWER, input, None, None, None)
    };

    register(&pg, support::REVIEWER, "agent").await;
    for gate in [
        "documents.delete",
        "erp.payment_create",
        "site.publish_page",
    ] {
        let (status, body) = call(gate, None).await;
        assert_eq!(status, 403, "{action} on {gate}: {body}");
        assert_eq!(
            body["type"], "human_only_gate",
            "{action} on {gate}: {body}"
        );
    }
    let (status, body) = call("blog.review", Some(Uuid::now_v7())).await;
    assert_eq!(status, 404, "{action} about a missing card: {body}");
    assert_eq!(
        stored().await.expect("count what is stored"),
        before,
        "{action} wrote nothing"
    );

    register(&pg, support::REVIEWER, "human").await;
    let (status, body) = call("documents.delete", None).await;
    assert!(matches!(status, 200 | 201), "{action} by a person: {body}");
}

/// @verify=PERSON.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_review_rejection_names_its_reason() {
    a_refused_review_outcome_names_its_reason(
        "review.reject",
        json!({"checklist_row": "C1", "reason": "read"}),
    )
    .await;
}

/// @verify=PERSON.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_review_waiver_names_its_reason() {
    a_refused_review_outcome_names_its_reason(
        "review.waive",
        json!({"waived_rule": "C1", "reason": "read"}),
    )
    .await;
}

/// A decision through the registered agent-operated account is stored as the agent it is, never
/// as a person, also when the account row and the decision label say human. By default it does not
/// decide a closure, and a closure stored under it does not close when the tenant does not give the
/// closure to an agent role; a real human account's decision passes.
/// @verify=PERSON.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_operated_accounts_decision_is_never_a_persons() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let (agent_id, agent_login) = agent_operated_approver(&pg, &seeded).await;

    // The registration drives account_is_person_tx: the stored kind is human here.
    let mut conn = pg
        .super_pool
        .acquire()
        .await
        .expect("acquire the owner connection");
    let person = conveyor_store::approval::account_is_person_tx(&mut conn, agent_id)
        .await
        .expect("read the account kind");
    assert!(
        !person,
        "the registered agent-operated account is not a person"
    );
    drop(conn);

    // Without a policy row or a delegation the writer refuses the machine decision; nothing is
    // stored and the gate stays pending.
    let gate = pending_gate(&pg, &seeded, "baseline").await;
    judges_a_baseline(&pg, &seeded, gate).await;
    let (status, body) = decide_as(&running, agent_login, gate, None).await;
    assert_eq!(
        status, 403,
        "registered account without a delegation: {body}"
    );
    assert_eq!(body["type"], "human_only_gate", "{body}");
    assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));

    // With the tenant's setting for that kind of gate the decision is stored agent, never human.
    role_given(&pg, &seeded, "baseline").await;
    let gate = pending_gate(&pg, &seeded, "baseline").await;
    judges_a_baseline(&pg, &seeded, gate).await;
    let (status, body) = decide_as(&running, agent_login, gate, None).await;
    assert_eq!(
        status, 200,
        "the policy admits the registered account: {body}"
    );
    assert_eq!(
        gate_state(&pg, gate).await,
        ("approved".to_owned(), vec!["agent".to_owned()])
    );
    let rows = decision_rows(&pg, gate).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["approver_id"], agent_id.to_string(), "{rows:?}");
    assert_eq!(rows[0]["decided_by_kind"], "agent", "{rows:?}");

    // With a delegation the decision stays a rule's.
    let gate = pending_gate(&pg, &seeded, "ordinary_choice").await;
    let (status, body) = decide_as(&running, agent_login, gate, Some(&delegation)).await;
    assert_eq!(
        status, 200,
        "the registered account under a delegation: {body}"
    );
    assert_eq!(
        gate_state(&pg, gate).await,
        ("approved".to_owned(), vec!["rule".to_owned()])
    );

    // A closure gate approved only by the registered account does not close by default.
    let gate = closure_gate(&pg, &project).await;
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
    policy_names(&pg, &seeded, "closure", "agent").await;
    let (status, body) = decide_as(&running, agent_login, gate, None).await;
    assert_eq!(
        status, 403,
        "the registered account decides the closure gate: {body}"
    );
    assert_eq!(body["type"], "human_only_gate", "{body}");
    assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));

    // The tenant's setting admits it, and its decision is stored as the agent's.
    role_given(&pg, &seeded, "closure").await;
    reviewed_by_another(&pg, &project).await;
    let (status, body) = decide_as(&running, agent_login, gate, None).await;
    assert_eq!(status, 200, "the tenant gave the closure to a role: {body}");
    let rows = decision_rows(&pg, gate).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["approver_id"], agent_id.to_string(), "{rows:?}");
    assert_eq!(rows[0]["decided_by_kind"], "agent", "{rows:?}");

    // The tenant gave the closure back to a person: the agent's decision no longer carries it.
    policy_names(&pg, &seeded, "closure", "human").await;
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 409, "the closure is a person's again: {body}");
    assert_eq!(body["type"], "closure_human_decision_required", "{body}");

    // Nor does a closure close that carries its decision from before, under a person's label.
    let labelled = sqlx::query(
        "UPDATE approval_decision SET decided_by_kind = 'human', via = NULL
          WHERE approval_id = $1 AND approver_id = $2",
    )
    .bind(gate)
    .bind(agent_id)
    .execute(&pg.super_pool)
    .await
    .expect("store the registered account's decision under a person's label");
    assert_eq!(labelled.rows_affected(), 1);
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(
        status, 409,
        "only the agent-operated account approved: {body}"
    );
    assert_eq!(body["type"], "closure_human_decision_required", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");

    // A real human account's decision passes and the project closes.
    sqlx::query("DELETE FROM approval_decision WHERE approval_id = $1")
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("clear the registered account's decision");
    sqlx::query("UPDATE approval SET status = 'pending' WHERE id = $1")
        .bind(gate)
        .execute(&pg.super_pool)
        .await
        .expect("reopen the closure gate");
    register(&pg, support::REVIEWER, "human").await;
    let (status, body) = decide(&running, gate, None).await;
    assert_eq!(status, 200, "a real human account decides: {body}");
    assert_eq!(
        gate_state(&pg, gate).await,
        ("approved".to_owned(), vec!["human".to_owned()])
    );
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(
        status, 200,
        "a real human account's decision passes: {body}"
    );
}

/// The checked-in agent-operated registration is embedded and parsed by the store, and a
/// malformed registration is refused rather than read as an empty list. (A missing file fails
/// the build through `include_str!`.)
/// @verify=PERSON.11
#[test]
fn the_agent_operated_registration_is_parsed_or_refused() {
    use conveyor_store::approval::{account_id_is_agent_operated, parse_agent_operated_accounts};
    for id in [
        AGENT_OPERATED_APPROVER,
        "01a1e607-17d9-77d3-98d3-a43a87c4633d",
        "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
    ] {
        let account: Uuid = id.parse().expect("a uuid");
        assert!(
            account_id_is_agent_operated(account).expect("the checked-in registration"),
            "{id}"
        );
    }
    assert!(
        !account_id_is_agent_operated(Uuid::now_v7()).expect("the checked-in registration"),
        "an unregistered account"
    );
    for bad in [
        "",
        "{not json",
        r#"{"schema":"wrong","accounts":[{"id":"01a1e8a7-8b23-76a9-9114-aafb95f7a545","display_name":"A","why":"w"}]}"#,
        r#"{"schema":"agent-operated-accounts/v1","accounts":[]}"#,
        r#"{"schema":"agent-operated-accounts/v1","accounts":[{"id":"not-a-uuid","display_name":"A","why":"w"}]}"#,
        r#"{"schema":"agent-operated-accounts/v1","accounts":[{"id":"01a1e8a7-8b23-76a9-9114-aafb95f7a545","display_name":"","why":"w"}]}"#,
        r#"{"schema":"agent-operated-accounts/v1","accounts":[{"id":"01a1e8a7-8b23-76a9-9114-aafb95f7a545","display_name":"A","why":""}]}"#,
        r#"{"schema":"agent-operated-accounts/v1","accounts":[{"id":"01a1e8a7-8b23-76a9-9114-aafb95f7a545","display_name":"A","why":"w"},{"id":"01a1e8a7-8b23-76a9-9114-aafb95f7a545","display_name":"B","why":"w"}]}"#,
    ] {
        assert!(parse_agent_operated_accounts(bad).is_err(), "{bad}");
    }
    let valid = r#"{"schema":"agent-operated-accounts/v1","accounts":[{"id":"01a1e8a7-8b23-76a9-9114-aafb95f7a545","display_name":"conveyor-approver","why":"used by agents"}]}"#;
    let parsed = parse_agent_operated_accounts(valid).expect("a valid registration");
    assert_eq!(parsed.len(), 1);
    assert!(parsed.contains(&AGENT_OPERATED_APPROVER.parse::<Uuid>().expect("a uuid")));
}

/// A closure gate that also carries an earlier decision by a job's meeting seat, which names no
/// account, closes on the person's decision.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_seats_decision_on_a_closure_gate_does_not_count_or_fail() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    // The seat's job binding is not needed by any reader here, so the row is stored without it.
    let mut tx = pg.super_pool.begin().await.expect("begin");
    sqlx::query("SET LOCAL session_replication_role = replica")
        .execute(&mut *tx)
        .await
        .expect("store the row without its binding");
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, job_binding_id, participant_kind, decision,
              decided_by_kind, via, created_at)
         SELECT $1, $2, $3, 'job', 'approve', 'agent', '{\"channel\": \"meeting\"}'::jsonb,
                min(created_at) - interval '1 microsecond'
           FROM approval_decision WHERE approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .bind(Uuid::now_v7())
    .execute(&mut *tx)
    .await
    .expect("store the seat's decision");
    tx.commit().await.expect("commit");

    let persons: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision WHERE approval_id = $1 AND approver_id IS NOT NULL",
    )
    .bind(gate)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the persons' decisions");
    assert_eq!(persons, 1);

    let approval = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "{body}");
}
