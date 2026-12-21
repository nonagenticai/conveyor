//! T9 / #526 — Phase G is a gate, and the design gate reads it for every track.
//!
//! Finding v1-p81-2: `phases_advance(g)` refuses without a live delivery contract and its
//! compliance review (an active waiver when the verdict is non-conformant), and the PM's
//! `design` gate performs the same three checks.
//!
//! `cargo test -p conveyor-actions --test togaf_phase_g`.

mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use serde_json::{Value, json};

const P: [&str; 3] = [
    "principles_catalog",
    "principle_derivation",
    "principle_realization",
];
const A: [&str; 4] = [
    "stakeholder_map",
    "driver_goal_objective",
    "requirements_catalog",
    "solution_concept",
];

/// A profile that carries every phase up to G; E, F and G borrow seeded types, which is legal
/// because a tailored requirement may name any type of the tenant's standard.
fn blueprint() -> Value {
    json!({
        "preliminary": { "psa": P },
        "a": { "psa": A },
        "b": { "hld": ["business_capability_map"] },
        "c": { "hld": ["data_entity_catalog"] },
        "d": { "hld": ["technology_standards"] },
        // A phase kept in the set keeps its mandatory rows (0102): the profile's own picks sit
        // beside them, never instead of them.
        "e": {
            "sd": ["solution_concept"],
            "hld": ["gap_analysis", "candidate_solutions", "project_context_diagram", "benefits_diagram"],
        },
        "f": { "sd": ["business_capability_map"], "hld": ["implementation_migration_plan"] },
        "g": { "sd": ["technology_standards"], "hld": ["compliance_review"] },
    })
}

const PHASES: [&str; 8] = ["preliminary", "a", "b", "c", "d", "e", "f", "g"];

async fn board_decision(f: &arch::Fixture, profile_id: &str) -> String {
    let board = arch::open_board(&f.running).await;
    let decision = arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": arch::id_of(&board),
            "decision": "approved",
            "evidence": { "charter": "PF-1" },
            "subject_kind": "adm_profile",
            "subject_id": profile_id,
        }),
        None,
    )
    .await;
    decision["approval_id"]
        .as_str()
        .expect("the board approval id")
        .to_owned()
}

async fn adopt_blueprint(f: &arch::Fixture) -> Value {
    let input = json!({
        "key": "adm",
        "name": "Tailored ADM",
        "phase_set": PHASES,
        "artifact_requirements": blueprint(),
        "contract_kinds": { "f": "delivery_contract", "g": "statement_of_intent" },
    });
    let draft = arch::ok(
        &f.running,
        "architecture.profile_tailor",
        input.clone(),
        None,
    )
    .await;
    let decision = board_decision(f, &arch::id_of(&draft)).await;
    let mut input = input;
    input["adopt_with_decision_id"] = json!(decision);
    arch::ok(&f.running, "architecture.profile_tailor", input, None).await
}

async fn approved(
    f: &arch::Fixture,
    project: &str,
    key: &str,
    phase: &str,
    plateau: &str,
    kind: &str,
) {
    let artifact_type_id = arch::type_id(&f.running, key).await;
    let created = arch::artifact(
        &f.running,
        phase,
        plateau,
        kind,
        key,
        arch::artifact_extra(f, project, key, kind, artifact_type_id).await,
    )
    .await;
    arch::approve_artifact(&f.running, &arch::id_of(&created)).await;
}

async fn review(f: &arch::Fixture, project: &str, contract: &str, level: &str) -> String {
    let review = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.reviews_record",
        json!({
            "project_id": project,
            "contract_id": contract,
            "level": level,
            "delegation_ref": f.delegation,
            "findings": [{ "finding": "the delivery is judged at Phase G" }],
            "evidence": { "ref": "phase G" },
        }),
        None,
    )
    .await;
    arch::id_of(&review)
}

