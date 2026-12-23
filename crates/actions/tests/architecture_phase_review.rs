//! T9 / conveyor#1575 — a review-gated phase cites its compliance review.
//!
//! P1: `architecture.phases_advance(g)` refuses without the delivery contract's compliance
//! review, and an accepted advance carries the review id in the response and in the phase row's
//! evidence. Phases A–F keep their approved-artefact evidence (the owner-approved re-scope,
//! 2026-12-05).
//!
//! `cargo test -p conveyor-actions --test architecture_phase_review`.

use crate::support;

use crate::arch;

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
    arch::approve_artifact(f, &arch::id_of(&created)).await;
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
    let (status, out) = arch::advance(f, &project, "preliminary").await;
    assert_eq!(status, 200, "Preliminary: {out}");
    for (key, kind) in [
        ("stakeholder_map", "matrix"),
        ("driver_goal_objective", "catalog"),
        ("requirements_catalog", "catalog"),
        ("solution_concept", "diagram"),
    ] {
        approved(f, &project, key, "a", "psa", kind).await;
    }
    let (status, out) = arch::advance(f, &project, "a").await;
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
    let (status, out) = arch::advance(f, &project, "b").await;
    assert_eq!(status, 200, "B: {out}");
    approved(f, &project, "data_entity_catalog", "c", "hld", "catalog").await;
    let (status, out) = arch::advance(f, &project, "c").await;
    assert_eq!(status, 200, "C: {out}");
    approved(f, &project, "technology_standards", "d", "hld", "catalog").await;
    let (status, out) = arch::advance(f, &project, "d").await;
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
    let (status, out) = arch::advance(f, &project, "e").await;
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
    let (status, out) = arch::advance(f, &project, "f").await;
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

    let (status, refused) = arch::advance(&f, &project, "g").await;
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

    let (status, out) = arch::advance(&f, &project, "g").await;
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

