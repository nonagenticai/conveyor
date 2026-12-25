//! #2983 — `@verify=GOV.2`: the governance dashboard reports bodies, board decisions, pending
//! approvals, policies by review date, RACI gaps, waivers/exceptions and the commitments
//! calendar, with `source`, `generated_on` and honest `unmeasured` counts.
//!
//! `cargo test -p conveyor-actions --test governance_dashboard`.

use crate::support;

use chrono::{Duration, Utc};
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn day_in(days: i64) -> String {
    (Utc::now().date_naive() + Duration::days(days)).to_string()
}

async fn seed_programme(pg: &support::Pg, seeded: &support::Seeded) -> uuid::Uuid {
    sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
        .bind(seeded.tenant_id)
        .bind(format!(
            "Governance dashboard programme {}",
            uuid::Uuid::now_v7().simple()
        ))
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the programme")
}

async fn seed_project(
    pg: &support::Pg,
    seeded: &support::Seeded,
    programme: Option<uuid::Uuid>,
) -> uuid::Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Governance dashboard project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("GD-{}", uuid::Uuid::now_v7().simple()))
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project")
}

async fn seed_waivers(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: uuid::Uuid,
) -> Vec<uuid::Uuid> {
    let contract: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status, approved_by,
              requested_by, approved_at)
         VALUES ($1, $2, 'statement_of_architecture_work', 'a', 'SAW', 'live', $3, $3, now())
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the contract");
    let review: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_compliance_review
             (tenant_id, project_id, contract_id, level, findings, evidence, reviewed_by)
         VALUES ($1, $2, $3, 'compliant', '[]'::jsonb, '[]'::jsonb, $4)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(contract)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the review");
    let now = Utc::now();
    let mut ids = Vec::new();
    for (days, reason) in [
        (90i64, "active waiver"),
        (10, "expiring waiver"),
        (-1, "expired waiver"),
    ] {
        let id: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO architecture_waiver
                 (tenant_id, review_id, owner_user_id, reason, reassessment_at)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(review)
        .bind(seeded.user_id)
        .bind(reason)
        .bind(now + Duration::days(days))
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the waiver");
        ids.push(id);
    }
    ids
}