#[tokio::test]
async fn phase_g_requires_a_live_contract_a_review_and_a_waiver() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;

    // Preliminary through E: every phase's profile set approved, then the gate advances.
    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        approved(&f, &project, key, "preliminary", "psa", kind).await;
    }
    let (status, out) = arch::advance(&f.running, &project, "preliminary").await;
    assert_eq!(status, 200, "Preliminary: {out}");
    for (key, kind) in [
        ("stakeholder_map", "matrix"),
        ("driver_goal_objective", "catalog"),
        ("requirements_catalog", "catalog"),
        ("solution_concept", "diagram"),
    ] {
        approved(&f, &project, key, "a", "psa", kind).await;
    }
    let (status, out) = arch::advance(&f.running, &project, "a").await;
    assert_eq!(status, 200, "A: {out}");
    approved(
        &f,
        &project,
        "business_capability_map",
        "b",
        "hld",
        "diagram",
    )
    .await;
    let (status, out) = arch::advance(&f.running, &project, "b").await;
    assert_eq!(status, 200, "B: {out}");
    approved(&f, &project, "data_entity_catalog", "c", "hld", "catalog").await;
    let (status, out) = arch::advance(&f.running, &project, "c").await;
    assert_eq!(status, 200, "C: {out}");
    approved(&f, &project, "technology_standards", "d", "hld", "catalog").await;
    let (status, out) = arch::advance(&f.running, &project, "d").await;
    assert_eq!(status, 200, "D: {out}");
    approved(&f, &project, "solution_concept", "e", "sd", "diagram").await;
    for (key, kind) in [
        ("gap_analysis", "matrix"),
        ("candidate_solutions", "catalog"),
        ("project_context_diagram", "diagram"),
        ("benefits_diagram", "diagram"),
    ] {
        approved(&f, &project, key, "e", "hld", kind).await;
    }
    let (status, out) = arch::advance(&f.running, &project, "e").await;
    assert_eq!(status, 200, "E: {out}");

    // F closes on its profile set and the live delivery contract it names.
    approved(
        &f,
        &project,
        "business_capability_map",
        "f",
        "sd",
        "diagram",
    )
    .await;
    approved(
        &f,
        &project,
        "implementation_migration_plan",
        "f",
        "hld",
        "catalog",
    )
    .await;
    let contract = arch::live_contract(&f, &project, "delivery_contract", "f").await;
    let (status, out) = arch::advance(&f.running, &project, "f").await;
    assert_eq!(status, 200, "F: {out}");
    assert_eq!(out["contract_id"], contract, "{out}");

    // G: the artefact set is approved, but the contract has no Phase-G review yet.
    approved(&f, &project, "technology_standards", "g", "sd", "catalog").await;
    approved(&f, &project, "compliance_review", "g", "hld", "catalog").await;
    let (status, refused) = arch::advance(&f.running, &project, "g").await;
    assert_eq!(status, 409, "G passed without a review: {refused}");
    assert_eq!(refused["type"], "architecture_review_missing", "{refused}");

    // A non-conformant review blocks until an active waiver covers it.
    let review_id = review(&f, &project, &contract, "non_conformant").await;
    let (status, refused) = arch::advance(&f.running, &project, "g").await;
    assert_eq!(
        status, 409,
        "G passed on a non-conformant review: {refused}"
    );
    assert_eq!(
        refused["type"], "architecture_review_non_conformant",
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("waiver"),
        "{refused}"
    );

    arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": review_id,
            "owner_user_id": f.owner,
            "reason": "accepted for this delivery",
            "cost_impact": "none",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    // The reviewed and waived delivery contract is not enough: Phase G also requires the
    // project's live Statement of Intent (#3153 P2). The live profile maps `g` to
    // `statement_of_intent`, so this is the profile-driven missing-SoI path: the refusal is
    // `architecture_soi_missing`, never `architecture_contract_not_live`.
    let (status, refused) = arch::advance(&f.running, &project, "g").await;
    assert_eq!(
        status, 409,
        "G passed without a statement of intent: {refused}"
    );
    assert_eq!(refused["type"], "architecture_soi_missing", "{refused}");
    arch::live_contract(&f, &project, "statement_of_intent", "g").await;
    let (status, out) = arch::advance(&f.running, &project, "g").await;
    assert_eq!(status, 200, "the waived review still blocked G: {out}");
    assert_eq!(out["closed_phase"], "g", "{out}");
    assert_eq!(out["contract_id"], contract, "{out}");
}

async fn route_design(f: &arch::Fixture, project: uuid::Uuid) -> (u16, Value) {
    arch::call(
        &f.running,
        "pm.route_gate",
        json!({
            "job_binding_id": f.binding,
            "project_id": project,
            "gate": "design",
            "kind": "design_gate",
            "evidence": [],
            // SPEC_V2 §5.4: an evidence-less gate needs a recorded waiver reason; this scenario
            // judges the contract/review half of the design gate.
            "evidence_waiver": "the live delivery contract is the design gate's evidence",
        }),
        None,
    )
    .await
}

#[tokio::test]
async fn the_design_gate_requires_the_phase_g_review() {
    let f = arch::fixture().await;
    let project = arch::raw_project(&f.pg, f.seeded.tenant_id, "Delivery").await;
    let contract = arch::live_contract(&f, &project.to_string(), "delivery_contract", "f").await;

    let (status, refused) = route_design(&f, project).await;
    assert_eq!(status, 409, "design passed without a review: {refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("compliance review"),
        "{refused}"
    );
    assert_eq!(
        arch::approval_count(&f.pg, project, "design").await,
        0,
        "the refused design gate wrote an approval row"
    );

    review(&f, &project.to_string(), &contract, "compliant").await;
    arch::live_contract(&f, &project.to_string(), "statement_of_intent", "g").await;
    let (status, out) = route_design(&f, project).await;
    assert_eq!(status, 201, "the reviewed contract opens design: {out}");
    assert!(out["approval_id"].is_string(), "{out}");
}

