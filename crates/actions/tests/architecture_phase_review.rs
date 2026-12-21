//! T9 / conveyor#1575 — a review-gated phase cites its compliance review.
//!
//! P1: `architecture.phases_advance(g)` refuses without the delivery contract's compliance
//! review, and an accepted advance carries the review id in the response and in the phase row's
//! evidence. Phases A–F keep their approved-artefact evidence (the owner-approved re-scope,
//! 2026-12-05).
//!
//! `cargo test -p conveyor-actions --test architecture_phase_review`.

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

/// The same tailored profile the Phase-G suite uses: every phase up to G carries a set.
fn blueprint() -> Value {
    json!({
        "preliminary": { "psa": P },
        "a": { "psa": A },
        "b": { "hld": ["business_capability_map"] },
        "c": { "hld": ["data_entity_catalog"] },
        "d": { "hld": ["technology_standards"] },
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
        "contract_kinds": { "f": "delivery_contract" },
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

/// Walk a fresh project from Preliminary to F and return (project, live delivery contract).
async fn walk_to_f(f: &arch::Fixture) -> (String, String) {
    adopt_blueprint(f).await;
    let project = arch::project(&f.running, "architecture").await;

    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        approved(f, &project, key, "preliminary", "psa", kind).await;
    }
    let (status, out) = arch::advance(&f.running, &project, "preliminary").await;
    assert_eq!(status, 200, "Preliminary: {out}");
    for (key, kind) in [
        ("stakeholder_map", "matrix"),
        ("driver_goal_objective", "catalog"),
        ("requirements_catalog", "catalog"),
        ("solution_concept", "diagram"),
    ] {
        approved(f, &project, key, "a", "psa", kind).await;
    }
    let (status, out) = arch::advance(&f.running, &project, "a").await;
    assert_eq!(status, 200, "A: {out}");
    approved(
        f,
        &project,
        "business_capability_map",
        "b",
        "hld",
        "diagram",
    )
    .await;
    let (status, out) = arch::advance(&f.running, &project, "b").await;
    assert_eq!(status, 200, "B: {out}");
    approved(f, &project, "data_entity_catalog", "c", "hld", "catalog").await;
    let (status, out) = arch::advance(&f.running, &project, "c").await;
    assert_eq!(status, 200, "C: {out}");
    approved(f, &project, "technology_standards", "d", "hld", "catalog").await;
    let (status, out) = arch::advance(&f.running, &project, "d").await;
    assert_eq!(status, 200, "D: {out}");
    approved(f, &project, "solution_concept", "e", "sd", "diagram").await;
    for (key, kind) in [
        ("gap_analysis", "matrix"),
        ("candidate_solutions", "catalog"),
        ("project_context_diagram", "diagram"),
        ("benefits_diagram", "diagram"),
    ] {
        approved(f, &project, key, "e", "hld", kind).await;
    }
    let (status, out) = arch::advance(&f.running, &project, "e").await;
    assert_eq!(status, 200, "E: {out}");
    approved(f, &project, "business_capability_map", "f", "sd", "diagram").await;
    approved(
        f,
        &project,
        "implementation_migration_plan",
        "f",
        "hld",
        "catalog",
    )
    .await;
    let contract = arch::live_contract(f, &project, "delivery_contract", "f").await;
    let (status, out) = arch::advance(&f.running, &project, "f").await;
    assert_eq!(status, 200, "F: {out}");
    // G's mandatory artefacts and its live Statement of Intent (#3153 P2), so the only missing
    // evidence is the review.
    approved(f, &project, "technology_standards", "g", "sd", "catalog").await;
    approved(f, &project, "compliance_review", "g", "hld", "catalog").await;
    arch::live_contract(f, &project, "statement_of_intent", "g").await;
    (project, contract)
}

async fn phase_status(f: &arch::Fixture, project: &str, phase: &str) -> String {
    sqlx::query_scalar(
        "SELECT status FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = $3",
    )
    .bind(f.seeded.tenant_id)
    .bind(project.parse::<uuid::Uuid>().expect("the project id"))
    .bind(phase)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the phase row")
}

#[tokio::test]
async fn evidenced_phase_without_review_is_refused() {
    let f = arch::fixture().await;
    let (project, _contract) = walk_to_f(&f).await;

    let (status, refused) = arch::advance(&f.running, &project, "g").await;
    assert_eq!(status, 409, "G passed without its review: {refused}");
    assert_eq!(refused["type"], "architecture_review_missing", "{refused}");
    assert_eq!(
        phase_status(&f, &project, "g").await,
        "open",
        "the refused advance closed G"
    );
}

#[tokio::test]
async fn evidenced_phase_cites_its_review() {
    let f = arch::fixture().await;
    let (project, contract) = walk_to_f(&f).await;
    let review_id = review(&f, &project, &contract, "compliant").await;

    let (status, out) = arch::advance(&f.running, &project, "g").await;
    assert_eq!(status, 200, "the reviewed contract still blocked G: {out}");
    assert_eq!(out["closed_phase"], "g", "{out}");
    assert_eq!(
        out["compliance_review_id"], review_id,
        "the response does not carry the review id: {out}"
    );
    let evidence: Value = sqlx::query_scalar(
        "SELECT evidence FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = 'g' AND status = 'accepted'",
    )
    .bind(f.seeded.tenant_id)
    .bind(project.parse::<uuid::Uuid>().expect("the project id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the accepted phase row");
    assert_eq!(
        evidence["compliance_review"], review_id,
        "the phase evidence does not cite the review: {evidence}"
    );
}
