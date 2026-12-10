//! T9 (#81) D4 — one compliance level per delivery contract, and a waiver with an owner and a
//! reassessment date.
//!
//! `rbuild -- test -p conveyor-api --test architecture_compliance`.

#[path = "architecture_support/mod.rs"]
mod arch;
#[path = "../../actions/tests/support/mod.rs"]
mod support;

use serde_json::json;

// @verify=ART.11
#[tokio::test]
async fn a_contract_request_cannot_retire_another_projects_contract() {
    // #2089 ART.11 / v1-w2a-4: a supersede is a revision of the same project's instrument.
    // Project B cannot retire project A's live contract, and A's contract stays live.
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let a = arch::project(&f.running, "architecture").await;
    let b = arch::project(&f.running, "architecture").await;
    let live = arch::live_contract(&f, &a, "statement_of_architecture_work", "a").await;

    let (status, refused) = f
        .running
        .invoke(
            "architecture.contracts_request",
            arch::TOKEN,
            json!({
                "project_id": b,
                "kind": "statement_of_architecture_work",
                "phase_code": "a",
                "title": "B's request",
                "body": {
                    "assignment": "b's work",
                    "enacting_actions": ["architecture.contracts_approve"],
                },
                "supersedes_id": live,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "a cross-project supersede was accepted: {refused}"
    );

    let read = arch::ok(
        &f.running,
        "architecture.contracts_get",
        json!({ "id": live }),
        None,
    )
    .await;
    assert_eq!(
        read["status"], "live",
        "project A's contract did not stay live: {read}"
    );
}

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
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    assert_eq!(waiver["owner_user_id"], owner.to_string(), "{waiver}");
    assert_eq!(waiver["status"], "active", "{waiver}");
}
