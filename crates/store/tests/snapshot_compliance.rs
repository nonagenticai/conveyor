//! #2983 — the public snapshot carries the `compliance` section (obligations, controls, their
//! mapping, assessments, control tests, findings, CAPA actions, exceptions) and the board
//! decisions in `architecture.json`, under the same programme boundary as every other section.
//!
//! `cargo test -p conveyor-store --test snapshot_compliance`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store as store;
use sqlx::PgPool;
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    tenant_id: Uuid,
    reviewer: Uuid,
    bound_obligation: Uuid,
    unbound_obligation: Uuid,
    control: Uuid,
    bound_assessment: Uuid,
    unbound_assessment: Uuid,
    bound_finding: Uuid,
    bound_capa: Uuid,
    bound_exception: Uuid,
    unbound_exception: Uuid,
    board_approval: Uuid,
}

async fn project(pool: &PgPool, tenant: Uuid, programme: Option<Uuid>, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(tenant)
    .bind(key)
    .bind(format!("Project {key}"))
    .bind(programme)
    .fetch_one(pool)
    .await
    .expect("insert the project")
}

async fn fixture(db: &support::TestDb) -> Fixture {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'Snapshot') RETURNING id")
            .bind(format!("snapshot-compliance-{}", Uuid::now_v7().simple()))
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant id");
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, 'P') RETURNING id")
            .bind(tenant_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the programme");
    let reviewer: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, 'reviewer@dev.invalid', 'Reviewer') RETURNING id",
    )
    .bind(format!("reviewer-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the reviewer");
    // The snapshot names a reviewer only when they are a member (#4599).
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(tenant_id)
        .bind(reviewer)
        .execute(&db.super_pool)
        .await
        .expect("make the reviewer a member");
    let bound_project = project(&db.super_pool, tenant_id, Some(programme), "BOUND").await;
    let unbound_project = project(&db.super_pool, tenant_id, None, "PRIVATE").await;

    let bound_obligation: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_obligation
             (tenant_id, framework, clause, source_ref, title, statement, owner_user_id,
              programme_id, project_id, review_at)
         VALUES ($1, 'ISO 27001', 'A.5.1', 'iso27001:2022:A.5.1', 'Policies',
                 'Policies are reviewed.', $2, $3, $4, '2027-06-30')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(reviewer)
    .bind(programme)
    .bind(bound_project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the bound obligation");
    let unbound_obligation: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_obligation
             (tenant_id, framework, clause, source_ref, title, statement, owner_user_id,
              project_id, review_at)
         VALUES ($1, 'ISO 27001', 'A.5.2', 'iso27001:2022:A.5.2', 'Private obligation',
                 'Not part of the programme.', $2, $3, '2027-06-30')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(reviewer)
    .bind(unbound_project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the unbound obligation");

    let control: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_control
             (tenant_id, title, description, owner_user_id, test_frequency, evidence)
         VALUES ($1, 'Access review', 'Quarterly review', $2, 'quarterly',
                 '[{\"ref\": \"evidence/access-review\"}]'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the control");
    for obligation in [bound_obligation, unbound_obligation] {
        sqlx::query(
            "INSERT INTO compliance_control_obligation (tenant_id, control_id, obligation_id)
             VALUES ($1, $2, $3)",
        )
        .bind(tenant_id)
        .bind(control)
        .bind(obligation)
        .execute(&db.super_pool)
        .await
        .expect("insert the control obligation link");
    }

    let bound_assessment: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_assessment
             (tenant_id, programme_id, project_id, period_start, period_end, criteria,
              assessor_user_id)
         VALUES ($1, $2, $3, '2026-01-01', '2026-12-31', 'ISO 27001 internal', $4)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(bound_project)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the bound assessment");
    let unbound_assessment: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_assessment
             (tenant_id, project_id, period_start, period_end, criteria, assessor_user_id)
         VALUES ($1, $2, '2026-01-01', '2026-12-31', 'Private assessment', $3)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(unbound_project)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the unbound assessment");
    sqlx::query(
        "INSERT INTO compliance_control_test
             (tenant_id, assessment_id, control_id, result, tested_by)
         VALUES ($1, $2, $3, 'pass', $4)",
    )
    .bind(tenant_id)
    .bind(bound_assessment)
    .bind(control)
    .bind(reviewer)
    .execute(&db.super_pool)
    .await
    .expect("insert the bound control test");
    sqlx::query(
        "INSERT INTO compliance_control_test
             (tenant_id, assessment_id, control_id, result, evidence_ref, tested_by)
         VALUES ($1, $2, $3, 'fail', 'evidence/private', $4)",
    )
    .bind(tenant_id)
    .bind(unbound_assessment)
    .bind(control)
    .bind(reviewer)
    .execute(&db.super_pool)
    .await
    .expect("insert the unbound control test");

    let bound_finding: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_finding
             (tenant_id, assessment_id, control_id, title, severity, owner_user_id, due_on,
              root_cause)
         VALUES ($1, $2, $3, 'Bound finding', 'high', $4, '2027-01-15', 'root cause')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(bound_assessment)
    .bind(control)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the bound finding");
    sqlx::query(
        "INSERT INTO compliance_finding
             (tenant_id, assessment_id, control_id, title, severity, owner_user_id, due_on,
              root_cause)
         VALUES ($1, $2, $3, 'Unbound finding', 'low', $4, '2027-01-15', 'root cause')",
    )
    .bind(tenant_id)
    .bind(unbound_assessment)
    .bind(control)
    .bind(reviewer)
    .execute(&db.super_pool)
    .await
    .expect("insert the unbound finding");
    let bound_capa: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_capa_action
             (tenant_id, finding_id, description, owner_user_id, due_on)
         VALUES ($1, $2, 'Remediate the finding', $3, '2027-01-31') RETURNING id",
    )
    .bind(tenant_id)
    .bind(bound_finding)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the bound CAPA action");
    let unbound_finding: Uuid = sqlx::query_scalar(
        "SELECT id FROM compliance_finding
          WHERE tenant_id = $1 AND assessment_id = $2",
    )
    .bind(tenant_id)
    .bind(unbound_assessment)
    .fetch_one(&db.super_pool)
    .await
    .expect("the unbound finding id");
    sqlx::query(
        "INSERT INTO compliance_capa_action
             (tenant_id, finding_id, description, owner_user_id, due_on)
         VALUES ($1, $2, 'Private remediation', $3, '2027-01-31')",
    )
    .bind(tenant_id)
    .bind(unbound_finding)
    .bind(reviewer)
    .execute(&db.super_pool)
    .await
    .expect("insert the unbound CAPA action");

    let bound_exception: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_exception
             (tenant_id, control_id, obligation_id, accepting_owner_user_id, requested_by,
              reason, compensating_control, risk_level, expires_on, status)
         VALUES ($1, $2, $3, $4, $4, 'vendor patch pending', 'weekly manual review', 'medium',
                 '2027-06-30', 'active')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(control)
    .bind(bound_obligation)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the bound exception");
    let unbound_exception: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_exception
             (tenant_id, control_id, obligation_id, accepting_owner_user_id, requested_by,
              reason, compensating_control, risk_level, expires_on, status)
         VALUES ($1, $2, $3, $4, $4, 'private deviation', 'private control', 'low',
                 '2027-06-30', 'active')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(control)
    .bind(unbound_obligation)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the unbound exception");

    // One board decision, recorded as an `approval` row and its `approval_decision`, plus a
    // non-board approval that must not appear in `board_decisions`.
    let board_approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, 'architecture_board', 'gate', 'approved', 1, $2,
                 '{\"subject_kind\": \"contract\"}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the board approval");
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, note)
         VALUES ($1, $2, $3, 'approve', 'board approved')",
    )
    .bind(tenant_id)
    .bind(board_approval)
    .bind(reviewer)
    .execute(&db.super_pool)
    .await
    .expect("insert the board decision");
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, 'documents.delete', 'gate', 'pending', 1, $2, '{}'::jsonb)",
    )
    .bind(tenant_id)
    .bind(reviewer)
    .execute(&db.super_pool)
    .await
    .expect("insert a non-board approval");

    Fixture {
        tenant,
        tenant_id,
        reviewer,
        bound_obligation,
        unbound_obligation,
        control,
        bound_assessment,
        unbound_assessment,
        bound_finding,
        bound_capa,
        bound_exception,
        unbound_exception,
        board_approval,
    }
}

