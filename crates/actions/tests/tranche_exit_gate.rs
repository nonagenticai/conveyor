//! The engine's tranche exit gate (conveyor#4597): a `continue` or `close` review ends a tranche
//! only on facts the record holds, and under an approval of that outcome at that commit.
//!
//! The scenarios are EXITENG.1 to EXITENG.9 and EXITENG.11. EXITENG.10, the closing of a project,
//! is in `tranche_review_evidence.rs`. No standing project passes the whole gate yet, because the
//! record stores no receipt (conveyor#4755): those tests assert that nothing else is refused.

use crate::support;

use conveyor_actions::spine::{
    REVIEW_REQUEST_JUDGED, TRANCHE_RESUME_GATE, TRANCHE_REVIEW_GATE,
    tranche_review_approval_holds_tx, tranche_review_request_current_tx, tranche_review_target,
};
use conveyor_actions::{ActionError, Authority, InvokeRequest};
use conveyor_auth::{ChannelAuthority, Role};
use conveyor_store::begin_scoped;
use conveyor_store::spine::{
    active_standing_declaration_tx, get_tranche_tx, list_standing_declarations_tx,
    tranche_ending_decision_tx,
};
use conveyor_store::tranche_exit::{open_package_prerequisites_tx, tranche_exit_gate_tx};
use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";
const DECLARE: &str = "tranches.standing_project_set";
const PACKAGE_SHA: &str = "1111111111111111111111111111111111111111";
const OTHER_SHA: &str = "2222222222222222222222222222222222222222";
const UNKNOWN_SHA: &str = "3333333333333333333333333333333333333333";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn uuid_of(value: &Value) -> Uuid {
    value
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("not an id: {value}"))
}

/// Assert a refusal by its code and by everything its text must name.
fn assert_refused(outcome: &(u16, Value), status: u16, code: &str, named: &[&str]) {
    let (got, body) = outcome;
    assert_eq!(*got, status, "{body}");
    assert_eq!(body["type"], code, "{body}");
    let detail = body["detail"].as_str().expect("a detail");
    for text in named {
        assert!(detail.contains(text), "{text:?} is not named in: {detail}");
    }
}

fn assert_ended(outcome: &(u16, Value)) {
    let (status, body) = outcome;
    assert_eq!(*status, 200, "{body}");
    assert_eq!(output(body)["state"], "closed", "{body}");
}

/// A programme and its published review document.
struct Programme {
    id: Uuid,
    document: String,
}

struct World {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    delegation: String,
}

impl World {
    async fn new() -> World {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
        let running = support::Running::start(&pg).await;
        let delegation = support::delegation_ref(&running, ALICE).await;
        World {
            pg,
            running,
            seeded,
            delegation,
        }
    }

    async fn programme(&self) -> Programme {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(format!("Exit programme {}", Uuid::now_v7().simple()))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the programme");
        let document =
            support::tranche_review_document(&self.running, ALICE, &id.to_string()).await;
        Programme { id, document }
    }

