#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-14 Board lifecycle acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-14-1 open_draft_with_charter
//! @verify=proc-PR-ARCH-14-2 draft_cannot_govern
//! @verify=proc-PR-ARCH-14-3 convene_and_sit
//! @verify=proc-PR-ARCH-14-4 delegated_decision_and_edit_refusal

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

struct BoardContext {
    project: String,
    active_list_id: Uuid,
    card: Value,
}

async fn seed_cards(f: &arch::Fixture) {
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);
}

async fn board_context(f: &arch::Fixture, card_name: &str) -> BoardContext {
    seed_cards(f).await;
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
    let active_list_id = uuid_of(&lane["list"], "id");
    let card = arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": active_list_id,
            "name": card_name,
            "card_type_code": "feature",
        }),
        None,
    )
    .await;
    BoardContext {
        project,
        active_list_id,
        card,
    }
}

async fn open_body(f: &arch::Fixture, key: &str, with_policy: bool) -> Value {
    // A sitting's convener authority requires the convening principal to be named in the body's
    // members; a position-only member list is valid for a board that never convenes a meeting.
    let members = if with_policy {
        json!([
            {
                "user_id": f.seeded.user_id.to_string(),
                "role": "chief architect",
            },
            { "role": "programme architect" },
        ])
    } else {
        json!([{ "role": "chief architect" }, { "role": "programme architect" }])
    };
    let mut input = json!({
        "kind": "architecture_board",
        "key": key,
        "name": format!("{key} board"),
        "charter": "Govern the architecture lifecycle under the adopted charter",
        "commissioning_authority": "P0 programme board",
        "decision_limits": { "spend": "none", "scope": "phase gates" },
        "members": members,
    });
    if with_policy {
        input["meeting_type_key"] = json!(key);
    }
    arch::created(&f.running, "architecture.board_open", input, None).await
}

async fn schedule_policy(f: &arch::Fixture, list_id: Uuid, key: &str) {
    arch::created(
        &f.running,
        "meetings.schedule",
        json!({
            "title": format!("Meeting type policy for {key}"),
            "description": "Sitting policy for the board",
            "list_id": list_id,
            "meeting_type_key": key,
            "policy": {
                "name": "Board",
                "decision_rule": "majority",
                "quorum": 1,
                "agenda_sources": [],
                "required_participation": [],
                "evidence_minimum": 0
            },
            "convener_kind": "app_user",
            "convener_id": f.seeded.user_id,
        }),
        None,
    )
    .await;
}

/// proc-PR-ARCH-14-1 — a governance body opens as a draft row carrying its charter and members.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_draft_with_charter() {
    let f = arch::fixture().await;
    let ctx = board_context(&f, "PR-ARCH-14 draft card").await;

    let board = open_body(&f, "lifecycle-board", false).await;
    let board_id = text(&board, "id");
    assert_eq!(text(&board, "status"), "draft", "{board}");
    assert_eq!(text(&board, "kind"), "architecture_board");
    assert_eq!(
        text(&board, "charter"),
        "Govern the architecture lifecycle under the adopted charter"
    );
    assert_eq!(
        text(&board, "commissioning_authority"),
        "P0 programme board"
    );
    let members = board["members"].as_array().expect("members");
    assert_eq!(members.len(), 2, "{board}");
    assert!(
        members
            .iter()
            .all(|member| member["role"].is_string() && member.get("user_id").is_none()),
        "members name positions, never named persons: {board}"
    );

    let read = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "key": "lifecycle-board" }),
        None,
    )
    .await;
    assert_eq!(text(&read, "id"), board_id);
    assert_eq!(text(&read, "status"), "draft");
    let listed = arch::ok(
        &f.running,
        "architecture.board_list",
        json!({ "kind": "architecture_board" }),
        None,
    )
    .await;
    assert!(
        listed["items"]
            .as_array()
            .expect("board_list items")
            .iter()
            .any(|row| row["id"] == board_id.as_str() && row["status"] == "draft"),
        "board_list reads the draft row: {listed}"
    );

    // A second open by key returns the row and does not overwrite its charter.
    let reopened = arch::created(
        &f.running,
        "architecture.board_open",
        json!({
            "kind": "architecture_board",
            "key": "lifecycle-board",
            "name": "Lifecycle Board renamed",
            "charter": "A different charter must not overwrite the recorded one",
            "commissioning_authority": "Another authority",
            "decision_limits": { "spend": "none" },
            "members": [{ "role": "replacement" }],
        }),
        None,
    )
    .await;
    assert_eq!(text(&reopened, "id"), board_id, "{reopened}");
    assert_eq!(
        text(&reopened, "charter"),
        "Govern the architecture lifecycle under the adopted charter",
        "a second open does not overwrite the charter: {reopened}"
    );
    assert_eq!(text(&ctx.card, "card_type_code"), "feature");
    assert!(!ctx.project.is_empty());
}

