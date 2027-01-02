//! A decision in a person's name is taken by that person.
//!
//! The copilot neither takes nor proposes one; the person decides on the approval card, in the web
//! interface or in Telegram (`channel_inbound.rs`). MCP carries neither a closure decision nor a
//! change of policy or rights, and every other MCP decision as before. The rule and its lists live
//! in `conveyor_actions::person_decision`, whose unit tests walk the registry.
//
// @verify=DECIDE.1 — the_copilot_does_not_decide_an_approval
// @verify=DECIDE.2 — a_decision_never_becomes_a_proposal
// @verify=DECIDE.3 — the_person_decides_on_the_card
// @verify=DECIDE.4 — the_person_decides_in_the_web_interface
// @verify=DECIDE.5 — other_copilot_work_is_unchanged
// @verify=DECIDE.7 — a_closure_is_not_decided_over_mcp
// @verify=DECIDE.8 — an_act_that_is_the_decision_is_not_taken_over_mcp
// @verify=DECIDE.9 — an_approved_publication_is_carried_out_over_mcp
// @verify=DECIDE.10 — other_mcp_decisions_are_unchanged

use crate::copilot;

use conveyor_actions::person_decision::REFUSED;
use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

use copilot::support;

/// Alice, an admin of the seeded tenant: the person whose session it is.
const TOKEN: &str = "dev:alice";

struct World {
    pg: support::Pg,
    tenant: Uuid,
    alice: Uuid,
    model: copilot::Model,
    running: support::Running,
}

async fn world() -> World {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    World {
        tenant: seeded.tenant_id,
        alice: seeded.user_id,
        pg,
        model,
        running,
    }
}

impl World {
    /// A pending approval on `gate`, requested by nobody in particular.
    async fn approval(&self, gate: &str, target: Option<String>) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
             VALUES ($1, $2, 'gate', 'pending', 1, $3) RETURNING id",
        )
        .bind(self.tenant)
        .bind(gate)
        .bind(json!({"description": "Decide this", "target": target}))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the approval")
    }

    async fn status(&self, approval: Uuid) -> String {
        sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
            .bind(approval)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the approval's status")
    }

    /// Every decision on the approval: who, and stored as what.
    async fn decisions(&self, approval: Uuid) -> Vec<(Uuid, String)> {
        sqlx::query_as(
            "SELECT approver_id, decided_by_kind FROM approval_decision WHERE approval_id = $1",
        )
        .bind(approval)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("the approval's decisions")
    }

    async fn assert_undecided(&self, approval: Uuid) {
        assert_eq!(self.status(approval).await, "pending");
        assert_eq!(self.decisions(approval).await, []);
    }

    async fn assert_decided_by_alice(&self, approval: Uuid) {
        assert_eq!(self.status(approval).await, "approved");
        assert_eq!(
            self.decisions(approval).await,
            [(self.alice, "human".to_owned())]
        );
    }

    async fn approvals(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
            .bind(self.tenant)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("count the approvals")
    }

    async fn policies(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM approval_policy WHERE tenant_id = $1")
            .bind(self.tenant)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("count the approval policies")
    }

    async fn project(&self, ceiling: Option<&str>) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, autonomy_ceiling)
             VALUES ($1, $2, 'Decision subject', $3) RETURNING id",
        )
        .bind(self.tenant)
        .bind(format!("DEC-{}", Uuid::now_v7().simple()))
        .bind(ceiling)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the project")
    }

    async fn conversation_on(&self, subject_kind: &str, subject_id: Uuid) -> Uuid {
        let (status, body) = self
            .running
            .http(
                Method::POST,
                "/api/copilot/conversations",
                Some(TOKEN),
                &[],
                Some(json!({"subject_kind": subject_kind, "subject_id": subject_id})),
            )
            .await;
        assert_eq!(status, 201, "create the conversation: {body}");
        Uuid::parse_str(body["id"].as_str().expect("id")).expect("uuid")
    }

    async fn web(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }
}

/// The turn completed without a proposal and its first call was refused by the person rule.
fn assert_refused_turn(status: u16, body: &Value, action: &str) {
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");
    assert!(body["proposal_id"].is_null(), "no proposal: {body}");
    let call = &body["turn"]["meta"]["tool_calls"][0];
    assert_eq!(call["action"], action, "{body}");
    assert_eq!(call["outcome"], format!("error:{REFUSED}"), "{body}");
}

