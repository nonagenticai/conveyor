//! #2983 — `@verify=COMP.4`: an exception requires an accepting owner, a compensating control,
//! a future expiry and an approval; status and expiry are computed.
//!
//! `cargo test -p conveyor-actions --test compliance_exceptions`.

use crate::agent_autonomy::{agent_account, grant_agents};
use crate::person_decides::{agent_operated_approver, register};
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

fn date_in(days: i64) -> String {
    (Utc::now().date_naive() + Duration::days(days)).to_string()
}

async fn create_control(running: &support::Running, owner: uuid::Uuid) -> String {
    let (status, body) = running
        .invoke(
            "compliance.controls_create",
            TOKEN,
            json!({
                "title": "Change approval control",
                "owner_user_id": owner,
                "test_frequency": "monthly",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// `@verify=COMP.4` — request refusals, approval decision, active/expiring/expired computation,
/// renewal and distinct-actor closure.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn exception_requires_accepting_owner_expiry_and_approval() {
    let (pg, running, seeded) = fixture().await;
    let owner = seeded.user_id;
    let reviewer = support::reviewer_id(&pg).await;
    let control_id = create_control(&running, owner).await;
    let future = date_in(60);

    // Missing accepting owner.
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_request",
            TOKEN,
            json!({
                "control_id": control_id,
                "reason": "vendor patch pending",
                "compensating_control": "manual review each week",
                "risk_level": "medium",
                "expires_on": future,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "compliance_exception_incomplete",
        "{refused}"
    );
    assert_eq!(
        refused["errors"][0]["field"], "accepting_owner_user_id",
        "{refused}"
    );

    // Missing expiry.
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_request",
            TOKEN,
            json!({
                "control_id": control_id,
                "accepting_owner_user_id": owner,
                "reason": "vendor patch pending",
                "compensating_control": "manual review each week",
                "risk_level": "medium",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "compliance_exception_incomplete",
        "{refused}"
    );
    assert_eq!(refused["errors"][0]["field"], "expires_on", "{refused}");

    // Past expiry.
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_request",
            TOKEN,
            json!({
                "control_id": control_id,
                "accepting_owner_user_id": owner,
                "reason": "vendor patch pending",
                "compensating_control": "manual review each week",
                "risk_level": "medium",
                "expires_on": "2020-01-01",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "expiry_not_future",
        "{refused}"
    );

    // Missing compensating control.
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_request",
            TOKEN,
            json!({
                "control_id": control_id,
                "accepting_owner_user_id": owner,
                "reason": "vendor patch pending",
                "risk_level": "medium",
                "expires_on": future,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"], "compensating_control",
        "{refused}"
    );

    // A complete request opens an approval row (gate `compliance_exception`).
    let (status, body) = running
        .invoke(
            "compliance.exceptions_request",
            TOKEN,
            json!({
                "control_id": control_id,
                "accepting_owner_user_id": owner,
                "reason": "vendor patch pending",
                "compensating_control": "manual review each week",
                "risk_level": "medium",
                "expires_on": future,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let created = output(&body);
    let exception_id = text(created, "id");
    assert_eq!(created["status"], "open", "pending approval: {body}");
    assert_eq!(created["expires_on"], future.as_str(), "{body}");
    let approval_id = text(created, "approval_id");

    // The approval's gate and subject are the exception.
    let approval_gate: String =
        sqlx::query_scalar("SELECT gate FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(uuid::Uuid::parse_str(&approval_id).expect("approval uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the approval row");
    assert_eq!(approval_gate, "compliance_exception", "{body}");

    // Decide the approval: the exception becomes active.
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

    let (status, body) = running
        .invoke(
            "compliance.exceptions_get",
            TOKEN,
            json!({"id": exception_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let active = output(&body);
    assert_eq!(active["status"], "active", "{body}");
    assert_eq!(active["approval_status"], "approved", "{body}");
    assert_eq!(active["approval_id"], approval_id.as_str(), "{body}");
    assert_eq!(active["expires_on"], future.as_str(), "{body}");
    assert_eq!(active["version"], 1, "{body}");

    // Renew needs a future expiry; a past date or a missing date is refused.
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_renew",
            TOKEN,
            json!({"id": exception_id, "expires_on": "2020-01-01"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "expiry_not_future",
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_renew",
            TOKEN,
            json!({"id": exception_id}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "expires_on_required",
        "{refused}"
    );

    // An actor who is neither the accepting owner nor the requester cannot renew.
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_renew",
            support::REVIEWER,
            json!({"id": exception_id, "expires_on": date_in(45)}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "exception_renewal_not_authorized",
        "{refused}"
    );

    // Renewing opens a fresh approval; until it is decided the exception is `open`, not active.
    let soon = date_in(10);
    let (status, body) = running
        .invoke(
            "compliance.exceptions_renew",
            TOKEN,
            json!({"id": exception_id, "expires_on": soon}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "open", "{body}");
    assert_eq!(output(&body)["approval_status"], "pending", "{body}");
    assert_eq!(output(&body)["expires_on"], soon.as_str(), "{body}");
    let renewed_version = output(&body)["version"].as_i64().expect("version");
    assert_eq!(renewed_version, 2, "{body}");
    let renewal_approval_id = text(output(&body), "approval_id");
    assert_ne!(
        renewal_approval_id, approval_id,
        "renewal must open a fresh approval, not reuse the old one: {body}"
    );

    // The renewing requester cannot approve their own renewal gate.
    let (status, refused) = running
        .invoke(
            "approvals.decide",
            TOKEN,
            json!({"approval_id": renewal_approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "the requester self-approved the renewal gate: {refused}"
    );
    assert!(
        refused.to_string().contains("requester cannot decide"),
        "{refused}"
    );

    // A distinct approver decides the renewal; it computes `expiring` in the 30-day window.
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": renewal_approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    let (status, body) = running
        .invoke(
            "compliance.exceptions_get",
            TOKEN,
            json!({"id": exception_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "expiring", "{body}");
    assert_eq!(output(&body)["approval_status"], "approved", "{body}");
    assert_eq!(
        output(&body)["approval_id"],
        renewal_approval_id.as_str(),
        "{body}"
    );
    assert_eq!(output(&body)["expires_on"], soon.as_str(), "{body}");

    // A date in the past computes `expired` (the row is never hidden).
    sqlx::query("UPDATE compliance_exception SET expires_on = CURRENT_DATE - 1 WHERE id = $1")
        .bind(uuid::Uuid::parse_str(&exception_id).expect("exception uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("move the expiry into the past");
    let (status, body) = running
        .invoke(
            "compliance.exceptions_get",
            TOKEN,
            json!({"id": exception_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "expired", "{body}");

    // Close by the owner/requester is refused.
    let if_match = format!("\"{renewed_version}\"");
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_close",
            TOKEN,
            json!({"id": exception_id, "closure_evidence": {"ref": "evidence/closure"}}),
            Some(if_match.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "exception_closure_requires_distinct_actor",
        "{refused}"
    );

    // A distinct actor with no evidence is refused.
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_close",
            support::REVIEWER,
            json!({"id": exception_id}),
            Some(if_match.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "closure_evidence_required",
        "{refused}"
    );

    // A distinct actor closes with evidence.
    let evidence = json!({"ref": "evidence/exception-closed", "note": "control restored"});
    let (status, body) = running
        .invoke(
            "compliance.exceptions_close",
            support::REVIEWER,
            json!({"id": exception_id, "closure_evidence": evidence}),
            Some(if_match.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "closed", "{body}");
    assert_eq!(output(&body)["closed_by"], reviewer.to_string(), "{body}");
    assert_eq!(output(&body)["closure_evidence"], evidence, "{body}");

    // The list filters by the computed status.
    let (status, body) = running
        .invoke(
            "compliance.exceptions_list",
            TOKEN,
            json!({"status": "closed"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("exceptions");
    assert_eq!(items.len(), 1, "{body}");
    assert_eq!(items[0]["id"], exception_id.as_str(), "{body}");
    assert_eq!(items[0]["status"], "closed", "{body}");
}

async fn request_medium_exception(
    running: &support::Running,
    owner: uuid::Uuid,
    expires_on: &str,
) -> Value {
    let (status, body) = running
        .invoke(
            "compliance.exceptions_request",
            TOKEN,
            json!({
                "accepting_owner_user_id": owner,
                "reason": "vendor patch pending",
                "compensating_control": "manual review each week",
                "risk_level": "medium",
                "expires_on": expires_on,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    output(&body).clone()
}

async fn request_high_exception(
    running: &support::Running,
    owner: uuid::Uuid,
    expires_on: &str,
    approval_id: Option<String>,
) -> (u16, Value) {
    let mut input = json!({
        "accepting_owner_user_id": owner,
        "reason": "high risk deviation for the quarter",
        "compensating_control": "daily manual review",
        "risk_level": "high",
        "expires_on": expires_on,
    });
    if let Some(approval_id) = approval_id {
        input["approval_id"] = json!(approval_id);
    }
    running
        .invoke(
            "compliance.exceptions_request",
            TOKEN,
            input,
            None,
            None,
            None,
        )
        .await
}

/// `@verify=COMP.4` — a rejected or voided approval leaves the exception in the terminal
/// `rejected` state; it never lingers as `open` and cannot be renewed or closed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rejected_and_voided_approvals_are_terminal_not_open() {
    let (pg, running, seeded) = fixture().await;
    let owner = seeded.user_id;
    let future = date_in(60);

    let created = request_medium_exception(&running, owner, &future).await;
    let exception_id = text(&created, "id");
    let approval_id = text(&created, "approval_id");

    // Rejecting the approval maps the exception to the terminal `rejected` status.
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "reject"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    let (status, body) = running
        .invoke(
            "compliance.exceptions_get",
            TOKEN,
            json!({"id": exception_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "rejected", "{body}");
    assert_eq!(output(&body)["approval_status"], "rejected", "{body}");

    // It is no longer listed as open.
    let (status, body) = running
        .invoke(
            "compliance.exceptions_list",
            TOKEN,
            json!({"status": "open"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !output(&body)["items"]
            .as_array()
            .expect("open exceptions")
            .iter()
            .any(|row| row["id"] == exception_id.as_str()),
        "a rejected exception lingered as open: {body}"
    );
    let (status, body) = running
        .invoke(
            "compliance.exceptions_list",
            TOKEN,
            json!({"status": "rejected"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        output(&body)["items"]
            .as_array()
            .expect("rejected exceptions")
            .iter()
            .any(|row| row["id"] == exception_id.as_str()),
        "the rejected exception is listed under rejected: {body}"
    );

    // A terminal rejected exception cannot be renewed or closed.
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_renew",
            TOKEN,
            json!({"id": exception_id, "expires_on": date_in(90)}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "exception_closed", "{refused}");
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_close",
            support::REVIEWER,
            json!({"id": exception_id, "closure_evidence": {"ref": "evidence/close"}}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "exception_closed", "{refused}");

    // A voided approval is terminal in the same way.
    let second = request_medium_exception(&running, owner, &future).await;
    let second_id = text(&second, "id");
    let second_approval = text(&second, "approval_id");
    sqlx::query("UPDATE approval SET status = 'voided' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(uuid::Uuid::parse_str(&second_approval).expect("approval uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("void the approval");
    let (status, body) = running
        .invoke(
            "compliance.exceptions_get",
            TOKEN,
            json!({"id": second_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "rejected", "{body}");
    assert_eq!(output(&body)["approval_status"], "voided", "{body}");
}

/// `@verify=COMP.4` — a high or critical risk exception requires an approved board or gate
/// decision, both when requested and when renewed (a fresh decision each time).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn high_risk_exception_requires_board_gate_approval() {
    let (pg, running, seeded) = fixture().await;
    let owner = seeded.user_id;
    let future = date_in(60);

    // No board decision is refused.
    let (status, refused) = request_high_exception(&running, owner, &future, None).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "board_approval_required", "{refused}");

    // A plain approved `compliance_exception` approval is not a board decision.
    let plain_approval: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, 'compliance_exception', 'gate', 'approved', 1, $2, '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the plain exception approval");
    let (status, refused) =
        request_high_exception(&running, owner, &future, Some(plain_approval.to_string())).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "board_approval_invalid", "{refused}");

    // A pending board decision is not approved.
    let pending_board: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, 'architecture_board', 'gate', 'pending', 1, $2, '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the pending board approval");
    let (status, refused) =
        request_high_exception(&running, owner, &future, Some(pending_board.to_string())).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "board_approval_invalid", "{refused}");

    // An approved board-gate decision activates the exception.
    let board_approval: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, 'architecture_board', 'gate', 'approved', 1, $2, '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the approved board approval");
    let (status, body) =
        request_high_exception(&running, owner, &future, Some(board_approval.to_string())).await;
    assert_eq!(status, 201, "{body}");
    let high = output(&body);
    let exception_id = text(high, "id");
    assert_eq!(high["status"], "active", "{body}");
    assert_eq!(high["approval_status"], "approved", "{body}");
    assert_eq!(high["approval_id"], board_approval.to_string(), "{body}");

    // The computed status refuses a high-risk row whose approval is not a board gate.
    let guarded_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_exception
             (tenant_id, accepting_owner_user_id, requested_by, reason, compensating_control,
              risk_level, expires_on, status, approval_id)
         VALUES ($1, $2, $2, 'guarded', 'manual', 'critical', CURRENT_DATE + 45, 'active', $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .bind(plain_approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the guarded exception");
    let (status, body) = running
        .invoke(
            "compliance.exceptions_get",
            TOKEN,
            json!({"id": guarded_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["status"],
        "open",
        "a high-risk exception without a board gate must not read active: {body}"
    );

    // Renewal refuses the old decision and requires a fresh approved board decision.
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_renew",
            TOKEN,
            json!({"id": exception_id, "expires_on": date_in(90)}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "board_approval_required", "{refused}");
    let (status, refused) = running
        .invoke(
            "compliance.exceptions_renew",
            TOKEN,
            json!({
                "id": exception_id,
                "expires_on": date_in(90),
                "approval_id": board_approval.to_string(),
            }),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "board_approval_invalid", "{refused}");

    let fresh_board: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, 'design_board', 'gate', 'approved', 1, $2, '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the fresh board approval");
    let (status, body) = running
        .invoke(
            "compliance.exceptions_renew",
            TOKEN,
            json!({
                "id": exception_id,
                "expires_on": date_in(45),
                "approval_id": fresh_board.to_string(),
            }),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "active", "{body}");
    assert_eq!(output(&body)["approval_status"], "approved", "{body}");
    assert_eq!(
        output(&body)["approval_id"],
        fresh_board.to_string(),
        "{body}"
    );
    assert_eq!(output(&body)["version"], 2, "{body}");
}

/// `@verify=COMP.4` — a high or critical risk exception's board decision is bound to the
/// exception's project or programme; an unrelated or unbound approval is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn high_risk_board_approval_is_bound_to_exception_scope() {
    let (pg, running, seeded) = fixture().await;
    let owner = seeded.user_id;
    let future = date_in(60);
    let programme: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Exception scope programme') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme");
    let other_programme: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Unrelated programme') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the other programme");
    let mut projects = Vec::new();
    for (key, programme_id) in [
        ("SCOPE-1", programme),
        ("SCOPE-2", programme),
        ("OTHER-1", other_programme),
    ] {
        let id: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, $2, $2, $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(key)
        .bind(programme_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the project");
        projects.push(id);
    }
    let (project, sibling_project, unrelated_project) = (projects[0], projects[1], projects[2]);

    async fn board_approval(
        pg: &support::Pg,
        seeded: &support::Seeded,
        project: Option<uuid::Uuid>,
    ) -> uuid::Uuid {
        sqlx::query_scalar(
            "INSERT INTO approval
                 (tenant_id, project_id, gate, kind, status, required_decisions, requested_by, meta)
             VALUES ($1, $2, 'architecture_board', 'gate', 'approved', 1, $3, '{}'::jsonb)
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(project)
        .bind(seeded.user_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the board approval")
    }

    async fn request_scoped(
        running: &support::Running,
        owner: uuid::Uuid,
        project: uuid::Uuid,
        expires_on: &str,
        approval_id: uuid::Uuid,
    ) -> (u16, Value) {
        running
            .invoke(
                "compliance.exceptions_request",
                TOKEN,
                json!({
                    "project_id": project,
                    "accepting_owner_user_id": owner,
                    "reason": "high risk deviation for the quarter",
                    "compensating_control": "daily manual review",
                    "risk_level": "high",
                    "expires_on": expires_on,
                    "approval_id": approval_id.to_string(),
                }),
                None,
                None,
                None,
            )
            .await
    }

    // An approval bound to another project of the same programme matches the programme scope.
    let sibling_board = board_approval(&pg, &seeded, Some(sibling_project)).await;
    let (status, body) = request_scoped(&running, owner, project, &future, sibling_board).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(
        output(&body)["project_id"],
        json!(project.to_string()),
        "{body}"
    );
    assert_eq!(output(&body)["status"], "active", "{body}");

    // An approval bound to an unrelated project is refused.
    let unrelated_board = board_approval(&pg, &seeded, Some(unrelated_project)).await;
    let (status, refused) =
        request_scoped(&running, owner, project, &future, unrelated_board).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "board_approval_invalid", "{refused}");

    // A tenant-level approval is not bound to a project-scoped exception.
    let tenant_board = board_approval(&pg, &seeded, None).await;
    let (status, refused) = request_scoped(&running, owner, project, &future, tenant_board).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "board_approval_invalid", "{refused}");

    // An approval bound to the exception's own project is accepted.
    let project_board = board_approval(&pg, &seeded, Some(project)).await;
    let (status, body) = request_scoped(&running, owner, project, &future, project_board).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["status"], "active", "{body}");

    // A tenant-level exception still accepts a tenant-level board approval.
    let (status, body) =
        request_high_exception(&running, owner, &future, Some(tenant_board.to_string())).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["status"], "active", "{body}");
}

/// `@verify=COMP.4` — the `compliance_exception` gate policy is settable, and its quorum drives
/// the approval opened by the request.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compliance_exception_gate_policy_is_configurable() {
    let (pg, running, seeded) = fixture().await;
    let (status, body) = running
        .invoke(
            "approval_policies.set",
            TOKEN,
            json!({
                "action": "compliance_exception",
                "approval": "required",
                "self_approval": "forbidden",
                "required_decisions": 2,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["required_decisions"], 2, "{body}");

    let (status, body) = running
        .invoke(
            "approval_policies.get",
            TOKEN,
            json!({"action": "compliance_exception"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["required_decisions"], 2, "{body}");

    let (status, body) = running
        .invoke(
            "compliance.exceptions_request",
            TOKEN,
            json!({
                "accepting_owner_user_id": seeded.user_id,
                "reason": "policy-driven exception",
                "compensating_control": "manual review",
                "risk_level": "medium",
                "expires_on": date_in(60),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let approval_id = text(output(&body), "approval_id");
    let quorum: i32 = sqlx::query_scalar(
        "SELECT required_decisions FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(uuid::Uuid::parse_str(&approval_id).expect("approval uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the approval row");
    assert_eq!(
        quorum, 2,
        "the policy quorum drives the exception gate: {body}"
    );
}

/// Who decided an approval, as the record keeps it.
enum Decided {
    /// An account, stored as this kind of decider, with the route the decision came by.
    By(uuid::Uuid, &'static str, Value),
    /// A job's seat in the board's sitting, which names no account.
    ByASeat,
    /// This account, in the approval itself: the record carries no decision of its own.
    InTheApproval(uuid::Uuid),
}

/// An approved decision of a board gate at the tenant's level.
async fn board_decision(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    decided: &Decided,
) -> String {
    let recorded_by = match decided {
        Decided::InTheApproval(account) => *account,
        _ => seeded.user_id,
    };
    let approval: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, requested_by)
         VALUES ($1, $2, 'gate', 'approved', 1, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .bind(recorded_by)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board's approval");
    match decided {
        Decided::By(account, kind, via) => {
            sqlx::query(
                "INSERT INTO approval_decision
                     (tenant_id, approval_id, approver_id, decision, decided_by_kind, via)
                 VALUES ($1, $2, $3, 'approve', $4, $5)",
            )
            .bind(seeded.tenant_id)
            .bind(approval)
            .bind(account)
            .bind(kind)
            .bind(via)
            .execute(&pg.super_pool)
            .await
            .expect("insert the decision");
        }
        Decided::ByASeat => {
            // No reader here needs the seat's job binding, so the row is stored without it.
            let mut tx = pg.super_pool.begin().await.expect("begin");
            sqlx::query("SET LOCAL session_replication_role = replica")
                .execute(&mut *tx)
                .await
                .expect("store the row without its binding");
            sqlx::query(
                "INSERT INTO approval_decision
                     (tenant_id, approval_id, job_binding_id, participant_kind, decision,
                      decided_by_kind, via)
                 VALUES ($1, $2, $3, 'job', 'approve', 'agent', $4)",
            )
            .bind(seeded.tenant_id)
            .bind(approval)
            .bind(uuid::Uuid::now_v7())
            .bind(json!({"surface": "meeting", "channel": "web"}))
            .execute(&mut *tx)
            .await
            .expect("insert the seat's decision");
            tx.commit().await.expect("commit");
        }
        Decided::InTheApproval(_) => {}
    }
    approval.to_string()
}

/// Decisions that are neither a person's, nor under a delegation, nor a seat's in the sitting.
async fn decisions_of_machines(
    pg: &support::Pg,
    seeded: &support::Seeded,
) -> Vec<(&'static str, Decided)> {
    let (agent, _) = agent_account(pg, seeded, "role-agent").await;
    let (operated, _) = agent_operated_approver(pg, seeded).await;
    register(pg, "dev:reviewer", "service").await;
    let service = support::reviewer_id(pg).await;
    let web = || json!({"channel": "web"});
    vec![
        ("an agent", Decided::By(agent, "agent", web())),
        ("a service", Decided::By(service, "rule", web())),
        (
            "an account that an agent operates",
            Decided::By(operated, "human", web()),
        ),
        (
            "an agent, without a decision of its own",
            Decided::InTheApproval(agent),
        ),
    ]
}

/// A high risk exception relies on a board decision by a person, under a published delegation or
/// by the seats of the board's sitting. Another decision does not carry it, under any of the
/// board gates' names.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_high_risk_exception_is_requested_on_an_admissible_board_decision() {
    let (pg, running, seeded) = fixture().await;
    let future = date_in(60);
    for (what, decided) in decisions_of_machines(&pg, &seeded).await {
        for gate in ["architecture_board", "design_board", "board"] {
            let approval = board_decision(&pg, &seeded, gate, &decided).await;
            let (status, refused) =
                request_high_exception(&running, seeded.user_id, &future, Some(approval)).await;
            assert_eq!(status, 409, "{gate} by {what}: {refused}");
            assert_eq!(refused["type"], "board_approval_invalid", "{gate}: {what}");
        }
    }
}

/// A renewal reads the board decision it names by the same rule.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_high_risk_exception_is_renewed_on_an_admissible_board_decision() {
    let (pg, running, seeded) = fixture().await;
    let person = Decided::By(seeded.user_id, "human", json!({"channel": "web"}));
    let approval = board_decision(&pg, &seeded, "board", &person).await;
    let (status, body) =
        request_high_exception(&running, seeded.user_id, &date_in(60), Some(approval)).await;
    assert_eq!(status, 201, "{body}");
    let exception = text(output(&body), "id");
    let renew = async |approval: String| {
        running
            .invoke(
                "compliance.exceptions_renew",
                TOKEN,
                json!({"id": exception, "expires_on": date_in(45), "approval_id": approval}),
                Some("\"1\""),
                None,
                None,
            )
            .await
    };
    for (what, decided) in decisions_of_machines(&pg, &seeded).await {
        let approval = board_decision(&pg, &seeded, "design_board", &decided).await;
        let (status, refused) = renew(approval).await;
        assert_eq!(status, 409, "{what}: {refused}");
        assert_eq!(refused["type"], "board_approval_invalid", "{what}");
    }
    let (status, body) = renew(board_decision(&pg, &seeded, "design_board", &person).await).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["version"], 2, "{body}");
}

/// The decisions a board takes carry the exception: a person's, a machine's under the published
/// delegation it names, and those of the seats in its sitting.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_decisions_of_a_board_carry_a_high_risk_exception() {
    // The delegation is published in a project, whose board needs the catalogue.
    let (pg, running, seeded) = support::close::fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let future = date_in(60);
    register(&pg, "dev:reviewer", "service").await;
    let service = support::reviewer_id(&pg).await;
    let under = json!({"channel": "web", "delegation_ref": delegation});
    let mut approvals = Vec::new();
    for decided in [
        Decided::By(seeded.user_id, "human", json!({"channel": "web"})),
        Decided::By(service, "rule", under),
        Decided::ByASeat,
        Decided::InTheApproval(seeded.user_id),
    ] {
        approvals.push(board_decision(&pg, &seeded, "architecture_board", &decided).await);
    }
    // The same through the board's own route.
    grant_agents(&pg, &seeded, &["architecture.board_decide"]).await;
    let body_id = support::close::board(&pg, seeded.tenant_id).await;
    for (login, delegated) in [(TOKEN, false), ("dev:reviewer", true)] {
        let mut input = json!({
            "body_id": body_id, "decision": "approved", "subject_kind": "board",
            "evidence": {"deviation": "the exception of the quarter"},
        });
        if delegated {
            input["delegation_ref"] = json!(delegation);
        }
        let (status, body) = running
            .invoke("architecture.board_decide", login, input, None, None, None)
            .await;
        assert_eq!(status, 201, "{login}: {body}");
        approvals.push(text(output(&body), "approval_id"));
    }
    for (position, approval) in approvals.into_iter().enumerate() {
        let (status, body) =
            request_high_exception(&running, seeded.user_id, &future, Some(approval)).await;
        assert_eq!(status, 201, "decision {position}: {body}");
        assert_eq!(output(&body)["status"], "active", "{position}: {body}");
    }
}
