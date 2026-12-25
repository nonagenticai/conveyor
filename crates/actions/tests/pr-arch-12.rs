#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-12 waiver and PDCA review calendar acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-12-1 plan_response_and_date
//! @verify=proc-PR-ARCH-12-2 record_waiver_fields_and_owner
//! @verify=proc-PR-ARCH-12-3 check_reassessment_and_risk
//! @verify=proc-PR-ARCH-12-4 owner_renew_or_close

use crate::arch;
use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn uuid_of(value: &Value, field: &str) -> Uuid {
    text(value, field).parse().expect("a uuid field")
}

struct WaiverContext {
    f: arch::Fixture,
    project: String,
    review_id: String,
    card: Value,
}

async fn seed_cards(f: &arch::Fixture) {
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);
}

async fn waiver_context(card_name: &str) -> WaiverContext {
    let f = arch::fixture().await;
    seed_cards(&f).await;
    let project = arch::project(&f.running, "delivery").await;
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let lane = board["lists"]
        .as_array()
        .expect("boards.get lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let card = arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": text(&lane["list"], "id"),
            "name": card_name,
            "card_type_code": "feature",
        }),
        None,
    )
    .await;
    let contract = arch::live_contract(&f, &project, "delivery_contract", "f").await;
    let review = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.reviews_record",
        json!({
            "project_id": project,
            "contract_id": contract,
            "level": "non_conformant",
            "delegation_ref": f.delegation,
            "findings": [{ "finding": "one deviation, accepted and waived" }],
            "evidence": { "ref": "phase G", "delegation_ref": f.delegation },
        }),
        None,
    )
    .await;
    WaiverContext {
        f,
        project,
        review_id: text(&review, "id"),
        card,
    }
}

