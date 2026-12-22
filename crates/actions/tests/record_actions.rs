//! #3143 — the two §10.4 programme-record actions: `approvals.escalate` and `pm.baseline`.
//!
//! * `approvals.escalate` opens a linked escalation approval (a new pending row naming the source
//!   approval and the reason), leaves the source approval pending and records no decision, and
//!   refuses an unknown or terminal approval with a typed error.
//! * `pm.baseline` is the §10.4 name for the PM's charter-gated baseline path: it requires the
//!   active PM job binding, shares `plan_project` with `pm.plan`/`projects.baseline` (WBS nodes,
//!   baseline row and baseline approval), and refuses an unauthorised caller and a baseline
//!   replacement without an approved change request.

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-record-actions".to_owned()),
        trace_id: Some("trace-record-actions".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    (pg, seeded)
}

/// One active project row, raw SQL: these tests are about the two actions, not project creation.
async fn seed_project(pg: &support::Pg, tenant_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status)
         VALUES ($1, $2, 'Record actions project', 'active') RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("REC-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project")
}

/// The PM job rows `assert_pm` reads: an active `pm` job, its published release and an active
/// `procedure` binding pinning that release (the same shape `spine_gates.rs` seeds).
async fn seed_pm_binding(pg: &support::Pg, tenant_id: Uuid) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the industry");
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title)
         VALUES ($1, 'pm_delivery', 'PM delivery') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the process");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, 'pm', $2, 'delivery', 'Project manager', 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the PM job");
    let release_hash = "a".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(&release_hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the PM release");
    sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              process_id, executor_kind, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'procedure', 'active')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(release)
    .bind(&release_hash)
    .bind(process)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the PM binding")
}

async fn seed_pending_approval(
    pg: &support::Pg,
    tenant: TenantId,
    requested_by: Uuid,
    project_id: Option<Uuid>,
) -> Uuid {
    let mut tx = store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the approval seed");
    let approval = store::approval::insert_approval_tx(
        &mut tx,
        tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id,
            eval_id: None,
            gate: "review".to_owned(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: Some(requested_by),
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({"description": "source question"}),
        },
    )
    .await
    .expect("insert the pending approval");
    tx.commit().await.expect("commit the pending approval");
    approval.id
}

/// @verify=RECP2.1 — `approvals.escalate` opens a linked escalation approval naming the source
/// approval and reason, leaves the source pending, records no decision, and refuses an unknown
/// or terminal approval with a typed error.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_escalation_opens_a_linked_approval_and_leaves_the_source_pending() {
    let (pg, seeded) = fixture().await;
    let project = seed_project(&pg, seeded.tenant_id).await;
    let source = seed_pending_approval(&pg, seeded.tenant, seeded.user_id, Some(project)).await;

    let escalated = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "approvals.escalate",
            json!({"approval_id": source, "reason": "no answer in 24 hours"}),
        ),
    )
    .await
    .expect("a pending approval escalates");
    assert_eq!(escalated.status, 200, "{}", escalated.body);
    let output = &escalated.body["output"];
    let escalation = Uuid::parse_str(output["id"].as_str().expect("the escalation id"))
        .expect("the escalation id is a uuid");
    assert_ne!(escalation, source, "an escalation is a new approval row");
    assert_eq!(output["status"], json!("pending"), "{output}");
    assert_eq!(output["kind"], json!("escalation"), "{output}");
    assert_eq!(
        output["project_id"],
        json!(project.to_string()),
        "the escalation mirrors the source's parent {output}"
    );
    assert_eq!(
        output["gate"],
        json!(format!("escalation:{source}")),
        "{output}"
    );
    assert_eq!(
        output["description"],
        json!(format!(
            "Escalation of approval {source}: no answer in 24 hours"
        )),
        "{output}"
    );

    // The source is untouched and still pending; the new row names both the source and reason.
    let source_status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(source)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the source approval");
    assert_eq!(
        source_status, "pending",
        "escalating must not silently decide the source"
    );
    let meta: Value = sqlx::query_scalar("SELECT meta FROM approval WHERE id = $1")
        .bind(escalation)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the escalation metadata");
    assert_eq!(meta["source_approval_id"], json!(source.to_string()));
    assert_eq!(meta["source_gate"], json!("review"));
    assert_eq!(meta["reason"], json!("no answer in 24 hours"));
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count decisions");
    assert_eq!(
        decisions, 0,
        "an escalation records no decision on either gate"
    );

    // An unknown approval is refused with its typed 404.
    let unknown = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "approvals.escalate",
            json!({"approval_id": Uuid::now_v7(), "reason": "no such gate"}),
        ),
    )
    .await
    .expect_err("an unknown approval must be refused");
    assert_eq!((unknown.status, unknown.code), (404, "approval_not_found"));

    // A blank reason is refused at the field boundary.
    let blank = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "approvals.escalate",
            json!({"approval_id": source, "reason": "   "}),
        ),
    )
    .await
    .expect_err("a blank escalation reason must be refused");
    assert_eq!(blank.status, 422, "{}", blank.detail);
    assert_eq!(
        blank.errors.first().map(|error| error.field.as_str()),
        Some("reason"),
        "{:?}",
        blank.errors
    );

    // A terminal approval is refused with its typed 409; the refusal writes no escalation row.
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(source)
        .execute(&pg.super_pool)
        .await
        .expect("make the source terminal");
    let terminal = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "approvals.escalate",
            json!({"approval_id": source, "reason": "too late"}),
        ),
    )
    .await
    .expect_err("a terminal approval must be refused");
    assert_eq!(
        (terminal.status, terminal.code),
        (409, "approval_not_pending")
    );
    let approvals: i64 = sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count approvals");
    assert_eq!(
        approvals, 2,
        "the refused escalations wrote no approval row"
    );
}