/// ADMP3.2 — a phase advance is gated by an approved `architecture.phases_advance` approval and
/// accepts the phase node with its artefacts, contract and review evidence.
#[tokio::test]
async fn phase_advance_requires_approval_and_records_the_accepted_node() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        approved(&f, &project, key, "preliminary", "psa", kind).await;
    }
    // Without the approved gate named on the call, the advance is refused.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.phases_advance",
        json!({"project_id": project, "phase_code": "preliminary"}),
        None,
    )
    .await;
    assert_eq!(status, 403, "an ungated advance passed: {refused}");
    assert_eq!(refused["type"], "approval_required", "{refused}");

    let (status, out) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 200, "the gated advance was refused: {out}");
    let approval_id: String = sqlx::query_scalar(
        "SELECT id::text FROM approval
          WHERE tenant_id = $1 AND project_id = $2
            AND gate = 'architecture.phases_advance' AND status = 'approved'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(f.seeded.tenant_id)
    .bind(uuid::Uuid::parse_str(&project).expect("a project id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the phase-advance approval");
    let (node_status, evidence): (String, Value) = sqlx::query_as(
        "SELECT status, evidence FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = 'preliminary'",
    )
    .bind(f.seeded.tenant_id)
    .bind(uuid::Uuid::parse_str(&project).expect("a project id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the preliminary phase node");
    assert_eq!(node_status, "accepted", "{evidence}");
    assert_eq!(evidence["approval"], approval_id.as_str(), "{evidence}");
    assert_eq!(evidence["artifacts"], out["artifact_ids"], "{evidence}");
    assert!(
        evidence["artifacts"]
            .as_array()
            .is_some_and(|ids| ids.len() == 3),
        "the accepted node carries its approved artefacts: {evidence}"
    );
    assert!(
        evidence.get("contract").is_some_and(Value::is_null)
            && evidence
                .get("compliance_review")
                .is_some_and(Value::is_null),
        "the Preliminary node carries null contract and compliance_review fields: {evidence}"
    );
    let (next_status, next_phase): (String, Option<String>) = sqlx::query_as(
        "SELECT status, meta->>'phase_code' FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase' AND status = 'open'
          ORDER BY position LIMIT 1",
    )
    .bind(f.seeded.tenant_id)
    .bind(uuid::Uuid::parse_str(&project).expect("a project id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the next open phase");
    assert_eq!(next_status, "open");
    assert_eq!(next_phase.as_deref(), Some("a"));
}

// ── #3161 P-U3 (PU3.3) — Preliminary refuses a conflicting principles catalogue ─────────────

const CATALOGUE_V5: &str = include_str!("../../../docs/architecture/principles/catalogue.v5.json");

fn snapshot_sha256() -> String {
    let snapshot: Value = serde_json::from_str(CATALOGUE_V5).expect("the PF-1 v5 snapshot");
    snapshot["snapshot_sha256"]
        .as_str()
        .expect("the PF-1 v5 snapshot hash")
        .to_owned()
}

fn ap_ids() -> Vec<String> {
    (1..=33).map(|i| format!("AP-{i:02}")).collect()
}

fn snapshot_entry_value(entry: &Value) -> Value {
    json!({
        "statement": entry["statement"],
        "rationale": entry["rationale"],
        "implications": entry["implications"],
        "enforcement": entry["enforcement"],
        "category": entry["category"],
        "origin": entry["origin"],
    })
}

fn catalogue_entries(ids: &[String]) -> Value {
    let snapshot: Value = serde_json::from_str(CATALOGUE_V5).expect("the PF-1 v5 snapshot");
    let entries = snapshot["entries"]
        .as_array()
        .expect("the PF-1 v5 snapshot entries");
    let fallback = &entries[0];
    let rows: Vec<Value> = ids
        .iter()
        .enumerate()
        .map(|(position, id)| {
            let entry = entries
                .iter()
                .find(|entry| entry["id"].as_str() == Some(id.as_str()))
                .unwrap_or(fallback);
            json!({
                "axis_a": id,
                "axis_b": entry["short_name"],
                "value": snapshot_entry_value(entry),
                "position": position,
            })
        })
        .collect();
    json!(rows)
}

async fn create_principles_catalogue(
    f: &arch::Fixture,
    project: &str,
    title: &str,
    entries: Value,
    meta: Value,
) -> (String, Value) {
    let artifact_type_id = arch::type_id(&f.running, "principles_catalog").await;
    let mut extra = arch::artifact_extra(
        f,
        project,
        "principles_catalog",
        "principles_catalog",
        artifact_type_id,
    )
    .await;
    extra["entries"] = entries;
    extra["meta"] = meta;
    let created = arch::artifact(
        &f.running,
        "preliminary",
        "psa",
        "principles_catalog",
        title,
        extra,
    )
    .await;
    let id = arch::id_of(&created);
    let approved = arch::approve_artifact(f, &id).await;
    (id, approved)
}

async fn preliminary_catalogue(
    f: &arch::Fixture,
    project: &str,
    entries: Value,
    meta: Value,
    with_derivation: bool,
    with_realization: bool,
) {
    let _ = create_principles_catalogue(f, project, "Principles catalog", entries, meta).await;
    if with_derivation {
        approved(
            f,
            project,
            "principle_derivation",
            "preliminary",
            "psa",
            "diagram",
        )
        .await;
    }
    if with_realization {
        approved(
            f,
            project,
            "principle_realization",
            "preliminary",
            "psa",
            "diagram",
        )
        .await;
    }
}

#[tokio::test]
async fn preliminary_refuses_principles_catalog_key_mismatch() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let mut ids = ap_ids();
    ids[32] = "AP-99".to_owned();
    preliminary_catalogue(
        &f,
        &project,
        catalogue_entries(&ids),
        json!({ "snapshot_sha256": snapshot_sha256() }),
        true,
        true,
    )
    .await;

    let (status, refused) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 422, "a mismatched catalogue advanced: {refused}");
    assert_eq!(
        refused["type"], "architecture_principles_catalog_mismatch",
        "{refused}"
    );
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("keys mismatch"), "{refused}");
    assert!(
        detail.contains("AP-99") && detail.contains("AP-33"),
        "{refused}"
    );
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "open",
        "the refused advance recorded a phase advance"
    );
}

#[tokio::test]
async fn preliminary_refuses_principles_catalog_count_mismatch() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let ids = ap_ids();
    preliminary_catalogue(
        &f,
        &project,
        catalogue_entries(&ids[..32]),
        json!({ "snapshot_sha256": snapshot_sha256() }),
        true,
        true,
    )
    .await;

    let (status, refused) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 422, "a short catalogue advanced: {refused}");
    assert_eq!(
        refused["type"], "architecture_principles_catalog_mismatch",
        "{refused}"
    );
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("carries 32 entries"), "{refused}");
    assert!(detail.contains("33 entries"), "{refused}");
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "open",
        "the refused advance recorded a phase advance"
    );
}

#[tokio::test]
async fn preliminary_refuses_principles_catalog_snapshot_hash_mismatch() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let ids = ap_ids();
    preliminary_catalogue(
        &f,
        &project,
        catalogue_entries(&ids),
        json!({ "snapshot_sha256": "0".repeat(64) }),
        true,
        true,
    )
    .await;

    let (status, refused) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 422, "a wrong snapshot hash advanced: {refused}");
    assert_eq!(
        refused["type"], "architecture_principles_catalog_mismatch",
        "{refused}"
    );
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("snapshot_sha256"), "{refused}");
    assert!(detail.contains("mismatches"), "{refused}");
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "open",
        "the refused advance recorded a phase advance"
    );
}

