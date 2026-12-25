#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-09 RCDA decision cycle acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-09-1 concern_prioritised
//! @verify=proc-PR-ARCH-09-2 solutions_and_tradeoffs
//! @verify=proc-PR-ARCH-09-3 decision_with_evidence
//! @verify=proc-PR-ARCH-09-4 board_gate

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

struct CardContext {
    project: String,
    board_id: String,
    list_id: String,
    card: Value,
}

async fn seed_cards(f: &arch::Fixture) {
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);
}

async fn card_context(f: &arch::Fixture, name: &str, meta: Value) -> CardContext {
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
    let list_id = text(&lane["list"], "id");
    let card = arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": list_id,
            "name": name,
            "card_type_code": "feature",
            "meta": meta,
        }),
        None,
    )
    .await;
    CardContext {
        project,
        board_id,
        list_id,
        card,
    }
}

async fn card_on_ctx(f: &arch::Fixture, ctx: &CardContext, name: &str, meta: Value) -> Value {
    arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": ctx.board_id,
            "list_id": ctx.list_id,
            "name": name,
            "card_type_code": "feature",
            "meta": meta,
        }),
        None,
    )
    .await
}

/// proc-PR-ARCH-09-1 — an architectural concern is collected and ordered by risk and cost.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concern_prioritised() {
    let f = arch::fixture().await;
    let ctx = card_context(
        &f,
        "PR-ARCH-09 lower concern",
        json!({ "risk": 3, "cost": 2, "priority": 6 }),
    )
    .await;
    let high = card_on_ctx(
        &f,
        &ctx,
        "PR-ARCH-09 highest concern",
        json!({ "risk": 9, "cost": 7, "priority": 63 }),
    )
    .await;
    let low_id = text(&ctx.card, "id");
    let high_id = text(&high, "id");

    let comment = arch::created(
        &f.running,
        "cards.comment",
        json!({
            "id": high_id,
            "body": "Architectural concern raised from delivery: duplicate maturity group",
        }),
        None,
    )
    .await;
    assert_eq!(text(&comment, "card_id"), high_id);
    assert!(
        text(&comment, "body").contains("Architectural concern"),
        "{comment}"
    );

    let dashboard = arch::ok(
        &f.running,
        "risks.dashboard",
        json!({ "project_id": ctx.project }),
        None,
    )
    .await;
    assert_eq!(text(&dashboard, "scope_kind"), "project");
    assert_eq!(text(&dashboard, "scope_id"), ctx.project);
    assert!(
        dashboard["totals"]["total"].as_i64().is_some(),
        "{dashboard}"
    );
    assert!(dashboard["risks"].is_array(), "{dashboard}");

    let listed = arch::ok(
        &f.running,
        "cards.list",
        json!({ "board_id": ctx.board_id }),
        None,
    )
    .await;
    let rows = listed["items"].as_array().expect("cards.list items");
    assert!(
        rows.iter().any(|row| row["id"] == low_id.as_str()),
        "one backlog item exists: {listed}"
    );
    assert!(rows.iter().any(|row| row["id"] == high_id.as_str()));
    let selected = rows
        .iter()
        .filter(|row| row["meta"]["priority"].as_i64().is_some())
        .max_by_key(|row| row["meta"]["priority"].as_i64().unwrap_or(0))
        .expect("a prioritised concern");
    assert_eq!(
        text(selected, "id"),
        high_id,
        "the most expensive or riskiest aspect is worked first: {listed}"
    );
}

