//! Finding 3 — the merge-gate auto-merge policy never resolves a run-scoped gate.
//!
//! `development_projects.merge_gate` may auto-approve the project-scoped merge gate under the
//! tenant's earned auto-merge policy, but a run-linked development gate (`approval.run_id` is
//! set, opened by the delivery executor on a run) is always a person's decision.
//!
//! * `a_run_scoped_merge_gate_is_never_auto_approved_by_the_policy`

use crate::support;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::development::ApproverKind;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const MERGE_GATE: &str = "development_projects.merge_gate";
const GATE_KIND: &str = "development";

/// A whole-second instant `offset_hours` from now. Postgres stores `timestamptz` at microsecond
/// precision, so a value with nanoseconds would not read back byte-identical.
fn at(offset_hours: i64) -> chrono::DateTime<chrono::Utc> {
    let now = chrono::Utc::now() + chrono::Duration::hours(offset_hours);
    chrono::DateTime::from_timestamp(now.timestamp(), 0).expect("a whole-second instant")
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn ok(pg: &support::Pg, tenant: TenantId, actor: Uuid, action: &str, input: Value) -> Value {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    outcome.body["output"].clone()
}

/// A third principal, so the implementer, the reviewer and the deciding admin are three people.
async fn coder(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('dev:coder', 'coder@dev.invalid', 'Coder')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("insert the implementer");
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the membership");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(&mut *tx)
    .await
    .expect("the implementer's membership");
    tx.commit().await.expect("commit");
    id
}

async fn charter(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    tag: &str,
) -> Value {
    support::seed_board_template(pg, tenant).await;
    ok(
        pg,
        tenant,
        admin,
        "development_projects.charter",
        json!({
            "title": format!("T6 development {tag} {}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": format!("issue/80-{tag}-{}", Uuid::now_v7().simple()),
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test all",
            "instrument_ref": "eval:development-project-v1",
        }),
    )
    .await
}

async fn record(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    step: &str,
    evidence: Value,
) {
    ok(
        pg,
        tenant,
        actor,
        "development_projects.record_step",
        json!({
            "development_project_id": development_project_id,
            "step": step,
            "evidence": evidence,
        }),
    )
    .await;
}

async fn gate(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    development_project_id: &str,
) -> Value {
    ok(
        pg,
        tenant,
        actor,
        action,
        json!({"development_project_id": development_project_id}),
    )
    .await
}

async fn decide(pg: &support::Pg, tenant: TenantId, actor: Uuid, approval_id: &str) -> Value {
    ok(
        pg,
        tenant,
        actor,
        "approvals.decide",
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await
}

fn head_sha() -> String {
    format!("{:040x}", Uuid::now_v7().as_u128())
}

/// branch → PR → green CI. The PR records its changed paths so the auto-merge path scope has
/// real evidence to evaluate.
async fn pipeline(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    pipeline_tag: &str,
) -> String {
    let head = head_sha();
    let lane: String = format!("issue/80-{pipeline_tag}");
    record(
        pg,
        tenant,
        actor,
        development_project_id,
        "branch",
        json!({"name": lane, "base": "main"}),
    )
    .await;
    record(
        pg,
        tenant,
        actor,
        development_project_id,
        "pull_request",
        json!({
            "number": 80,
            "url": "https://github.com/nonagenticai/conveyor/pull/80",
            "head_sha": head,
            "paths": ["crates/actions/src/development.rs"],
        }),
    )
    .await;
    record(
        pg,
        tenant,
        actor,
        development_project_id,
        "ci",
        json!({"run_id": format!("run-{pipeline_tag}"), "sha": head, "verdict": "green"}),
    )
    .await;
    head
}

/// The review gate opened and approved by a principal other than the implementer.
async fn review_approved(
    pg: &support::Pg,
    tenant: TenantId,
    implementer: Uuid,
    reviewer: Uuid,
    development_project_id: &str,
) -> String {
    let review = gate(
        pg,
        tenant,
        implementer,
        "development_projects.review_gate",
        development_project_id,
    )
    .await;
    let approval_id = review["approval_id"]
        .as_str()
        .expect("a review approval id")
        .to_owned();
    decide(pg, tenant, reviewer, &approval_id).await;
    approval_id
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_scoped_merge_gate_is_never_auto_approved_by_the_policy() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    // The tenant's earned auto-merge policy: every typed condition is satisfied by the
    // pipeline evidence below, so a project-scoped gate is rule-approved.
    let expires_at = at(24);
    let conditions = json!({
        "consecutive_green_runs": 1,
        "independent_reviewer": true,
        "path_scope": ["crates/"],
    });
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the policy write");
    store::approval_policy::set(
        &mut tx,
        alice.tenant,
        &store::approval_policy::ApprovalPolicy {
            action: MERGE_GATE.to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Required,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: ApproverKind::Auto,
            conditions: conditions.clone(),
            expires_at: Some(expires_at),
            required_decisions: 1,
        },
        Some(alice.user_id),
    )
    .await
    .expect("record the tenant's earned policy");
    tx.commit().await.expect("commit");

    // A. A run-scoped merge gate (run_id set, as the delivery executor opens it) is NOT
    // auto-approved by the merge-gate policy: it stays pending for a person to decide.
    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "f3run").await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    let project_row = project["project_id"]
        .as_str()
        .expect("a project row id")
        .to_owned();
    let head = pipeline(&pg, alice.tenant, implementer, &dev, "f3run").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &dev).await;

    let run_id: Uuid = {
        let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
            .await
            .expect("scope the run insert");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running')
             RETURNING id",
        )
        .bind(alice.tenant.as_uuid())
        .bind(Uuid::parse_str(&project_row).expect("a project row uuid"))
        .fetch_one(&mut *tx)
        .await
        .expect("insert the run");
        tx.commit().await.expect("commit");
        id
    };
    let run_gate_id = {
        let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
            .await
            .expect("scope the run-scoped gate insert");
        let new = store::approval::NewApproval {
            run_id: Some(run_id),
            project_id: Some(Uuid::parse_str(&project_row).expect("a project row uuid")),
            gate: MERGE_GATE.to_owned(),
            kind: GATE_KIND.to_owned(),
            required_decisions: 1,
            requested_by: Some(implementer),
            meta: json!({
                "development_project_id": dev,
                "implementer_id": implementer.to_string(),
                "target": format!("merge:{project_row}:{head}"),
                "head_sha": head,
            }),
            ..store::approval::NewApproval::new(MERGE_GATE, GATE_KIND)
        };
        let approval = store::approval::insert_approval_tx(&mut tx, alice.tenant, &new)
            .await
            .expect("insert the run-scoped merge gate");
        tx.commit().await.expect("commit");
        approval.id
    };

    let opened = gate(&pg, alice.tenant, implementer, MERGE_GATE, &dev).await;
    assert_eq!(
        opened["approval_id"],
        json!(run_gate_id.to_string()),
        "the merge gate reads the run-scoped gate: {opened}"
    );
    assert_eq!(
        opened["status"],
        json!("pending"),
        "a run-scoped gate is never auto-approved: {opened}"
    );
    assert_eq!(
        opened["auto_merge"],
        json!(false),
        "the auto-merge path does not resolve a run-scoped gate: {opened}"
    );
    assert!(
        opened["reasons"].as_array().is_some_and(|reasons| reasons
            .iter()
            .any(|reason| reason.as_str().unwrap_or_default().contains("run-scoped"))),
        "the evaluation names the run-scoped refusal: {opened}"
    );

    let (status, rule_decisions): (String, i64) = {
        let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
            .await
            .expect("scope the gate read");
        let row: (String, i64) = sqlx::query_as(
            "SELECT a.status,
                    (SELECT count(*) FROM approval_decision d
                      WHERE d.approval_id = a.id AND d.decided_by_kind = 'rule')
               FROM approval a WHERE a.id = $1",
        )
        .bind(run_gate_id)
        .fetch_one(&mut *tx)
        .await
        .expect("read the run-scoped gate");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(status, "pending", "the run-scoped gate stays pending");
    assert_eq!(rule_decisions, 0, "no rule decision was recorded");

    // B. The non-run (project-scoped) merge gate keeps the existing behaviour: the same
    // policy auto-approves it with a recorded `rule` decision.
    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "f3proj").await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    pipeline(&pg, alice.tenant, implementer, &dev, "f3proj").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &dev).await;
    let auto_gate = gate(&pg, alice.tenant, implementer, MERGE_GATE, &dev).await;
    assert_eq!(auto_gate["approver_kind"], json!("auto"), "{auto_gate}");
    assert_eq!(
        auto_gate["conditions_satisfied"],
        json!(true),
        "{auto_gate}"
    );
    assert_eq!(auto_gate["auto_merge"], json!(true), "{auto_gate}");
    assert_eq!(auto_gate["status"], json!("approved"), "{auto_gate}");
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the decision read");
    let kind: String =
        sqlx::query_scalar("SELECT decided_by_kind FROM approval_decision WHERE approval_id = $1")
            .bind(Uuid::parse_str(auto_gate["approval_id"].as_str().unwrap()).expect("a uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("read the auto decision");
    tx.commit().await.expect("commit");
    assert_eq!(
        kind, "rule",
        "a project-scoped gate is still rule-approved by the earned policy"
    );
}