async fn calendar_stage(f: &arch::Fixture, waiver_id: &str) -> (String, String, i64) {
    sqlx::query_as::<_, (String, String, i64)>(
        "SELECT pdca_stage, status, version FROM architecture_review_calendar
          WHERE tenant_id = $1 AND waiver_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(waiver_id.parse::<Uuid>().expect("waiver id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the stored review-calendar row")
}

async fn waiting_lane(f: &arch::Fixture, project: &str) -> String {
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    board["lists"]
        .as_array()
        .expect("boards.get lists")
        .iter()
        .find(|row| row["list"]["kind"] == "waiting")
        .map(|row| text(&row["list"], "id"))
        .unwrap_or_else(|| panic!("no waiting lane in {board}"))
}

/// proc-PR-ARCH-12-1 — the deviation is reviewed and a response with a reassessment date is
/// planned.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plan_response_and_date() {
    let fx = waiver_context("PR-ARCH-12 plan card").await;
    let f = &fx.f;
    let read = arch::ok(
        &f.running,
        "architecture.reviews_get",
        json!({ "id": fx.review_id }),
        None,
    )
    .await;
    assert_eq!(text(&read, "level"), "non_conformant", "{read}");
    let listed = arch::ok(
        &f.running,
        "architecture.reviews_list",
        json!({ "project_id": fx.project }),
        None,
    )
    .await;
    assert_eq!(listed["items"].as_array().map(Vec::len), Some(1));
    let risks = arch::ok(
        &f.running,
        "risks.dashboard",
        json!({ "project_id": fx.project }),
        None,
    )
    .await;
    assert!(risks["totals"]["total"].as_i64().is_some(), "{risks}");

    let waiver = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "owner_user_id": f.owner,
            "reason": "waive: accepted for a defined period",
            "cost_impact": "one sprint",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    let waiver_id = text(&waiver, "id");
    assert_eq!(text(&waiver, "status"), "active", "{waiver}");
    assert!(
        text(&waiver, "reason").starts_with("waive:"),
        "the plan names the chosen response: {waiver}"
    );
    assert!(
        waiver["reassessment_at"].is_string(),
        "the plan schedules a reassessment date: {waiver}"
    );
    let (stage, status, version) = calendar_stage(f, &waiver_id).await;
    assert_eq!(stage, "do", "the stored calendar is at PDCA stage do");
    assert_eq!(status, "active");
    assert_eq!(version, 2, "plan then do were stored");

    let stages: Vec<String> = sqlx::query_scalar(
        "SELECT payload->>'pdca_stage' FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'architecture_waiver'
            AND aggregate_id = $2
          ORDER BY seq",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&waiver_id).expect("waiver id"))
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("read the waiver lifecycle events");
    assert_eq!(
        stages,
        vec!["plan", "do"],
        "the plan then do stages are stored"
    );
}

/// proc-PR-ARCH-12-2 — the waiver is recorded with a distinct accepting owner and complete
/// fields.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn record_waiver_fields_and_owner() {
    let fx = waiver_context("PR-ARCH-12 fields card").await;
    let f = &fx.f;
    let reviewer = support::reviewer_id(&f.pg).await;

    let (status, refused) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "reason": "no owner named",
            "cost_impact": "none",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "an accepting owner is required: {refused}");

    let (status, refused) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "owner_user_id": f.owner,
            "reason": "no reassessment date",
            "cost_impact": "none",
            "risk_impact": "low",
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 422,
        "a future reassessment date is required: {refused}"
    );

    let (status, refused) = arch::call(
        &f.running,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "owner_user_id": f.owner,
            "reason": "the requester tries to waive",
            "cost_impact": "none",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "the requester cannot waive: {refused}");
    assert_eq!(text(&refused, "type"), "requester_is_waiver_owner");

    let (status, refused) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "owner_user_id": reviewer,
            "reason": "the reviewer cannot be the accepting owner",
            "cost_impact": "none",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "the reviewer cannot be the owner: {refused}");
    assert_eq!(text(&refused, "type"), "reviewer_is_waiver_owner");

    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "owner_user_id": f.owner,
            "reason": "the reviewer cannot waive its own finding",
            "cost_impact": "none",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "the reviewer cannot waive: {refused}");
    assert_eq!(text(&refused, "type"), "reviewer_is_waiver_owner");

    let waiver = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "owner_user_id": f.owner,
            "reason": "accepted for this delivery",
            "cost_impact": "one sprint",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    let waiver_id = text(&waiver, "id");
    assert_eq!(text(&waiver, "owner_user_id"), f.owner.to_string());
    assert_eq!(text(&waiver, "reason"), "accepted for this delivery");
    assert_eq!(text(&waiver, "cost_impact"), "one sprint");
    assert_eq!(text(&waiver, "risk_impact"), "low");
    assert_eq!(text(&waiver, "status"), "active");
    assert!(waiver["reassessment_at"].is_string());

    let page = arch::ok(
        &f.running,
        "architecture.waivers_list",
        json!({ "project_id": fx.project }),
        None,
    )
    .await;
    let row = page["items"]
        .as_array()
        .expect("waivers")
        .iter()
        .find(|row| row["id"] == waiver_id.as_str())
        .expect("the recorded waiver is listed");
    assert_eq!(text(row, "owner_user_id"), f.owner.to_string());
    assert_eq!(text(row, "status"), "active");
}

/// proc-PR-ARCH-12-3 — the reassessment check reads the waiver and the risk register.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn check_reassessment_and_risk() {
    let fx = waiver_context("PR-ARCH-12 check card").await;
    let f = &fx.f;

    let lapsed = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "owner_user_id": f.owner,
            "reason": "accepted for the pilot",
            "cost_impact": "none",
            "risk_impact": "low",
            "reassessment_at": "2020-01-01T00:00:00Z",
        }),
        None,
    )
    .await;
    let lapsed_id = text(&lapsed, "id");
    let page = arch::ok(
        &f.running,
        "architecture.waivers_list",
        json!({ "project_id": fx.project }),
        None,
    )
    .await;
    let row = page["items"]
        .as_array()
        .expect("waivers")
        .iter()
        .find(|row| row["id"] == lapsed_id.as_str())
        .expect("a lapsed waiver is returned, never hidden");
    assert_eq!(text(row, "status"), "expired", "{page}");
    let expired = arch::ok(
        &f.running,
        "architecture.waivers_list",
        json!({ "project_id": fx.project, "status": "expired" }),
        None,
    )
    .await;
    assert_eq!(
        expired["items"].as_array().map(Vec::len),
        Some(1),
        "{expired}"
    );

    let risks = arch::ok(
        &f.running,
        "risks.dashboard",
        json!({ "project_id": fx.project }),
        None,
    )
    .await;
    assert!(risks["risks"].is_array(), "{risks}");

    let active = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "owner_user_id": f.owner,
            "reason": "accepted until the next release",
            "cost_impact": "one sprint",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    let active_id = text(&active, "id");
    let (status, renewed) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.waivers_renew",
        json!({
            "id": active_id,
            "reassessment_at": "2028-06-30T00:00:00Z",
        }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 200, "the owner renews: {renewed}");
    assert_eq!(text(&renewed, "status"), "active", "{renewed}");
    assert_eq!(text(&renewed, "reassessment_at"), "2028-06-30T00:00:00Z");
    let (stage, status, version) = calendar_stage(f, &active_id).await;
    assert_eq!(
        stage, "check",
        "renewal advances the stored calendar to check"
    );
    assert_eq!(status, "active");
    assert_eq!(version, 3, "plan, do and check were stored");
}