    async fn tranche(&self, programme: &Programme, number: i32, state: &str) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(programme.id)
        .bind(number)
        .bind(state)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the tranche")
    }

    /// A project of the programme, in `tranche` or outside every tranche.
    async fn project(
        &self,
        programme: &Programme,
        tranche: Option<Uuid>,
        key: &str,
        status: &str,
    ) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, status, programme_id, tranche_id)
             VALUES ($1, $2, $2, $3, $4, $5) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(key)
        .bind(status)
        .bind(programme.id)
        .bind(tranche)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the project")
    }

    async fn set_project_status(&self, project: Uuid, status: &str) {
        sqlx::query("UPDATE project SET status = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(self.seeded.tenant_id)
            .bind(project)
            .bind(status)
            .execute(&self.pg.super_pool)
            .await
            .expect("set the project's status");
    }

    /// Close a project the way a finished one is recorded: its status and its decided gate.
    async fn close_project(&self, project: Uuid) {
        self.set_project_status(project, "closed").await;
        support::close::approve_closure_gate(&self.pg, &self.seeded, &project.to_string()).await;
    }

    async fn card(&self, project: Uuid, name: &str, meta: Value) -> Uuid {
        let board: Uuid = sqlx::query_scalar(
            "INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .bind(format!("Board {}", Uuid::now_v7().simple()))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the board");
        let list: Uuid = sqlx::query_scalar(
            "INSERT INTO list (tenant_id, board_id, name, position, kind)
             VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(board)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the list");
        let card_type: Uuid = sqlx::query_scalar(
            "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'feature', 'Feature')
             ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the card type");
        sqlx::query_scalar(
            "INSERT INTO card
                 (tenant_id, board_id, list_id, card_type_id, name, position, created_by, meta)
             VALUES ($1, $2, $3, $4, $5, 0, $6, $7) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(board)
        .bind(list)
        .bind(card_type)
        .bind(name)
        .bind(self.seeded.user_id)
        .bind(meta)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the card")
    }

    /// An open P0 rework card charged to the project named `owner`.
    async fn open_p0(&self, project: Uuid, owner: &str) -> Uuid {
        let meta = json!({"rework_key": format!("{owner}-p0"), "severity": "P0",
                          "owner_project": owner});
        self.card(project, "Repair the outage", meta).await
    }

    /// Move a card to a done lane of its board.
    async fn finish_card(&self, card: Uuid) {
        self.execute(
            "WITH done AS (
                 INSERT INTO list (tenant_id, board_id, name, position, kind)
                 SELECT tenant_id, board_id, 'Done', 1, 'done' FROM card
                  WHERE tenant_id = $1 AND id = $2
                 RETURNING id)
             UPDATE card SET list_id = (SELECT id FROM done) WHERE tenant_id = $1 AND id = $2",
            card,
        )
        .await;
    }

    /// A work package with its card.
    async fn package(&self, project: Uuid, title: &str, status: &str) -> Uuid {
        let card = self.card(project, title, json!({})).await;
        sqlx::query_scalar(
            "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, card_id)
             VALUES ($1, $2, 'work_package', $3, $4, $5) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .bind(title)
        .bind(status)
        .bind(card)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the work package")
    }

    async fn set_package(&self, package: Uuid, status: &str, evidence: Value) {
        sqlx::query(
            "UPDATE wbs_node SET status = $3, evidence = $4 WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.seeded.tenant_id)
        .bind(package)
        .bind(status)
        .bind(evidence)
        .execute(&self.pg.super_pool)
        .await
        .expect("update the work package");
    }

    /// A work package accepted on a passing scenario at a commit merged into the default branch.
    async fn delivered_package(&self, project: Uuid, title: &str) -> Uuid {
        let package = self.package(project, title, "open").await;
        self.set_package(package, "accepted", acceptance(package))
            .await;
        support::merge_commit(
            &self.pg,
            &self.seeded,
            project,
            PACKAGE_SHA,
            "main",
            "2050-01-01T00:00:00Z",
        )
        .await;
        package
    }

    async fn register_row(&self, project: Uuid, kind: &str, status: &str, body: &str) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO project_register_item (tenant_id, project_id, kind, title, status, body)
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .bind(kind)
        .bind(format!("A {kind} entry"))
        .bind(status)
        .bind(body)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the register row")
    }

    /// A benefit with a complete baseline and a later reading, both on record.
    async fn measured_benefit(&self, programme: &Programme, project: Uuid, reference: &str) {
        let benefit: Uuid = sqlx::query_scalar(
            "INSERT INTO benefit_profile
                 (tenant_id, programme_id, project_id, reference, status, baseline)
             VALUES ($1, $2, $3, $4, 'active', $5) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(programme.id)
        .bind(project)
        .bind(reference)
        .bind(json!({
            "value": 10, "unit": "hours", "measured_at": "2026-01-01T00:00:00Z",
            "method": "timed", "evidence": [{"kind": "document", "id": "baseline"}],
        }))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the benefit");
        sqlx::query(
            "INSERT INTO benefit_transition
                 (tenant_id, benefit_id, baseline_measured_at, enacted_at, post_measured_at,
                  post_value, evidence)
             VALUES ($1, $2, '2026-01-01', '2026-02-01', '2026-03-01', 4, $3)",
        )
        .bind(self.seeded.tenant_id)
        .bind(benefit)
        .bind(json!([{"kind": "document", "id": "reading"}]))
        .execute(&self.pg.super_pool)
        .await
        .expect("insert the benefit transition");
    }

    /// An active project that misses nothing a standing project needs except its declaration and
    /// its receipt. Returns the project and its delivered package.
    async fn running_project(
        &self,
        programme: &Programme,
        tranche: Option<Uuid>,
        key: &str,
    ) -> (Uuid, Uuid) {
        let project = self.project(programme, tranche, key, "active").await;
        let package = self.delivered_package(project, "Build the service").await;
        for kind in ["risk", "issue", "assumption", "dependency"] {
            self.register_row(project, kind, "open", "Kept and reviewed.")
                .await;
        }
        self.measured_benefit(programme, project, &format!("B-{key}"))
            .await;
        (project, package)
    }

    async fn project_dependency(&self, from: Uuid, to: Uuid, kind: &str) {
        sqlx::query(
            "INSERT INTO project_dependency (tenant_id, from_project, to_project, kind)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(self.seeded.tenant_id)
        .bind(from)
        .bind(to)
        .bind(kind)
        .execute(&self.pg.super_pool)
        .await
        .expect("insert the project dependency");
    }

    async fn package_dependency(&self, from: Uuid, to: Uuid, kind: &str) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO wbs_dependency (tenant_id, from_node, to_node, kind)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(from)
        .bind(to)
        .bind(kind)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the package dependency")
    }

    async fn drop_package_dependency(&self, id: Uuid) {
        self.execute(
            "DELETE FROM wbs_dependency WHERE tenant_id = $1 AND id = $2",
            id,
        )
        .await;
    }

    /// A complete review input at [`support::SNAPSHOT_SHA`]. A tranche without a member gets a
    /// closed one.
    async fn input(&self, programme: &Programme, tranche: Uuid, decision: &str) -> Value {
        let mut evidence = support::tranche_review_evidence(&self.pg, &self.seeded, tranche).await;
        evidence["snapshot_sha"] = json!(support::SNAPSHOT_SHA);
        json!({
            "id": tranche,
            "decision": decision,
            "delegation_ref": self.delegation,
            "document_id": programme.document,
            "evidence": evidence,
        })
    }

    async fn request(&self, action: &str, input: &Value) -> (u16, Value) {
        self.running
            .invoke(
                "approvals.request",
                ALICE,
                json!({"gate": action, "kind": "action", "action": action, "input": input}),
                None,
                None,
                None,
            )
            .await
    }

    /// Request the gate of `action` for `input` and let the reviewer approve it.
    async fn gate(&self, action: &str, input: &Value) -> Uuid {
        let (status, body) = self.request(action, input).await;
        assert_eq!(status, 200, "{body}");
        let gate = uuid_of(&output(&body)["id"]);
        self.decide(gate, "approve").await;
        gate
    }

    /// Let the reviewer decide a pending gate.
    async fn decide(&self, gate: Uuid, decision: &str) {
        let (status, body) = self
            .running
            .invoke(
                "approvals.decide",
                support::REVIEWER,
                json!({"approval_id": gate, "decision": decision, "note": "Read and decided."}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }

    /// The same request as [`World::request`], made by an agent.
    async fn request_as_agent(&self, input: &Value) -> Uuid {
        let agent = support::work_package::reviewer_agent_id(&self.pg, &self.seeded).await;
        let answer = support::work_package::call(
            &self.pg,
            &self.seeded,
            InvokeRequest {
                credential_alias: None,
                action: "approvals.request".to_owned(),
                input: json!({"gate": TRANCHE_REVIEW_GATE, "kind": "action",
                              "action": TRANCHE_REVIEW_GATE, "input": input}),
                precondition: None,
                idempotency_key: None,
                approval_id: None,
                actor_id: agent,
                actor_kind: "agent".to_owned(),
                role: Role::Member,
                policy: Default::default(),
                authority: Authority::Channel(ChannelAuthority::new(
                    "mcp",
                    None,
                    Default::default(),
                )),
                request_id: Some(format!("rid-{}", Uuid::now_v7())),
                trace_id: None,
                depth: 0,
                app_key: "conveyor-test".to_owned(),
                usage: None,
            },
        )
        .await
        .expect("the agent's request runs");
        assert_eq!(answer.status, 200, "{}", answer.body);
        uuid_of(&output(&answer.body)["id"])
    }

    /// Whether `gate` would still authorise this review, as the read-only check answers it.
    async fn holds(
        &self,
        tranche: Uuid,
        decision: &str,
        sha: Option<&str>,
        gate: Uuid,
    ) -> Result<(), ActionError> {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("open a transaction");
        let row = get_tranche_tx(&mut tx, self.seeded.tenant, tranche)
            .await
            .expect("read the tranche")
            .expect("the tranche");
        let answer = tranche_review_approval_holds_tx(
            &mut tx,
            self.seeded.tenant,
            &row,
            decision,
            sha,
            gate,
        )
        .await;
        tx.rollback().await.expect("leave the record as it was");
        answer
    }

    /// Whether `gate`, whatever its status, is still the request for this review.
    async fn current(
        &self,
        tranche: Uuid,
        decision: &str,
        sha: Option<&str>,
        gate: Uuid,
    ) -> Result<(), ActionError> {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("open a transaction");
        let row = get_tranche_tx(&mut tx, self.seeded.tenant, tranche)
            .await
            .expect("read the tranche")
            .expect("the tranche");
        let answer = tranche_review_request_current_tx(
            &mut tx,
            self.seeded.tenant,
            &row,
            decision,
            sha,
            gate,
        )
        .await;
        tx.rollback().await.expect("leave the record as it was");
        answer
    }

    /// The decision that ends the tranche now.
    async fn ending(&self, tranche: Uuid) -> &'static str {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("open a transaction");
        let row = get_tranche_tx(&mut tx, self.seeded.tenant, tranche)
            .await
            .expect("read the tranche")
            .expect("the tranche");
        let answer = tranche_ending_decision_tx(&mut tx, self.seeded.tenant, &row)
            .await
            .expect("read the next tranche");
        tx.rollback().await.expect("leave the record as it was");
        answer
    }

    async fn under(&self, action: &str, input: &Value, gate: Uuid) -> (u16, Value) {
        self.running
            .invoke_approved(action, ALICE, input.clone(), None, gate)
            .await
    }

    /// Request, approve and record the review `input`. A tranche that does not pass the gate is
    /// refused at the request, and that refusal is the answer.
    async fn review(&self, input: &Value) -> (u16, Value) {
        let (status, body) = self.request(TRANCHE_REVIEW_GATE, input).await;
        if status != 200 {
            return (status, body);
        }
        let gate = uuid_of(&output(&body)["id"]);
        self.decide(gate, "approve").await;
        self.under(TRANCHE_REVIEW_GATE, input, gate).await
    }

    /// An approved gate written straight into the record, requested by Alice and decided by
    /// `approver` as `decided_by`.
    async fn raw_gate(&self, gate: &str, target: &str, approver: Uuid, decided_by: &str) -> Uuid {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, gate, kind, status, requested_by, meta)
             VALUES ($1, $2, 'action', 'approved', $3, jsonb_build_object('target', $4::text))
             RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(gate)
        .bind(self.seeded.user_id)
        .bind(target)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the approval");
        self.decided(id, approver, decided_by).await;
        id
    }

    /// A real request for `input`'s review, with a decision written straight into the record:
    /// `approver` decided it as `decided_by`.
    async fn review_gate_by(&self, input: &Value, approver: Uuid, decided_by: &str) -> Uuid {
        let (status, body) = self.request(TRANCHE_REVIEW_GATE, input).await;
        assert_eq!(status, 200, "{body}");
        let id = uuid_of(&output(&body)["id"]);
        self.execute(
            "UPDATE approval SET status = 'approved' WHERE tenant_id = $1 AND id = $2",
            id,
        )
        .await;
        self.decided(id, approver, decided_by).await;
        id
    }

    async fn decided(&self, approval: Uuid, approver: Uuid, decided_by: &str) {
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind, via)
             VALUES ($1, $2, $3, 'approve', $4,
                     CASE $4 WHEN 'agent' THEN '{\"agent_role\": \"quality\"}'::jsonb END)",
        )
        .bind(self.seeded.tenant_id)
        .bind(approval)
        .bind(approver)
        .bind(decided_by)
        .execute(&self.pg.super_pool)
        .await
        .expect("insert the decision");
    }

    /// The tenant's own setting: an agent in the quality role decides tranche reviews.
    async fn let_agents_decide(&self) {
        sqlx::query(
            "INSERT INTO approval_policy
                 (tenant_id, action, approval, self_approval, approver_kind, conditions, updated_by)
             VALUES ($1, $2, 'required', 'forbidden', 'agent', '{\"agent_role\": \"quality\"}', $3)",
        )
        .bind(self.seeded.tenant_id)
        .bind(TRANCHE_REVIEW_GATE)
        .bind(self.seeded.user_id)
        .execute(&self.pg.super_pool)
        .await
        .expect("set the approval policy");
    }

    async fn declare(
        &self,
        project: Uuid,
        ongoing: &[(Uuid, &str)],
        open: &[(Uuid, &str)],
    ) -> Uuid {
        let input = declaration(project, "It serves every tranche.", ongoing, open);
        let gate = self.gate(DECLARE, &input).await;
        let (status, body) = self.under(DECLARE, &input, gate).await;
        assert_eq!(status, 200, "{body}");
        uuid_of(&output(&body)["id"])
    }

    async fn retire(&self, project: Uuid, declaration: Uuid) {
        let input = json!({"project_id": project, "operation": "retire",
                           "reason": "It ends.", "declaration_id": declaration});
        let gate = self.gate(DECLARE, &input).await;
        let (status, body) = self.under(DECLARE, &input, gate).await;
        assert_eq!(status, 200, "{body}");
        assert_eq!(output(&body)["status"], "retired", "{body}");
        assert_eq!(output(&body)["version"], 2, "{body}");
    }

    /// The whole stored row of a tranche.
    async fn tranche_row(&self, tranche: Uuid) -> Value {
        sqlx::query_scalar(
            "SELECT to_jsonb(t) FROM programme_tranche t WHERE t.tenant_id = $1 AND t.id = $2",
        )
        .bind(self.seeded.tenant_id)
        .bind(tranche)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("read the tranche")
    }

    async fn state(&self, tranche: Uuid) -> String {
        self.tranche_row(tranche).await["state"]
            .as_str()
            .expect("a state")
            .to_owned()
    }

    /// The stored evidence of the tranche's reviews, oldest first.
    async fn reviews(&self, tranche: Uuid) -> Vec<Value> {
        sqlx::query_scalar(
            "SELECT evidence FROM programme_tranche_review
              WHERE tenant_id = $1 AND tranche_id = $2 ORDER BY reviewed_at, id",
        )
        .bind(self.seeded.tenant_id)
        .bind(tranche)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("read the reviews")
    }

    async fn approval_meta(&self, approval: Uuid) -> Value {
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(self.seeded.tenant_id)
            .bind(approval)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("read the approval")
    }

    /// Record that `sha` was merged into the default branch at this moment.
    async fn merge_now(&self, project: Uuid, sha: &str) {
        let now: String = sqlx::query_scalar("SELECT clock_timestamp()::text")
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("read the clock");
        support::merge_commit(&self.pg, &self.seeded, project, sha, "main", &now).await;
    }

    /// Run one statement over the tenant (`$1`) and one id (`$2`).
    async fn execute(&self, sql: &'static str, id: Uuid) {
        sqlx::query(sql)
            .bind(self.seeded.tenant_id)
            .bind(id)
            .execute(&self.pg.super_pool)
            .await
            .expect("change the fixture");
    }
}

/// The acceptance record of a package proven at [`PACKAGE_SHA`].
fn acceptance(package: Uuid) -> Value {
    json!({
        "schema": "work_package_acceptance/v1",
        "work_package_id": package,
        "status": "accepted",
        "evidence": {
            "merge_sha": PACKAGE_SHA,
            "scenarios": {"RUN.1": {"result": "pass", "sha": PACKAGE_SHA}},
        },
    })
}

fn declaration(
    project: Uuid,
    reason: &str,
    ongoing: &[(Uuid, &str)],
    open: &[(Uuid, &str)],
) -> Value {
    let nodes = |nodes: &[(Uuid, &str)]| -> Vec<Value> {
        nodes
            .iter()
            .map(|(id, title)| json!({"id": id, "title": title}))
            .collect()
    };
    json!({"project_id": project, "operation": "declare", "reason": reason,
           "ongoing_nodes": nodes(ongoing), "open_nodes": nodes(open)})
}

/// Name `declaration` at `version` in the review.
fn pin(input: &mut Value, declaration: Uuid, version: i64) {
    input["evidence"]["standing_declarations"] =
        json!([{"declaration_id": declaration, "version": version}]);
}

/// Assert that the missing receipt is the one thing the gate still refuses.
fn assert_only_the_receipt(outcome: &(u16, Value), key: &str) {
    assert_refused(outcome, 409, "tranche_exit_gate_refused", &[]);
    assert_eq!(
        outcome.1["detail"],
        format!("the tranche cannot end: {key}: receipt not stored for project {key}"),
        "{}",
        outcome.1
    );
}

/// @verify=EXITENG.1 — the stored facts of the members decide; a caller's own block does not.
#[tokio::test(flavor = "multi_thread")]
async fn close_review_passes_only_on_stored_member_facts() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let last = w.tranche(&programme, 1, "planned").await;
    let first = w
        .project(&programme, Some(tranche), "MEMBER-A", "active")
        .await;
    let second = w
        .project(&programme, Some(tranche), "MEMBER-B", "active")
        .await;
    w.close_project(first).await;

    let mut input = w.input(&programme, tranche, "continue").await;
    input["evidence"]["tranche_exit"] = json!({
        "snapshot_sha": support::SNAPSHOT_SHA,
        "members": {"MEMBER-B": {"verdict": "green"}},
    });
    input["evidence"]["exit_gate"] = json!({"schema": "the caller's own"});
    let refused = w.review(&input).await;
    assert_refused(
        &refused,
        409,
        "tranche_exit_gate_refused",
        &["MEMBER-B: the project is active, not closed"],
    );
    assert!(!refused.1.to_string().contains("MEMBER-A"), "{}", refused.1);
    assert_eq!(w.state(tranche).await, "authorised");
    assert!(w.reviews(tranche).await.is_empty());

    // Closed in name only: the record holds no decided closure for it.
    w.set_project_status(second, "closed").await;
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_exit_gate_refused",
        &["MEMBER-B: the record holds no closure gate for it"],
    );

    // Both are closed, and the first one has an open P0.
    w.close_project(second).await;
    let card = w.open_p0(first, "MEMBER-A").await;
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_exit_gate_refused",
        &["MEMBER-A: open P0 work: MEMBER-A-p0"],
    );
    w.finish_card(card).await;
    // The gate refuses again when the review is recorded: a member reopened after the approval.
    let reopened = async |tranche: Uuid, input: &Value, member: Uuid, named: &str| {
        let gate = w.gate(TRANCHE_REVIEW_GATE, input).await;
        w.set_project_status(member, "active").await;
        assert_refused(
            &w.under(TRANCHE_REVIEW_GATE, input, gate).await,
            409,
            "tranche_exit_gate_refused",
            &[named],
        );
        assert!(w.reviews(tranche).await.is_empty());
        w.set_project_status(member, "closed").await;
    };
    let named = "MEMBER-B: the project is active, not closed";
    reopened(tranche, &input, second, named).await;
    assert_ended(&w.review(&input).await);
    let stored = w.reviews(tranche).await;
    assert_eq!(stored.len(), 1);
    let verdict = &stored[0]["exit_gate"];
    assert_eq!(verdict["schema"], "tranche-exit-gate/v1", "{verdict}");
    assert_eq!(verdict["snapshot"]["sha"], support::SNAPSHOT_SHA);
    let members: Vec<&str> = verdict["members"]
        .as_array()
        .expect("the members")
        .iter()
        .filter_map(|member| member["key"].as_str())
        .collect();
    assert_eq!(members, ["MEMBER-A", "MEMBER-B"], "{verdict}");

    // The same holds for a close.
    let open = w
        .project(&programme, Some(last), "MEMBER-C", "paused")
        .await;
    let input = w.input(&programme, last, "close").await;
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_exit_gate_refused",
        &["MEMBER-C: the project is paused, not closed"],
    );
    w.close_project(open).await;
    let named = "MEMBER-C: the project is active, not closed";
    reopened(last, &input, open, named).await;
    assert_ended(&w.review(&input).await);
}