async fn snapshot(db: &support::TestDb, tenant: TenantId) -> store::snapshot::SnapshotData {
    let mut tx = store::begin_scoped(&db.owner, tenant).await.expect("scope");
    let data = store::snapshot::snapshot_tx(&mut tx, tenant)
        .await
        .expect("snapshot");
    tx.rollback().await.expect("rollback");
    data
}

#[tokio::test]
async fn the_snapshot_carries_the_compliance_section_and_board_decisions() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let data = snapshot(&db, f.tenant).await;

    // Every array the compliance section publishes.
    for key in [
        "obligations",
        "controls",
        "control_obligations",
        "assessments",
        "control_tests",
        "findings",
        "capa_actions",
        "exceptions",
    ] {
        assert!(
            data.compliance[key].is_array(),
            "compliance.{key} must be an array: {}",
            data.compliance
        );
    }

    let obligations = data.compliance["obligations"]
        .as_array()
        .expect("obligations");
    assert_eq!(obligations.len(), 1, "{obligations:?}");
    assert_eq!(
        obligations[0]["id"],
        f.bound_obligation.to_string(),
        "only the programme-bound obligation is public"
    );
    assert!(
        !obligations
            .iter()
            .any(|row| row["id"] == f.unbound_obligation.to_string()),
        "{obligations:?}"
    );

    let controls = data.compliance["controls"].as_array().expect("controls");
    assert!(
        controls
            .iter()
            .any(|row| row["id"] == f.control.to_string()),
        "{controls:?}"
    );

    let links = data.compliance["control_obligations"]
        .as_array()
        .expect("control_obligations");
    assert_eq!(
        links.len(),
        1,
        "the link to the unbound obligation is dropped: {links:?}"
    );
    assert_eq!(links[0]["control_id"], f.control.to_string(), "{links:?}");
    assert_eq!(
        links[0]["obligation_id"],
        f.bound_obligation.to_string(),
        "{links:?}"
    );

    let assessments = data.compliance["assessments"]
        .as_array()
        .expect("assessments");
    assert_eq!(assessments.len(), 1, "{assessments:?}");
    assert_eq!(
        assessments[0]["id"],
        f.bound_assessment.to_string(),
        "{assessments:?}"
    );

    let tests = data.compliance["control_tests"]
        .as_array()
        .expect("control_tests");
    assert_eq!(tests.len(), 1, "{tests:?}");
    assert_eq!(
        tests[0]["assessment_id"],
        f.bound_assessment.to_string(),
        "{tests:?}"
    );
    assert_eq!(tests[0]["result"], "pass", "{tests:?}");

    let findings = data.compliance["findings"].as_array().expect("findings");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(
        findings[0]["id"],
        f.bound_finding.to_string(),
        "{findings:?}"
    );

    let capa = data.compliance["capa_actions"]
        .as_array()
        .expect("capa_actions");
    assert_eq!(capa.len(), 1, "{capa:?}");
    assert_eq!(capa[0]["id"], f.bound_capa.to_string(), "{capa:?}");

    let exceptions = data.compliance["exceptions"]
        .as_array()
        .expect("exceptions");
    assert_eq!(exceptions.len(), 1, "{exceptions:?}");
    assert_eq!(
        exceptions[0]["id"],
        f.bound_exception.to_string(),
        "{exceptions:?}"
    );
    assert!(
        !exceptions
            .iter()
            .any(|row| row["id"] == f.unbound_exception.to_string()),
        "{exceptions:?}"
    );

    // Board decisions ride in architecture.json beside the board body.
    let decisions = data.architecture["board_decisions"]
        .as_array()
        .expect("architecture.board_decisions");
    assert_eq!(decisions.len(), 1, "{decisions:?}");
    assert_eq!(
        decisions[0]["id"],
        f.board_approval.to_string(),
        "{decisions:?}"
    );
    assert_eq!(decisions[0]["gate"], "architecture_board", "{decisions:?}");
    assert_eq!(decisions[0]["status"], "approved", "{decisions:?}");
    assert_eq!(
        decisions[0]["decisions"][0]["decision"], "approve",
        "{decisions:?}"
    );
    assert_eq!(
        decisions[0]["decisions"][0]["approver_name"], "Reviewer",
        "{decisions:?}"
    );
    // The existing architecture keys are still there.
    for key in ["board", "compliance_reviews", "waivers", "contracts"] {
        assert!(
            data.architecture.get(key).is_some(),
            "architecture.{key} must survive the projection change"
        );
    }
    let _ = (f.tenant_id, f.reviewer, f.unbound_assessment);
}