/// `@verify=GOV.2` — counts and lists are returned with source, generated_on and unmeasured.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn governance_dashboard_reports_boards_approvals_policies_raci_gaps_and_expiry() {
    let (pg, running, seeded) = fixture().await;
    let programme = seed_programme(&pg, &seeded).await;
    let project = seed_project(&pg, &seeded, Some(programme)).await;
    let other_project = seed_project(&pg, &seeded, Some(programme)).await;

    // Bodies: one complete, one missing charter/commissioning authority/decision limits.
    let (status, body) = running
        .invoke(
            "architecture.board_open",
            TOKEN,
            json!({
                "kind": "architecture_board",
                "key": "arch-board",
                "name": "Architecture Board",
                "charter": "Owns the architecture decisions",
                "commissioning_authority": "Executive",
                "decision_limits": {"spend": "10k"},
                "members": [{"role": "chief architect"}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let complete_body = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "architecture.board_open",
            TOKEN,
            json!({
                "kind": "other",
                "key": "incomplete-forum",
                "name": "Incomplete forum",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let incomplete_body = text(output(&body), "id");

    // Board decisions: one approved on this project with a recorded decision, one pending on
    // another project (excluded from the project view).
    let board_approval: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval
             (tenant_id, project_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, $2, 'architecture_board', 'gate', 'approved', 1, $3,
                 '{\"subject_kind\": \"contract\"}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board approval");
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, note)
         VALUES ($1, $2, $3, 'approve', 'board approved the contract')",
    )
    .bind(seeded.tenant_id)
    .bind(board_approval)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the board decision");
    let pending_board: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval
             (tenant_id, project_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, $2, 'design_board', 'gate', 'pending', 1, $3, '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(other_project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the pending board approval");
    let pending_gate: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval
             (tenant_id, project_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, $2, 'documents.delete', 'gate', 'pending', 1, $3, '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the pending gate");

    // Policy rows: overdue, due soon, current and undated, with and without an owner.
    sqlx::query(
        "INSERT INTO approval_policy (tenant_id, action, approval, self_approval, meta)
         VALUES ($1, 'documents.delete', 'required', 'forbidden',
                 '{\"review_at\": \"2020-01-01\", \"owner\": \"alice\"}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed an overdue policy");
    sqlx::query(
        "INSERT INTO approval_policy (tenant_id, action, approval, self_approval, meta)
         VALUES ($1, 'documents.update', 'required', 'forbidden', $2::jsonb)",
    )
    .bind(seeded.tenant_id)
    .bind(json!({"review_at": day_in(10), "owner": "alice"}).to_string())
    .execute(&pg.super_pool)
    .await
    .expect("seed a due-soon policy");
    sqlx::query(
        "INSERT INTO decision_policy (tenant_id, kind, gate, meta)
         VALUES ($1, 'gate.precheck', 'design', '{\"review_at\": \"2099-01-01\"}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed a decision policy");
    sqlx::query(
        "INSERT INTO meeting_type (tenant_id, key, name)
         VALUES ($1, 'steering', 'Steering forum')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed a meeting type");

    // RACI: one subject lacks an accountable, one carries it.
    let position: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO position (tenant_id, chain, scope_kind, title, holder_user_id, status)
         VALUES ($1, 'line', 'tenant', 'Accountable seat', $2, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the position");
    sqlx::query(
        "INSERT INTO raci_assignment (tenant_id, subject_kind, subject_id, letter, position_id)
         VALUES ($1, 'project', $2, 'R', $3)",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(position)
    .execute(&pg.super_pool)
    .await
    .expect("assign R without A");
    sqlx::query(
        "INSERT INTO raci_assignment (tenant_id, subject_kind, subject_id, letter, position_id)
         VALUES ($1, 'project', $2, 'A', $3)",
    )
    .bind(seeded.tenant_id)
    .bind(other_project)
    .bind(position)
    .execute(&pg.super_pool)
    .await
    .expect("assign A");

    // Waivers: active, expiring and expired on the project.
    let waiver_ids = seed_waivers(&pg, &seeded, project).await;

    // An approved, expiring compliance exception.
    let exception_approval: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval
             (tenant_id, project_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, $2, 'compliance_exception', 'gate', 'approved', 1, $3, '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the exception approval");
    let exception_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_exception
             (tenant_id, project_id, accepting_owner_user_id, requested_by, reason,
              compensating_control, risk_level, expires_on, status, approval_id)
         VALUES ($1, $2, $3, $3, 'vendor patch pending', 'weekly manual review', 'medium',
                 CURRENT_DATE + 10, 'active', $4)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .bind(exception_approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the exception");
    // A project-only exception (no control or obligation) on the other project stays in that
    // project's scope alone and never leaks into this project's dashboard.
    let other_exception_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_exception
             (tenant_id, project_id, accepting_owner_user_id, requested_by, reason,
              compensating_control, risk_level, expires_on, status)
         VALUES ($1, $2, $3, $3, 'other project deviation', 'weekly review', 'low',
                 CURRENT_DATE + 15, 'open')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(other_project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the other project exception");

    // A scoped obligation (overdue review) on the project.
    let (status, body) = running
        .invoke(
            "compliance.obligations_create",
            TOKEN,
            json!({
                "framework": "ISO 27001",
                "clause": "A.5.1",
                "source_ref": "iso27001:2022:A.5.1",
                "title": "Information security policies",
                "owner_user_id": seeded.user_id,
                "project_id": project,
                "review_at": day_in(-3),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let obligation_id = text(output(&body), "id");

    // A risk review (overdue) on the project.
    let risk_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, code, title, status, review_at)
         VALUES ($1, $2, 'risk', 'R-01', 'Vendor delay', 'open', CURRENT_DATE - 2)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the risk");

    // An assessment, finding and CAPA action in the project's scope.
    let assessment: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_assessment
             (tenant_id, project_id, period_start, period_end, criteria, assessor_user_id)
         VALUES ($1, $2, CURRENT_DATE - 30, CURRENT_DATE + 30, 'internal', $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the assessment");
    let finding_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_finding
             (tenant_id, assessment_id, title, severity, owner_user_id, due_on, root_cause)
         VALUES ($1, $2, 'Overdue finding', 'high', $3, CURRENT_DATE - 2, 'root cause')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(assessment)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the finding");
    let capa_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_capa_action
             (tenant_id, finding_id, description, owner_user_id, due_on)
         VALUES ($1, $2, 'Fix the control', $3, CURRENT_DATE - 1)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(finding_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the CAPA action");

    // A tranche review date in the programme.
    let tranche_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state, review_at)
         VALUES ($1, $2, 1, 'in_review', now() + interval '5 days') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tranche");

    // The project-scoped dashboard.
    let (status, body) = running
        .invoke(
            "governance.dashboard",
            TOKEN,
            json!({"project_id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let dashboard = output(&body);
    assert_eq!(dashboard["source"], "governance.dashboard", "{body}");
    assert!(
        dashboard["generated_on"].as_str().is_some(),
        "the dashboard carries its generation date: {body}"
    );
    assert_eq!(dashboard["scope"]["kind"], "project", "{body}");
    assert_eq!(
        dashboard["scope"]["project_id"],
        json!(project.to_string()),
        "{body}"
    );

    // Bodies: tenant-scoped only (no scope column), so the project view omits them and records
    // the source unmeasured rather than mixing in the tenant-wide set.
    let bodies = &dashboard["bodies"];
    assert_eq!(bodies["total"], 0, "{body}");
    assert!(
        dashboard["unmeasured"]["metrics"]["bodies"]
            .as_str()
            .is_some(),
        "a scoped view reports the unscoped body source as unmeasured: {body}"
    );

    // Board decisions: the project-scoped approved decision and its decision rows; the other
    // project's pending decision is excluded.
    let decisions = dashboard["board_decisions"]
        .as_array()
        .expect("board decisions");
    let approved = decisions
        .iter()
        .find(|row| row["id"] == board_approval.to_string())
        .unwrap_or_else(|| panic!("the approved board decision is listed: {body}"));
    assert_eq!(approved["gate"], "architecture_board", "{body}");
    assert_eq!(approved["status"], "approved", "{body}");
    assert_eq!(approved["decisions"][0]["decision"], "approve", "{body}");
    assert_eq!(
        approved["decisions"][0]["approver_id"],
        json!(seeded.user_id.to_string()),
        "{body}"
    );
    assert_eq!(
        approved["decisions"][0]["note"], "board approved the contract",
        "{body}"
    );
    assert!(
        !decisions
            .iter()
            .any(|row| row["id"] == pending_board.to_string()),
        "another project's board decision leaked into the project view: {body}"
    );

    // Approvals by gate and the pending list.
    let by_gate = dashboard["approvals_by_gate"]
        .as_array()
        .expect("approvals by gate");
    let arch_gate = by_gate
        .iter()
        .find(|row| row["gate"] == "architecture_board")
        .unwrap_or_else(|| panic!("architecture_board gate: {body}"));
    assert_eq!(arch_gate["approved"], 1, "{body}");
    assert_eq!(arch_gate["decided"], 1, "{body}");
    let pending_gate_row = by_gate
        .iter()
        .find(|row| row["gate"] == "documents.delete")
        .unwrap_or_else(|| panic!("documents.delete gate: {body}"));
    assert_eq!(pending_gate_row["pending"], 1, "{body}");
    assert!(
        !by_gate.iter().any(|row| row["gate"] == "design_board"),
        "another project's gate leaked into the project view: {body}"
    );
    let pending = dashboard["pending_approvals"]
        .as_array()
        .expect("pending approvals");
    assert!(
        pending
            .iter()
            .any(|row| row["id"] == pending_gate.to_string() && row["gate"] == "documents.delete"),
        "{body}"
    );
    assert!(
        !pending
            .iter()
            .any(|row| row["id"] == pending_board.to_string()),
        "another project's pending approval leaked into the project view: {body}"
    );

    // Policies: no scope column, so omitted from the project view and reported unmeasured.
    let policies = &dashboard["policies"];
    assert_eq!(policies["total"], 0, "{body}");
    assert_eq!(policies["overdue"], 0, "{body}");
    assert!(
        dashboard["unmeasured"]["metrics"]["policy_review"]
            .as_str()
            .is_some(),
        "a scoped view reports the unscoped policy source as unmeasured: {body}"
    );

    // RACI coverage: only this project's assignments (the other project's accountable is
    // excluded), so the project itself is the one gap.
    let raci = &dashboard["raci"];
    assert_eq!(raci["subjects"], 1, "{body}");
    assert_eq!(raci["accountable"], 0, "{body}");
    assert_eq!(raci["coverage"], 0.0, "{body}");
    assert_eq!(raci["assignments"], 1, "{body}");
    let gaps = raci["gaps"].as_array().expect("raci gaps");
    assert_eq!(gaps.len(), 1, "{body}");
    assert_eq!(gaps[0]["subject_kind"], "project", "{body}");
    assert_eq!(gaps[0]["subject_id"], json!(project.to_string()), "{body}");
    assert_eq!(gaps[0]["letters"], json!(["R"]), "{body}");

    // Waivers by computed status.
    let waivers = &dashboard["waivers"];
    assert_eq!(waivers["total"], 3, "{body}");
    assert_eq!(waivers["active"], 1, "{body}");
    assert_eq!(waivers["expiring"], 1, "{body}");
    assert_eq!(waivers["expired"], 1, "{body}");
    assert_eq!(waivers["closed"], 0, "{body}");

    // Exceptions by computed status.
    let exceptions = &dashboard["exceptions"];
    assert_eq!(exceptions["total"], 1, "{body}");
    assert_eq!(exceptions["expiring"], 1, "{body}");
    assert_eq!(
        exceptions["items"][0]["id"],
        json!(exception_id.to_string()),
        "{body}"
    );
    assert!(
        !exceptions["items"]
            .as_array()
            .expect("exceptions")
            .iter()
            .any(|row| row["id"] == other_exception_id.to_string()),
        "another project's exception leaked into the project view: {body}"
    );

    // The other project's view carries only its own project-only exception.
    let (status, other_body) = running
        .invoke(
            "governance.dashboard",
            TOKEN,
            json!({"project_id": other_project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{other_body}");
    let other_exceptions = &output(&other_body)["exceptions"];
    assert_eq!(other_exceptions["total"], 1, "{other_body}");
    assert_eq!(
        other_exceptions["items"][0]["id"],
        json!(other_exception_id.to_string()),
        "{other_body}"
    );

    // The programme scope rolls both projects' exceptions up.
    let (status, programme_body) = running
        .invoke(
            "governance.dashboard",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{programme_body}");
    let programme_exceptions = &output(&programme_body)["exceptions"];
    assert_eq!(programme_exceptions["total"], 2, "{programme_body}");
    for id in [exception_id, other_exception_id] {
        assert!(
            programme_exceptions["items"]
                .as_array()
                .expect("programme exceptions")
                .iter()
                .any(|row| row["id"] == id.to_string()),
            "the programme scope carries {id}: {programme_body}"
        );
    }

    // Commitments calendar: every source present with its status.
    let commitments = &dashboard["commitments"];
    let items = commitments["items"].as_array().expect("commitments");
    let has_kind = |kind: &str, subject_id: &str, status: &str| {
        items.iter().any(|row| {
            row["kind"] == kind && row["subject_id"] == subject_id && row["status"] == status
        })
    };
    assert!(
        has_kind("risk_review", &risk_id.to_string(), "overdue"),
        "{body}"
    );
    assert!(
        has_kind("obligation_review", &obligation_id, "overdue"),
        "{body}"
    );
    assert!(
        has_kind("exception_expiry", &exception_id.to_string(), "due_soon"),
        "{body}"
    );
    assert!(
        has_kind("finding_due", &finding_id.to_string(), "overdue"),
        "{body}"
    );
    assert!(
        has_kind("capa_due", &capa_id.to_string(), "overdue"),
        "{body}"
    );
    assert!(
        has_kind("tranche_review", &tranche_id.to_string(), "due_soon"),
        "{body}"
    );
    for waiver_id in &waiver_ids {
        assert!(
            items.iter().any(|row| {
                row["kind"] == "waiver_reassessment" && row["subject_id"] == waiver_id.to_string()
            }),
            "the waiver {waiver_id} is on the calendar: {body}"
        );
    }
    assert_eq!(commitments["total"], items.len() as i64, "{body}");
    assert!(commitments["overdue"].as_i64().unwrap_or(0) >= 3, "{body}");

    // Tenant-wide scope answers the tenant-wide sets with kind `tenant`.
    let (status, tenant_body) = running
        .invoke("governance.dashboard", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{tenant_body}");
    let tenant_view = output(&tenant_body);
    assert_eq!(tenant_view["scope"]["kind"], "tenant", "{tenant_body}");
    assert_eq!(
        tenant_view["exceptions"]["total"], 2,
        "the tenant scope sees both project exceptions: {tenant_body}"
    );

    // Bodies: both published, the incomplete one named.
    let bodies = &tenant_view["bodies"];
    assert_eq!(bodies["total"], 2, "{tenant_body}");
    assert_eq!(bodies["by_status"]["draft"], 2, "{tenant_body}");
    let incomplete = bodies["incomplete"].as_array().expect("incomplete bodies");
    assert!(
        incomplete.iter().any(|id| id == incomplete_body.as_str()),
        "{tenant_body}"
    );
    assert!(
        !incomplete.iter().any(|id| id == complete_body.as_str()),
        "{tenant_body}"
    );

    // Board decisions include the pending one on the other project.
    let decisions = tenant_view["board_decisions"]
        .as_array()
        .expect("tenant board decisions");
    assert!(
        decisions
            .iter()
            .any(|row| row["id"] == pending_board.to_string() && row["status"] == "pending"),
        "{tenant_body}"
    );

    // Policies by review state.
    let policies = &tenant_view["policies"];
    assert_eq!(policies["overdue"], 1, "{tenant_body}");
    assert_eq!(policies["due_soon"], 1, "{tenant_body}");
    assert_eq!(policies["current"], 1, "{tenant_body}");
    assert_eq!(policies["undated"], 1, "{tenant_body}");
    assert!(
        policies["missing_owner"].as_i64().unwrap_or(0) >= 2,
        "{tenant_body}"
    );
    let policy_items = policies["items"].as_array().expect("policy items");
    let overdue = policy_items
        .iter()
        .find(|row| row["id"] == "approval_policy:documents.delete")
        .unwrap_or_else(|| panic!("the overdue policy is listed: {tenant_body}"));
    assert_eq!(overdue["review_at"], "2020-01-01", "{tenant_body}");
    assert_eq!(overdue["review_due"], true, "{tenant_body}");

    // RACI coverage over both projects: one gap (R only) and one accountable subject.
    let raci = &tenant_view["raci"];
    assert_eq!(raci["subjects"], 2, "{tenant_body}");
    assert_eq!(raci["accountable"], 1, "{tenant_body}");
    assert_eq!(raci["coverage"], 0.5, "{tenant_body}");
    assert_eq!(raci["assignments"], 2, "{tenant_body}");
    let gaps = raci["gaps"].as_array().expect("raci gaps");
    assert_eq!(gaps.len(), 1, "{tenant_body}");
    assert_eq!(gaps[0]["subject_kind"], "project", "{tenant_body}");
    assert_eq!(
        gaps[0]["subject_id"],
        json!(project.to_string()),
        "{tenant_body}"
    );
    assert_eq!(gaps[0]["letters"], json!(["R"]), "{tenant_body}");

    // Honest unmeasured: the policy rows with no review date / no owner and the incomplete body.
    let unmeasured = &tenant_view["unmeasured"];
    assert_eq!(unmeasured["counts"]["policies_undated"], 1, "{tenant_body}");
    assert!(
        unmeasured["counts"]["policies_without_owner"]
            .as_i64()
            .unwrap_or(0)
            >= 1,
        "{tenant_body}"
    );
    assert_eq!(
        unmeasured["counts"]["bodies_incomplete"], 1,
        "{tenant_body}"
    );
}

/// `@verify=GOV.2` — an empty tenant reports `unmeasured` for the empty denominators rather
/// than a fabricated zero.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn empty_governance_sources_are_unmeasured_not_zero() {
    let (_pg, running, _seeded) = fixture().await;
    let (status, body) = running
        .invoke("governance.dashboard", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let dashboard = output(&body);
    let unmeasured = &dashboard["unmeasured"];
    assert!(
        unmeasured["metrics"]["raci_coverage"].as_str().is_some(),
        "an empty RACI denominator is unmeasured: {body}"
    );
    assert_eq!(dashboard["raci"]["coverage"], Value::Null, "{body}");
    assert!(
        unmeasured["metrics"]["policy_review"].as_str().is_some(),
        "no policy rows is an unmeasured source: {body}"
    );
    assert_eq!(dashboard["policies"]["total"], 0, "{body}");
    assert_eq!(dashboard["policies"]["overdue"], 0, "{body}");
}