/// A tranche without any member project proves nothing, so it does not end.
#[tokio::test(flavor = "multi_thread")]
async fn a_tranche_without_a_member_project_is_refused() {
    let w = World::new().await;
    let programme = w.programme().await;
    let other = w.tranche(&programme, 0, "authorised").await;
    let empty = w.tranche(&programme, 1, "authorised").await;
    // The evidence and the merge come from the other tranche, so this one stays empty.
    let mut input = w.input(&programme, other, "close").await;
    input["id"] = json!(empty);
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_exit_gate_refused",
        &["tranche 1 has no member project"],
    );
    assert_eq!(w.state(empty).await, "authorised");
}

/// @verify=EXITENG.2 — recorded prerequisites hold a tranche back; tranche numbers do not.
#[tokio::test(flavor = "multi_thread")]
async fn a_tranche_closes_when_its_recorded_dependencies_are_finished() {
    let w = World::new().await;
    let programme = w.programme().await;
    let lower = w.tranche(&programme, 0, "authorised").await;
    let tranche = w.tranche(&programme, 1, "authorised").await;
    let last = w.tranche(&programme, 2, "planned").await;
    let member = w
        .project(&programme, Some(tranche), "MEMBER", "active")
        .await;
    let waiting = w.package(member, "Use the bridge", "accepted").await;
    w.close_project(member).await;

    let bridge = w.project(&programme, Some(lower), "BRIDGE", "active").await;
    let gone = w.project(&programme, None, "GONE", "archived").await;
    let road = w.project(&programme, Some(lower), "ROAD", "active").await;
    let paving = w.package(road, "Pave the road", "open").await;
    let old = w.project(&programme, None, "OLD", "active").await;
    let news = w.project(&programme, None, "NEWS", "active").await;
    w.project_dependency(member, bridge, "needs").await;
    w.project_dependency(gone, member, "blocks").await;
    w.package_dependency(waiting, paving, "needs").await;
    // These two never hold a tranche back.
    w.project_dependency(member, old, "supersedes").await;
    w.project_dependency(news, member, "informs").await;

    let input = w.input(&programme, tranche, "continue").await;
    let refused = w.review(&input).await;
    assert_refused(
        &refused,
        409,
        "tranche_dependency_open",
        &[
            "project BRIDGE is active, not closed (needed by MEMBER)",
            "project GONE is archived, not closed; the plan must change (needed by MEMBER)",
            "work package \"Pave the road\" of ROAD is open, not accepted (needed by MEMBER Use \
             the bridge",
        ],
    );
    let detail = refused.1["detail"].as_str().expect("a detail").to_owned();
    assert!(
        !detail.contains("OLD") && !detail.contains("NEWS"),
        "{detail}"
    );
    // All of them, in the same order every time.
    let at = |text: &str| detail.find(text).expect("named above");
    assert!(
        at("BRIDGE") < at("GONE") && at("GONE") < at("ROAD"),
        "{detail}"
    );
    assert_eq!(w.review(&input).await.1["detail"], detail);
    assert_eq!(w.state(tranche).await, "authorised");

    // Closed without a closure review is not finished.
    w.set_package(paving, "accepted", json!([])).await;
    w.execute(
        "DELETE FROM project_dependency WHERE tenant_id = $1 AND from_project = $2",
        gone,
    )
    .await;
    w.set_project_status(bridge, "closed").await;
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_dependency_open",
        &["project BRIDGE is closed but not FULLY DONE"],
    );
    w.set_project_status(bridge, "active").await;
    support::close::publish_closure_review(
        &w.pg,
        w.seeded.tenant,
        &w.running,
        &bridge.to_string(),
        "None.",
    )
    .await;
    w.set_project_status(bridge, "closed").await;

    // A prerequisite that is declared standing counts when its delivered packages pass.
    let service = w
        .project(&programme, Some(lower), "SERVICE", "active")
        .await;
    let run = w.package(service, "Run the service", "open").await;
    w.declare(service, &[(run, "Run the service")], &[]).await;
    w.project_dependency(member, service, "needs").await;
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_dependency_open",
        &[
            "standing project SERVICE is unfinished",
            "no accepted work package is proven delivered",
        ],
    );
    w.delivered_package(service, "Build the service").await;

    // An open P0 of a prerequisite project refuses, closed or standing. ROAD is needed through
    // one package only, so its open P0 is not asked for.
    w.open_p0(road, "ROAD").await;
    for (project, owner, named) in [
        (
            bridge,
            "BRIDGE",
            "project BRIDGE has open P0 work: BRIDGE-p0",
        ),
        (
            service,
            "SERVICE",
            "standing project SERVICE is unfinished: open P0 work: SERVICE-p0",
        ),
    ] {
        let card = w.open_p0(project, owner).await;
        let refused = w.review(&input).await;
        assert_refused(&refused, 409, "tranche_dependency_open", &[named]);
        assert!(!refused.1.to_string().contains("ROAD"), "{}", refused.1);
        w.finish_card(card).await;
    }

    // The lower-numbered tranche is still open, and that holds nothing back.
    assert_ended(&w.review(&input).await);
    assert_eq!(w.state(lower).await, "authorised");
    assert_eq!(w.state(last).await, "authorised");
}

/// A prerequisite stays recorded when the package that needs it is cancelled, so it still holds the
/// tranche; the refusal names the row, and correcting the plan releases the tranche.
#[tokio::test(flavor = "multi_thread")]
async fn the_prerequisite_of_a_cancelled_package_still_holds_the_tranche() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let member = w
        .project(&programme, Some(tranche), "MEMBER", "active")
        .await;
    let dropped = w.package(member, "Dropped work", "cancelled").await;
    w.close_project(member).await;
    let other = w.project(&programme, None, "OTHER", "active").await;
    let open = w.package(other, "Other work", "open").await;
    let row = w.package_dependency(dropped, open, "needs").await;

    let input = w.input(&programme, tranche, "close").await;
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_dependency_open",
        &[
            "work package \"Other work\" of OTHER is open, not accepted",
            &format!("needed by MEMBER Dropped work (cancelled), dependency {row}"),
        ],
    );
    w.drop_package_dependency(row).await;
    assert_ended(&w.review(&input).await);
}

/// Only a package that its own project's declaration in force names as ongoing waits for nothing.
///
/// The reader is called directly: a tranche with a standing member is refused on its receipt
/// before its dependencies are judged, until the record stores receipts (conveyor#4755).
#[tokio::test(flavor = "multi_thread")]
async fn only_a_package_declared_ongoing_waits_for_nothing() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let service = w
        .project(&programme, Some(tranche), "SERVICE", "active")
        .await;
    let run = w.package(service, "Run the service", "open").await;
    let improve = w.package(service, "Improve the service", "open").await;
    let plain = w
        .project(&programme, Some(tranche), "PLAIN", "active")
        .await;
    let task = w.package(plain, "Plain work", "open").await;
    let other = w.project(&programme, None, "OTHER", "active").await;
    let open = w.package(other, "Other work", "open").await;
    for waiting in [run, improve, task] {
        w.package_dependency(waiting, open, "needs").await;
    }
    let dependents = async || -> Vec<String> {
        let mut tx = begin_scoped(&w.pg.owner, w.seeded.tenant)
            .await
            .expect("scope the read");
        let record = get_tranche_tx(&mut tx, w.seeded.tenant, tranche)
            .await
            .expect("read the tranche")
            .expect("the tranche");
        open_package_prerequisites_tx(&mut tx, w.seeded.tenant, &record)
            .await
            .expect("read the prerequisites")
            .into_iter()
            .map(|(_, dependent)| {
                let (package, _) = dependent
                    .split_once(", dependency ")
                    .expect("the dependency row is named");
                package.to_owned()
            })
            .collect()
    };

    let everyone = vec![
        "PLAIN Plain work",
        "SERVICE Improve the service",
        "SERVICE Run the service",
    ];
    assert_eq!(dependents().await, everyone, "without a declaration");
    let declared = w
        .declare(
            service,
            &[(run, "Run the service")],
            &[(improve, "Improve the service")],
        )
        .await;
    assert_eq!(
        dependents().await,
        vec!["PLAIN Plain work", "SERVICE Improve the service"],
        "the ongoing package waits for nothing"
    );
    w.set_package(run, "cancelled", json!([])).await;
    assert_eq!(
        dependents().await,
        vec![
            "PLAIN Plain work",
            "SERVICE Improve the service",
            "SERVICE Run the service (cancelled)",
        ],
        "a cancelled package does not run on"
    );
    w.set_package(run, "open", json!([])).await;
    w.retire(service, declared).await;
    assert_eq!(dependents().await, everyone, "after the retirement");
}

