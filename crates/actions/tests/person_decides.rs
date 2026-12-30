//! conveyor#4616 — a person decides a project or tranche closure.
//!
//! The registered kind of the account decides whether a decision is a person's, on every surface.
//! A machine's decision names the delegation it acts under; a closure is never a machine's.

use crate::arch;
use crate::support;

use serde_json::{Value, json};
use support::close::*;
use uuid::Uuid;

/// Register the account behind `subject` as `kind`.
async fn register(pg: &support::Pg, subject: &str, kind: &str) {
    let updated = sqlx::query("UPDATE app_user SET kind = $2 WHERE oidc_subject = $1")
        .bind(subject)
        .bind(kind)
        .execute(&pg.super_pool)
        .await
        .expect("register the account's kind");
    assert_eq!(updated.rows_affected(), 1, "one account {subject}");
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

async fn decide(
    running: &support::Running,
    approval: Uuid,
    delegation: Option<&str>,
) -> (u16, Value) {
    let mut input = json!({"approval_id": approval, "decision": "approve"});
    if let Some(delegation) = delegation {
        input["delegation_ref"] = json!(delegation);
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

/// The tenant's policy row for `action` names `approver` as the kind that decides.
async fn policy_names(pg: &support::Pg, seeded: &support::Seeded, action: &str, approver: &str) {
    sqlx::query(
        "INSERT INTO approval_policy (tenant_id, action, approval, self_approval, approver_kind)
         VALUES ($1, $2, 'required', 'forbidden', $3)
         ON CONFLICT (tenant_id, action) DO UPDATE SET approver_kind = excluded.approver_kind",
    )
    .bind(seeded.tenant_id)
    .bind(action)
    .bind(approver)
    .execute(&pg.super_pool)
    .await
    .expect("a policy that names the approver");
}

/// Every decision row of a gate, whole.
async fn decision_rows(pg: &support::Pg, gate: Uuid) -> Vec<Value> {
    sqlx::query_scalar(
        "SELECT to_jsonb(d) FROM approval_decision d WHERE d.approval_id = $1 ORDER BY d.id",
    )
    .bind(gate)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the decision rows")
}

async fn closure_gate(pg: &support::Pg, project: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM approval WHERE project_id = $1::uuid AND gate = 'closure'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the closure gate")
}

async fn close_approval(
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

async fn close_with(running: &support::Running, project: &str, approval: Uuid) -> (u16, Value) {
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

/// No delegation and no policy row lets a machine decide a closure.
/// @verify=PERSON.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_is_decided_by_a_person() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    for gate_name in conveyor_store::approval::CLOSURE_GATES {
        for policy in ["agent", "service", "rule"] {
            policy_names(&pg, &seeded, gate_name, policy).await;
            let gate = pending_gate(&pg, &seeded, gate_name).await;
            for kind in ["agent", "service"] {
                register(&pg, support::REVIEWER, kind).await;
                for reference in [None, Some(delegation.as_str())] {
                    let (status, body) = decide(&running, gate, reference).await;
                    assert_eq!(
                        status, 403,
                        "{gate_name} by {kind}, policy {policy}, {reference:?}: {body}"
                    );
                    assert_eq!(body["type"], "human_only_gate", "{body}");
                    assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));
                }
            }
        }
        register(&pg, support::REVIEWER, "human").await;
        // A person's decision under a delegation is a rule's decision, so it is refused too.
        let gate = pending_gate(&pg, &seeded, gate_name).await;
        let (status, body) = decide(&running, gate, Some(&delegation)).await;
        assert_eq!(status, 403, "{gate_name} as a rule: {body}");
        assert_eq!(gate_state(&pg, gate).await, ("pending".to_owned(), vec![]));
    }

    // The gates without an effect of their own on approval: a person decides them, also while
    // the policy row names a rule.
    for gate_name in ["projects.close", "pm.close", "tranches.review"] {
        let gate = pending_gate(&pg, &seeded, gate_name).await;
        let (status, body) = decide(&running, gate, None).await;
        assert_eq!(status, 200, "{gate_name} by a person: {body}");
        assert_eq!(
            gate_state(&pg, gate).await,
            ("approved".to_owned(), vec!["human".to_owned()])
        );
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
    assert!(matches!(status, 403 | 409), "{status}: {body}");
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
}

/// A policy row that waives the approval waives it for a person, not for a machine.
/// @verify=PERSON.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waived_approval_does_not_let_a_machine_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions, expires_at)
         VALUES ($1, 'projects.close', 'waived', 'forbidden', 'auto',
                 '{\"max_reverts\": 0}'::jsonb, now() + interval '1 day')
         ON CONFLICT (tenant_id, action) DO UPDATE
            SET approval = 'waived', approver_kind = 'auto',
                conditions = excluded.conditions, expires_at = excluded.expires_at",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("waive the approval");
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

    register(&pg, TOKEN, "agent").await;
    let (status, body) = attempt().await;
    assert!((400..500).contains(&status), "{status}: {body}");
    assert_eq!(project_status(&running, &project).await, "active");

    register(&pg, TOKEN, "human").await;
    let (status, body) = attempt().await;
    assert_eq!(status, 200, "{body}");
}

/// A project that is closed stays closed, and its decisions stay as they were stored.
/// @verify=PERSON.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closed_projects_and_stored_decisions_are_unchanged() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    let before = decision_rows(&pg, gate).await;

    register(&pg, support::REVIEWER, "agent").await;
    assert_eq!(project_status(&running, &project).await, "closed");
    assert_eq!(decision_rows(&pg, gate).await, before);
}

/// The migration registers the accounts it lists, and changes nothing else.
/// @verify=PERSON.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_migration_registers_the_listed_accounts() {
    let pg = support::Pg::fresh().await;
    let sql = include_str!("../../../migrations/0339_register_agent_account.sql");
    // Every account the migration lists: one quoted id on a line of its own.
    let listed: Vec<Uuid> = sql
        .lines()
        .filter_map(|line| {
            line.trim()
                .trim_end_matches(',')
                .strip_prefix('\'')?
                .strip_suffix('\'')?
                .parse()
                .ok()
        })
        .collect();
    assert!(!listed.is_empty(), "the migration lists an account");
    let other = Uuid::now_v7();
    for id in listed.iter().chain([&other]) {
        sqlx::query("INSERT INTO app_user (id, display_name) VALUES ($1, 'An account')")
            .bind(id)
            .execute(&pg.super_pool)
            .await
            .expect("insert the account");
    }
    // Applying it twice changes a row once.
    for _ in 0..2 {
        sqlx::raw_sql(sql)
            .execute(&pg.super_pool)
            .await
            .expect("apply the migration");
    }
    let read = |id: Uuid| {
        sqlx::query_as::<_, (String, i64)>("SELECT kind, version FROM app_user WHERE id = $1")
            .bind(id)
            .fetch_one(&pg.super_pool)
    };
    for id in &listed {
        assert_eq!(read(*id).await.expect("read"), ("agent".to_owned(), 2));
    }
    assert_eq!(read(other).await.expect("read"), ("human".to_owned(), 1));
}

/// An approved governed asset names its approver, the time and the kind.
/// @verify=PERSON.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_governed_asset_approval_records_its_decider() {
    let (pg, running, seeded) = fixture().await;
    let reviewer = support::reviewer_id(&pg).await;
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