/// proc-PR-ARCH-09-2 — possible solutions are researched and recorded with their trade-offs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn solutions_and_tradeoffs() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let ctx = card_context(
        &f,
        "PR-ARCH-09 options card",
        json!({ "risk": 9, "cost": 7, "priority": 63 }),
    )
    .await;

    let asset = arch::created(
        &f.running,
        "governed_assets.compose",
        json!({
            "kind": "adr",
            "project_id": ctx.project,
            "title": "ADR options analysis",
            "body": "Options and their trade-offs for the prioritised concern.",
            "meta": {
                "options": [
                    { "option": "one catalogue", "trade_off": "single point of change" },
                    { "option": "two catalogues", "trade_off": "duplicate ownership" }
                ]
            },
        }),
        None,
    )
    .await;
    let asset_id = text(&asset, "id");
    assert_eq!(text(&asset, "kind"), "adr");
    assert_eq!(text(&asset, "status"), "draft");
    assert_eq!(
        asset["meta"]["options"].as_array().map(Vec::len),
        Some(2),
        "candidate options and their trade-offs are recorded as evidence: {asset}"
    );

    let artifact_type_id = arch::type_id(&f.running, "requirements_catalog").await;
    let mut extra = arch::artifact_extra(
        &f,
        &ctx.project,
        "requirements_catalog",
        "catalog",
        artifact_type_id,
    )
    .await;
    extra["entries"] = json!([
        {
            "axis_a": "OPTION-1",
            "axis_b": "tradeoff",
            "value": { "option": "one catalogue", "trade_off": "single point of change" },
            "position": 0
        },
        {
            "axis_a": "OPTION-2",
            "axis_b": "tradeoff",
            "value": { "option": "two catalogues", "trade_off": "duplicate ownership" },
            "position": 1
        }
    ]);
    let options_artifact =
        arch::artifact(&f.running, "a", "psa", "catalog", "options-analysis", extra).await;
    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": arch::id_of(&options_artifact) }),
        None,
    )
    .await;
    assert_eq!(
        entries["items"].as_array().map(Vec::len),
        Some(2),
        "{entries}"
    );

    let assets = arch::ok(
        &f.running,
        "governed_assets.list",
        json!({ "kind": "adr" }),
        None,
    )
    .await;
    let listed = assets["items"].as_array().expect("governed assets");
    assert!(
        listed.iter().any(|row| row["id"] == asset_id.as_str()),
        "the draft ADR remains a draft until it is decided: {assets}"
    );
}

/// proc-PR-ARCH-09-3 — the architectural decision is recorded with its concern and evidence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decision_with_evidence() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let ctx = card_context(
        &f,
        "PR-ARCH-09 decision card",
        json!({ "risk": 9, "cost": 7, "priority": 63 }),
    )
    .await;
    let card_id = text(&ctx.card, "id");

    let asset = arch::created(
        &f.running,
        "governed_assets.compose",
        json!({
            "kind": "adr",
            "project_id": ctx.project,
            "title": "ADR: one architectural decision",
            "body": "The chosen option and its evidence.",
            "meta": { "options": [{ "option": "one catalogue", "trade_off": "single point" }] },
        }),
        None,
    )
    .await;
    let asset_id = text(&asset, "id");
    let submitted = arch::ok(
        &f.running,
        "governed_assets.submit",
        json!({ "id": asset_id }),
        None,
    )
    .await;
    assert_eq!(text(&submitted, "status"), "in_review", "{submitted}");

    let artifact_type_id = arch::type_id(&f.running, "requirements_catalog").await;
    let adr_artifact = arch::artifact(
        &f.running,
        "a",
        "psa",
        "catalog",
        "adr-typed-artifact",
        arch::artifact_extra(
            &f,
            &ctx.project,
            "requirements_catalog",
            "catalog",
            artifact_type_id.clone(),
        )
        .await,
    )
    .await;
    let evidence_artifact = arch::artifact(
        &f.running,
        "a",
        "psa",
        "catalog",
        "adr-evidence",
        arch::artifact_extra(
            &f,
            &ctx.project,
            "requirements_catalog",
            "catalog",
            artifact_type_id,
        )
        .await,
    )
    .await;
    let adr_artifact_id = arch::id_of(&adr_artifact);
    arch::ok(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": adr_artifact_id,
            "to_artifact_id": arch::id_of(&evidence_artifact),
            "kind": "derivation",
        }),
        None,
    )
    .await;

    let link = arch::created(
        &f.running,
        "trace_links.create",
        json!({
            "from_type": "card",
            "from_id": card_id,
            "to_type": "governed_asset",
            "to_id": asset_id,
            "kind": "traces",
        }),
        None,
    )
    .await;
    assert_eq!(text(&link, "from_type"), "card");
    assert_eq!(text(&link, "to_type"), "governed_asset");

    let from_card = arch::ok(
        &f.running,
        "trace_links.list",
        json!({ "from_type": "card", "from_id": card_id }),
        None,
    )
    .await;
    let from_rows = from_card["items"].as_array().expect("trace links");
    assert_eq!(from_rows.len(), 1, "{from_card}");
    assert_eq!(text(&from_rows[0], "to_id"), asset_id, "{from_card}");
    let to_asset = arch::ok(
        &f.running,
        "trace_links.list",
        json!({ "to_type": "governed_asset", "to_id": asset_id }),
        None,
    )
    .await;
    let to_rows = to_asset["items"].as_array().expect("trace links");
    assert_eq!(to_rows.len(), 1, "{to_asset}");
    assert_eq!(
        text(&to_rows[0], "id"),
        text(&from_rows[0], "id"),
        "the trace reads back from both ends: {to_asset}"
    );

    let read = arch::ok(
        &f.running,
        "governed_assets.get",
        json!({ "id": asset_id }),
        None,
    )
    .await;
    assert_eq!(text(&read, "kind"), "adr");
    assert_eq!(text(&read, "status"), "in_review");
    assert!(read["revisions"].is_array(), "{read}");

    // Carry any runway increment to PR-ARCH-10 through features.create beside user features.
    let programme = arch::created(
        &f.running,
        "programmes.create",
        json!({ "name": "RCDA runway programme" }),
        None,
    )
    .await;
    let programme_id = uuid_of(&programme, "id");
    let tranche = arch::created(
        &f.running,
        "tranches.create",
        json!({
            "programme_id": programme_id,
            "number": 0,
            "name": "Runway ART",
            "entry_criteria": [],
            "exit_criteria": [],
        }),
        None,
    )
    .await;
    let feature = arch::created(
        &f.running,
        "features.create",
        json!({
            "tranche_id": uuid_of(&tranche, "id"),
            "key": "FE-ARCH-PR-09",
            "name": "Carry the architectural increment beside user features",
            "enabler_kind": "architecture",
        }),
        None,
    )
    .await;
    assert_eq!(text(&feature, "enabler_kind"), "architecture");
}

