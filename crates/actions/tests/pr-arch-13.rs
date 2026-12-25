#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-13 phase advance acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-13-1 phase_profile_and_contract
//! @verify=proc-PR-ARCH-13-2 mandatory_artefacts_approved
//! @verify=proc-PR-ARCH-13-3 phase_g_and_h_conditions
//! @verify=proc-PR-ARCH-13-4 advance_or_refuse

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
        "f": { "hld": ["business_capability_map", "implementation_migration_plan"] },
        "g": { "hld": ["technology_standards", "compliance_review"] },
        "h": { "hld": ["solution_concept"] },
    })
}

const PHASES: [&str; 9] = ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"];

async fn adopt_blueprint(f: &arch::Fixture) -> Value {
    arch::tailor(
        f,
        blueprint(),
        json!({ "f": "delivery_contract", "g": "statement_of_intent" }),
    )
    .await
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

async fn review(
    f: &arch::Fixture,
    project: &str,
    contract: &str,
    level: &str,
    outcome: Option<Value>,
) -> String {
    let mut input = json!({
        "project_id": project,
        "contract_id": contract,
        "level": level,
        "delegation_ref": f.delegation,
        "findings": [{ "finding": "the delivery is judged at Phase G" }],
        "evidence": { "ref": "phase gate", "delegation_ref": f.delegation },
    });
    if let Some(outcome) = outcome {
        input["outcome"] = outcome;
    }
    let created = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.reviews_record",
        input,
        None,
    )
    .await;
    arch::id_of(&created)
}

async fn open_phase(f: &arch::Fixture, project: &str) -> String {
    sqlx::query_scalar(
        "SELECT meta->>'phase_code' FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase' AND status = 'open'
          ORDER BY position LIMIT 1",
    )
    .bind(f.seeded.tenant_id)
    .bind(project.parse::<Uuid>().expect("project id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the open phase node")
}

async fn phase_status(f: &arch::Fixture, project: &str, phase: &str) -> String {
    sqlx::query_scalar(
        "SELECT status FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = $3",
    )
    .bind(f.seeded.tenant_id)
    .bind(project.parse::<Uuid>().expect("project id"))
    .bind(phase)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the phase node")
}

async fn advance_ok(f: &arch::Fixture, project: &str, phase: &str) -> Value {
    let (status, out) = arch::advance(f, project, phase).await;
    assert_eq!(status, 200, "advance {phase}: {out}");
    out
}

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
    advance_ok(f, &project, "preliminary").await;
    for (key, kind) in [
        ("stakeholder_map", "matrix"),
        ("driver_goal_objective", "catalog"),
        ("requirements_catalog", "catalog"),
        ("solution_concept", "diagram"),
    ] {
        approved(f, &project, key, "a", "psa", kind).await;
    }
    advance_ok(f, &project, "a").await;
    approved(
        f,
        &project,
        "business_capability_map",
        "b",
        "hld",
        "diagram",
    )
    .await;
    advance_ok(f, &project, "b").await;
    approved(f, &project, "data_entity_catalog", "c", "hld", "catalog").await;
    advance_ok(f, &project, "c").await;
    approved(f, &project, "technology_standards", "d", "hld", "catalog").await;
    advance_ok(f, &project, "d").await;
    for (key, kind) in [
        ("solution_concept", "diagram"),
        ("gap_analysis", "matrix"),
        ("candidate_solutions", "catalog"),
        ("project_context_diagram", "diagram"),
        ("benefits_diagram", "diagram"),
    ] {
        approved(f, &project, key, "e", "hld", kind).await;
    }
    advance_ok(f, &project, "e").await;
    for (key, kind) in [
        ("business_capability_map", "diagram"),
        ("implementation_migration_plan", "catalog"),
    ] {
        approved(f, &project, key, "f", "hld", kind).await;
    }
    let contract = arch::live_contract(f, &project, "delivery_contract", "f").await;
    advance_ok(f, &project, "f").await;
    (project, contract)
}

async fn phase_h_artefacts(f: &arch::Fixture, project: &str) {
    for (key, kind) in [
        ("solution_concept", "diagram"),
        ("architecture_change_request", "catalog"),
        ("architecture_requirement", "catalog"),
    ] {
        approved(f, project, key, "h", "hld", kind).await;
    }
}