/// @verify=EXITENG.3 — the tenant's approval policy says which kind of decider counts.
#[tokio::test(flavor = "multi_thread")]
async fn decider_kind_follows_tenant_approval_policy() {
    let w = World::new().await;
    let programme = w.programme().await;
    let first = w.tranche(&programme, 0, "authorised").await;
    let second = w.tranche(&programme, 1, "planned").await;
    let reviewer = support::reviewer_id(&w.pg).await;

    // By default a person decides, never the one who asked, and the record says who it was.
    let input = w.input(&programme, first, "continue").await;
    let own = w.review_gate_by(&input, w.seeded.user_id, "human").await;
    assert_refused(
        &w.under(TRANCHE_REVIEW_GATE, &input, own).await,
        409,
        "requester_cannot_decide",
        &[],
    );
    assert_ended(&w.review(&input).await);
    assert_eq!(
        w.reviews(first).await[0]["decided_by"],
        json!([{"approver_id": reviewer, "kind": "human"}])
    );

    // The tenant gives the gate to an agent role: an agent's decision in that role counts, and a
    // rule's that names no role does not.
    let mut input = w.input(&programme, second, "close").await;
    input["evidence"]["decided_by"] = json!([{"kind": "human"}]);
    let rule = w.review_gate_by(&input, reviewer, "rule").await;
    w.let_agents_decide().await;
    assert_refused(
        &w.under(TRANCHE_REVIEW_GATE, &input, rule).await,
        403,
        "closure_person_required",
        &["unless the tenant gives it to an agent role"],
    );
    let agent = w.review_gate_by(&input, reviewer, "agent").await;
    assert_ended(&w.under(TRANCHE_REVIEW_GATE, &input, agent).await);
    assert_eq!(
        w.reviews(second).await[0]["decided_by"],
        json!([{"approver_id": reviewer, "kind": "agent"}]),
        "the record states the real decider, not the caller's"
    );
}

/// @verify=EXITENG.4 — a declared standing project is judged on its delivered packages.
#[tokio::test(flavor = "multi_thread")]
async fn standing_project_is_judged_on_its_delivered_packages() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let (project, built) = w
        .running_project(&programme, Some(tranche), "SERVICE")
        .await;
    let run = w.package(project, "Run the service", "open").await;
    let mut input = w.input(&programme, tranche, "close").await;

    // Without a declaration it is a project like any other.
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_exit_gate_refused",
        &["SERVICE: the project is active, not closed"],
    );

    let declared = w.declare(project, &[(run, "Run the service")], &[]).await;
    pin(&mut input, declared, 1);
    assert_only_the_receipt(&w.review(&input).await, "SERVICE");

    // Another package that is not accepted is refused by name, cancelled ones included.
    let extra = w.package(project, "Extend the service", "open").await;
    for status in ["open", "cancelled"] {
        w.set_package(extra, status, json!([])).await;
        let named = format!(
            "work package \"Extend the service\" ({extra}) is {status} and not declared ongoing"
        );
        assert_refused(
            &w.review(&input).await,
            409,
            "tranche_exit_gate_refused",
            &[&named],
        );
    }
    w.set_package(extra, "accepted", json!([])).await;
    assert_only_the_receipt(&w.review(&input).await, "SERVICE");

    // Accepted is not delivered: without proof at a merged commit no package counts.
    let mut elsewhere = acceptance(built);
    elsewhere["evidence"]["merge_sha"] = json!(UNKNOWN_SHA);
    elsewhere["evidence"]["scenarios"]["RUN.1"]["sha"] = json!(UNKNOWN_SHA);
    let mut failed = acceptance(built);
    failed["evidence"]["scenarios"]["RUN.1"]["result"] = json!("fail");
    for evidence in [json!([]), elsewhere, failed] {
        w.set_package(built, "accepted", evidence).await;
        assert_refused(
            &w.review(&input).await,
            409,
            "tranche_exit_gate_refused",
            &["SERVICE: no accepted work package is proven delivered"],
        );
    }
    w.set_package(built, "accepted", acceptance(built)).await;
    assert_only_the_receipt(&w.review(&input).await, "SERVICE");
}

/// A declaration says that a project runs on, so a paused or archived project does not pass on it:
/// neither as a member nor as a prerequisite.
#[tokio::test(flavor = "multi_thread")]
async fn a_standing_project_that_is_not_active_is_refused() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let waiting = w.tranche(&programme, 1, "authorised").await;
    let (service, _) = w
        .running_project(&programme, Some(tranche), "SERVICE")
        .await;
    let declared = w.declare(service, &[], &[]).await;
    let member = w
        .project(&programme, Some(waiting), "MEMBER", "active")
        .await;
    w.close_project(member).await;
    w.project_dependency(member, service, "needs").await;

    let mut own = w.input(&programme, tranche, "continue").await;
    pin(&mut own, declared, 1);
    let other = w.input(&programme, waiting, "close").await;
    for status in ["paused", "archived"] {
        w.set_project_status(service, status).await;
        let reason = format!("it is declared standing but the project is {status}");
        assert_refused(
            &w.review(&own).await,
            409,
            "tranche_exit_gate_refused",
            &["SERVICE", &reason],
        );
        assert_refused(
            &w.review(&other).await,
            409,
            "tranche_dependency_open",
            &["standing project SERVICE is unfinished", &reason],
        );
    }
    w.set_project_status(service, "active").await;
    assert_only_the_receipt(&w.review(&own).await, "SERVICE");
    assert_ended(&w.review(&other).await);
}

/// @verify=EXITENG.5 — a declaration is set and retired under its own approval, with a reason, and
/// a review names the version it relied on.
#[tokio::test(flavor = "multi_thread")]
async fn standing_declaration_is_a_governed_tenant_fact() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let (project, _) = w
        .running_project(&programme, Some(tranche), "SERVICE")
        .await;
    let run = w.package(project, "Run the service", "open").await;
    let extend = w.package(project, "Extend the service", "open").await;
    let ongoing = [(run, "Run the service")];
    let open = [(extend, "Extend the service")];

    // No approval, no reason, or an open package the approver was not shown: nothing is declared.
    let input = declaration(project, "It serves every tranche.", &ongoing, &open);
    let refused = w
        .running
        .invoke(DECLARE, ALICE, input.clone(), None, None, None)
        .await;
    assert_refused(&refused, 403, "approval_required", &[]);
    let (status, refused) = w
        .request(DECLARE, &declaration(project, "  ", &ongoing, &open))
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(refused.to_string().contains("reason"), "{refused}");
    let hidden = declaration(project, "It serves every tranche.", &ongoing, &[]);
    let gate = w.gate(DECLARE, &hidden).await;
    assert_refused(
        &w.under(DECLARE, &hidden, gate).await,
        409,
        "standing_declaration_refused",
        &["Extend the service"],
    );

    // The approver reads both lists and the reason.
    let gate = w.gate(DECLARE, &input).await;
    let target = w.approval_meta(gate).await["target"]
        .as_str()
        .expect("a target")
        .to_owned();
    for shown in [
        format!("runs on and never blocks: \"Run the service\" ({run})"),
        format!("open and still blocks: \"Extend the service\" ({extend})"),
        "reason: It serves every tranche.".to_owned(),
    ] {
        assert!(target.contains(&shown), "{shown:?} is not in {target:?}");
    }
    let (status, body) = w.under(DECLARE, &input, gate).await;
    assert_eq!(status, 200, "{body}");
    let first = uuid_of(&output(&body)["id"]);
    assert_eq!(output(&body)["version"], 1, "{body}");
    w.set_package(extend, "accepted", json!([])).await;

    // A review names the declaration at its current version.
    let mut review = w.input(&programme, tranche, "close").await;
    let unnamed = format!("does not name standing declaration {first} at its current version 1");
    assert_refused(
        &w.review(&review).await,
        409,
        "tranche_exit_gate_refused",
        &[&unnamed],
    );
    pin(&mut review, first, 7);
    assert_refused(
        &w.review(&review).await,
        409,
        "tranche_exit_gate_refused",
        &[&unnamed],
    );
    pin(&mut review, first, 1);
    assert_only_the_receipt(&w.review(&review).await, "SERVICE");

    // Retired: the project is judged on its closure, and the old version is stale.
    w.retire(project, first).await;
    let stale = format!("standing declaration {first} at version 1 is not in force");
    assert_refused(
        &w.review(&review).await,
        409,
        "tranche_exit_gate_refused",
        &["SERVICE: the project is active, not closed", &stale],
    );

    // A used approval sets nothing again; a new declaration needs its own.
    w.set_package(extend, "open", json!([])).await;
    assert_refused(
        &w.under(DECLARE, &input, gate).await,
        409,
        "standing_declaration_refused",
        &["already been used"],
    );
    w.set_package(extend, "accepted", json!([])).await;
    let second = w.declare(project, &ongoing, &[]).await;
    let unnamed = format!("does not name standing declaration {second}");
    assert_refused(
        &w.review(&review).await,
        409,
        "tranche_exit_gate_refused",
        &[&unnamed, &stale],
    );
    pin(&mut review, second, 1);
    assert_only_the_receipt(&w.review(&review).await, "SERVICE");

    // Both stay readable.
    let (status, body) = w
        .running
        .invoke(
            "tranches.standing_project_list",
            ALICE,
            json!({"programme_id": programme.id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let listed: Vec<(Uuid, &str)> = output(&body)["items"]
        .as_array()
        .expect("the declarations")
        .iter()
        .map(|row| {
            (
                uuid_of(&row["id"]),
                row["status"].as_str().expect("a status"),
            )
        })
        .collect();
    assert_eq!(listed, [(second, "active"), (first, "retired")]);
}

/// Another tenant reads no standing declaration of this one, neither its rows nor through the
/// store's own reads. The schema owner without a tenant reads none either.
#[tokio::test(flavor = "multi_thread")]
async fn another_tenant_reads_no_standing_declaration() {
    const ROWS: &str = "SELECT count(*) FROM programme_standing_declaration";
    let w = World::new().await;
    let other = support::seed(&w.pg, "dev-b", "carol", "Carol").await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let (project, _) = w
        .running_project(&programme, Some(tranche), "SERVICE")
        .await;
    let declared = w.declare(project, &[], &[]).await;

    for (tenant, expected) in [(w.seeded.tenant, vec![declared]), (other.tenant, vec![])] {
        let mut tx = begin_scoped(&w.pg.runtime, tenant)
            .await
            .expect("scope a transaction to the tenant");
        let rows: i64 = sqlx::query_scalar(ROWS)
            .fetch_one(&mut *tx)
            .await
            .expect("count the declarations");
        assert_eq!(rows, expected.len() as i64, "the rows of {tenant:?}");
        // Asked as the tenant that holds the row, so that the table's own policy must refuse.
        let listed: Vec<Uuid> =
            list_standing_declarations_tx(&mut tx, w.seeded.tenant, programme.id)
                .await
                .expect("list the declarations")
                .iter()
                .map(|row| row.id)
                .collect();
        assert_eq!(listed, expected, "the list of {tenant:?}");
        let active = active_standing_declaration_tx(&mut tx, w.seeded.tenant, project)
            .await
            .expect("read the active declaration")
            .map(|row| row.id);
        assert_eq!(
            active,
            expected.first().copied(),
            "the active one of {tenant:?}"
        );
    }

    let unscoped: i64 = sqlx::query_scalar(ROWS)
        .fetch_one(&w.pg.owner)
        .await
        .expect("count as the schema owner");
    assert_eq!(unscoped, 0);
}

/// Whoever approved the review did not know of a declaration made after the request, so that
/// approval no longer counts.
#[tokio::test(flavor = "multi_thread")]
async fn a_member_declared_standing_after_the_request_makes_the_approval_stale() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let (project, _) = w
        .running_project(&programme, Some(tranche), "SERVICE")
        .await;
    let mut input = w.input(&programme, tranche, "close").await;
    // Closed when the review is requested, then reopened and declared standing.
    w.close_project(project).await;
    let early = w.gate(TRANCHE_REVIEW_GATE, &input).await;
    w.set_project_status(project, "active").await;
    let declared = w.declare(project, &[], &[]).await;
    pin(&mut input, declared, 1);
    assert_refused(
        &w.under(TRANCHE_REVIEW_GATE, &input, early).await,
        409,
        "tranche_review_approval_stale",
        &[],
    );
    assert_only_the_receipt(&w.review(&input).await, "SERVICE");
}

/// @verify=EXITENG.6 — what each outcome does to the tranche and to the next one.
#[tokio::test(flavor = "multi_thread")]
async fn continue_terminal_close_pause_stop_resume() {
    let w = World::new().await;
    let programme = w.programme().await;
    let first = w.tranche(&programme, 0, "authorised").await;
    let retired = w.tranche(&programme, 1, "retired").await;
    let second = w.tranche(&programme, 2, "planned").await;
    let third = w.tranche(&programme, 3, "in_review").await;
    let last = w.tranche(&programme, 4, "planned").await;
    let before_retired = w.tranche_row(retired).await;
    let before_third = w.tranche_row(third).await;
    let before_last = w.tranche_row(last).await;

    // `close` ends only the last live tranche.
    let early = w.input(&programme, first, "close").await;
    assert_refused(
        &w.review(&early).await,
        409,
        "tranche_close_not_terminal",
        &[],
    );

    // `continue` authorises the next tranche that is not retired, when it is still planned.
    let input = w.input(&programme, first, "continue").await;
    assert_ended(&w.review(&input).await);
    assert_eq!(w.state(second).await, "authorised");
    assert_eq!(w.tranche_row(retired).await, before_retired);

    // The next tranche is already in review: it stays exactly as it is, and so does the one after.
    let input = w.input(&programme, second, "continue").await;
    assert_ended(&w.review(&input).await);
    assert_eq!(w.tranche_row(third).await, before_third);
    assert_eq!(w.tranche_row(last).await, before_last);

    // Pause and resume, each under an approval that names it.
    let pause = w.input(&programme, third, "pause").await;
    let gate = w.gate(TRANCHE_REVIEW_GATE, &pause).await;
    assert_eq!(
        w.approval_meta(gate).await["target"],
        format!("{} pause", tranche_review_target(third))
    );
    let (status, body) = w.under(TRANCHE_REVIEW_GATE, &pause, gate).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(w.state(third).await, "paused");
    let resume = w
        .raw_gate(
            TRANCHE_RESUME_GATE,
            &third.to_string(),
            support::reviewer_id(&w.pg).await,
            "human",
        )
        .await;
    let (status, body) = w
        .running
        .invoke(
            "tranches.resume",
            ALICE,
            json!({"tranche_id": third, "approval_id": resume, "note": "The cause is gone."}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(w.state(third).await, "in_review");
    let input = w.input(&programme, third, "continue").await;
    assert_ended(&w.review(&input).await);
    assert_eq!(w.state(last).await, "authorised");

    // Stop, and then the terminal close of the last live tranche.
    let stop = w.input(&programme, last, "stop").await;
    let gate = w.gate(TRANCHE_REVIEW_GATE, &stop).await;
    assert_eq!(
        w.approval_meta(gate).await["target"],
        format!("{} stop", tranche_review_target(last))
    );
    let (status, body) = w.under(TRANCHE_REVIEW_GATE, &stop, gate).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(w.state(last).await, "stopped");
    let input = w.input(&programme, last, "close").await;
    assert_ended(&w.review(&input).await);
}

/// Closing one tranche authorises the next one. That decides nothing about the next tranche, so
/// its own approval and its commit, both from before that moment, still count: finished tranches
/// that were approved together close in every order, each straight from the plan if need be.
#[tokio::test(flavor = "multi_thread")]
async fn tranches_approved_together_close_in_every_order() {
    let w = World::new().await;
    for (round, order) in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ]
    .into_iter()
    .enumerate()
    {
        let programme = w.programme().await;
        let sha = format!("{:040x}", 0xabc0 + round);
        let mut approved = Vec::new();
        for (number, decision) in [(0, "continue"), (1, "continue"), (2, "close")] {
            let tranche = w.tranche(&programme, number, "planned").await;
            let member = support::closed_member(&w.pg, &w.seeded, programme.id, tranche).await;
            let mut input = w.input(&programme, tranche, decision).await;
            input["evidence"]["snapshot_sha"] = json!(sha);
            approved.push((tranche, member, input));
        }
        // One commit for all three, merged before any of them is closed.
        w.merge_now(approved[0].1, &sha).await;
        let mut gates = Vec::new();
        for (_, _, input) in &approved {
            gates.push(w.gate(TRANCHE_REVIEW_GATE, input).await);
        }
        assert_eq!(w.state(approved[order[0]].0).await, "planned");
        for index in order {
            let (tranche, _, input) = &approved[index];
            let outcome = w.under(TRANCHE_REVIEW_GATE, input, gates[index]).await;
            assert_eq!(outcome.0, 200, "order {order:?}, {index}: {}", outcome.1);
            assert_ended(&outcome);
            assert_eq!(w.reviews(*tranche).await.len(), 1, "order {order:?}");
        }
        for (tranche, _, _) in &approved {
            assert_eq!(w.state(*tranche).await, "closed", "order {order:?}");
        }
    }
}

/// The end of a tranche cannot be requested before its work is finished, and an approval whose
/// request the engine did not judge does not count either.
#[tokio::test(flavor = "multi_thread")]
async fn an_approval_from_before_the_tranche_was_finished_does_not_count() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "planned").await;
    let member = w
        .project(&programme, Some(tranche), "MEMBER", "active")
        .await;
    let input = w.input(&programme, tranche, "close").await;
    assert_refused(
        &w.request(TRANCHE_REVIEW_GATE, &input).await,
        409,
        "tranche_exit_gate_refused",
        &["MEMBER", "the project is active, not closed"],
    );
    let target = format!(
        "{} close at commit {}",
        tranche_review_target(tranche),
        support::SNAPSHOT_SHA
    );
    let reviewer = support::reviewer_id(&w.pg).await;
    let unjudged = w
        .raw_gate(TRANCHE_REVIEW_GATE, &target, reviewer, "human")
        .await;

    w.close_project(member).await;
    assert_refused(
        &w.under(TRANCHE_REVIEW_GATE, &input, unjudged).await,
        409,
        "tranche_review_request_not_judged",
        &["request it again"],
    );
    assert!(w.reviews(tranche).await.is_empty());
    assert_ended(&w.review(&input).await);
}

