//! #2983 — `@verify=COMP.5`: the compliance dashboard reports coverage, tests by result,
//! findings by severity/status/age, overdue CAPA, exceptions and assessments in scope, with
//! `source`, `generated_on` and honest `unmeasured` counts.
//!
//! `cargo test -p conveyor-actions --test compliance_dashboard`.

#[path = "support/mod.rs"]
mod support;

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
            "Compliance dashboard programme {}",
            uuid::Uuid::now_v7().simple()
        ))
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the programme")
}

async fn seed_project(
    pg: &support::Pg,
    seeded: &support::Seeded,
    programme: uuid::Uuid,
) -> uuid::Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Compliance dashboard project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CD-{}", uuid::Uuid::now_v7().simple()))
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project")
}

/// `@verify=COMP.5` — coverage, tests by result, findings, CAPA and exception posture.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compliance_dashboard_reports_coverage_findings_capa_and_exceptions() {
    let (pg, running, seeded) = fixture().await;
    let programme = seed_programme(&pg, &seeded).await;
    let project = seed_project(&pg, &seeded, programme).await;
    let other_project = seed_project(&pg, &seeded, programme).await;
    let owner = seeded.user_id;

    // Two obligations: one mapped to controls, one unmapped; the first review is overdue.
    let (status, body) = running
        .invoke(
            "compliance.obligations_create",
            TOKEN,
            json!({
                "framework": "ISO 27001",
                "clause": "A.5.1",
                "source_ref": "iso27001:2022:A.5.1",
                "title": "Information security policies",
                "owner_user_id": owner,
                "project_id": project,
                "review_at": day_in(-3),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let obligation_mapped = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "compliance.obligations_create",
            TOKEN,
            json!({
                "framework": "ISO 27001",
                "clause": "A.5.2",
                "source_ref": "iso27001:2022:A.5.2",
                "title": "Roles and responsibilities",
                "owner_user_id": owner,
                "project_id": project,
                "review_at": day_in(60),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let obligation_unmapped = text(output(&body), "id");

    // Two controls: one with evidence, one without; both mapped to the first obligation.
    let (status, body) = running
        .invoke(
            "compliance.controls_create",
            TOKEN,
            json!({
                "title": "Access review",
                "owner_user_id": owner,
                "test_frequency": "quarterly",
                "evidence": [{"ref": "evidence/access-review"}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let control_covered = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "compliance.controls_create",
            TOKEN,
            json!({
                "title": "Backup restore test",
                "owner_user_id": owner,
                "test_frequency": "quarterly",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let control_gap = text(output(&body), "id");
    for control in [&control_covered, &control_gap] {
        let (status, body) = running
            .invoke(
                "compliance.controls_link",
                TOKEN,
                json!({"control_id": control, "obligation_id": obligation_mapped}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }

    // An overdue in-progress assessment with two recorded tests.
    let (status, body) = running
        .invoke(
            "compliance.assessments_start",
            TOKEN,
            json!({
                "project_id": project,
                "period_start": "2020-01-01",
                "period_end": "2020-06-30",
                "criteria": "ISO 27001 internal assessment",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let assessment_id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "compliance.assessments_record_test",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": control_covered,
                "result": "pass",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "compliance.assessments_record_test",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": control_gap,
                "result": "fail",
                "evidence_ref": "evidence/backup-restore-failed",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // A live high finding, overdue, and an overdue unlinked CAPA action.
    let (status, body) = running
        .invoke(
            "compliance.findings_create",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": control_gap,
                "title": "Backup restore test failed",
                "description": "The restore test failed during the period",
                "severity": "high",
                "owner_user_id": owner,
                "due_on": day_in(-2),
                "root_cause": "the restore runbook was not exercised",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let finding_id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "compliance.capa_create",
            TOKEN,
            json!({
                "finding_id": finding_id,
                "description": "Exercise the restore runbook quarterly",
                "owner_user_id": owner,
                "due_on": day_in(-1),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let capa_id = text(output(&body), "id");

    // An approved exception expiring inside 30 days.
    let (status, body) = running
        .invoke(
            "compliance.exceptions_request",
            TOKEN,
            json!({
                "control_id": control_covered,
                "accepting_owner_user_id": owner,
                "reason": "vendor patch pending",
                "compensating_control": "manual access review each week",
                "risk_level": "medium",
                "expires_on": day_in(10),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let exception_id = text(output(&body), "id");
    let approval_id = text(output(&body), "approval_id");
    assert_eq!(
        output(&body)["project_id"],
        json!(project.to_string()),
        "the exception inherits its control's obligation project: {body}"
    );
    let approval_project: Option<uuid::Uuid> =
        sqlx::query_scalar("SELECT project_id FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(uuid::Uuid::parse_str(&approval_id).expect("approval uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the exception approval row");
    assert_eq!(
        approval_project,
        Some(project),
        "the exception approval carries the exception's project scope: {body}"
    );
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");

    // A project-only exception (no control or obligation) on the other project.
    let other_exception_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_exception
             (tenant_id, project_id, accepting_owner_user_id, requested_by, reason,
              compensating_control, risk_level, expires_on, status)
         VALUES ($1, $2, $3, $3, 'other project deviation', 'weekly review', 'medium',
                 CURRENT_DATE + 20, 'open')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(other_project)
    .bind(owner)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project-only exception");

    // The project-scoped dashboard.
    let (status, body) = running
        .invoke(
            "compliance.dashboard",
            TOKEN,
            json!({"project_id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let dashboard = output(&body);
    assert_eq!(dashboard["source"], "compliance.dashboard", "{body}");
    assert!(
        dashboard["generated_on"].as_str().is_some(),
        "the dashboard carries its generation date: {body}"
    );
    assert_eq!(dashboard["scope"]["kind"], "project", "{body}");

    // Obligations and coverage.
    let obligations = &dashboard["obligations"];
    assert_eq!(obligations["total"], 2, "{body}");
    assert_eq!(obligations["live"], 2, "{body}");
    assert_eq!(obligations["active"], 2, "{body}");
    assert_eq!(obligations["overdue_review"], 1, "{body}");
    assert_eq!(obligations["coverage"]["numerator"], 1, "{body}");
    assert_eq!(obligations["coverage"]["denominator"], 2, "{body}");
    assert_eq!(obligations["coverage"]["measured"], true, "{body}");
    assert_eq!(obligations["coverage"]["ratio"], 0.5, "{body}");
    let obligation_gaps = obligations["gaps"].as_array().expect("obligation gaps");
    assert_eq!(obligation_gaps.len(), 1, "{body}");
    assert_eq!(
        obligation_gaps[0]["id"],
        json!(obligation_unmapped),
        "{body}"
    );

    // Controls and coverage.
    let controls = &dashboard["controls"];
    assert_eq!(controls["total"], 2, "{body}");
    assert_eq!(controls["active"], 2, "{body}");
    assert_eq!(controls["coverage"]["numerator"], 1, "{body}");
    assert_eq!(controls["coverage"]["denominator"], 2, "{body}");
    assert_eq!(controls["coverage"]["ratio"], 0.5, "{body}");
    assert_eq!(controls["without_tests"], 0, "{body}");
    let control_gaps = controls["gaps"].as_array().expect("control gaps");
    assert_eq!(control_gaps.len(), 1, "{body}");
    assert_eq!(control_gaps[0]["id"], json!(control_gap), "{body}");
    assert_eq!(control_gaps[0]["missing"], json!(["evidence"]), "{body}");

    // Tests by the six-value vocabulary.
    let tests = &dashboard["tests_by_result"];
    for key in [
        "pass",
        "fail",
        "partial",
        "not_tested",
        "not_applicable",
        "unmeasured",
    ] {
        assert!(
            tests.get(key).is_some(),
            "tests_by_result carries {key}: {body}"
        );
    }
    assert_eq!(tests["pass"], 1, "{body}");
    assert_eq!(tests["fail"], 1, "{body}");
    assert_eq!(tests["partial"], 0, "{body}");
    assert_eq!(tests["not_tested"], 0, "{body}");
    assert_eq!(tests["not_applicable"], 0, "{body}");
    assert_eq!(tests["unmeasured"], 0, "{body}");

    // Findings by severity, status and age.
    let findings = &dashboard["findings"];
    assert_eq!(findings["total"], 1, "{body}");
    assert_eq!(findings["live"], 1, "{body}");
    assert_eq!(findings["closed"], 0, "{body}");
    assert_eq!(findings["by_severity"]["high"], 1, "{body}");
    assert_eq!(findings["by_severity"]["critical"], 0, "{body}");
    assert_eq!(findings["by_status"]["open"], 1, "{body}");
    assert_eq!(findings["overdue"], 1, "{body}");
    assert_eq!(findings["age_buckets"]["0-30"], 1, "{body}");
    assert_eq!(findings["age_buckets"]["90+"], 0, "{body}");

    // CAPA overdue and unlinked.
    let capa = &dashboard["capa"];
    assert_eq!(capa["total"], 1, "{body}");
    assert_eq!(capa["live"], 1, "{body}");
    assert_eq!(capa["by_status"]["open"], 1, "{body}");
    assert_eq!(capa["overdue"], 1, "{body}");
    assert_eq!(capa["unlinked"], 1, "{body}");
    let overdue_actions = capa["overdue_actions"].as_array().expect("overdue CAPA");
    assert_eq!(overdue_actions.len(), 1, "{body}");
    assert_eq!(overdue_actions[0]["id"], json!(capa_id), "{body}");
    assert_eq!(
        overdue_actions[0]["finding_id"],
        json!(finding_id),
        "{body}"
    );

    // Exceptions: the approved exception expires inside 30 days.
    let exceptions = &dashboard["exceptions"];
    assert_eq!(exceptions["total"], 1, "{body}");
    assert_eq!(exceptions["open"], 0, "{body}");
    assert_eq!(exceptions["expiring"], 1, "{body}");
    assert_eq!(exceptions["expired"], 0, "{body}");
    assert_eq!(exceptions["closed"], 0, "{body}");
    let exception_items = exceptions["items"].as_array().expect("exceptions");
    assert_eq!(exception_items.len(), 1, "{body}");
    assert_eq!(exception_items[0]["id"], json!(exception_id), "{body}");
    assert_eq!(exception_items[0]["status"], "expiring", "{body}");
    assert_eq!(exception_items[0]["approval_status"], "approved", "{body}");

    // The other project's dashboard carries its own project-only exception and not this one.
    let (status, body) = running
        .invoke(
            "compliance.dashboard",
            TOKEN,
            json!({"project_id": other_project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let other_exceptions = &output(&body)["exceptions"];
    assert_eq!(other_exceptions["total"], 1, "{body}");
    assert_eq!(
        other_exceptions["items"][0]["id"],
        json!(other_exception_id),
        "{body}"
    );

    // Assessments: in progress and overdue.
    let assessments = &dashboard["assessments"];
    assert_eq!(assessments["total"], 1, "{body}");
    assert_eq!(assessments["in_progress"], 1, "{body}");
    assert_eq!(assessments["overdue"], 1, "{body}");
    assert_eq!(assessments["without_tests"], 0, "{body}");
    assert_eq!(
        assessments["overdue_items"][0]["id"],
        json!(assessment_id),
        "{body}"
    );

    // Honest unmeasured counts for rows missing a field or a mapping.
    let unmeasured = &dashboard["unmeasured"];
    assert_eq!(
        unmeasured["counts"]["obligations_without_controls"], 1,
        "{body}"
    );
    assert_eq!(
        unmeasured["counts"]["controls_without_evidence"], 1,
        "{body}"
    );

    // The programme scope rolls the project's rows up.
    let (status, body) = running
        .invoke(
            "compliance.dashboard",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let programme_dashboard = output(&body);
    assert_eq!(programme_dashboard["scope"]["kind"], "programme", "{body}");
    assert_eq!(programme_dashboard["obligations"]["total"], 2, "{body}");
    assert_eq!(programme_dashboard["tests_by_result"]["pass"], 1, "{body}");
    assert_eq!(
        programme_dashboard["exceptions"]["total"], 2,
        "the programme scope rolls both projects' exceptions up: {body}"
    );

    // Tenant-wide scope answers the same rows with kind `tenant`.
    let (status, body) = running
        .invoke("compliance.dashboard", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["scope"]["kind"], "tenant", "{body}");
    assert_eq!(output(&body)["obligations"]["total"], 2, "{body}");
    assert_eq!(output(&body)["exceptions"]["total"], 2, "{body}");
}

/// `@verify=COMP.5` — an empty tenant reports `unmeasured` coverage rather than 0 or 100%.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn empty_compliance_sources_are_unmeasured_not_zero() {
    let (_pg, running, _seeded) = fixture().await;
    let (status, body) = running
        .invoke("compliance.dashboard", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let dashboard = output(&body);
    assert_eq!(
        dashboard["obligations"]["coverage"]["measured"], false,
        "{body}"
    );
    assert_eq!(
        dashboard["obligations"]["coverage"]["ratio"],
        Value::Null,
        "{body}"
    );
    assert_eq!(
        dashboard["controls"]["coverage"]["measured"], false,
        "{body}"
    );
    assert_eq!(
        dashboard["controls"]["coverage"]["ratio"],
        Value::Null,
        "{body}"
    );
    let unmeasured = &dashboard["unmeasured"];
    assert!(
        unmeasured["metrics"]["obligation_coverage"]
            .as_str()
            .is_some(),
        "{body}"
    );
    assert!(
        unmeasured["metrics"]["control_coverage"].as_str().is_some(),
        "{body}"
    );
    let tests = &dashboard["tests_by_result"];
    assert_eq!(tests.as_object().map(|map| map.len()), Some(6), "{body}");
    assert_eq!(tests["pass"], 0, "{body}");
    assert_eq!(tests["unmeasured"], 0, "{body}");
}
