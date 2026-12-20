//! #2983 — `@verify=COMP.2`: an assessment records control tests with an honest result
//! vocabulary (`pass | fail | partial | not_tested | not_applicable | unmeasured`).
//!
//! `cargo test -p conveyor-actions --test compliance_assessment`.

#[path = "support/mod.rs"]
mod support;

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

async fn seed_project(pg: &support::Pg, seeded: &support::Seeded) -> uuid::Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Compliance assessment project') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CA-{}", uuid::Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project")
}

async fn create_control(running: &support::Running, owner: uuid::Uuid, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "compliance.controls_create",
            TOKEN,
            json!({
                "title": title,
                "owner_user_id": owner,
                "test_frequency": "quarterly",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// `@verify=COMP.2` — tests are recorded with the six-value vocabulary, `fail` needs evidence,
/// `unmeasured` is preserved distinctly, and completion needs at least one test.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn assessment_records_control_tests_with_an_honest_result_vocabulary() {
    let (pg, running, seeded) = fixture().await;
    let project = seed_project(&pg, &seeded).await;

    // A mapped control: obligation → control → link.
    let (status, body) = running
        .invoke(
            "compliance.obligations_create",
            TOKEN,
            json!({
                "framework": "ISO 27001",
                "clause": "A.8.2",
                "title": "Privileged access rights",
                "owner_user_id": seeded.user_id,
                "review_at": "2027-06-30",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let obligation_id = text(output(&body), "id");
    let pass_control = create_control(&running, seeded.user_id, "Privileged access review").await;
    let (status, body) = running
        .invoke(
            "compliance.controls_link",
            TOKEN,
            json!({"control_id": pass_control, "obligation_id": obligation_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let fail_control = create_control(&running, seeded.user_id, "Backup restore test").await;
    let untested_control = create_control(&running, seeded.user_id, "Supplier risk review").await;
    let unmeasured_control = create_control(&running, seeded.user_id, "Log retention check").await;

    // Start the assessment.
    let (status, body) = running
        .invoke(
            "compliance.assessments_start",
            TOKEN,
            json!({
                "project_id": project,
                "period_start": "2026-01-01",
                "period_end": "2026-12-31",
                "criteria": "ISO 27001 internal assessment",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let assessment = output(&body);
    let assessment_id = text(assessment, "id");
    assert_eq!(assessment["status"], "in_progress", "{body}");
    assert_eq!(assessment["project_id"], project.to_string(), "{body}");
    assert_eq!(assessment["tests"], json!([]), "{body}");
    assert_eq!(assessment["version"], 1, "{body}");

    // Completion with no test recorded is refused.
    let (status, refused) = running
        .invoke(
            "compliance.assessments_complete",
            TOKEN,
            json!({"id": assessment_id}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "assessment_has_no_tests", "{refused}");

    // `pass` needs no evidence.
    let (status, body) = running
        .invoke(
            "compliance.assessments_record_test",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": pass_control,
                "result": "pass",
                "evidence_ref": "evidence/access-review-q4",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["result"], "pass", "{body}");

    // `fail` without evidence is refused.
    let (status, refused) = running
        .invoke(
            "compliance.assessments_record_test",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": fail_control,
                "result": "fail",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "test_evidence_required",
        "{refused}"
    );

    // `fail` with evidence is recorded.
    let (status, body) = running
        .invoke(
            "compliance.assessments_record_test",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": fail_control,
                "result": "fail",
                "evidence_ref": "evidence/restore-log",
                "evidence_notes": "restore failed after step 2",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["result"], "fail", "{body}");

    // `not_tested` and `unmeasured` are both recorded and stay distinct.
    let (status, body) = running
        .invoke(
            "compliance.assessments_record_test",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": untested_control,
                "result": "not_tested",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["result"], "not_tested", "{body}");

    let (status, body) = running
        .invoke(
            "compliance.assessments_record_test",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": unmeasured_control,
                "result": "unmeasured",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["result"],
        "unmeasured",
        "unmeasured is never coerced to 0 or pass: {body}"
    );

    // An unknown result is refused with the vocabulary named.
    let (status, refused) = running
        .invoke(
            "compliance.assessments_record_test",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": pass_control,
                "result": "mostly_fine",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["code"], "invalid_value", "{refused}");

    // Read back per control.
    let (status, body) = running
        .invoke(
            "compliance.assessments_get",
            TOKEN,
            json!({"id": assessment_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let tests = output(&body)["tests"].as_array().expect("tests");
    assert_eq!(tests.len(), 4, "{body}");
    let result_for = |control: &str| -> String {
        tests
            .iter()
            .find(|test| test["control_id"] == control)
            .unwrap_or_else(|| panic!("no test for control {control} in {body}"))["result"]
            .as_str()
            .expect("a result")
            .to_owned()
    };
    assert_eq!(result_for(&pass_control), "pass", "{body}");
    assert_eq!(result_for(&fail_control), "fail", "{body}");
    assert_eq!(result_for(&untested_control), "not_tested", "{body}");
    assert_eq!(result_for(&unmeasured_control), "unmeasured", "{body}");

    // Complete the assessment with at least one test recorded.
    let (status, body) = running
        .invoke(
            "compliance.assessments_complete",
            TOKEN,
            json!({"id": assessment_id}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "complete", "{body}");
    assert!(output(&body)["completed_at"].is_string(), "{body}");
    assert_eq!(output(&body)["version"], 2, "{body}");

    // A completed assessment refuses further tests.
    let (status, refused) = running
        .invoke(
            "compliance.assessments_record_test",
            TOKEN,
            json!({
                "assessment_id": assessment_id,
                "control_id": pass_control,
                "result": "pass",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "assessment_not_in_progress", "{refused}");

    // The list read returns the same completed assessment with its tests.
    let (status, body) = running
        .invoke(
            "compliance.assessments_list",
            TOKEN,
            json!({"project_id": project.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("assessments");
    assert_eq!(items.len(), 1, "{body}");
    assert_eq!(items[0]["status"], "complete", "{body}");
    assert_eq!(
        items[0]["tests"].as_array().expect("tests").len(),
        4,
        "{body}"
    );
}