/// Nothing a caller writes in a request is the engine's own mark.
#[tokio::test(flavor = "multi_thread")]
async fn a_caller_cannot_write_the_mark_of_a_judged_request() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    w.project(&programme, Some(tranche), "MEMBER", "active")
        .await;
    let mut input = w.input(&programme, tranche, "close").await;
    let mark = json!({
        "schema": "tranche-review-request/v1",
        "target": format!("{} close at commit {}", tranche_review_target(tranche),
                          support::SNAPSHOT_SHA),
        "snapshot_sha": support::SNAPSHOT_SHA,
    });
    input["evidence"][REVIEW_REQUEST_JUDGED] = mark.clone();
    assert_refused(
        &w.request(TRANCHE_REVIEW_GATE, &input).await,
        409,
        "tranche_exit_gate_refused",
        &["MEMBER"],
    );
    // A pause is not judged, so its approval has no mark, whatever the caller sends along.
    let mut pause = input.clone();
    pause["decision"] = json!("pause");
    let (status, body) = w
        .running
        .invoke(
            "approvals.request",
            ALICE,
            json!({"gate": TRANCHE_REVIEW_GATE, "kind": "action", "action": TRANCHE_REVIEW_GATE,
                   "input": pause, "proposed_input": {REVIEW_REQUEST_JUDGED: mark}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let gate = uuid_of(&output(&body)["id"]);
    let meta = w.approval_meta(gate).await;
    assert!(meta.get(REVIEW_REQUEST_JUDGED).is_none(), "{meta}");
}

/// What got worse after an approved request still refuses when the review is recorded.
#[tokio::test(flavor = "multi_thread")]
async fn a_prerequisite_reopened_after_the_request_refuses_the_review() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let member = support::closed_member(&w.pg, &w.seeded, programme.id, tranche).await;
    let (service, package) = w.running_project(&programme, None, "SERVICE").await;
    w.declare(service, &[], &[]).await;
    w.project_dependency(member, service, "needs").await;
    let input = w.input(&programme, tranche, "close").await;
    let gate = w.gate(TRANCHE_REVIEW_GATE, &input).await;
    w.execute(
        "UPDATE wbs_node SET status = 'open' WHERE tenant_id = $1 AND id = $2",
        package,
    )
    .await;
    assert_refused(
        &w.under(TRANCHE_REVIEW_GATE, &input, gate).await,
        409,
        "tranche_dependency_open",
        &["standing project SERVICE is unfinished", "is open"],
    );
    assert!(w.reviews(tranche).await.is_empty());
}

/// An accepted package merged after the judged commit refuses the request, and a package finished
/// after the request does not void the approval. Without a merge on record nothing is later.
#[tokio::test(flavor = "multi_thread")]
async fn a_package_merged_after_the_commit_refuses_the_request_only() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let member = support::closed_member(&w.pg, &w.seeded, programme.id, tranche).await;
    let (service, _) = w.running_project(&programme, None, "SERVICE").await;
    w.declare(service, &[], &[]).await;
    w.project_dependency(member, service, "needs").await;
    w.package(service, "Without a merge on record", "accepted")
        .await;
    let input = w.input(&programme, tranche, "close").await;
    let gate = w.gate(TRANCHE_REVIEW_GATE, &input).await;

    let extra = w.package(service, "Finished later", "open").await;
    let record = json!({"evidence": {"merge_sha": OTHER_SHA}});
    w.set_package(extra, "accepted", record).await;
    let when = "2100-06-01T00:00:00Z";
    support::merge_commit(&w.pg, &w.seeded, service, OTHER_SHA, "main", when).await;
    assert_refused(
        &w.request(TRANCHE_REVIEW_GATE, &input).await,
        409,
        "tranche_dependency_open",
        &["Finished later", "was merged after the judged commit"],
    );
    assert_ended(&w.under(TRANCHE_REVIEW_GATE, &input, gate).await);
}

/// A package added after an approved request is judged when the review is recorded, like every
/// other one: as work of a standing project, and through its `needs` and `blocks` rows. Once it is
/// settled, the same approval ends the tranche.
#[tokio::test(flavor = "multi_thread")]
async fn a_package_added_after_the_request_is_judged_at_the_review() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let member = w
        .project(&programme, Some(tranche), "MEMBER", "active")
        .await;
    w.close_project(member).await;
    let (service, _) = w.running_project(&programme, None, "SERVICE").await;
    w.declare(service, &[], &[]).await;
    w.project_dependency(member, service, "needs").await;
    let input = w.input(&programme, tranche, "close").await;
    let gate = w.gate(TRANCHE_REVIEW_GATE, &input).await;
    let refuses = async |named: &[&str]| {
        assert_refused(
            &w.under(TRANCHE_REVIEW_GATE, &input, gate).await,
            409,
            "tranche_dependency_open",
            named,
        );
        assert!(w.reviews(tranche).await.is_empty());
    };

    let added = w.package(service, "Added work", "open").await;
    refuses(&[
        "standing project SERVICE is unfinished",
        "\"Added work\"",
        "is open and not declared ongoing",
    ])
    .await;
    w.set_package(added, "accepted", json!({})).await;

    let outside = w.project(&programme, None, "OUTSIDE", "active").await;
    let unfinished = w.package(outside, "Outside work", "open").await;
    let ours = w.package(member, "Our added work", "accepted").await;
    let row = w.package_dependency(ours, unfinished, "needs").await;
    refuses(&[
        "work package \"Outside work\" of OUTSIDE is open, not accepted",
        &format!("needed by MEMBER Our added work, dependency {row}"),
    ])
    .await;
    w.drop_package_dependency(row).await;
    for (from, to) in [(ours, unfinished), (unfinished, ours)] {
        let row = w.package_dependency(from, to, "blocks").await;
        refuses(&[&format!("`blocks` dependency {row}"), "is not settled"]).await;
        w.drop_package_dependency(row).await;
    }
    assert_ended(&w.under(TRANCHE_REVIEW_GATE, &input, gate).await);
}