/// proc-PR-ARCH-12-4 — only the accepting owner renews or closes the waiver.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn owner_renew_or_close() {
    let fx = waiver_context("PR-ARCH-12 owner card").await;
    let f = &fx.f;
    let waiver = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": fx.review_id,
            "owner_user_id": f.owner,
            "reason": "accepted until the next release",
            "cost_impact": "one sprint",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    let waiver_id = text(&waiver, "id");

    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.waivers_renew",
        json!({
            "id": waiver_id,
            "reassessment_at": "2028-06-30T00:00:00Z",
        }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 409, "a non-owner cannot renew: {refused}");
    assert_eq!(text(&refused, "type"), "waiver_owner_required");

    let (status, renewed) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.waivers_renew",
        json!({
            "id": waiver_id,
            "reassessment_at": "2028-06-30T00:00:00Z",
        }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 200, "the owner renews: {renewed}");
    assert_eq!(text(&renewed, "status"), "active", "{renewed}");
    assert_eq!(renewed["version"].as_i64(), Some(2), "{renewed}");

    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.waivers_close",
        json!({
            "id": waiver_id,
            "closure_evidence": { "ref": "evidence/waiver-close" },
        }),
        Some("\"2\""),
    )
    .await;
    assert_eq!(status, 409, "a non-owner cannot close: {refused}");
    assert_eq!(text(&refused, "type"), "waiver_owner_required");

    let (status, refused) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.waivers_close",
        json!({ "id": waiver_id }),
        Some("\"2\""),
    )
    .await;
    assert_eq!(status, 422, "closing needs closure evidence: {refused}");

    let evidence = json!({
        "ref": "evidence/waiver-closed",
        "verified": "the deviation was removed from the delivery contract",
    });
    let (status, closed) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.waivers_close",
        json!({ "id": waiver_id, "closure_evidence": evidence }),
        Some("\"2\""),
    )
    .await;
    assert_eq!(status, 200, "the owner closes with evidence: {closed}");
    assert_eq!(text(&closed, "status"), "closed", "{closed}");
    assert_eq!(text(&closed, "closed_by"), f.owner.to_string());
    assert_eq!(closed["closure_evidence"], evidence);
    assert_eq!(closed["version"].as_i64(), Some(3), "{closed}");

    let (stage, status, version) = calendar_stage(f, &waiver_id).await;
    assert_eq!(stage, "act", "closure stores the calendar at stage act");
    assert_eq!(status, "completed");
    assert_eq!(version, 4);
    let dashboard = arch::ok(
        &f.running,
        "governance.dashboard",
        json!({ "project_id": fx.project }),
        None,
    )
    .await;
    let completed = dashboard["commitments"]["items"]
        .as_array()
        .expect("governance dashboard commitments")
        .iter()
        .find(|row| row["subject_kind"] == "review_calendar" && row["status"] == "completed")
        .expect("the completed calendar row remains readable in the tenant");
    assert!(
        text(completed, "title").contains("[act]"),
        "the closed calendar row stores stage act: {dashboard}"
    );

    let waiting = waiting_lane(f, &fx.project).await;
    let card = arch::ok(
        &f.running,
        "cards.get",
        json!({ "id": text(&fx.card, "id") }),
        None,
    )
    .await;
    let version = card["card"]["version"].as_i64().expect("card version");
    let moved = arch::ok(
        &f.running,
        "cards.move",
        json!({ "id": text(&fx.card, "id"), "list_id": waiting }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(text(&moved, "list_id"), waiting);
    assert!(!uuid_of(&fx.card, "id").is_nil());
}