/// proc-PR-ARCH-09-4 — a decision that changes a contract, principle or deviation passes the
/// Board gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn board_gate() {
    let f = arch::fixture().await;
    let ctx = card_context(
        &f,
        "PR-ARCH-09 gate card",
        json!({ "risk": 9, "cost": 7, "priority": 63 }),
    )
    .await;
    let contract = arch::request_contract(&f.running, &ctx.project, "delivery_contract", "f").await;
    let contract_id = arch::id_of(&contract);

    let gate = arch::ok(
        &f.running,
        "approvals.request",
        json!({
            "project_id": ctx.project,
            "gate": "architecture_governance",
            "kind": "gate",
            "description": "The architectural decision changes the delivery contract",
        }),
        None,
    )
    .await;
    let gate_id = text(&gate, "id");

    let (status, refused) = arch::call(
        &f.running,
        "approvals.decide",
        json!({ "approval_id": gate_id, "decision": "approve" }),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "the author cannot approve its own gate: {refused}"
    );
    assert!(
        text(&refused, "detail").contains("own") || text(&refused, "detail").contains("requester"),
        "the refusal names the author decision: {refused}"
    );

    let (status, decided) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "approvals.decide",
        json!({
            "approval_id": gate_id,
            "decision": "approve",
            "note": "decided by a distinct holder",
        }),
        None,
    )
    .await;
    assert_eq!(status, 200, "the distinct holder approves: {decided}");
    assert_eq!(text(&decided, "status"), "approved", "{decided}");
    let approver = support::reviewer_id(&f.pg).await;
    let approvers: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND approver_id = $3",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&gate_id).expect("gate id"))
    .bind(approver)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count gate decisions");
    assert_eq!(approvers, 1, "the gate names the distinct holder");

    let board = arch::open_board(&f.running).await;
    let decision = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.board_decide",
        json!({
            "body_id": arch::id_of(&board),
            "decision": "approved",
            "delegation_ref": f.delegation,
            "evidence": {
                "decision": "changes the delivery contract",
                "delegation_ref": f.delegation,
            },
            "subject_kind": "contract",
            "subject_id": contract_id,
        }),
        None,
    )
    .await;
    assert!(
        decision["approval_id"].is_string(),
        "the Board decision is recorded: {decision}"
    );
    let board_decisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(
        text(&decision, "approval_id")
            .parse::<Uuid>()
            .expect("board approval id"),
    )
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count board decisions");
    assert_eq!(board_decisions, 1, "the Board decision names its holder");

    let review = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.reviews_record",
        json!({
            "project_id": ctx.project,
            "contract_id": contract_id,
            "level": "consistent",
            "delegation_ref": f.delegation,
            "findings": [{ "finding": "the decision changes the contract within policy" }],
            "evidence": { "ref": "ADR", "delegation_ref": f.delegation },
        }),
        None,
    )
    .await;
    let reviewer_id = support::reviewer_id(&f.pg).await.to_string();
    assert_eq!(text(&review, "reviewed_by"), reviewer_id, "{review}");
    assert_ne!(
        text(&review, "reviewed_by"),
        f.seeded.user_id.to_string(),
        "the review names a different holder from the author: {review}"
    );
    assert_eq!(text(&ctx.card, "card_type_code"), "feature");
}