/// The same for a package added to a standing member. The gate is called directly: a request for a
/// tranche with a standing member is refused on its receipt until the record stores receipts
/// (conveyor#4755).
#[tokio::test(flavor = "multi_thread")]
async fn a_standing_members_added_package_and_its_needs_are_judged() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let (service, _) = w
        .running_project(&programme, Some(tranche), "SERVICE")
        .await;
    let declared = w.declare(service, &[], &[]).await;
    let mut input = w.input(&programme, tranche, "close").await;
    pin(&mut input, declared, 1);
    let judge = async || -> String {
        let mut tx = begin_scoped(&w.pg.runtime, w.seeded.tenant)
            .await
            .expect("open a transaction");
        let row = get_tranche_tx(&mut tx, w.seeded.tenant, tranche)
            .await
            .expect("read the tranche")
            .expect("the tranche");
        tranche_exit_gate_tx(&mut tx, w.seeded.tenant, &row, None, &input["evidence"])
            .await
            .expect_err("the receipt is missing")
            .to_string()
    };
    let refused = judge().await;
    assert!(
        refused.ends_with("SERVICE: receipt not stored for project SERVICE"),
        "{refused}"
    );

    let added = w.package(service, "Added work", "open").await;
    let outside = w.project(&programme, None, "OUTSIDE", "active").await;
    let unfinished = w.package(outside, "Outside work", "open").await;
    let needs = w.package_dependency(added, unfinished, "needs").await;
    let outgoing = w.package_dependency(added, unfinished, "blocks").await;
    let incoming = w.package_dependency(unfinished, added, "blocks").await;
    let refused = judge().await;
    for named in [
        format!("\"Added work\" ({added}) is open and not declared ongoing"),
        format!("needed by SERVICE Added work, dependency {needs}"),
        format!("`blocks` dependency {outgoing}"),
        format!("`blocks` dependency {incoming}"),
    ] {
        assert!(
            refused.contains(&named),
            "{named:?} is not named in: {refused}"
        );
    }
}

/// A refusal names everything that is not met, of the members and of what they depend on. Only an
/// unknown commit stands alone, because everything else is judged at it.
#[tokio::test(flavor = "multi_thread")]
async fn a_refusal_names_the_open_members_and_the_open_prerequisites_together() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let first = w
        .project(&programme, Some(tranche), "FIRST", "active")
        .await;
    w.project(&programme, Some(tranche), "SECOND", "paused")
        .await;
    let bridge = w.project(&programme, None, "BRIDGE", "active").await;
    w.project_dependency(first, bridge, "needs").await;
    let mut input = w.input(&programme, tranche, "close").await;
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_exit_gate_refused",
        &[
            "FIRST",
            "SECOND",
            "project BRIDGE is active, not closed (needed by FIRST)",
        ],
    );

    input["evidence"]["snapshot_sha"] = json!(UNKNOWN_SHA);
    let refused = w.review(&input).await;
    assert_refused(&refused, 409, "tranche_exit_gate_refused", &[]);
    let detail = refused.1["detail"].as_str().expect("a detail");
    assert!(
        !detail.contains("FIRST") && !detail.contains("BRIDGE"),
        "{detail}"
    );
}

/// A rejection ends its own request only: a person or an agent asks again in the same round, at the
/// same commit or a later one, and the new approval ends the tranche.
#[tokio::test(flavor = "multi_thread")]
async fn a_rejected_request_does_not_block_a_new_one_and_is_no_approval() {
    let w = World::new().await;
    let programme = w.programme().await;
    let later = "5555555555555555555555555555555555555555";
    for (number, agent, sha) in [
        (0, false, support::SNAPSHOT_SHA),
        (1, true, support::SNAPSHOT_SHA),
        (2, false, later),
        (3, true, later),
    ] {
        let tranche = w.tranche(&programme, number, "planned").await;
        // The one tranche after it, so that each of them ends with the same decision.
        let after = w.tranche(&programme, number + 100, "planned").await;
        let mut input = w.input(&programme, tranche, "continue").await;
        let (status, body) = w.request(TRANCHE_REVIEW_GATE, &input).await;
        assert_eq!(status, 200, "{body}");
        let rejected = uuid_of(&output(&body)["id"]);
        w.decide(rejected, "reject").await;
        assert_refused(
            &w.under(TRANCHE_REVIEW_GATE, &input, rejected).await,
            403,
            "approval_not_approved",
            &["rejected"],
        );

        if sha == later {
            let member: Uuid = sqlx::query_scalar(
                "SELECT id FROM project WHERE tenant_id = $1 AND tranche_id = $2 LIMIT 1",
            )
            .bind(w.seeded.tenant_id)
            .bind(tranche)
            .fetch_one(&w.pg.super_pool)
            .await
            .expect("the tranche's member");
            let merged = "2100-02-01T00:00:00Z";
            support::merge_commit(&w.pg, &w.seeded, member, later, "main", merged).await;
        }
        input["evidence"]["snapshot_sha"] = json!(sha);
        let again = if agent {
            w.request_as_agent(&input).await
        } else {
            let (status, body) = w.request(TRANCHE_REVIEW_GATE, &input).await;
            assert_eq!(status, 200, "{body}");
            uuid_of(&output(&body)["id"])
        };
        assert_ne!(again, rejected);
        w.decide(again, "approve").await;
        // The old request is still a rejection.
        assert_refused(
            &w.under(TRANCHE_REVIEW_GATE, &input, rejected).await,
            403,
            "approval_not_approved",
            &["rejected"],
        );
        assert_eq!(w.state(tranche).await, "planned");
        assert_ended(&w.under(TRANCHE_REVIEW_GATE, &input, again).await);
        w.execute(
            "UPDATE programme_tranche SET state = 'retired' WHERE tenant_id = $1 AND id = $2",
            after,
        )
        .await;
    }
}

/// Pausing or stopping is not an end: an unfinished tranche is paused or stopped on a request that
/// names no commit.
#[tokio::test(flavor = "multi_thread")]
async fn an_unfinished_tranche_is_paused_or_stopped_without_a_judged_commit() {
    let w = World::new().await;
    let programme = w.programme().await;
    for (number, decision, state) in [(0, "pause", "paused"), (1, "stop", "stopped")] {
        let tranche = w.tranche(&programme, number, "authorised").await;
        w.project(
            &programme,
            Some(tranche),
            &format!("OPEN-{number}"),
            "active",
        )
        .await;
        let input = w.input(&programme, tranche, decision).await;
        let mut asked = input.clone();
        asked["evidence"]
            .as_object_mut()
            .expect("the evidence")
            .remove("snapshot_sha");
        let gate = w.gate(TRANCHE_REVIEW_GATE, &asked).await;
        let (status, body) = w.under(TRANCHE_REVIEW_GATE, &input, gate).await;
        assert_eq!(status, 200, "{body}");
        assert_eq!(w.state(tranche).await, state);
    }
}

/// The two questions a caller may ask without recording anything are answered by the rules the
/// review itself applies.
#[tokio::test(flavor = "multi_thread")]
async fn the_read_only_checks_answer_as_the_review_does() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let after = w.tranche(&programme, 1, "authorised").await;
    assert_eq!(w.ending(tranche).await, "continue");
    assert_eq!(w.ending(after).await, "close");

    let input = w.input(&programme, tranche, "continue").await;
    let sha = Some(support::SNAPSHOT_SHA);
    let (status, body) = w.request(TRANCHE_REVIEW_GATE, &input).await;
    assert_eq!(status, 200, "{body}");
    let gate = uuid_of(&output(&body)["id"]);
    let code = |answer: Result<(), ActionError>| answer.expect_err("a refusal").code;
    assert_eq!(
        code(w.holds(tranche, "continue", sha, gate).await),
        "approval_not_approved"
    );
    w.decide(gate, "approve").await;
    w.holds(tranche, "continue", sha, gate)
        .await
        .unwrap_or_else(|refused| panic!("{}: {}", refused.code, refused.detail));
    assert_eq!(
        code(w.holds(tranche, "close", sha, gate).await),
        "tranche_review_outcome_not_approved"
    );
    assert_eq!(
        code(w.holds(tranche, "continue", Some(OTHER_SHA), gate).await),
        "tranche_review_commit_not_approved"
    );
    assert_eq!(
        w.holds(tranche, "continue", None, gate)
            .await
            .expect_err("no commit is named")
            .status,
        422
    );
    assert_eq!(
        code(w.holds(after, "continue", sha, gate).await),
        "approval_wrong_target"
    );

    w.execute(
        "UPDATE programme_tranche SET state = 'retired' WHERE tenant_id = $1 AND id = $2",
        after,
    )
    .await;
    assert_eq!(w.ending(tranche).await, "close");
}

/// A request is current for its own outcome, commit and round whether or not it is decided; only an
/// approved one authorises the review.
#[tokio::test(flavor = "multi_thread")]
async fn a_request_is_current_before_and_after_its_decision_until_the_round_ends() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let (sha, other) = (Some(support::SNAPSHOT_SHA), Some(OTHER_SHA));
    let input = w.input(&programme, tranche, "close").await;
    let (status, body) = w.request(TRANCHE_REVIEW_GATE, &input).await;
    assert_eq!(status, 200, "{body}");
    let gate = uuid_of(&output(&body)["id"]);
    let passes = |answer: Result<(), ActionError>| {
        answer.unwrap_or_else(|refused| panic!("{}: {}", refused.code, refused.detail));
    };
    let code = |answer: Result<(), ActionError>| answer.expect_err("a refusal").code;

    for approved in [false, true] {
        if approved {
            w.decide(gate, "approve").await;
            passes(w.holds(tranche, "close", sha, gate).await);
        } else {
            assert_eq!(
                code(w.holds(tranche, "close", sha, gate).await),
                "approval_not_approved"
            );
        }
        passes(w.current(tranche, "close", sha, gate).await);
        assert_eq!(
            code(w.current(tranche, "continue", sha, gate).await),
            "tranche_review_outcome_not_approved"
        );
        assert_eq!(
            code(w.current(tranche, "close", other, gate).await),
            "tranche_review_commit_not_approved"
        );
    }

    // A new round: the request is from before it.
    w.execute(
        "UPDATE programme_tranche SET authorised_at = now() WHERE tenant_id = $1 AND id = $2",
        tranche,
    )
    .await;
    for answer in [
        w.current(tranche, "close", sha, gate).await,
        w.holds(tranche, "close", sha, gate).await,
    ] {
        assert_eq!(code(answer), "tranche_review_approval_stale");
    }
}

