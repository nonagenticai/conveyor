#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-11 compliance review acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-11-1 contract_and_artefacts
//! @verify=proc-PR-ARCH-11-2 one_level_distinct_reviewer
//! @verify=proc-PR-ARCH-11-3 waiver_owner_and_dates
//! @verify=proc-PR-ARCH-11-4 phase_g_gate_checks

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
    card: Value,
    board_id: String,
}

async fn seed_cards(f: &arch::Fixture) {
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);
}

async fn project_with_card(f: &arch::Fixture, name: &str) -> CardContext {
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
    let card = arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": text(&lane["list"], "id"),
            "name": name,
            "card_type_code": "feature",
        }),
        None,
    )
    .await;
    CardContext {
        project,
        card,
        board_id,
    }
}

async fn lane(f: &arch::Fixture, project: &str, kind: &str) -> String {
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let rows = board["lists"].as_array().expect("boards.get lists");
    rows.iter()
        .find(|row| row["list"]["kind"] == kind)
        .map(|row| text(&row["list"], "id"))
        .unwrap_or_else(|| panic!("no {kind} lane in {board}"))
}

async fn review(f: &arch::Fixture, project: &str, contract: &str, level: &str) -> Value {
    arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.reviews_record",
        json!({
            "project_id": project,
            "contract_id": contract,
            "level": level,
            "delegation_ref": f.delegation,
            "findings": [{ "finding": "the delivery is judged at Phase G" }],
            "evidence": { "ref": "phase G", "delegation_ref": f.delegation },
        }),
        None,
    )
    .await
}

async fn route_design(f: &arch::Fixture, project: Uuid) -> (u16, Value) {
    arch::call(
        &f.running,
        "pm.route_gate",
        json!({
            "job_binding_id": f.binding,
            "project_id": project,
            "gate": "design",
            "kind": "design_gate",
            "evidence": [],
            "evidence_waiver": "the live delivery contract is the design gate's evidence",
        }),
        None,
    )
    .await
}

/// proc-PR-ARCH-11-1 — the live delivery contract and the measured artefacts are loaded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_and_artefacts() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let ctx = project_with_card(&f, "PR-ARCH-11 contract card").await;

    let contract = arch::live_contract(&f, &ctx.project, "delivery_contract", "f").await;
    let read = arch::ok(
        &f.running,
        "architecture.contracts_get",
        json!({ "id": contract }),
        None,
    )
    .await;
    assert_eq!(text(&read, "status"), "live", "{read}");
    assert_eq!(text(&read, "kind"), "delivery_contract");
    let listed = arch::ok(
        &f.running,
        "architecture.contracts_list",
        json!({ "project_id": ctx.project }),
        None,
    )
    .await;
    assert!(
        listed["items"]
            .as_array()
            .expect("contracts")
            .iter()
            .any(|row| row["id"] == contract.as_str() && row["status"] == "live"),
        "the subject is the live delivery contract: {listed}"
    );

    let artifact_type_id = arch::type_id(&f.running, "requirements_catalog").await;
    let artifact = arch::artifact(
        &f.running,
        "a",
        "psa",
        "catalog",
        "measured-architecture-artefact",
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
    let artifact_id = arch::id_of(&artifact);
    arch::approve_artifact(&f, &artifact_id).await;
    let artifacts = arch::ok(
        &f.running,
        "architecture.artifacts_list",
        json!({ "project_id": ctx.project }),
        None,
    )
    .await;
    assert!(
        artifacts["items"]
            .as_array()
            .expect("artifacts")
            .iter()
            .any(|row| row["id"] == artifact_id.as_str()),
        "{artifacts}"
    );
    let artefact = arch::ok(
        &f.running,
        "architecture.artifacts_get",
        json!({ "id": artifact_id }),
        None,
    )
    .await;
    assert_eq!(text(&artefact, "status"), "approved", "{artefact}");
    let profile = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    assert!(profile["standard"].is_array(), "{profile}");
    assert_eq!(text(&ctx.card, "card_type_code"), "feature");
}