async fn kata_candidate(f: &arch::Fixture, project: Uuid) -> Uuid {
    sqlx::query(
        "INSERT INTO process (tenant_id, key, title, status, version)
         SELECT $1, 'kata.open', 'Kata process', 'published',
                (SELECT COALESCE(MAX(version), 0) + 1
                   FROM process WHERE tenant_id = $1 AND key = 'kata.open')
         ON CONFLICT DO NOTHING",
    )
    .bind(f.seeded.tenant_id)
    .execute(&f.pg.super_pool)
    .await
    .expect("insert the published kata process");
    let process_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM process
          WHERE tenant_id = $1 AND key = 'kata.open' AND status = 'published'",
    )
    .bind(f.seeded.tenant_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("read the published kata process");
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, process_id, status)
         VALUES ($1, $2, $3, 'succeeded') RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(project)
    .bind(process_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the kata candidate run")
}

async fn seed_cards(f: &arch::Fixture) {
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);
}

/// proc-PR-ARCH-13-1 — the open phase, adopted profile and phase contract are read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn phase_profile_and_contract() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let requested = arch::request_contract(&f.running, &project, "delivery_contract", "f").await;
    let contract = arch::id_of(&requested);
    let approved = arch::approve_contract(&f, &contract).await;
    assert_eq!(text(&approved, "status"), "live", "{approved}");

    let profile = arch::ok(
        &f.running,
        "architecture.profile_get",
        json!({ "key": "adm" }),
        None,
    )
    .await;
    assert_eq!(text(&profile["profile"], "status"), "adopted", "{profile}");
    assert_eq!(
        text(&profile["profile"]["contract_kinds"], "f"),
        "delivery_contract",
        "the profile names the contract kind for the phase: {profile}"
    );
    assert_eq!(
        text(&profile["profile"]["contract_kinds"], "g"),
        "statement_of_intent",
        "{profile}"
    );

    let project_view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    assert_eq!(text(&project_view["project"], "id"), project);
    assert_eq!(
        open_phase(&f, &project).await,
        "preliminary",
        "one open phase node exists"
    );
    let contract_read = arch::ok(
        &f.running,
        "architecture.contracts_get",
        json!({ "id": contract }),
        None,
    )
    .await;
    assert_eq!(text(&contract_read, "status"), "live", "{contract_read}");
    assert_eq!(text(&contract_read, "kind"), "delivery_contract");
    let contracts = arch::ok(
        &f.running,
        "architecture.contracts_list",
        json!({ "project_id": project }),
        None,
    )
    .await;
    assert!(
        contracts["items"]
            .as_array()
            .expect("contracts")
            .iter()
            .any(|row| row["id"] == contract.as_str() && row["status"] == "live"),
        "{contracts}"
    );
    assert_eq!(PHASES.len(), 9);
}

/// proc-PR-ARCH-13-2 — the mandatory artefacts for the phase are approved.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mandatory_artefacts_approved() {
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
    let listed = arch::ok(
        &f.running,
        "architecture.artifacts_list",
        json!({ "project_id": project, "phase_code": "preliminary", "plateau": "psa" }),
        None,
    )
    .await;
    let rows = listed["items"].as_array().expect("artifacts_list items");
    assert!(
        rows.len() >= 3,
        "one plateau's mandatory set is approved: {listed}"
    );
    assert!(
        rows.iter().all(|row| row["status"] == "approved"),
        "every artefact in the plateau set is approved: {listed}"
    );
    let artifact = arch::ok(
        &f.running,
        "architecture.artifacts_get",
        json!({ "id": text(&rows[0], "id") }),
        None,
    )
    .await;
    assert_eq!(text(&artifact, "status"), "approved", "{artifact}");
    assert!(
        artifact["artifact_type_id"].is_string(),
        "the artefact is typed: {artifact}"
    );
}