/// A return to the plan starts a new round; the neighbour's `continue` that follows does not start
/// another one.
#[tokio::test(flavor = "multi_thread")]
async fn a_tranche_returned_to_the_plan_keeps_its_new_approval_when_its_neighbour_closes() {
    let w = World::new().await;
    let programme = w.programme().await;
    let first = w.tranche(&programme, 0, "planned").await;
    let second = w.tranche(&programme, 1, "planned").await;
    let _last = w.tranche(&programme, 2, "planned").await;
    let input = w.input(&programme, second, "continue").await;
    let old = w.gate(TRANCHE_REVIEW_GATE, &input).await;
    assert_ended(&w.under(TRANCHE_REVIEW_GATE, &input, old).await);

    // What `tranches.reopen` records when it returns a tranche to the plan.
    let reopening = w
        .raw_gate(
            "tranche.reopen",
            &second.to_string(),
            support::reviewer_id(&w.pg).await,
            "human",
        )
        .await;
    w.execute(
        "UPDATE approval SET meta = meta || jsonb_build_object(
                'reopen', jsonb_build_object('reopened_at', clock_timestamp()))
          WHERE tenant_id = $1 AND id = $2",
        reopening,
    )
    .await;
    w.execute(
        "UPDATE programme_tranche
            SET state = 'planned', authorised_at = NULL, authorisation_review_id = NULL
          WHERE tenant_id = $1 AND id = $2",
        second,
    )
    .await;

    let renewed = w.gate(TRANCHE_REVIEW_GATE, &input).await;
    let neighbour = w.input(&programme, first, "continue").await;
    assert_ended(&w.review(&neighbour).await);
    assert_eq!(w.state(second).await, "authorised");
    assert_refused(
        &w.under(TRANCHE_REVIEW_GATE, &input, old).await,
        409,
        "tranche_review_approval_stale",
        &[],
    );
    assert_ended(&w.under(TRANCHE_REVIEW_GATE, &input, renewed).await);
    assert_eq!(w.reviews(second).await.len(), 2);
}

/// A `continue` whose authorisation of the next tranche is missing can be linked afterwards. That
/// link decides nothing about the next tranche, so an approval given before it still counts.
#[tokio::test(flavor = "multi_thread")]
async fn an_approval_stays_valid_when_a_missing_review_link_is_repaired_later() {
    let w = World::new().await;
    let programme = w.programme().await;
    let first = w.tranche(&programme, 0, "planned").await;
    let second = w.tranche(&programme, 1, "planned").await;
    let neighbour = w.input(&programme, first, "continue").await;
    assert_ended(&w.review(&neighbour).await);
    let review = w.tranche_row(second).await["authorisation_review_id"].clone();
    assert!(review.is_string(), "the continue links its review");

    // The record as it is when the authorisation never landed.
    w.execute(
        "UPDATE programme_tranche
            SET state = 'planned', authorised_at = NULL, authorisation_review_id = NULL
          WHERE tenant_id = $1 AND id = $2",
        second,
    )
    .await;
    let input = w.input(&programme, second, "close").await;
    let approved = w.gate(TRANCHE_REVIEW_GATE, &input).await;

    let repaired = w
        .running
        .invoke(
            "tranches.authorise",
            ALICE,
            json!({"review_id": review}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(repaired.0, 200, "{}", repaired.1);
    let row = w.tranche_row(second).await;
    assert_eq!(row["state"], "authorised", "{row}");
    assert_eq!(row["authorisation_review_id"], review, "{row}");

    assert_ended(&w.under(TRANCHE_REVIEW_GATE, &input, approved).await);
    assert_eq!(w.state(second).await, "closed");
    assert_eq!(w.reviews(second).await.len(), 1);
}

/// A `continue` review that carries no verdict of the gate never passed it, so it authorises no
/// next tranche.
#[tokio::test(flavor = "multi_thread")]
async fn a_review_without_the_gates_verdict_authorises_no_next_tranche() {
    let w = World::new().await;
    let programme = w.programme().await;
    let closed = w.tranche(&programme, 0, "closed").await;
    let next = w.tranche(&programme, 1, "planned").await;
    let review: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche_review
             (tenant_id, tranche_id, decision, evidence, reviewed_by)
         VALUES ($1, $2, 'continue', '{\"acceptance\": \"old\"}'::jsonb, $3) RETURNING id",
    )
    .bind(w.seeded.tenant_id)
    .bind(closed)
    .bind(w.seeded.user_id)
    .fetch_one(&w.pg.super_pool)
    .await
    .expect("insert the old review");
    let refused = w
        .running
        .invoke(
            "tranches.authorise",
            ALICE,
            json!({"review_id": review}),
            None,
            None,
            None,
        )
        .await;
    assert_refused(
        &refused,
        409,
        "tranche_exit_gate_refused",
        &["was recorded without the exit gate's verdict"],
    );
    assert_eq!(w.state(next).await, "planned");
}

/// @verify=EXITENG.7 — every other condition of a standing project refuses by its own name.
#[tokio::test(flavor = "multi_thread")]
async fn standing_project_other_member_conditions_bind_from_stored_facts() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let (project, _) = w
        .running_project(&programme, Some(tranche), "SERVICE")
        .await;
    let declared = w.declare(project, &[], &[]).await;
    let mut input = w.input(&programme, tranche, "close").await;
    pin(&mut input, declared, 1);
    let refuses = async |named: &str| {
        assert_refused(
            &w.review(&input).await,
            409,
            "tranche_exit_gate_refused",
            &[named],
        );
    };
    assert_only_the_receipt(&w.review(&input).await, "SERVICE");

    // An open P0.
    let card = w
        .card(
            project,
            "Repair the outage",
            json!({"rework_key": "outage-p0", "severity": "P0", "owner_project": "SERVICE"}),
        )
        .await;
    refuses("open P0 work: outage-p0").await;
    w.finish_card(card).await;
    assert_only_the_receipt(&w.review(&input).await, "SERVICE");

    // A register of which only an archived entry, or an entry without text, is left.
    w.execute(
        "UPDATE project_register_item SET status = 'archived'
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'risk'",
        project,
    )
    .await;
    refuses("no register entry with text, other than archived ones, of kind risk").await;
    w.register_row(project, "risk", "open", "").await;
    refuses("of kind risk").await;
    w.register_row(project, "risk", "open", "The region can fail.")
        .await;
    assert_only_the_receipt(&w.review(&input).await, "SERVICE");

    // A benefit without its later reading, and no benefit at all.
    w.execute(
        "UPDATE benefit_transition SET post_value = NULL
          WHERE tenant_id = $1
            AND benefit_id IN (SELECT id FROM benefit_profile WHERE project_id = $2)",
        project,
    )
    .await;
    refuses("benefit B-SERVICE is not measured at the judged commit").await;
    w.execute(
        "DELETE FROM benefit_profile WHERE tenant_id = $1 AND project_id = $2",
        project,
    )
    .await;
    refuses("it has no benefit profile").await;
    w.measured_benefit(&programme, project, "B-SERVICE").await;

    // A receipt the caller sends is not the record's.
    let mut claimed = input.clone();
    for field in ["receipt", "receipts", "standing_receipts"] {
        claimed["evidence"][field] =
            json!({"SERVICE": {"git_sha": support::SNAPSHOT_SHA, "verdict": "green"}});
    }
    assert_only_the_receipt(&w.review(&claimed).await, "SERVICE");

    // A fact that cannot be read is unknown, and that refuses.
    let other = w.tranche(&programme, 1, "authorised").await;
    let member = support::closed_member(&w.pg, &w.seeded, programme.id, other).await;
    let mut meta = json!({});
    meta[conveyor_domain::project_meta::REOPENED_AT] = json!("some day");
    sqlx::query("UPDATE project SET meta = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(w.seeded.tenant_id)
        .bind(member)
        .bind(meta)
        .execute(&w.pg.super_pool)
        .await
        .expect("write an unreadable time");
    let unknown = w.input(&programme, other, "close").await;
    assert_refused(
        &w.review(&unknown).await,
        409,
        "tranche_exit_gate_refused",
        &["when it was reopened is unknown"],
    );
}

/// An accepted risk does not hold a standing project back (owner ruling 2027-01-01): it shows that
/// the register is kept. An open P0 still refuses.
#[tokio::test(flavor = "multi_thread")]
async fn an_accepted_risk_does_not_hold_a_standing_project_and_an_open_p0_does() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let (project, _) = w
        .running_project(&programme, Some(tranche), "SERVICE")
        .await;
    w.execute(
        "UPDATE project_register_item SET status = 'accepted'
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'risk'",
        project,
    )
    .await;
    let declared = w.declare(project, &[], &[]).await;
    let mut input = w.input(&programme, tranche, "close").await;
    pin(&mut input, declared, 1);
    assert_only_the_receipt(&w.review(&input).await, "SERVICE");
    w.card(
        project,
        "Repair the outage",
        json!({"rework_key": "outage-p0", "severity": "P0", "owner_project": "SERVICE"}),
    )
    .await;
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_exit_gate_refused",
        &["open P0 work: outage-p0"],
    );
}

/// An open P0 refuses for every project the tranche is judged on, and a finished one does not: its
/// own closed or standing member, and a closed or standing prerequisite. A dependency on a single
/// package asks only for that package.
#[tokio::test(flavor = "multi_thread")]
async fn an_open_p0_of_a_member_or_a_prerequisite_refuses_and_a_finished_one_does_not() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let member = w
        .project(&programme, Some(tranche), "MEMBER", "active")
        .await;
    let waiting = w.package(member, "Waiting", "accepted").await;
    w.close_project(member).await;
    let closed = w.project(&programme, None, "CLOSED", "active").await;
    support::close::publish_closure_review(
        &w.pg,
        w.seeded.tenant,
        &w.running,
        &closed.to_string(),
        "None.",
    )
    .await;
    w.set_project_status(closed, "closed").await;
    let (standing, _) = w.running_project(&programme, None, "STANDING").await;
    w.declare(standing, &[], &[]).await;
    for prerequisite in [closed, standing] {
        w.project_dependency(member, prerequisite, "needs").await;
    }
    let (single, package) = w.running_project(&programme, None, "SINGLE").await;
    w.package_dependency(waiting, package, "needs").await;
    w.open_p0(single, "SINGLE").await;
    let input = w.input(&programme, tranche, "close").await;

    let (member_code, prerequisite_code) = ("tranche_exit_gate_refused", "tranche_dependency_open");
    for (project, owner, code, named) in [
        (
            member,
            "MEMBER",
            member_code,
            "MEMBER: open P0 work: MEMBER-p0",
        ),
        (
            closed,
            "CLOSED",
            prerequisite_code,
            "project CLOSED has open P0 work: CLOSED-p0",
        ),
        (
            standing,
            "STANDING",
            prerequisite_code,
            "standing project STANDING is unfinished: open P0 work: STANDING-p0",
        ),
    ] {
        // Opened after an approved request, so the review refuses as well.
        let gate = w.gate(TRANCHE_REVIEW_GATE, &input).await;
        let card = w.open_p0(project, owner).await;
        for refused in [
            w.request(TRANCHE_REVIEW_GATE, &input).await,
            w.under(TRANCHE_REVIEW_GATE, &input, gate).await,
        ] {
            assert_refused(&refused, 409, code, &[named]);
        }
        // Finished: the same request passes again.
        w.finish_card(card).await;
        w.gate(TRANCHE_REVIEW_GATE, &input).await;
    }
    assert!(w.reviews(tranche).await.is_empty());
    assert_ended(&w.review(&input).await);

    // A standing member is asked the same; what it still misses is its receipt.
    let tranche = w.tranche(&programme, 1, "authorised").await;
    let (service, _) = w
        .running_project(&programme, Some(tranche), "SERVICE")
        .await;
    let declared = w.declare(service, &[], &[]).await;
    let mut input = w.input(&programme, tranche, "close").await;
    pin(&mut input, declared, 1);
    let card = w.open_p0(service, "SERVICE").await;
    assert_refused(
        &w.review(&input).await,
        409,
        "tranche_exit_gate_refused",
        &["SERVICE: open P0 work: SERVICE-p0"],
    );
    w.finish_card(card).await;
    assert_only_the_receipt(&w.review(&input).await, "SERVICE");
}