#[tokio::test]
async fn preliminary_refuses_tampered_entry_with_correct_snapshot_hash() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let ids = ap_ids();
    let mut entries = catalogue_entries(&ids);
    entries[32]["value"]["statement"] = json!("tampered statement");
    preliminary_catalogue(
        &f,
        &project,
        entries,
        json!({ "snapshot_sha256": snapshot_sha256() }),
        true,
        true,
    )
    .await;

    let (status, refused) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(
        status, 422,
        "a correct pinned hash let tampered entries advance: {refused}"
    );
    assert_eq!(
        refused["type"], "architecture_principles_catalog_mismatch",
        "{refused}"
    );
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("entries content mismatches"), "{refused}");
    assert!(detail.contains("AP-33"), "{refused}");
    assert!(detail.contains("statement"), "{refused}");
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "open",
        "the refused advance recorded a phase advance"
    );
}

#[tokio::test]
async fn preliminary_accepts_catalogue_without_meta_when_entries_match() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let ids = ap_ids();
    preliminary_catalogue(&f, &project, catalogue_entries(&ids), json!({}), true, true).await;

    let (status, out) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(
        status, 200,
        "a genuine v5 catalogue with matching entries and no snapshot meta was refused: {out}"
    );
    assert_eq!(out["closed_phase"], "preliminary", "{out}");
}

#[tokio::test]
async fn preliminary_refuses_catalogue_without_meta_when_entries_differ() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let ids = ap_ids();
    let mut entries = catalogue_entries(&ids);
    entries[32]["value"]["statement"] = json!("tampered statement");
    preliminary_catalogue(&f, &project, entries, json!({}), true, true).await;

    let (status, refused) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(
        status, 422,
        "a catalogue whose entries differ from the snapshot advanced: {refused}"
    );
    assert_eq!(
        refused["type"], "architecture_principles_catalog_mismatch",
        "{refused}"
    );
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("entries content mismatches"), "{refused}");
    assert!(detail.contains("AP-33"), "{refused}");
    assert!(detail.contains("statement"), "{refused}");
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "open",
        "the refused advance recorded a phase advance"
    );
}

#[tokio::test]
async fn preliminary_refuses_missing_derivation_and_realization() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let ids = ap_ids();
    preliminary_catalogue(
        &f,
        &project,
        catalogue_entries(&ids),
        json!({}),
        false,
        false,
    )
    .await;

    let (status, refused) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(
        status, 422,
        "missing derivation/realization advanced: {refused}"
    );
    assert_eq!(
        refused["type"], "architecture_principles_evidence_missing",
        "{refused}"
    );
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("principle_derivation"), "{refused}");
    assert!(detail.contains("principle_realization"), "{refused}");
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "open",
        "the refused advance recorded a phase advance"
    );
}

#[tokio::test]
async fn preliminary_selects_newest_approved_principles_catalogue() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    // An older approved catalogue (10 entries, the retired shape) stays approved after a
    // supersede; the gate must select the newest approved, non-superseded catalogue.
    let old_entries = catalogue_entries(&ap_ids()[..10]);
    let (old_id, old_approved) = create_principles_catalogue(
        &f,
        &project,
        "Old principles catalog",
        old_entries,
        json!({}),
    )
    .await;
    let old_version = old_approved["version"]
        .as_i64()
        .expect("the approved old catalogue version");
    let successor = arch::created(
        &f.running,
        "architecture.artifacts_supersede",
        json!({ "id": old_id }),
        Some(&format!("\"{old_version}\"")),
    )
    .await;
    let new_id = arch::id_of(&successor);
    let new_version = successor["version"]
        .as_i64()
        .expect("the supersede draft version");
    let updated = arch::ok(
        &f.running,
        "architecture.artifacts_update",
        json!({
            "id": new_id,
            "entries": catalogue_entries(&ap_ids()),
            "replace_entries": true,
            "meta": {},
        }),
        Some(&format!("\"{new_version}\"")),
    )
    .await;
    let updated_version = updated["version"]
        .as_i64()
        .expect("the updated successor version");
    arch::seed_artifact_board_decision(&f, &new_id).await;
    let (status, approved_new) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": new_id }),
        Some(&format!("\"{updated_version}\"")),
    )
    .await;
    assert_eq!(
        status, 200,
        "the distinct approver approves the successor: {approved_new}"
    );
    assert_eq!(approved_new["status"], "approved", "{approved_new}");
    approved(
        &f,
        &project,
        "principle_derivation",
        "preliminary",
        "psa",
        "diagram",
    )
    .await;
    approved(
        &f,
        &project,
        "principle_realization",
        "preliminary",
        "psa",
        "diagram",
    )
    .await;

    let (status, out) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(
        status, 200,
        "the newest approved non-superseded catalogue must be selected: {out}"
    );
    assert_eq!(out["closed_phase"], "preliminary", "{out}");
}