/// proc-PR-ARCH-14-2 — a draft body cannot govern or go live without its own approved decision.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn draft_cannot_govern() {
    let f = arch::fixture().await;
    let board = open_body(&f, "draft-only-board", false).await;
    let board_id = text(&board, "id");
    let version = board["version"].as_i64().unwrap_or(1);

    // A direct status patch to active is refused.
    let (status, refused) = arch::call(
        &f.running,
        "governance.bodies_update",
        json!({ "id": board_id, "status": "active" }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(
        status, 409,
        "a draft body cannot be patched active: {refused}"
    );
    assert_eq!(
        text(&refused, "type"),
        "body_activation_requires_board_decision",
        "{refused}"
    );

    // A draft body cannot decide a subject (a contract request it cannot pretend to own).
    let project = arch::project(&f.running, "delivery").await;
    let contract = arch::request_contract(&f.running, &project, "delivery_contract", "f").await;
    let contract_id = arch::id_of(&contract);
    let (status, refused) = arch::call(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
            "decision": "approved",
            "evidence": { "contract": contract_id },
            "subject_kind": "contract",
            "subject_id": contract_id,
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "a draft body cannot decide a subject: {refused}"
    );
    assert!(
        text(&refused, "detail").contains("not active"),
        "the refusal says the body is not active: {refused}"
    );
    let read = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "id": board_id }),
        None,
    )
    .await;
    assert_eq!(
        text(&read, "status"),
        "draft",
        "the body stays draft: {read}"
    );

    // A self-approval with an empty charter, authority or members is refused.
    let empty = arch::created(
        &f.running,
        "architecture.board_open",
        json!({
            "kind": "design_board",
            "key": "empty-board",
            "name": "Empty board",
            "charter": "",
            "commissioning_authority": "",
            "decision_limits": {},
            "members": [],
        }),
        None,
    )
    .await;
    let empty_id = text(&empty, "id");
    let (status, refused) = arch::call(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": empty_id,
            "decision": "approved",
            "evidence": { "charter": "none" },
            "subject_kind": "board",
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "an empty-charter self approval is refused: {refused}"
    );
    let empty_read = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "id": empty_id }),
        None,
    )
    .await;
    assert_eq!(text(&empty_read, "status"), "draft");
    assert!(!contract_id.is_empty());
}

/// proc-PR-ARCH-14-3 — the body's own approved board decision convenes it and a sitting
/// decides an item.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn convene_and_sit() {
    let f = arch::fixture().await;
    let ctx = board_context(&f, "PR-ARCH-14 sitting card").await;
    schedule_policy(&f, ctx.active_list_id, "sitting_board").await;

    let board = open_body(&f, "sitting_board", true).await;
    let board_id = text(&board, "id");
    assert_eq!(text(&board, "status"), "draft");
    let decision = arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
            "decision": "approved",
            "evidence": { "charter": "convene the board" },
            "subject_kind": "board",
        }),
        None,
    )
    .await;
    assert!(decision["approval_id"].is_string(), "{decision}");
    let active = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "id": board_id }),
        None,
    )
    .await;
    assert_eq!(text(&active, "status"), "active", "{active}");

    let contract = arch::request_contract(&f.running, &ctx.project, "delivery_contract", "f").await;
    let contract_id = arch::id_of(&contract);
    let sitting = arch::created(
        &f.running,
        "architecture.board_sit_open",
        json!({
            "body_id": board_id,
            "subject_kind": "contract",
            "subject_id": contract_id,
            "list_id": ctx.active_list_id,
            "evidence": [{ "kind": "document", "ref": "charter" }],
        }),
        None,
    )
    .await;
    let meeting_id = text(&sitting, "meeting_id");
    let approval_id = text(&sitting, "approval_id");

    let reviewer = support::reviewer_id(&f.pg).await;
    arch::created(
        &f.running,
        "meetings.invite",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": reviewer,
            "seat": "chair",
        }),
        None,
    )
    .await;
    let (status, responded) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "meetings.respond",
        json!({ "meeting_id": meeting_id, "response": "accepted" }),
        None,
    )
    .await;
    assert_eq!(status, 200, "the chair accepts: {responded}");
    assert_eq!(text(&responded, "response_state"), "accepted");

    let detail = arch::ok(
        &f.running,
        "meetings.get",
        json!({ "meeting_id": meeting_id }),
        None,
    )
    .await;
    let item_id = text(
        detail["agenda"]
            .as_array()
            .expect("meeting agenda")
            .first()
            .expect("the sitting agenda item"),
        "id",
    );
    let (status, position) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
            "participant_kind": "app_user",
            "participant_id": reviewer,
            "stance": "approve",
            "rationale": "the contract is approved by the sitting",
            "conditions": [],
            "surface": "web",
        }),
        None,
    )
    .await;
    assert_eq!(status, 201, "the chair records their position: {position}");
    let result = arch::ok(
        &f.running,
        "architecture.board_sit_decide",
        json!({
            "body_id": board_id,
            "meeting_id": meeting_id,
            "agenda_item_id": item_id,
        }),
        None,
    )
    .await;
    assert_eq!(text(&result, "approval_status"), "approved", "{result}");
    assert_eq!(
        text(&result, "approval_id"),
        approval_id,
        "the sitting decides its subject approval: {result}"
    );
    assert!(
        result["decisions_written"].as_u64().unwrap_or(0) >= 1,
        "one decision per qualifying seat: {result}"
    );
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&approval_id).expect("approval id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count sitting decisions");
    assert_eq!(rows, 1, "one decision row per qualifying seat");
}