fn assert_mcp_refused(result: &Value) {
    assert_eq!(result["isError"], true, "{result}");
    assert_eq!(result["structuredContent"]["type"], REFUSED, "{result}");
    assert_eq!(result["structuredContent"]["status"], 403, "{result}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_copilot_does_not_decide_an_approval() {
    let w = world().await;
    let approval = w.approval("portal.definition", None).await;
    let conversation = copilot::conversation(&w.running, TOKEN).await;

    w.model.tool_call(
        "approvals_decide",
        json!({"approval_id": approval, "decision": "approve"}),
    );
    w.model.text("You can decide this on its card.");
    let (status, body) = copilot::turn(&w.running, TOKEN, conversation, "handle it").await;

    assert_refused_turn(status, &body, "approvals.decide");
    w.assert_undecided(approval).await;

    // A change of rights is the person's own too.
    let policies = w.policies().await;
    w.model.tool_call(
        "approval_policies_set",
        json!({"action": "ops.k8s_restart", "approval": "required", "self_approval": "forbidden"}),
    );
    w.model
        .text("You can change this policy in the web interface.");
    let (status, body) = copilot::turn(&w.running, TOKEN, conversation, "change it").await;
    assert_refused_turn(status, &body, "approval_policies.set");
    assert_eq!(w.policies().await, policies);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_decision_never_becomes_a_proposal() {
    let w = world().await;
    let approval = w.approval("portal.definition", None).await;
    for ceiling in ["assist", "approval"] {
        let project = w.project(Some(ceiling)).await;
        let conversation = w.conversation_on("project", project).await;
        let approvals = w.approvals().await;
        w.model.tool_call(
            "approvals_decide",
            json!({"approval_id": approval, "decision": "approve"}),
        );
        w.model.text("You can decide this on its card.");
        let (status, body) = copilot::turn(&w.running, TOKEN, conversation, "handle it").await;

        assert_eq!(status, 201, "{ceiling}: {body}");
        assert_eq!(
            body["turn"]["meta"]["status"], "completed",
            "{ceiling}: {body}"
        );
        assert!(body["proposal_id"].is_null(), "{ceiling}: {body}");
        // The ceiling is asked before the person rule, so its refusal is the one the model gets:
        // no approval is named, and the turn loop opens none for a person's decision.
        let calls = body["turn"]["meta"]["tool_calls"]
            .as_array()
            .expect("the turn's tool calls");
        assert_eq!(calls.len(), 1, "{ceiling}: {body}");
        assert_eq!(calls[0]["action"], "approvals.decide", "{ceiling}: {body}");
        assert_eq!(
            calls[0]["outcome"], "error:approval_required",
            "{ceiling}: {body}"
        );
        assert_eq!(
            w.model.unplanned(),
            0,
            "{ceiling}: every model call is scripted"
        );
        assert_eq!(
            w.approvals().await,
            approvals,
            "{ceiling}: no proposal is stored"
        );
        w.assert_undecided(approval).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_person_decides_on_the_card() {
    let w = world().await;
    let approval = w.approval("portal.definition", None).await;
    let conversation = w.conversation_on("approval", approval).await;
    w.model.tool_call(
        "surfaces_show",
        json!({"kind": "approval", "subject_kind": "approval", "subject_id": approval}),
    );
    w.model.text("Here is the approval.");
    let (status, body) = copilot::turn(&w.running, TOKEN, conversation, "show it").await;
    assert_eq!(status, 201, "{body}");
    w.assert_undecided(approval).await;

    let (status, body) = w
        .running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/surface/actions"),
            Some(TOKEN),
            &[],
            Some(json!({
                "surface_id": format!("approval:approval:{approval}"),
                "name": "approve",
                "source_component_id": "approve",
                "context": {"approval_id": approval},
                "timestamp": chrono::Utc::now()
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            })),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    w.assert_decided_by_alice(approval).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_person_decides_in_the_web_interface() {
    let w = world().await;
    let approval = w.approval("portal.definition", None).await;
    let (status, body) = w
        .web(
            "approvals.decide",
            json!({"approval_id": approval, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    w.assert_decided_by_alice(approval).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn other_copilot_work_is_unchanged() {
    let w = world().await;
    let conversation = copilot::conversation(&w.running, TOKEN).await;

    w.model
        .tool_call("projects_create", json!({"title": "Ordinary work"}));
    w.model.text("Created.");
    let (status, body) = copilot::turn(&w.running, TOKEN, conversation, "create it").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");
    assert_eq!(
        body["turn"]["meta"]["tool_calls"][0]["outcome"], "ok",
        "{body}"
    );
    assert_eq!(
        copilot::invocations(&w.pg, w.tenant, "projects.create").await,
        1
    );

    // Closing a project carries out a decision others take, so it stays a proposal.
    let project = w.project(None).await;
    w.model.tool_call("projects_close", json!({"id": project}));
    let (status, body) = copilot::turn(&w.running, TOKEN, conversation, "close it").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "proposed", "{body}");
    let proposal =
        Uuid::parse_str(body["proposal_id"].as_str().expect("a proposal")).expect("uuid");
    let decide_via: Value =
        sqlx::query_scalar("SELECT meta->'decide_via' FROM approval WHERE id = $1")
            .bind(proposal)
            .fetch_one(&w.pg.super_pool)
            .await
            .expect("the proposal's channels");
    assert_eq!(decide_via, json!(["web", "telegram"]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_is_not_decided_over_mcp() {
    let w = world().await;
    let mut mcp = support::Mcp::connect(&w.running, TOKEN).await;
    let mut closures = Vec::new();
    for gate in ["closure", "projects.close", "tranches.review"] {
        let approval = w.approval(gate, None).await;
        let result = mcp
            .call(
                "approvals_decide",
                json!({"approval_id": approval, "decision": "approve"}),
                None,
            )
            .await;
        assert_mcp_refused(&result);
        w.assert_undecided(approval).await;
        closures.push(approval);

        // A waiver of the gate is the same decision.
        let approvals = w.approvals().await;
        let result = mcp
            .call(
                "review_waive",
                json!({"gate": gate, "waived_rule": "closure", "reason": "not needed"}),
                None,
            )
            .await;
        assert_mcp_refused(&result);
        assert_eq!(w.approvals().await, approvals);
    }

    // The publication of a decision document is decided in the same places.
    let document = decision_document(&w).await;
    let approval = w
        .approval("documents.publish", Some(format!("document/{document}")))
        .await;
    let result = mcp
        .call(
            "approvals_decide",
            json!({"approval_id": approval, "decision": "approve"}),
            None,
        )
        .await;
    assert_mcp_refused(&result);
    w.assert_undecided(approval).await;

    // The person decides the same closure in the web interface.
    let (status, body) = w
        .web(
            "approvals.decide",
            json!({"approval_id": closures[0], "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    w.assert_decided_by_alice(closures[0]).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_act_that_is_the_decision_is_not_taken_over_mcp() {
    let w = world().await;
    let mut mcp = support::Mcp::connect(&w.running, TOKEN).await;
    let id = Uuid::now_v7();
    let policy =
        json!({"action": "ops.k8s_restart", "approval": "required", "self_approval": "forbidden"});
    let calls = [
        ("approval_policies.set", policy.clone()),
        (
            "channels.policy_set",
            json!({"channel_kind": "telegram", "entries": []}),
        ),
        ("channels.policy_reset", json!({"channel_kind": "telegram"})),
        (
            "decision_policies.create",
            json!({"kind": "person.decision", "gate": "person_decision", "threshold": 0.8,
                   "fail_policy": "closed", "action": "block"}),
        ),
        (
            "decision_policies.update",
            json!({"id": id, "threshold": 0.7}),
        ),
        (
            "invites.create",
            json!({"email": "invited@example.com", "role": "admin"}),
        ),
        (
            "members.set_role",
            json!({"user_id": w.alice, "role": "member"}),
        ),
        ("roles.policy_reset", json!({})),
        ("roles.policy_set", json!({"entries": []})),
        ("tranches.authorise", json!({"review_id": id})),
        (
            "tranches.reopen",
            json!({"tranche_id": id, "approval_id": id, "reason": "again"}),
        ),
        (
            "tranches.resume",
            json!({"tranche_id": id, "approval_id": id, "note": "again"}),
        ),
    ];
    let names: std::collections::BTreeSet<&str> = calls.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names,
        conveyor_actions::person_decision::MCP_CLOSED_ACTS
            .into_iter()
            .collect(),
        "every closed action is tried"
    );
    for (action, input) in calls {
        let tool = action.replace('.', "_");
        let result = mcp.call(&tool, input, None).await;
        assert_mcp_refused(&result);
        let done: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM action_invocation
              WHERE tenant_id = $1 AND action = $2 AND outcome = 'ok'",
        )
        .bind(w.tenant)
        .bind(action)
        .fetch_one(&w.pg.super_pool)
        .await
        .expect("count the completed invocations");
        assert_eq!(done, 0, "{action}");
    }

    // A project with no closure gate, which a policy lets close without an approval.
    let project = w.project(None).await;
    let tenant = conveyor_domain::TenantId::from_uuid(w.tenant).expect("a tenant");
    let mut tx = conveyor_store::begin_scoped(&w.pg.owner, tenant)
        .await
        .expect("scope the waiver");
    conveyor_store::approval_policy::set(
        &mut tx,
        tenant,
        &conveyor_store::approval_policy::ApprovalPolicy {
            action: "projects.close".to_owned(),
            approval: conveyor_store::approval_policy::ApprovalRequirement::Waived,
            self_approval: conveyor_store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"max_reverts": 0}),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::days(1)),
            required_decisions: 1,
        },
        None,
    )
    .await
    .expect("waive the approval");
    tx.commit().await.expect("commit the waiver");
    let result = mcp
        .call("projects_close", json!({"id": project}), None)
        .await;
    assert_mcp_refused(&result);
    let status: String = sqlx::query_scalar("SELECT status FROM project WHERE id = $1")
        .bind(project)
        .fetch_one(&w.pg.super_pool)
        .await
        .expect("the project's status");
    assert_ne!(status, "closed");

    // The person makes the same change in the web interface.
    let (status, body) = w.web("approval_policies.set", policy).await;
    assert!((200..300).contains(&status), "{status} {body}");
}

/// An unpublished decision document that satisfies its category's standard.
async fn decision_document(w: &World) -> Uuid {
    let project = w.project(None).await;
    let body = conveyor_domain::output_standard::missing_sections("decision", "")
        .iter()
        .map(|heading| format!("## {heading}\n\nText.\n"))
        .collect::<Vec<_>>()
        .join("\n");
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title, kind, status, category, body)
         VALUES ($1, $2, 'A decision', 'document', 'active', 'decision', $3) RETURNING id",
    )
    .bind(w.tenant)
    .bind(project)
    .bind(if body.is_empty() {
        "Text.".to_owned()
    } else {
        body
    })
    .fetch_one(&w.pg.super_pool)
    .await
    .expect("insert the document")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approved_publication_is_carried_out_over_mcp() {
    let w = world().await;
    let document = decision_document(&w).await;
    support::approve_publish(&w.running, TOKEN, &document.to_string()).await;
    let version: i64 = sqlx::query_scalar("SELECT version FROM document WHERE id = $1")
        .bind(document)
        .fetch_one(&w.pg.super_pool)
        .await
        .expect("the document's version");

    let mut mcp = support::Mcp::connect(&w.running, TOKEN).await;
    let result = mcp
        .call(
            "documents_publish",
            json!({"id": document, "publish": true, "_version": version}),
            None,
        )
        .await;
    assert_eq!(result["isError"], false, "{result}");
    let published: bool =
        sqlx::query_scalar("SELECT published_at IS NOT NULL FROM document WHERE id = $1")
            .bind(document)
            .fetch_one(&w.pg.super_pool)
            .await
            .expect("the document's publication");
    assert!(published);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn other_mcp_decisions_are_unchanged() {
    let w = world().await;
    let mut mcp = support::Mcp::connect(&w.running, TOKEN).await;

    // Asking for an approval stays open, for a closure too.
    let project = w.project(None).await;
    let result = mcp
        .call(
            "approvals_request",
            json!({"gate": "design_choice", "kind": "gate", "description": "Choose one",
                   "project_id": project}),
            None,
        )
        .await;
    assert_eq!(result["isError"], false, "{result}");

    let approval = w.approval("design_choice", None).await;
    let result = mcp
        .call(
            "approvals_decide",
            json!({"approval_id": approval, "decision": "approve"}),
            None,
        )
        .await;
    assert_eq!(result["isError"], false, "{result}");
    w.assert_decided_by_alice(approval).await;
}