/// @verify=EXITENG.8 — one outcome at one commit, which the record holds as merged.
#[tokio::test(flavor = "multi_thread")]
async fn exit_gate_is_judged_at_the_accepted_snapshots_commit() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let member = support::closed_member(&w.pg, &w.seeded, programme.id, tranche).await;
    let close = w.input(&programme, tranche, "close").await;
    let at = |sha: &str| {
        let mut input = close.clone();
        input["evidence"]["snapshot_sha"] = json!(sha);
        input
    };
    let merged = async |sha: &str, base: &str, when: &str| {
        support::merge_commit(&w.pg, &w.seeded, member, sha, base, when).await;
    };

    // A commit the record does not hold, one merged elsewhere, one from before the closure.
    assert_refused(
        &w.review(&at(UNKNOWN_SHA)).await,
        409,
        "tranche_exit_gate_refused",
        &[UNKNOWN_SHA, "is on the default branch is unknown"],
    );
    merged(OTHER_SHA, "release", "2100-01-01T00:00:00Z").await;
    assert_refused(
        &w.review(&at(OTHER_SHA)).await,
        409,
        "tranche_exit_gate_refused",
        &["was merged into \"release\", not into the default branch \"main\""],
    );
    merged(PACKAGE_SHA, "main", "2020-01-01T00:00:00Z").await;
    assert_refused(
        &w.review(&at(PACKAGE_SHA)).await,
        409,
        "tranche_exit_gate_refused",
        &["after the judged commit"],
    );
    w.execute(
        "UPDATE programme_tranche SET authorised_at = now() WHERE tenant_id = $1 AND id = $2",
        tranche,
    )
    .await;
    assert_refused(
        &w.review(&at(PACKAGE_SHA)).await,
        409,
        "tranche_exit_gate_refused",
        &["before this review round began"],
    );

    // An approval of another commit, or of none.
    let reviewer = support::reviewer_id(&w.pg).await;
    let tip = "4444444444444444444444444444444444444444";
    merged(tip, "main", "2100-06-01T00:00:00Z").await;
    let other_commit = w.gate(TRANCHE_REVIEW_GATE, &at(tip)).await;
    let no_commit = w
        .raw_gate(
            TRANCHE_REVIEW_GATE,
            &format!("{} close", tranche_review_target(tranche)),
            reviewer,
            "human",
        )
        .await;
    for gate in [other_commit, no_commit] {
        assert_refused(
            &w.under(TRANCHE_REVIEW_GATE, &close, gate).await,
            409,
            "tranche_review_commit_not_approved",
            &["names the same commit"],
        );
    }

    // An approval of another outcome, or of no outcome.
    let decided = |decision: &str| {
        let mut input = close.clone();
        input["decision"] = json!(decision);
        input
    };
    for (approved, reviewed) in [
        ("continue", "close"),
        ("close", "continue"),
        ("pause", "stop"),
        ("pause", "close"),
    ] {
        let gate = w.gate(TRANCHE_REVIEW_GATE, &decided(approved)).await;
        assert_refused(
            &w.under(TRANCHE_REVIEW_GATE, &decided(reviewed), gate).await,
            409,
            "tranche_review_outcome_not_approved",
            &["names the same outcome"],
        );
    }
    let bare = w
        .raw_gate(
            TRANCHE_REVIEW_GATE,
            &tranche_review_target(tranche),
            reviewer,
            "human",
        )
        .await;
    assert_refused(
        &w.under(TRANCHE_REVIEW_GATE, &close, bare).await,
        409,
        "tranche_review_outcome_not_approved",
        &[],
    );

    // An approval of this outcome at this commit, whose request the engine did not judge.
    let unjudged = w
        .raw_gate(
            TRANCHE_REVIEW_GATE,
            &format!(
                "{} close at commit {}",
                tranche_review_target(tranche),
                support::SNAPSHOT_SHA
            ),
            reviewer,
            "human",
        )
        .await;
    assert_refused(
        &w.under(TRANCHE_REVIEW_GATE, &close, unjudged).await,
        409,
        "tranche_review_request_not_judged",
        &["request it again"],
    );

    // A request that names no commit is refused when it is made.
    for decision in ["continue", "close"] {
        let mut unpinned = decided(decision);
        unpinned["evidence"]
            .as_object_mut()
            .expect("the evidence")
            .remove("snapshot_sha");
        let (status, refused) = w.request(TRANCHE_REVIEW_GATE, &unpinned).await;
        assert_eq!(status, 422, "{refused}");
        assert!(refused.to_string().contains("snapshot_sha"), "{refused}");
    }

    // The request tells the person deciding which merge it is. Without one on record there is
    // nothing to decide, and a refused request opens no approval.
    let approvals = async || -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
            .bind(w.seeded.tenant_id)
            .fetch_one(&w.pg.super_pool)
            .await
            .expect("count the approvals")
    };
    let before = approvals().await;
    assert_refused(
        &w.request(TRANCHE_REVIEW_GATE, &at(UNKNOWN_SHA)).await,
        409,
        "tranche_exit_gate_refused",
        &[UNKNOWN_SHA, "is on the default branch is unknown"],
    );
    assert_eq!(approvals().await, before);
    let gate = w.gate(TRANCHE_REVIEW_GATE, &close).await;
    let description = w.approval_meta(gate).await["description"]
        .as_str()
        .expect("a description")
        .to_owned();
    let pull: i64 = sqlx::query_scalar(
        "SELECT pull_number::bigint FROM github_merge_fact WHERE tenant_id = $1 AND merge_sha = $2",
    )
    .bind(w.seeded.tenant_id)
    .bind(support::SNAPSHOT_SHA)
    .fetch_one(&w.pg.super_pool)
    .await
    .expect("the pull request that merged the commit");
    assert!(
        description.contains(&format!(
            "Judged at commit 0123456789, merged into main on 2100-01-01 00:00 UTC by pull \
             request #{pull}."
        )),
        "{description}"
    );

    // Reopened after the approval: the record at the review counts.
    w.set_project_status(member, "active").await;
    assert_refused(
        &w.under(TRANCHE_REVIEW_GATE, &close, gate).await,
        409,
        "tranche_exit_gate_refused",
        &["the project is active, not closed"],
    );
    w.set_project_status(member, "closed").await;
    assert!(w.reviews(tranche).await.is_empty());

    // A later merge is the tip, and the approved commit still passes.
    assert_ended(&w.under(TRANCHE_REVIEW_GATE, &close, gate).await);
}

/// @verify=EXITENG.9 — by default a person ends a tranche; only the tenant's own setting for it
/// lets another decider.
#[tokio::test(flavor = "multi_thread")]
async fn default_setting_refuses_a_close_without_a_persons_decision() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let close = w.input(&programme, tranche, "close").await;
    let reviewer = support::reviewer_id(&w.pg).await;
    for kind in ["rule", "agent"] {
        let gate = w.review_gate_by(&close, reviewer, kind).await;
        assert_refused(
            &w.under(TRANCHE_REVIEW_GATE, &close, gate).await,
            403,
            "closure_person_required",
            &["needs a person's approval"],
        );
    }
    assert_eq!(w.state(tranche).await, "authorised");
    assert!(w.reviews(tranche).await.is_empty());

    w.let_agents_decide().await;
    let agent = w.review_gate_by(&close, reviewer, "agent").await;
    assert_ended(&w.under(TRANCHE_REVIEW_GATE, &close, agent).await);
}

/// A decision that only cites a published delegation is not the tenant's setting for ending a
/// tranche, whoever takes it.
#[tokio::test(flavor = "multi_thread")]
async fn a_delegation_alone_is_not_the_tenants_setting() {
    let w = World::new().await;
    let programme = w.programme().await;
    let tranche = w.tranche(&programme, 0, "authorised").await;
    let close = w.input(&programme, tranche, "close").await;
    let (status, body) = w.request(TRANCHE_REVIEW_GATE, &close).await;
    assert_eq!(status, 200, "{body}");
    let gate = uuid_of(&output(&body)["id"]);
    let (status, body) = w
        .running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": gate, "decision": "approve", "delegation_ref": w.delegation}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "human_only_gate", "{body}");
    assert_eq!(w.state(tranche).await, "authorised");
    assert!(w.reviews(tranche).await.is_empty());

    // The same review closes on a person's own decision.
    assert_ended(&w.review(&close).await);
}

/// @verify=EXITENG.11 — a `blocks` row across the tranche's edge refuses until the plan is
/// corrected, because the gate does not guess who waits for whom.
#[tokio::test(flavor = "multi_thread")]
async fn a_blocks_row_between_packages_refuses_the_close() {
    let w = World::new().await;
    let programme = w.programme().await;
    let first = w.tranche(&programme, 0, "authorised").await;
    let second = w.tranche(&programme, 1, "authorised").await;
    let outside = w.project(&programme, None, "OUTSIDE", "active").await;
    // Finished, so a guess in either direction would have let the tranche end.
    let theirs = w.package(outside, "Their work", "accepted").await;

    for (tranche, decision, key, replaced) in [
        (first, "continue", "ONE", false),
        (second, "close", "TWO", true),
    ] {
        let member = w.project(&programme, Some(tranche), key, "active").await;
        let ours = w.package(member, "Our work", "accepted").await;
        let inner = w.package(member, "Our other work", "accepted").await;
        w.close_project(member).await;
        // Between two packages of the same tranche it holds nothing back.
        w.package_dependency(inner, ours, "blocks").await;
        let outgoing = w.package_dependency(ours, theirs, "blocks").await;
        let incoming = w.package_dependency(theirs, ours, "blocks").await;

        let input = w.input(&programme, tranche, decision).await;
        let refused = w.review(&input).await;
        let out_named = format!(
            "`blocks` dependency {outgoing} between work packages \"Our work\" of {key} and \
             \"Their work\" of OUTSIDE"
        );
        let in_named = format!(
            "`blocks` dependency {incoming} between work packages \"Their work\" of OUTSIDE and \
             \"Our work\" of {key}"
        );
        assert_refused(
            &refused,
            409,
            "tranche_dependency_open",
            &[&out_named, &in_named],
        );
        assert!(
            !refused.1.to_string().contains("Our other work"),
            "{}",
            refused.1
        );
        assert_ne!(w.state(tranche).await, "closed");

        w.drop_package_dependency(outgoing).await;
        assert_refused(
            &w.review(&input).await,
            409,
            "tranche_dependency_open",
            &[&in_named],
        );
        w.drop_package_dependency(incoming).await;
        if replaced {
            w.package_dependency(ours, theirs, "needs").await;
        }
        assert_ended(&w.review(&input).await);
    }
}