/// proc-PR-ARCH-11-2 — one compliance level is recorded by a distinct reviewer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_level_distinct_reviewer() {
    let f = arch::fixture().await;
    let ctx = project_with_card(&f, "PR-ARCH-11 level card").await;
    let contract = arch::live_contract(&f, &ctx.project, "delivery_contract", "f").await;
    let review = review(&f, &ctx.project, &contract, "compliant").await;
    let review_id = uuid_of(&review, "id");
    assert_eq!(text(&review, "level"), "compliant");
    let reviewer = support::reviewer_id(&f.pg).await.to_string();
    assert_eq!(text(&review, "reviewed_by"), reviewer, "{review}");
    assert_ne!(
        text(&review, "reviewed_by"),
        f.seeded.user_id.to_string(),
        "the reviewer is not the contract requester: {review}"
    );

    let read = arch::ok(
        &f.running,
        "architecture.reviews_get",
        json!({ "id": review_id }),
        None,
    )
    .await;
    assert_eq!(text(&read, "level"), "compliant", "{read}");
    let listed = arch::ok(
        &f.running,
        "architecture.reviews_list",
        json!({ "project_id": ctx.project }),
        None,
    )
    .await;
    assert_eq!(
        listed["items"].as_array().map(Vec::len),
        Some(1),
        "exactly one review row exists: {listed}"
    );

    // The contract requester (alice) cannot record the review of its own contract.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.reviews_record",
        json!({
            "project_id": ctx.project,
            "contract_id": contract,
            "level": "compliant",
            "delegation_ref": f.delegation,
            "findings": [{ "finding": "self review" }],
            "evidence": { "ref": "phase G" },
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "the requester cannot be the reviewer: {refused}"
    );
    assert_eq!(text(&refused, "type"), "requester_is_reviewer", "{refused}");
}

/// proc-PR-ARCH-11-3 — a non-conformant deviation is waived with its owner and dates.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn waiver_owner_and_dates() {
    let f = arch::fixture().await;
    let ctx = project_with_card(&f, "PR-ARCH-11 waiver card").await;
    let contract = arch::live_contract(&f, &ctx.project, "delivery_contract", "f").await;
    let review = review(&f, &ctx.project, &contract, "non_conformant").await;
    let review_id = text(&review, "id");

    let finding = arch::created(
        &f.running,
        "compliance.findings_create",
        json!({
            "title": "Architecture deviation",
            "description": "The delivery departs from the architecture specification",
            "severity": "high",
            "owner_user_id": f.owner,
            "due_on": "2027-01-31",
            "root_cause": "the delivery did not apply the standards artefact",
        }),
        None,
    )
    .await;
    let finding_id = uuid_of(&finding, "id");
    let capa = arch::created(
        &f.running,
        "compliance.capa_create",
        json!({
            "finding_id": finding_id,
            "description": "Remediate the deviation and rehearse the standard",
            "owner_user_id": f.owner,
            "due_on": "2027-01-31",
        }),
        None,
    )
    .await;
    assert_eq!(text(&capa, "finding_id"), finding_id.to_string());

    let reassessment_at = "2020-01-01T00:00:00Z".to_string();
    let high_risk = json!({
        "review_id": review_id,
        "owner_user_id": f.owner,
        "reason": "accepted with a high risk exposure",
        "cost_impact": "two sprints",
        "risk_impact": "high",
        "reassessment_at": &reassessment_at,
    });
    let (status, refused) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        high_risk.clone(),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "a high-risk waiver is refused without the Board: {refused}"
    );
    assert_eq!(text(&refused, "type"), "board_approval_required");

    let board = arch::open_board(&f.running).await;
    let decision = arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": arch::id_of(&board),
            "decision": "approved",
            "evidence": { "risk": "accepted by the Board" },
            "subject_kind": "compliance_review",
            "subject_id": review_id,
        }),
        None,
    )
    .await;
    let approval_id = text(&decision, "approval_id");
    let mut input = high_risk;
    input["approval_id"] = json!(approval_id);
    let waiver = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        input,
        None,
    )
    .await;
    assert_eq!(text(&waiver, "status"), "active", "{waiver}");
    assert_eq!(text(&waiver, "owner_user_id"), f.owner.to_string());
    assert_eq!(
        text(&waiver, "reason"),
        "accepted with a high risk exposure"
    );
    assert_eq!(text(&waiver, "cost_impact"), "two sprints");
    assert_eq!(text(&waiver, "risk_impact"), "high");
    assert!(
        waiver["reassessment_at"].is_string(),
        "the waiver names a future reassessment date: {waiver}"
    );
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
    assert_ne!(
        text(&waiver, "owner_user_id"),
        support::reviewer_id(&f.pg).await.to_string(),
        "the accepting owner is distinct from the reviewer: {waiver}"
    );
}