/// @verify=RECP2.2 — `pm.baseline` is the §10.4 PM route over the shared charter-gated baseline
/// path: it refuses a non-PM binding and an unchartered project, writes WBS nodes, the baseline
/// row and the baseline gate, and refuses a replacement without an approved change request.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pm_baseline_shares_the_charter_gated_path_and_refuses_without_change() {
    let (pg, seeded) = fixture().await;
    let binding = seed_pm_binding(&pg, seeded.tenant_id).await;
    let project = seed_project(&pg, seeded.tenant_id).await;

    // Unauthorised caller: an unknown binding is not an active PM job.
    let unauthorised = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "pm.baseline",
            json!({
                "job_binding_id": Uuid::now_v7(),
                "project_id": project,
                "wbs": [{"kind": "phase", "title": "Delivery"}],
            }),
        ),
    )
    .await
    .expect_err("a non-PM binding must be refused");
    assert_eq!(
        (unauthorised.status, unauthorised.code),
        (403, "not_pm_job")
    );

    // No approved charter: the shared charter-gated path refuses before writing any row.
    let unchartered = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "pm.baseline",
            json!({
                "job_binding_id": binding,
                "project_id": project,
                "wbs": [{"kind": "phase", "title": "Delivery"}],
            }),
        ),
    )
    .await
    .expect_err("a project without an approved charter gate cannot be baselined");
    assert_eq!(
        (unchartered.status, unchartered.code),
        (409, "charter_not_approved")
    );
    let baselines: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_baseline WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count baselines");
    let nodes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count WBS nodes");
    assert_eq!(
        (baselines, nodes),
        (0, 0),
        "a refused baseline writes nothing"
    );

    // An approved charter gate: the PM baseline writes the WBS, the baseline and its gate.
    sqlx::query(
        "INSERT INTO approval
            (tenant_id, project_id, gate, kind, status, required_decisions, requested_by)
         VALUES ($1, $2, 'charter', 'charter', 'approved', 1, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("an approved charter gate");

    let created = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "pm.baseline",
            json!({
                "job_binding_id": binding,
                "project_id": project,
                "wbs": [
                    {"kind": "phase", "title": "Delivery"},
                    {"kind": "deliverable", "title": "First scope", "parent_index": 0},
                ],
                "baseline_kind": "scope",
            }),
        ),
    )
    .await
    .expect("an approved charter gate admits pm.baseline");
    assert_eq!(created.status, 201, "{}", created.body);
    let output = &created.body["output"];
    assert_eq!(
        output["wbs_ids"].as_array().map(Vec::len),
        Some(2),
        "{output}"
    );
    let baseline_id = Uuid::parse_str(output["baseline_id"].as_str().expect("baseline id"))
        .expect("baseline id is a uuid");
    let approval_id = Uuid::parse_str(output["approval_id"].as_str().expect("approval id"))
        .expect("approval id is a uuid");
    let baseline_kind: String =
        sqlx::query_scalar("SELECT kind FROM project_baseline WHERE id = $1")
            .bind(baseline_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the baseline");
    assert_eq!(baseline_kind, "scope");
    let gate: (String, String) = sqlx::query_as("SELECT gate, status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the baseline gate");
    assert_eq!(
        gate,
        ("baseline".to_owned(), "pending".to_owned()),
        "pm.baseline opens the baseline approval gate"
    );

    // Approve the baseline row, then a replacement without an approved change request is refused.
    sqlx::query("UPDATE project_baseline SET approved_by = $2 WHERE id = $1")
        .bind(baseline_id)
        .bind(seeded.user_id)
        .execute(&pg.super_pool)
        .await
        .expect("approve the baseline row");
    let replaced = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "pm.baseline",
            json!({
                "job_binding_id": binding,
                "project_id": project,
                "wbs": [{"kind": "phase", "title": "Second delivery"}],
                "baseline_kind": "scope",
            }),
        ),
    )
    .await
    .expect_err("a baseline replacement needs an approved change request");
    assert_eq!(
        (replaced.status, replaced.code),
        (409, "change_request_required")
    );
    let baselines: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_baseline WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count baselines");
    let nodes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count WBS nodes");
    assert_eq!(
        (baselines, nodes),
        (1, 2),
        "the refused replacement wrote no WBS node and no baseline"
    );
}
