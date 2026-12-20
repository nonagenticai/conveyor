//! #2983 — `@verify=COMP.1`: obligations and controls are registered and mapped.
//!
//! `cargo test -p conveyor-actions --test compliance_register`.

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

async fn create_control(running: &support::Running, owner: uuid::Uuid) -> String {
    let (status, body) = running
        .invoke(
            "compliance.controls_create",
            TOKEN,
            json!({
                "title": "Access review",
                "description": "Quarterly access review control",
                "owner_user_id": owner,
                "test_frequency": "quarterly",
                "implementation_notes": "Reviewed in the access tool",
                "evidence": [{"ref": "policy/access-review"}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["status"], "active", "{body}");
    text(output(&body), "id")
}

/// `@verify=COMP.1` — an obligation and a control are registered, linked and read back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn obligations_and_controls_are_registered_and_mapped() {
    let (_pg, running, seeded) = fixture().await;

    let (status, body) = running
        .invoke(
            "compliance.obligations_create",
            TOKEN,
            json!({
                "framework": "ISO 27001",
                "clause": "A.5.1",
                "source_ref": "iso27001:2022:A.5.1",
                "title": "Information security policies",
                "statement": "Policies are defined, approved and reviewed.",
                "owner_user_id": seeded.user_id,
                "review_at": "2027-06-30",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let obligation = output(&body);
    let obligation_id = text(obligation, "id");
    assert_eq!(obligation["framework"], "ISO 27001", "{body}");
    assert_eq!(obligation["clause"], "A.5.1", "{body}");
    assert_eq!(obligation["review_at"], "2027-06-30", "{body}");
    assert_eq!(obligation["status"], "active", "{body}");
    assert_eq!(obligation["version"], 1, "{body}");
    assert_eq!(obligation["control_ids"], json!([]), "{body}");

    let control_id = create_control(&running, seeded.user_id).await;

    // Link control ↔ obligation; the duplicate link is idempotent.
    let (status, body) = running
        .invoke(
            "compliance.controls_link",
            TOKEN,
            json!({"control_id": control_id, "obligation_id": obligation_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let link = output(&body);
    assert_eq!(link["control_id"], control_id, "{body}");
    assert_eq!(link["obligation_id"], obligation_id, "{body}");
    let link_id = text(link, "id");
    let (status, again) = running
        .invoke(
            "compliance.controls_link",
            TOKEN,
            json!({"control_id": control_id, "obligation_id": obligation_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "duplicate link: {again}");
    assert_eq!(
        output(&again)["id"],
        link_id,
        "the link is idempotent: {again}"
    );

    // The obligation list reads the mapping back.
    let (status, body) = running
        .invoke(
            "compliance.obligations_list",
            TOKEN,
            json!({"framework": "ISO 27001"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let obligations = output(&body)["items"].as_array().expect("a page");
    assert_eq!(obligations.len(), 1, "{body}");
    assert_eq!(obligations[0]["id"], obligation_id.as_str(), "{body}");
    assert_eq!(
        obligations[0]["control_ids"],
        json!([control_id.as_str()]),
        "the obligation list carries the mapped control: {body}"
    );

    // The control list filtered by the obligation reads the mapping back.
    let (status, body) = running
        .invoke(
            "compliance.controls_list",
            TOKEN,
            json!({"obligation_id": obligation_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let controls = output(&body)["items"].as_array().expect("a page");
    assert_eq!(controls.len(), 1, "{body}");
    assert_eq!(controls[0]["id"], control_id.as_str(), "{body}");
    assert_eq!(
        controls[0]["obligation_ids"],
        json!([obligation_id.as_str()]),
        "the control list carries the mapped obligation: {body}"
    );

    // get on both sides carries the mapping.
    let (status, body) = running
        .invoke(
            "compliance.controls_get",
            TOKEN,
            json!({"id": control_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["obligation_ids"],
        json!([obligation_id.as_str()]),
        "{body}"
    );
    let (status, body) = running
        .invoke(
            "compliance.obligations_get",
            TOKEN,
            json!({"id": obligation_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["control_ids"],
        json!([control_id.as_str()]),
        "{body}"
    );

    // Version-guarded update: version 1 advances to 2, and a stale If-Match is refused.
    let (status, body) = running
        .invoke(
            "compliance.obligations_update",
            TOKEN,
            json!({"id": obligation_id, "status": "review_due"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "review_due", "{body}");
    assert_eq!(output(&body)["version"], 2, "{body}");
    let (status, refused) = running
        .invoke(
            "compliance.obligations_update",
            TOKEN,
            json!({"id": obligation_id, "status": "active"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "a stale version is refused: {refused}");
    assert_eq!(refused["type"], "version_mismatch", "{refused}");
}

/// `@verify=COMP.1` — an incomplete obligation (or control) is refused with a typed code.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn incomplete_obligation_is_refused_with_a_typed_code() {
    let (_pg, running, seeded) = fixture().await;

    // Missing owner.
    let (status, refused) = running
        .invoke(
            "compliance.obligations_create",
            TOKEN,
            json!({
                "framework": "ISO 27001",
                "clause": "A.5.2",
                "title": "Roles and responsibilities",
                "review_at": "2027-06-30",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "compliance_obligation_incomplete",
        "{refused}"
    );
    assert_eq!(refused["errors"][0]["field"], "owner_user_id", "{refused}");

    // Missing review date.
    let (status, refused) = running
        .invoke(
            "compliance.obligations_create",
            TOKEN,
            json!({
                "framework": "ISO 27001",
                "clause": "A.5.2",
                "title": "Roles and responsibilities",
                "owner_user_id": seeded.user_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "compliance_obligation_incomplete",
        "{refused}"
    );
    assert_eq!(refused["errors"][0]["field"], "review_at", "{refused}");

    // Missing framework.
    let (status, refused) = running
        .invoke(
            "compliance.obligations_create",
            TOKEN,
            json!({
                "clause": "A.5.2",
                "title": "Roles and responsibilities",
                "owner_user_id": seeded.user_id,
                "review_at": "2027-06-30",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "compliance_obligation_incomplete",
        "{refused}"
    );
    assert_eq!(refused["errors"][0]["field"], "framework", "{refused}");

    // Missing clause.
    let (status, refused) = running
        .invoke(
            "compliance.obligations_create",
            TOKEN,
            json!({
                "framework": "ISO 27001",
                "title": "Roles and responsibilities",
                "owner_user_id": seeded.user_id,
                "review_at": "2027-06-30",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "compliance_obligation_incomplete",
        "{refused}"
    );
    assert_eq!(refused["errors"][0]["field"], "clause", "{refused}");

    // A control without its test frequency is refused with its own typed code.
    let (status, refused) = running
        .invoke(
            "compliance.controls_create",
            TOKEN,
            json!({
                "title": "Incomplete control",
                "owner_user_id": seeded.user_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "compliance_control_incomplete",
        "{refused}"
    );
    assert_eq!(refused["errors"][0]["field"], "test_frequency", "{refused}");
}
