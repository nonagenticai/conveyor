//! The MSP register depth (0135, #1590) — the 2016 workshop guide's risk and issue entry
//! fields, stored as validated columns and read back through `registers.get|list`.
//!
//! The risk scenarios bind `@verify=risk-fields-roundtrip` and `@verify=risk-category-refused`;
//! the issue scenarios bind `@verify=issue-fields-roundtrip` and `@verify=issue-date-order-refused`;
//! the regression binds `@verify=register-existing-rows`. The unit's acceptance command is
//! `cargo-guard.py test -p conveyor-actions --test register_msp_depth`.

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
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_project(running: &support::Running, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": title, "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A real `job_catalogue` row: the issue and the risk rules need an owner.
async fn owner_job(pg: &support::Pg, seeded: &support::Seeded) -> uuid::Uuid {
    let industry: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'pm', $2, 'Programme manager') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("job")
}

/// A complete programme risk with the fields #1498 settled on the pre-existing columns.
async fn create_risk(running: &support::Running, programme: &str, owner: uuid::Uuid) -> String {
    let (status, body) = running
        .invoke(
            "registers.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "kind": "risk",
                "code": "R-01",
                "title": "Vendor delay on the shared platform",
                "probability": "medium",
                "impact": 4,
                "owner_job_id": owner,
                "review_at": "2026-12-01",
                "response": "Weekly vendor checkpoint and a fallback supplier",
                "links": {
                    "cards": [],
                    "requirements": [{"kind": "objective", "ref": "reduce cycle time"}],
                    "decisions": []
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A complete open programme issue (owner and review date are the issue rule's minimum).
async fn create_issue(running: &support::Running, programme: &str, owner: uuid::Uuid) -> String {
    let (status, body) = running
        .invoke(
            "registers.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "kind": "issue",
                "title": "The shared platform's vendor contract is unclear",
                "owner_job_id": owner,
                "review_at": "2026-12-15"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A project baseline, so the change row can satisfy the §5.5 change rule.
async fn take_baseline(running: &support::Running, project: &str) -> String {
    let (status, body) = running
        .invoke(
            "baselines.take",
            TOKEN,
            json!({"project_id": project, "kind": "scope"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A `kind='change'` row in the programme register: the guide's change-control reference.
async fn create_change(running: &support::Running, programme: &str, baseline: &str) -> String {
    let (status, body) = running
        .invoke(
            "registers.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "kind": "change",
                "title": "Add the MSP register fields",
                "baseline_ref": baseline,
                "meta": {"impact": {"scope": {"delta": "the MSP assurance fields"}}}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

fn etag(record: &Value) -> String {
    format!("\"{}\"", record["version"].as_i64().expect("a version"))
}

/// `@verify=risk-fields-roundtrip` — a risk records its before, after and residual assessment,
/// and `registers.get|list` return every field.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn risk_fields_roundtrip() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "MSP risk programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let risk_id = create_risk(&running, &programme, owner).await;

    let (status, body) = running
        .invoke(
            "registers.get",
            TOKEN,
            json!({"id": risk_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let stored = output(&body);
    let version = etag(stored);

    let (status, body) = running
        .invoke(
            "registers.update",
            TOKEN,
            json!({
                "id": risk_id,
                "probability_after": "low",
                "impact_after": 2,
                "proximity_on": "2026-06-30",
                "expected_value": 12.5,
                "response_category": "reduce",
                "residual_note": "A named fallback supplier absorbs the delay"
            }),
            Some(version.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let updated = output(&body);
    assert_eq!(updated["probability_after"], "low", "{body}");
    assert_eq!(updated["impact_after"], 2, "{body}");
    assert_eq!(updated["proximity_on"], "2026-06-30", "{body}");
    assert_eq!(updated["expected_value"], json!(12.5), "{body}");
    assert_eq!(updated["response_category"], "reduce", "{body}");
    assert_eq!(
        updated["residual_note"], "A named fallback supplier absorbs the delay",
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "registers.get",
            TOKEN,
            json!({"id": risk_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let read = output(&body);
    assert_eq!(read["probability_after"], "low", "{body}");
    assert_eq!(read["impact_after"], 2, "{body}");
    assert_eq!(read["expected_value"], json!(12.5), "{body}");

    let (status, body) = running
        .invoke(
            "registers.list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        output(&body)["items"]
            .as_array()
            .expect("a page")
            .iter()
            .any(|item| item["id"] == json!(risk_id)),
        "the programme read must return the risk: {body}"
    );
}

/// `@verify=risk-category-refused` — an unknown response category is refused and names the field.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn risk_category_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Refused category programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let risk_id = create_risk(&running, &programme, owner).await;

    let (status, body) = running
        .invoke(
            "registers.update",
            TOKEN,
            json!({"id": risk_id, "response_category": "outsource"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "response_category", "{body}");
    assert_eq!(
        body["errors"][0]["code"], "unknown_response_category",
        "{body}"
    );
}

/// `@verify=issue-fields-roundtrip` — an issue records its dates, category, change control and
/// lessons, and the cited change row resolves.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn issue_fields_roundtrip() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "MSP issue programme").await;
    let project = create_project(&running, "Baseline project").await;
    let baseline = take_baseline(&running, &project).await;
    let change = create_change(&running, &programme, &baseline).await;
    let owner = owner_job(&pg, &seeded).await;
    let issue_id = create_issue(&running, &programme, owner).await;

    let (status, body) = running
        .invoke(
            "registers.update",
            TOKEN,
            json!({
                "id": issue_id,
                "raised_on": "2026-11-01",
                "category": "change_request",
                "change_item_id": change,
                "resolution": "Approved through CR-1 and delivered",
                "lessons": "Raise the register change before the tranche review"
            }),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let issue = output(&body);
    assert_eq!(issue["raised_on"], "2026-11-01", "{body}");
    assert_eq!(issue["category"], "change_request", "{body}");
    assert_eq!(issue["change_item_id"], json!(change), "{body}");
    assert_eq!(
        issue["resolution"], "Approved through CR-1 and delivered",
        "{body}"
    );
    assert_eq!(
        issue["lessons"], "Raise the register change before the tranche review",
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "registers.get",
            TOKEN,
            json!({"id": change}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the cited change row must resolve: {body}");
    assert_eq!(output(&body)["kind"], "change", "{body}");
}

/// `@verify=issue-date-order-refused` — a resolution before the raise date is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn issue_date_order_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Out-of-order issue programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let issue_id = create_issue(&running, &programme, owner).await;

    let (status, body) = running
        .invoke(
            "registers.update",
            TOKEN,
            json!({
                "id": issue_id,
                "raised_on": "2026-06-10",
                "resolved_on": "2026-06-01",
                "resolution": "Resolved before it was raised"
            }),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "resolved_on", "{body}");
    assert_eq!(
        body["errors"][0]["code"], "issue_date_order_invalid",
        "{body}"
    );
}

/// `@verify=register-existing-rows` — a risk completed before this unit still reads and updates;
/// no field is lost and the new fields are null until supplied.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn register_existing_rows() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Existing risk programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let risk_id = create_risk(&running, &programme, owner).await;

    let (status, body) = running
        .invoke(
            "registers.get",
            TOKEN,
            json!({"id": risk_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let before = output(&body);
    for field in [
        "probability_after",
        "impact_after",
        "proximity_on",
        "expected_value",
        "response_category",
        "residual_note",
        "action_owner_job_id",
        "raised_on",
        "resolved_on",
        "raised_by_job_id",
        "category",
        "change_item_id",
        "resolution",
        "lessons",
    ] {
        assert_eq!(
            before[field],
            Value::Null,
            "{field} must start null: {body}"
        );
    }
    let version = etag(before);

    let (status, body) = running
        .invoke(
            "registers.update",
            TOKEN,
            json!({
                "id": risk_id,
                "residual_note": "The fallback supplier is contracted"
            }),
            Some(version.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let after = output(&body);
    assert_eq!(
        after["residual_note"], "The fallback supplier is contracted",
        "{body}"
    );
    assert_eq!(after["probability"], "medium", "{body}");
    assert_eq!(after["impact"], 4, "{body}");
    assert_eq!(
        after["response"], "Weekly vendor checkpoint and a fallback supplier",
        "{body}"
    );
    assert_eq!(after["review_at"], "2026-12-01", "{body}");
    assert_eq!(after["owner_job_id"], json!(owner.to_string()), "{body}");
    assert!(
        after["links"]["requirements"]
            .as_array()
            .is_some_and(|links| !links.is_empty()),
        "the risk keeps its links: {body}"
    );
}

/// Extra (not a DoD scenario): the guide's four issue severity levels are enforced when a value
/// is supplied; legacy free text is untouched by a write that omits severity.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn issue_severity_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Severity programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let issue_id = create_issue(&running, &programme, owner).await;

    let (status, body) = running
        .invoke(
            "registers.update",
            TOKEN,
            json!({"id": issue_id, "severity": "high"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "severity", "{body}");
    assert_eq!(
        body["errors"][0]["code"], "unknown_issue_severity",
        "{body}"
    );
}