#[tokio::test]
async fn the_design_gate_refuses_a_missing_or_unlive_statement_of_intent() {
    let f = arch::fixture().await;
    let project = arch::raw_project(&f.pg, f.seeded.tenant_id, "Delivery").await;
    let contract = arch::live_contract(&f, &project.to_string(), "delivery_contract", "f").await;
    review(&f, &project.to_string(), &contract, "compliant").await;

    // Missing: the live delivery contract and its review do not open design without an SoI.
    let (status, refused) = route_design(&f, project).await;
    assert_eq!(
        status, 409,
        "design passed without a statement of intent: {refused}"
    );
    assert_eq!(refused["type"], "architecture_soi_missing", "{refused}");
    assert_eq!(
        arch::approval_count(&f.pg, project, "design").await,
        0,
        "the refused design gate wrote an approval row"
    );

    // Unlive: a draft Statement of Intent is not a live contract.
    let draft =
        arch::request_contract(&f.running, &project.to_string(), "statement_of_intent", "g").await;
    let (status, refused) = route_design(&f, project).await;
    assert_eq!(
        status, 409,
        "a draft statement of intent opened design: {refused}"
    );
    assert_eq!(refused["type"], "architecture_soi_missing", "{refused}");

    // Live: approving the Statement of Intent opens the design gate.
    arch::approve_contract(&f, &arch::id_of(&draft)).await;
    let (status, out) = route_design(&f, project).await;
    assert_eq!(
        status, 201,
        "the live statement of intent opens design: {out}"
    );
    assert!(out["approval_id"].is_string(), "{out}");
}

#[tokio::test]
async fn waivers_are_listed_with_their_project_and_computed_status() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let contract = arch::live_contract(&f, &project, "delivery_contract", "f").await;
    let review_id = review(&f, &project, &contract, "non_conformant").await;

    let active = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": &review_id,
            "owner_user_id": f.owner,
            "reason": "accepted until the next release",
            "cost_impact": "one sprint",
            "risk_impact": "low",
            "reassessment_at": "2027-01-31T00:00:00Z",
        }),
        None,
    )
    .await;
    let lapsed = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        json!({
            "review_id": &review_id,
            "owner_user_id": f.owner,
            "reason": "accepted for the pilot",
            "cost_impact": "none",
            "risk_impact": "low",
            "reassessment_at": "2020-01-01T00:00:00Z",
        }),
        None,
    )
    .await;

    let page = arch::ok(
        &f.running,
        "architecture.waivers_list",
        json!({ "project_id": &project }),
        None,
    )
    .await;
    let items = page["items"].as_array().expect("a page of waivers");
    assert_eq!(items.len(), 2, "{page}");
    let active_id = arch::id_of(&active);
    let active_row = items
        .iter()
        .find(|row| row["id"] == active_id.as_str())
        .expect("the active waiver is listed");
    assert_eq!(
        active_row["project_id"].as_str(),
        Some(project.as_str()),
        "the list names the project its review governs: {active_row}"
    );
    assert_eq!(active_row["status"], "active", "{active_row}");
    let lapsed_id = arch::id_of(&lapsed);
    let lapsed_row = items
        .iter()
        .find(|row| row["id"] == lapsed_id.as_str())
        .expect("a lapsed waiver is returned, not hidden");
    assert_eq!(lapsed_row["status"], "expired", "{lapsed_row}");

    let expired = arch::ok(
        &f.running,
        "architecture.waivers_list",
        json!({ "project_id": &project, "status": "expired" }),
        None,
    )
    .await;
    let rows = expired["items"].as_array().expect("a page of waivers");
    assert_eq!(rows.len(), 1, "{expired}");
    assert_eq!(rows[0]["id"], lapsed_id.as_str(), "{expired}");
}

#[tokio::test]
async fn a_high_risk_waiver_needs_the_board() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let contract = arch::live_contract(&f, &project, "delivery_contract", "f").await;
    let review_id = review(&f, &project, &contract, "non_conformant").await;

    let input = json!({
        "review_id": &review_id,
        "owner_user_id": f.owner,
        "reason": "accepted with a high risk exposure",
        "cost_impact": "two sprints",
        "risk_impact": "high",
        "reassessment_at": "2027-01-31T00:00:00Z",
    });
    let (status, refused) = arch::call_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        input.clone(),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "a high-risk waiver was granted without the Board: {refused}"
    );
    assert_eq!(refused["type"], "board_approval_required", "{refused}");

    // The Board decides about the review the waiver attaches to; then the waiver is granted.
    let board = arch::open_board(&f.running).await;
    let decision = arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": arch::id_of(&board),
            "decision": "approved",
            "evidence": { "risk": "accepted by the Board" },
            "subject_kind": "compliance_review",
            "subject_id": &review_id,
        }),
        None,
    )
    .await;
    let approval_id = decision["approval_id"]
        .as_str()
        .expect("the board approval id")
        .to_owned();

    let mut approved_input = input;
    approved_input["approval_id"] = json!(approval_id);
    let granted = arch::created_as(
        &f.running,
        arch::OWNER,
        "architecture.reviews_waive",
        approved_input,
        None,
    )
    .await;
    assert_eq!(granted["status"], "active", "{granted}");
}
