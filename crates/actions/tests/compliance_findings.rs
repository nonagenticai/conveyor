//! #2983 — `@verify=COMP.3`: a finding closes only with independent verified evidence and a
//! linked CAPA work package.
//!
//! `cargo test -p conveyor-actions --test compliance_findings`.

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

/// A real project and WBS work package for a CAPA action to link.
///
/// A `work_package` node owes its card (`wbs_node_work_package_card_required`, 0097), so the
/// fixture creates the card on a board/list/type like any real work package.
async fn seed_work_package(pg: &support::Pg, seeded: &support::Seeded) -> uuid::Uuid {
    let project: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Finding remediation project') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("FR-{}", uuid::Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let board: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name)
         VALUES ($1, $2, 'Finding remediation board') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board");
    let list: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the list");
    let card_type: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'feature', 'Feature') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the card type");
    let card: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, created_by)
         VALUES ($1, $2, $3, $4, 'Remediate the control gap', 0, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the card");
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, card_id)
         VALUES ($1, $2, 'work_package', 'Remediate the control gap', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the work package")
}

async fn create_finding(running: &support::Running, owner: uuid::Uuid, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "compliance.findings_create",
            TOKEN,
            json!({
                "title": title,
                "description": "The control was not operated for the period",
                "severity": "high",
                "owner_user_id": owner,
                "due_on": "2027-01-15",
                "root_cause": "the quarterly review had no named operator",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// `@verify=COMP.3` — owner closure is refused; a distinct verifier closes with evidence and a
/// linked CAPA work package.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn finding_closes_only_with_independent_verified_evidence_and_capa() {
    let (pg, running, seeded) = fixture().await;
    let owner = seeded.user_id;
    let verifier_id = support::reviewer_id(&pg).await;
    let work_package = seed_work_package(&pg, &seeded).await;

    let finding_id = create_finding(&running, owner, "Access review not performed").await;

    // Link a CAPA action to the finding and a real WBS work package.
    let (status, body) = running
        .invoke(
            "compliance.capa_create",
            TOKEN,
            json!({
                "finding_id": finding_id,
                "description": "Assign an operator and schedule the quarterly review",
                "owner_user_id": owner,
                "due_on": "2027-01-31",
                "work_package_id": work_package,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["finding_id"], finding_id, "{body}");
    assert_eq!(
        output(&body)["work_package_id"],
        work_package.to_string(),
        "{body}"
    );
    assert_eq!(output(&body)["status"], "open", "{body}");

    // The owner attempts closure: refused with a typed code.
    let (status, refused) = running
        .invoke(
            "compliance.findings_verify_close",
            TOKEN,
            json!({
                "id": finding_id,
                "closure_evidence": {"ref": "evidence/self-signed"},
            }),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "the owner closed their own finding: {refused}");
    assert_eq!(refused["type"], "finding_owner_cannot_close", "{refused}");

    // A distinct verifier with no evidence is refused.
    let (status, refused) = running
        .invoke(
            "compliance.findings_verify_close",
            support::REVIEWER,
            json!({"id": finding_id}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "closure_evidence_required",
        "{refused}"
    );

    // The distinct verifier records closure evidence and closes the finding.
    let evidence = json!({
        "ref": "evidence/verified-remediation",
        "verified_by": "dev:reviewer",
        "checks": ["access review scheduled", "operator named"],
    });
    let (status, body) = running
        .invoke(
            "compliance.findings_verify_close",
            support::REVIEWER,
            json!({"id": finding_id, "closure_evidence": evidence}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let closed = output(&body);
    assert_eq!(closed["status"], "closed", "{body}");
    assert_eq!(closed["closed_by"], verifier_id.to_string(), "{body}");
    assert_eq!(closed["closure_evidence"], evidence, "{body}");
    assert!(closed["closed_at"].is_string(), "{body}");
    assert_eq!(closed["version"], 2, "{body}");

    // The finding read-back shows the closure.
    let (status, body) = running
        .invoke(
            "compliance.findings_get",
            TOKEN,
            json!({"id": finding_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "closed", "{body}");
    assert_eq!(
        output(&body)["closed_by"],
        verifier_id.to_string(),
        "{body}"
    );
    assert_eq!(output(&body)["closure_evidence"], evidence, "{body}");

    // A second finding whose CAPA has no work package cannot close.
    let second = create_finding(&running, owner, "Finding without a work package").await;
    let (status, body) = running
        .invoke(
            "compliance.capa_create",
            TOKEN,
            json!({
                "finding_id": second,
                "description": "Unlinked remediation",
                "owner_user_id": owner,
                "due_on": "2027-01-31",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, refused) = running
        .invoke(
            "compliance.findings_verify_close",
            support::REVIEWER,
            json!({
                "id": second,
                "closure_evidence": {"ref": "evidence/verified-remediation"},
            }),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "capa_work_package_required", "{refused}");

    // Closure is never accepted through findings.update.
    let (status, refused) = running
        .invoke(
            "compliance.findings_update",
            TOKEN,
            json!({"id": second, "status": "closed"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "finding_close_requires_verify",
        "{refused}"
    );

    // The list returns both findings with their statuses.
    let (status, body) = running
        .invoke(
            "compliance.findings_list",
            TOKEN,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("findings");
    assert_eq!(items.len(), 2, "{body}");
    assert!(
        items
            .iter()
            .any(|row| row["id"] == finding_id.as_str() && row["status"] == "closed")
    );
    assert!(
        items
            .iter()
            .any(|row| row["id"] == second.as_str() && row["status"] == "open")
    );
}

/// `@verify=COMP.3` — CAPA verification requires evidence and a verifier distinct from both the
/// CAPA owner and the finding owner.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capa_verification_requires_evidence_and_distinct_verifier() {
    let (pg, running, seeded) = fixture().await;
    let finding_owner = seeded.user_id;
    let capa_owner = support::reviewer_id(&pg).await;
    let verifier_two = support::reviewer_two_id(&pg).await;

    let finding_id = create_finding(&running, finding_owner, "CAPA verification finding").await;
    let (status, body) = running
        .invoke(
            "compliance.capa_create",
            TOKEN,
            json!({
                "finding_id": finding_id,
                "description": "Remediate the control gap",
                "owner_user_id": capa_owner,
                "due_on": "2027-01-31",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let capa_id = text(output(&body), "id");
    let evidence = json!({"ref": "evidence/capa-verified", "checks": ["control restored"]});

    // The finding owner cannot verify the CAPA.
    let (status, refused) = running
        .invoke(
            "compliance.capa_update",
            TOKEN,
            json!({"id": capa_id, "status": "verified", "evidence": evidence}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "capa_verifier_not_distinct", "{refused}");

    // The CAPA owner cannot verify their own remediation either.
    let (status, refused) = running
        .invoke(
            "compliance.capa_update",
            support::REVIEWER,
            json!({"id": capa_id, "status": "verified", "evidence": evidence}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "capa_verifier_not_distinct", "{refused}");

    // A distinct verifier still needs evidence.
    let (status, refused) = running
        .invoke(
            "compliance.capa_update",
            support::REVIEWER_TWO,
            json!({"id": capa_id, "status": "verified"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "capa_verification_evidence_required",
        "{refused}"
    );

    // A distinct verifier with evidence records verification.
    let (status, body) = running
        .invoke(
            "compliance.capa_update",
            support::REVIEWER_TWO,
            json!({"id": capa_id, "status": "verified", "evidence": evidence}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "verified", "{body}");
    assert_eq!(
        output(&body)["verified_by"],
        verifier_two.to_string(),
        "{body}"
    );
    assert_eq!(output(&body)["evidence"], evidence, "{body}");
}