/// proc-PR-ARCH-14-4 — an active body records a delegated subject decision and cannot be
/// edited behind its back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn delegated_decision_and_edit_refusal() {
    let f = arch::fixture().await;
    let ctx = board_context(&f, "PR-ARCH-14 delegated card").await;
    let board = open_body(&f, "delegated-board", false).await;
    let board_id = text(&board, "id");
    arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
            "decision": "approved",
            "evidence": { "charter": "convene the board" },
            "subject_kind": "board",
        }),
        None,
    )
    .await;
    let active = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "id": board_id }),
        None,
    )
    .await;
    assert_eq!(text(&active, "status"), "active");
    let active_version = active["version"].as_i64().expect("board version");

    let contract = arch::request_contract(&f.running, &ctx.project, "delivery_contract", "f").await;
    let contract_id = arch::id_of(&contract);
    let decision = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
            "decision": "approved",
            "delegation_ref": f.delegation,
            "evidence": { "delegation_ref": f.delegation, "contract": contract_id },
            "subject_kind": "contract",
            "subject_id": contract_id,
        }),
        None,
    )
    .await;
    let approval_id = text(&decision, "approval_id");
    let delegated: Option<String> = sqlx::query_scalar(
        "SELECT via->>'delegation_ref' FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&approval_id).expect("approval id"))
    .fetch_optional(&f.pg.super_pool)
    .await
    .expect("read the delegated decision");
    assert_eq!(
        delegated.as_deref(),
        Some(f.delegation.as_str()),
        "the decision records its typed delegation authority"
    );

    // A delegation named only inside evidence is refused.
    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
            "decision": "approved",
            "evidence": { "delegation_ref": f.delegation },
            "subject_kind": "contract",
            "subject_id": contract_id,
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "evidence-only delegation is refused: {refused}"
    );
    assert_eq!(text(&refused, "type"), "delegation_ref_not_input");

    // An active body's charter, members and decision limits cannot be edited behind its back.
    for patch in [
        json!({ "id": board_id, "charter": "Amended behind the board" }),
        json!({ "id": board_id, "members": [{ "role": "replacement" }] }),
        json!({ "id": board_id, "decision_limits": { "spend": "unlimited" } }),
    ] {
        let (status, refused) = arch::call(
            &f.running,
            "governance.bodies_update",
            patch,
            Some(&format!("\"{active_version}\"")),
        )
        .await;
        assert_eq!(status, 409, "an active-body edit is refused: {refused}");
        assert_eq!(
            text(&refused, "type"),
            "active_body_edit_refused",
            "{refused}"
        );
    }

    let view = arch::ok(
        &f.running,
        "projects.get",
        json!({ "id": ctx.project }),
        None,
    )
    .await;
    let delivery_board_id = text(&view["boards"][0], "id");
    let board_view = arch::ok(
        &f.running,
        "boards.get",
        json!({ "id": delivery_board_id }),
        None,
    )
    .await;
    let waiting = board_view["lists"]
        .as_array()
        .expect("boards.get lists")
        .iter()
        .find(|row| row["list"]["kind"] == "waiting")
        .expect("waiting lane");
    let card = arch::ok(
        &f.running,
        "cards.get",
        json!({ "id": text(&ctx.card, "id") }),
        None,
    )
    .await;
    let card_version = card["card"]["version"].as_i64().expect("card version");
    let moved = arch::ok(
        &f.running,
        "cards.move",
        json!({
            "id": text(&ctx.card, "id"),
            "list_id": text(&waiting["list"], "id"),
        }),
        Some(&format!("\"{card_version}\"")),
    )
    .await;
    assert_eq!(text(&moved, "list_id"), text(&waiting["list"], "id"));
    assert_eq!(text(&active, "id"), board_id);
}