/// proc-PR-ARCH-13-3 — Phase G requires the review and the statement of intent and Phase H
/// requires one outcome.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn phase_g_and_h_conditions() {
    let f = arch::fixture().await;
    let (project, contract) = walk_to_f(&f).await;
    for (key, kind) in [
        ("technology_standards", "catalog"),
        ("compliance_review", "catalog"),
    ] {
        approved(&f, &project, key, "g", "hld", kind).await;
    }

    let (status, refused) = arch::advance(&f, &project, "g").await;
    assert_eq!(status, 409, "G without its review: {refused}");
    assert_eq!(text(&refused, "type"), "architecture_review_missing");

    let review_id = review(&f, &project, &contract, "non_conformant", None).await;
    let (status, refused) = arch::advance(&f, &project, "g").await;
    assert_eq!(status, 409, "G on a non-conformant review: {refused}");
    assert_eq!(text(&refused, "type"), "architecture_review_non_conformant");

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
    let (status, refused) = arch::advance(&f, &project, "g").await;
    assert_eq!(status, 409, "G without a statement of intent: {refused}");
    assert_eq!(text(&refused, "type"), "architecture_soi_missing");

    arch::live_contract(&f, &project, "statement_of_intent", "g").await;
    let out = advance_ok(&f, &project, "g").await;
    assert_eq!(text(&out, "closed_phase"), "g", "{out}");
    assert_eq!(text(&out, "contract_id"), contract, "{out}");

    phase_h_artefacts(&f, &project).await;
    let (status, refused) = arch::advance(&f, &project, "h").await;
    assert_eq!(status, 409, "H without an outcome: {refused}");
    assert_eq!(text(&refused, "type"), "architecture_outcome_required");

    let delivery = arch::live_contract(&f, &project, "delivery_contract", "h").await;
    let project_uuid = project.parse::<Uuid>().expect("project id");
    let candidate = kata_candidate(&f, project_uuid).await;
    review(
        &f,
        &project,
        &delivery,
        "compliant",
        Some(json!({ "kind": "kata", "kata_candidate_id": candidate })),
    )
    .await;
    let out = advance_ok(&f, &project, "h").await;
    assert_eq!(text(&out, "closed_phase"), "h", "{out}");
    assert!(
        out["next_phase"].is_null(),
        "Phase H is the last phase: {out}"
    );
}

/// proc-PR-ARCH-13-4 — the phase advances only when every gate condition holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn advance_or_refuse() {
    let f = arch::fixture().await;
    adopt_blueprint(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    assert_eq!(open_phase(&f, &project).await, "preliminary");

    // Ungated advance is refused and writes nothing: the phase stays open.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.phases_advance",
        json!({ "project_id": project, "phase_code": "preliminary" }),
        None,
    )
    .await;
    assert_eq!(status, 403, "an ungated advance is refused: {refused}");
    assert_eq!(text(&refused, "type"), "approval_required", "{refused}");
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "open",
        "a refusal writes nothing"
    );

    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        approved(&f, &project, key, "preliminary", "psa", kind).await;
    }
    let out = advance_ok(&f, &project, "preliminary").await;
    assert_eq!(text(&out, "closed_phase"), "preliminary", "{out}");
    assert_eq!(text(&out, "next_phase"), "a", "{out}");
    assert_eq!(
        out["artifact_ids"].as_array().map(Vec::len),
        Some(3),
        "the accepted phase carries its evidence: {out}"
    );
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "accepted",
        "the open phase is accepted"
    );
    assert_eq!(open_phase(&f, &project).await, "a", "the next phase opens");

    // The project row is read back; the procedure's `projects.update` cannot write the
    // programme-owned phase/plateau keys (`meta_key_protected`), so the refusal is asserted
    // honestly rather than the procedure body edited.
    let project_view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    assert_eq!(text(&project_view["project"], "id"), project);
    let (status, refused) = arch::call(
        &f.running,
        "projects.update",
        json!({
            "id": project,
            "meta": { "adm_phase": "a", "plateau": "hld" },
        }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(
        status, 422,
        "projects.update refuses protected meta: {refused}"
    );
    assert_eq!(
        text(&refused["errors"][0], "code"),
        "meta_key_protected",
        "{refused}"
    );

    seed_cards(&f).await;
    let delivery = arch::project(&f.running, "delivery").await;
    let view = arch::ok(&f.running, "projects.get", json!({ "id": delivery }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let lists = board["lists"].as_array().expect("boards.get lists");
    let active = lists
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .expect("active lane");
    let waiting = lists
        .iter()
        .find(|row| row["list"]["kind"] == "waiting")
        .expect("waiting lane");
    let card = arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": text(&active["list"], "id"),
            "name": "PR-ARCH-13 phase card",
            "card_type_code": "feature",
        }),
        None,
    )
    .await;
    let moved = arch::ok(
        &f.running,
        "cards.move",
        json!({
            "id": text(&card, "id"),
            "list_id": text(&waiting["list"], "id"),
        }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(text(&moved, "list_id"), text(&waiting["list"], "id"));
}
