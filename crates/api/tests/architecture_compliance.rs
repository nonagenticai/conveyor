//! T9 (#81) D4 — one compliance level per delivery contract, and a waiver with an owner and a
//! reassessment date.
//!
//! `rbuild -- test -p conveyor-api --test architecture_compliance`.

use crate::arch;
use crate::support;

use serde_json::json;

#[tokio::test]
async fn one_level_and_a_dated_waiver() {
    let f = arch::fixture().await;
    let project = arch::raw_project(&f.pg, f.seeded.tenant_id, "Delivery").await;
    let project_id = project.to_string();
    let contract = arch::live_contract(&f, &project_id, "delivery_contract", "f").await;

    let review = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.reviews_record",
        json!({
            "project_id": project_id,
            "contract_id": contract,
            "level": "compliant",
            "delegation_ref": f.delegation,
            "findings": [{ "finding": "one deviation, waived below" }],
            "evidence": {"ref": "run:1", "delegation_ref": f.delegation},
        }),
        None,
    )
    .await;
    let review_id = arch::id_of(&review);
    assert_eq!(review["level"], "compliant", "{review}");

    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.reviews_record",
        json!({
            "project_id": project_id,
            "contract_id": contract,
            "level": "non_conformant",
            "delegation_ref": f.delegation,
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "a second level on the same contract: {refused}"
    );
    assert_eq!(refused["type"], "conflict", "{refused}");

    let (status, refused) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": review_id,
            "reason": "accepted for this delivery",
            "cost_impact": "none",
            "risk_impact": "low",
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "a waiver with no owner and no date: {refused}");
    assert_eq!(
        refused["errors"][0]["code"], "owner_and_date_required",
        "{refused}"
    );

    let owner = f.owner;
    let reassessment_at = "2020-01-01T00:00:00Z".to_string();
    let waiver = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": review_id,
            "owner_user_id": owner,
            "reason": "accepted for this delivery",
            "cost_impact": "none",
            "risk_impact": "low",
            "reassessment_at": &reassessment_at,
        }),
        None,
    )
    .await;
    assert_eq!(waiver["owner_user_id"], owner.to_string(), "{waiver}");
    assert_eq!(waiver["status"], "active", "{waiver}");
    let recorded_until = chrono::DateTime::parse_from_rfc3339(
        waiver["reassessment_at"]
            .as_str()
            .expect("the waiver records its reassessment date"),
    )
    .expect("the recorded reassessment date parses");
    assert!(
        recorded_until.with_timezone(&chrono::Utc) > chrono::Utc::now(),
        "the recorded reassessment date is later than now: {waiver}"
    );
}

// @verify=ART.11 — a contract request from project B cannot retire project A's live contract
// (v1-w2a-4 no longer reproduces). A supersede is a revision of the SAME project's instrument.
#[tokio::test]
async fn a_contract_request_cannot_retire_another_projects_contract() {
    let f = arch::fixture().await;
    let project_a = arch::raw_project(&f.pg, f.seeded.tenant_id, "Alpha").await;
    let project_b = arch::raw_project(&f.pg, f.seeded.tenant_id, "Beta").await;
    let project_a_id = project_a.to_string();
    let project_b_id = project_b.to_string();
    let live = arch::live_contract(&f, &project_a_id, "delivery_contract", "f").await;

    // Project B asks to retire project A's live contract.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.contracts_request",
        json!({
            "project_id": project_b_id,
            "kind": "delivery_contract",
            "phase_code": "f",
            "title": "Beta delivery contract (v2)",
            "purpose": "retire project A's contract",
            "scope": "project Beta delivery",
            "review_date": "2027-01-15",
            "body": {
                "assignment": "retire A's contract",
                "enacting_actions": ["architecture.contracts_approve"],
            },
            "supersedes_id": live,
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "a cross-project supersede was accepted: {refused}"
    );
    assert_eq!(refused["type"], "conflict", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("same project"),
        "the refusal does not name the project boundary: {refused}"
    );

    // Project A's contract is untouched: the refusal wrote neither the retirement nor a row.
    let got = arch::ok(
        &f.running,
        "architecture.contracts_get",
        json!({ "id": live }),
        None,
    )
    .await;
    assert_eq!(got["status"], "live", "A's contract left live: {got}");
    let listed = arch::ok(
        &f.running,
        "architecture.contracts_list",
        json!({ "project_id": project_a_id }),
        None,
    )
    .await;
    assert_eq!(
        listed["items"].as_array().expect("contracts").len(),
        1,
        "the refused request wrote a replacement contract: {listed}"
    );
}