/// proc-PR-ARCH-11-4 — the Phase-G gate checks the live contract, its review, the statement of
/// intent and any waiver.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn phase_g_gate_checks() {
    let f = arch::fixture().await;
    let ctx = project_with_card(&f, "PR-ARCH-11 gate card").await;
    let project_uuid = ctx.project.parse::<Uuid>().expect("project id");
    let contract = arch::live_contract(&f, &ctx.project, "delivery_contract", "f").await;
    review(&f, &ctx.project, &contract, "compliant").await;
    arch::live_contract(&f, &ctx.project, "statement_of_intent", "g").await;
    let (status, out) = route_design(&f, project_uuid).await;
    assert_eq!(status, 201, "the reviewed contract opens design: {out}");
    assert!(out["approval_id"].is_string(), "{out}");

    // A compliant review without a live statement of intent refuses the design gate.
    let no_soi = arch::raw_project(&f.pg, f.seeded.tenant_id, "Design gate no SoI").await;
    let no_soi_id = no_soi.to_string();
    let contract2 = arch::live_contract(&f, &no_soi_id, "delivery_contract", "f").await;
    review(&f, &no_soi_id, &contract2, "compliant").await;
    let (status, refused) = route_design(&f, no_soi).await;
    assert_eq!(
        status, 409,
        "design without a statement of intent: {refused}"
    );
    assert_eq!(
        text(&refused, "type"),
        "architecture_soi_missing",
        "{refused}"
    );
    arch::live_contract(&f, &no_soi_id, "statement_of_intent", "g").await;
    let (status, out) = route_design(&f, no_soi).await;
    assert_eq!(
        status, 201,
        "the live statement of intent opens design: {out}"
    );

    // A non-conformant review without an active waiver refuses the design gate.
    let waived = arch::raw_project(&f.pg, f.seeded.tenant_id, "Design gate waiver").await;
    let waived_id = waived.to_string();
    let contract3 = arch::live_contract(&f, &waived_id, "delivery_contract", "f").await;
    let review3 = review(&f, &waived_id, &contract3, "non_conformant").await;
    arch::live_contract(&f, &waived_id, "statement_of_intent", "g").await;
    let (status, refused) = route_design(&f, waived).await;
    assert_eq!(
        status, 409,
        "a non-conformant review without a waiver: {refused}"
    );
    assert_eq!(
        text(&refused, "type"),
        "architecture_review_non_conformant",
        "{refused}"
    );
    assert_eq!(
        arch::approval_count(&f.pg, waived, "design").await,
        0,
        "the refused design gate wrote no approval row"
    );
    arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": text(&review3, "id"),
            "owner_user_id": f.owner,
            "reason": "accepted for this delivery",
            "cost_impact": "none",
            "risk_impact": "low",
            "reassessment_at": arch::in_days(90),
        }),
        None,
    )
    .await;
    let (status, out) = route_design(&f, waived).await;
    assert_eq!(status, 201, "the waiver opens the design gate: {out}");

    let waiting = lane(&f, &ctx.project, "waiting").await;
    let card = arch::ok(
        &f.running,
        "cards.get",
        json!({ "id": text(&ctx.card, "id") }),
        None,
    )
    .await;
    let version = card["card"]["version"].as_i64().expect("card version");
    let moved = arch::ok(
        &f.running,
        "cards.move",
        json!({ "id": text(&ctx.card, "id"), "list_id": waiting }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(text(&moved, "list_id"), waiting);
    assert!(!ctx.board_id.is_empty());
}
