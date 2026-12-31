//! T9 / #526 — the ADM profile is a board-adopted instrument, not a client-supplied map.
//!
//! Findings v1-p81-1, v1-p81-3 and v1-u5a-t9-1: only an adopted profile governs a phase gate,
//! the standard's `artifact_type.mandatory` rows always join the profile's sets, `profile_tailor`
//! refuses an unknown key / a phase outside `phase_set` / a dropped mandatory type, an adopted
//! profile is immutable, and adoption cites an approved architecture-board decision about it.
//!
//! `cargo test -p conveyor-actions --test togaf_profile_gates`.

use crate::arch;
use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

/// The seeded standard's mandatory set for Preliminary through D.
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

fn tailor_input(key: &str, phase_set: Value, requirements: Value, kinds: Value) -> Value {
    json!({
        "key": key,
        "name": format!("Tailored ADM {key}"),
        "phase_set": phase_set,
        "artifact_requirements": requirements,
        "contract_kinds": kinds,
    })
}

async fn tailor(f: &arch::Fixture, input: Value) -> (u16, Value) {
    arch::call(&f.running, "architecture.profile_tailor", input, None).await
}

/// The approved board decision about one profile, returning its approval id.
async fn board_decision(f: &arch::Fixture, profile_id: &str) -> String {
    let board = arch::open_board(&f.running).await;
    let board_id = arch::id_of(&board);
    let decision = arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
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

/// Tailor a draft, take its board decision, and adopt it through the same action.
async fn adopt(
    f: &arch::Fixture,
    key: &str,
    phase_set: Value,
    requirements: Value,
    kinds: Value,
) -> Value {
    let input = tailor_input(key, phase_set.clone(), requirements.clone(), kinds.clone());
    let draft = arch::ok(&f.running, "architecture.profile_tailor", input, None).await;
    let decision = board_decision(f, &arch::id_of(&draft)).await;
    let mut input = tailor_input(key, phase_set, requirements, kinds);
    input["adopt_with_decision_id"] = json!(decision);
    arch::ok(&f.running, "architecture.profile_tailor", input, None).await
}

/// Create one approved artefact of a seeded type.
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

/// Write an adopted profile past the action, exactly as the finding's actor does.
async fn insert_profile(
    f: &arch::Fixture,
    key: &str,
    phase_set: &Value,
    requirements: Value,
    kinds: Value,
) {
    // An adopted profile must cite an existing board decision (0107); the finding under test is
    // the malformed requirement map, not the adoption evidence.
    let decision: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'architecture_board', 'architecture_board', 'approved')
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the board decision");
    sqlx::query(
        "INSERT INTO adm_profile
            (tenant_id, key, name, phase_set, artifact_requirements, contract_kinds,
             status, adopted_at, board_decision_id)
         VALUES ($1, $2, $3, $4, $5, $6, 'adopted', now(), $7)",
    )
    .bind(f.seeded.tenant_id)
    .bind(key)
    .bind(format!("Inserted {key}"))
    .bind(phase_set)
    .bind(requirements)
    .bind(kinds)
    .bind(decision)
    .execute(&f.pg.super_pool)
    .await
    .expect("insert an adopted profile");
}

async fn close_preliminary(f: &arch::Fixture, project: &str) {
    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        approved(f, project, key, "preliminary", "psa", kind).await;
    }
    let (status, out) = arch::advance(f, project, "preliminary").await;
    assert_eq!(status, 200, "Preliminary: {out}");
}

// @verify=DESIGN-PUBLISH-01a2c136-aa5e-3 — a phase stays open until its mandatory artefacts exist.
#[tokio::test]
async fn an_absent_or_partial_profile_set_does_not_satisfy_the_gate() {
    let f = arch::fixture().await;
    adopt(
        &f,
        "adm",
        json!(["preliminary"]),
        json!({ "preliminary": { "psa": P } }),
        json!({}),
    )
    .await;
    let project = arch::project(&f.running, "architecture").await;
    close_preliminary(&f, &project).await;

    // The finding's actor: an adopted profile with no requirement set at all, written past the
    // action (the action refuses to create it), then advanced by key.
    let phases = json!(["preliminary", "a", "b", "c", "d"]);
    insert_profile(&f, "empty-adm", &phases, json!({}), json!({})).await;
    insert_profile(
        &f,
        "partial-adm",
        &phases,
        json!({ "a": { "psa": ["stakeholder_map"] } }),
        json!({}),
    )
    .await;
    approved(&f, &project, "stakeholder_map", "a", "psa", "matrix").await;

    let (status, refused) = arch::advance_with_profile(&f, &project, "a", Some("empty-adm")).await;
    assert_eq!(
        status, 409,
        "an empty phase entry satisfied the gate: {refused}"
    );
    assert_eq!(
        refused["type"], "architecture_artifact_missing",
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("driver_goal_objective"),
        "an absent phase entry falls back to the standard's mandatory rows: {refused}"
    );

    let (status, refused) =
        arch::advance_with_profile(&f, &project, "a", Some("partial-adm")).await;
    assert_eq!(
        status, 409,
        "the profile subtracted the standard's mandatory rows: {refused}"
    );
    assert_eq!(
        refused["type"], "architecture_artifact_missing",
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("driver_goal_objective"),
        "artifact_type.mandatory was not read: {refused}"
    );
}

#[tokio::test]
async fn a_draft_profile_cannot_govern_the_gate() {
    let f = arch::fixture().await;
    let draft = arch::ok(
        &f.running,
        "architecture.profile_tailor",
        tailor_input(
            "adm",
            json!(["preliminary"]),
            json!({ "preliminary": { "psa": P } }),
            json!({}),
        ),
        None,
    )
    .await;
    assert_eq!(draft["status"], "draft", "{draft}");
    let project = arch::project(&f.running, "architecture").await;
    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        approved(&f, &project, key, "preliminary", "psa", kind).await;
    }

    // With only a draft in the tenant, the gate falls back to the standard (v1-p81-1); the
    // draft's own set never governs. The standard's preliminary artefacts are approved above,
    // so the phase closes on the standard — and the draft is still refused when named.
    let (status, governed) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(
        status, 200,
        "the standard governs when only a draft exists: {governed}"
    );

    let (status, refused) =
        arch::advance_with_profile(&f, &project, "preliminary", Some("adm")).await;
    assert_eq!(status, 409, "a named draft governed the gate: {refused}");
    assert_eq!(
        refused["type"], "architecture_profile_not_adopted",
        "{refused}"
    );
}

#[tokio::test]
async fn profile_tailor_refuses_an_empty_phase_set() {
    let f = arch::fixture().await;
    let (status, refused) = tailor(
        &f,
        tailor_input("no-phases", json!([]), json!({}), json!({})),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "phase_set", "{refused}");

    // An omitted phase_set is the same empty tailoring, not an accepted profile.
    let (status, refused) = tailor(&f, json!({ "key": "no-phases", "name": "No phases" })).await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "phase_set", "{refused}");
}

#[tokio::test]
async fn profile_tailor_refuses_an_unknown_requirement_key() {
    let f = arch::fixture().await;
    let (status, refused) = tailor(
        &f,
        tailor_input(
            "bad-key",
            json!(["a"]),
            json!({ "a": { "psa": ["stakeholder_map", "not_a_standard_type"] } }),
            json!({}),
        ),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"], "artifact_requirements",
        "{refused}"
    );
    assert!(
        refused["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("not_a_standard_type"),
        "{refused}"
    );
}

#[tokio::test]
async fn profile_tailor_refuses_a_phase_outside_the_set() {
    let f = arch::fixture().await;
    let (status, refused) = tailor(
        &f,
        tailor_input(
            "phase-outside",
            json!(["preliminary", "a"]),
            json!({
                "a": { "psa": A },
                "b": { "hld": ["business_capability_map"] },
            }),
            json!({}),
        ),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"], "artifact_requirements",
        "{refused}"
    );
    assert!(
        refused["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("phase_set"),
        "{refused}"
    );
}

#[tokio::test]
async fn profile_tailor_refuses_a_dropped_mandatory_type() {
    let f = arch::fixture().await;
    let (status, refused) = tailor(
        &f,
        tailor_input(
            "dropped-mandatory",
            json!(["preliminary", "a"]),
            json!({
                "preliminary": { "psa": P },
                "a": { "psa": ["stakeholder_map"] },
            }),
            json!({}),
        ),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"], "artifact_requirements",
        "{refused}"
    );
    assert!(
        refused["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("driver_goal_objective"),
        "{refused}"
    );
}

#[tokio::test]
async fn an_adopted_profile_cannot_be_rewritten() {
    let f = arch::fixture().await;
    let adopted = adopt(
        &f,
        "adm",
        json!(["preliminary"]),
        json!({ "preliminary": { "psa": P } }),
        json!({}),
    )
    .await;
    assert_eq!(adopted["status"], "adopted", "{adopted}");

    // A valid replacement payload still may not rewrite an adopted profile.
    let (status, refused) = tailor(
        &f,
        tailor_input(
            "adm",
            json!(["preliminary"]),
            json!({ "preliminary": { "psa": P } }),
            json!({ "preliminary": "statement_of_architecture_work" }),
        ),
    )
    .await;
    assert_eq!(status, 409, "an adopted profile was rewritten: {refused}");
    assert_eq!(refused["type"], "conflict", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("immutable"),
        "{refused}"
    );

    let read = arch::ok(
        &f.running,
        "architecture.profile_get",
        json!({ "key": "adm" }),
        None,
    )
    .await;
    assert_eq!(
        read["profile"]["artifact_requirements"]["preliminary"]["psa"][0], "principles_catalog",
        "the adopted requirements changed: {read}"
    );
    assert_eq!(
        read["profile"]["contract_kinds"],
        json!({}),
        "the adopted contract kinds changed: {read}"
    );
    assert_eq!(read["profile"]["status"], "adopted", "{read}");
}

#[tokio::test]
async fn adoption_requires_an_approved_decision_about_this_profile() {
    let f = arch::fixture().await;
    let input = tailor_input(
        "adm",
        json!(["preliminary"]),
        json!({ "preliminary": { "psa": P } }),
        json!({}),
    );
    let draft = arch::ok(
        &f.running,
        "architecture.profile_tailor",
        input.clone(),
        None,
    )
    .await;
    let profile_id = arch::id_of(&draft);

    // Any UUID is not a board decision.
    let mut random = input.clone();
    random["adopt_with_decision_id"] = json!(Uuid::now_v7().to_string());
    let (status, refused) =
        arch::call(&f.running, "architecture.profile_tailor", random, None).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_profile_decision_required",
        "{refused}"
    );

    // A decision about another profile does not adopt this one.
    arch::ok(
        &f.running,
        "architecture.profile_tailor",
        tailor_input(
            "other",
            json!(["preliminary"]),
            json!({ "preliminary": { "psa": P } }),
            json!({}),
        ),
        None,
    )
    .await;
    let decision = board_decision(&f, &profile_id).await;
    let mut wrong = tailor_input(
        "other",
        json!(["preliminary"]),
        json!({ "preliminary": { "psa": P } }),
        json!({}),
    );
    wrong["adopt_with_decision_id"] = json!(decision);
    let (status, refused) =
        arch::call(&f.running, "architecture.profile_tailor", wrong, None).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_profile_decision_required",
        "{refused}"
    );

    // A rejected decision is not an adoption.
    let board = arch::open_board(&f.running).await;
    let rejected = arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": arch::id_of(&board),
            "decision": "rejected",
            "evidence": { "charter": "PF-1" },
            "subject_kind": "adm_profile",
            "subject_id": profile_id,
        }),
        None,
    )
    .await;
    let mut refused_adoption = input.clone();
    refused_adoption["adopt_with_decision_id"] = rejected["approval_id"].clone();
    let (status, refused) = arch::call(
        &f.running,
        "architecture.profile_tailor",
        refused_adoption,
        None,
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_profile_decision_required",
        "{refused}"
    );

    // The approved decision about THIS profile adopts it, and the adopted profile opens the gate.
    let mut accepted = input;
    accepted["adopt_with_decision_id"] = json!(decision);
    let adopted = arch::ok(&f.running, "architecture.profile_tailor", accepted, None).await;
    assert_eq!(adopted["status"], "adopted", "{adopted}");
    assert_eq!(adopted["board_decision_id"], decision, "{adopted}");

    let project = arch::project(&f.running, "architecture").await;
    close_preliminary(&f, &project).await;
}

/// The standard must carry E–H, or an architecture profile can never satisfy a phase-E/F/H gate
/// (migration 0102). A profile naming the eight types is adopted; dropping one mandatory E–H
/// type from a phase the profile keeps is refused as a weakened gate.
#[tokio::test]
async fn the_standard_carries_the_architecture_tracks_e_to_h() {
    let f = arch::fixture().await;
    let requirements = json!({
        "preliminary": { "psa": P },
        "a": { "psa": A },
        "b": { "hld": ["business_capability_map"] },
        "c": { "hld": ["data_entity_catalog"] },
        "d": { "hld": ["technology_standards"] },
        "e": { "hld": ["gap_analysis", "candidate_solutions", "project_context_diagram", "benefits_diagram"] },
        "f": { "hld": ["implementation_migration_plan"] },
        "g": { "hld": ["compliance_review"] },
        "h": { "hld": ["architecture_change_request", "architecture_requirement"] },
    });
    let phases = json!(["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"]);
    let adopted = adopt(
        &f,
        "adm-e-h",
        phases.clone(),
        requirements.clone(),
        json!({ "g": "statement_of_intent", "h": "request_for_architecture" }),
    )
    .await;
    assert_eq!(adopted["status"], "adopted", "{adopted}");

    let mut weakened = requirements;
    weakened["e"] =
        json!({ "hld": ["gap_analysis", "candidate_solutions", "project_context_diagram"] });
    let (status, refused) = tailor(
        &f,
        tailor_input("adm-e-h-weak", phases, weakened, json!({})),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("benefits_diagram"),
        "{refused}"
    );
}

/// #1090 P1.3: the prepared profile v4 names the Phase C data set and stays a draft until the
/// Board adopts it.
#[tokio::test]
async fn the_prepared_profile_names_the_phase_c_set() {
    let f = arch::fixture().await;
    const PHASE_C: [&str; 17] = [
        "data_entity_catalog",
        "data_entity_business_function",
        "application_data",
        "conceptual_data",
        "logical_data",
        "data_dissemination",
        "application_portfolio",
        "interface_catalog",
        "application_organization",
        "role_application",
        "application_function",
        "application_interaction",
        "application_communication",
        "application_use_case",
        "process_application_realization",
        "application_migration",
        "software_distribution",
    ];
    let draft = arch::ok(
        &f.running,
        "architecture.profile_tailor",
        tailor_input(
            "conveyor-software-delivery-v4",
            json!(["c"]),
            json!({ "c": { "hld": PHASE_C } }),
            json!({}),
        ),
        None,
    )
    .await;
    assert_eq!(
        draft["status"], "draft",
        "the prepared profile adopted itself: {draft}"
    );
    let keys = draft["artifact_requirements"]["c"]["hld"]
        .as_array()
        .unwrap_or_else(|| panic!("the prepared profile has no Phase C HLD set: {draft}"));
    for key in PHASE_C {
        assert!(
            keys.iter().any(|value| value.as_str() == Some(key)),
            "the prepared profile is missing {key}: {draft}"
        );
    }
}

/// #1103: the read surface returns the Phase B notation types with their ids at b/hld, and
/// neither is mandatory, so no adopted profile's gate gains a requirement.
#[tokio::test]
async fn the_standard_carries_the_phase_b_notation_types() {
    let f = arch::fixture().await;
    // The fixture does not seed the standard; `tailor` does it on the profile path, and this
    // test reads the standard directly.
    arch::seed_standard(&f).await;
    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let standard = read["standard"]
        .as_array()
        .unwrap_or_else(|| panic!("profile_get returned no standard: {read}"));
    for key in ["business_use_case", "process_flow"] {
        let row = standard
            .iter()
            .find(|row| row["key"] == key)
            .unwrap_or_else(|| panic!("the standard is missing {key}: {read}"));
        assert_eq!(row["artifact_kind"], "diagram", "{key}: {row}");
        assert_eq!(row["phase_code"], "b", "{key}: {row}");
        assert_eq!(row["plateau"], "hld", "{key}: {row}");
        assert_eq!(
            row["mandatory"], false,
            "{key} must stay non-mandatory: {row}"
        );
        assert!(
            row["id"].as_str().is_some_and(|id| !id.is_empty()),
            "{key} has no artifact_type_id: {row}"
        );
    }
}

/// ADMP2.1 — the adopted profile and an approved principles catalogue cite an approved,
/// subject-bound architecture-board decision: `meta.subject_kind` and `meta.subject_id` name
/// the subject, and a decision citing another subject does not approve the artefact.
#[tokio::test]
async fn adopted_profile_and_principles_catalog_cite_subject_bound_board_decisions() {
    let f = arch::fixture().await;
    let adopted = adopt(
        &f,
        "adm",
        json!(["preliminary"]),
        json!({ "preliminary": { "psa": P } }),
        json!({}),
    )
    .await;
    let profile_id = arch::id_of(&adopted);
    let profile_decision = adopted["board_decision_id"]
        .as_str()
        .expect("the adopted profile cites its board decision")
        .to_owned();
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(Uuid::parse_str(&profile_decision).expect("the decision uuid"))
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("read the profile board decision");
    assert_eq!(meta["subject_kind"], "adm_profile", "{meta}");
    assert_eq!(meta["subject_id"], profile_id.as_str(), "{meta}");

    let board = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "key": "architecture-board" }),
        None,
    )
    .await;
    let board_id = arch::id_of(&board);
    let project = arch::project(&f.running, "architecture").await;
    let artifact_type_id = arch::type_id(&f.running, "principles_catalog").await;
    let created = arch::artifact(
        &f.running,
        "preliminary",
        "psa",
        "principles_catalog",
        "Conveyor architecture principles — PF-1",
        arch::artifact_extra(
            &f,
            &project,
            "principles_catalog",
            "principles_catalog",
            artifact_type_id,
        )
        .await,
    )
    .await;
    let artifact_id = arch::id_of(&created);

    // Without any decision the principles catalogue cannot be approved.
    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": artifact_id }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 409, "an unbound catalogue was approved: {refused}");
    assert_eq!(
        refused["type"], "architecture_board_decision_required",
        "{refused}"
    );

    let decision = arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
            "decision": "approved",
            "evidence": { "catalogue": "AP-01…AP-33" },
            "subject_kind": "artifact",
            "subject_id": artifact_id,
        }),
        None,
    )
    .await;
    let decision_id = decision["approval_id"]
        .as_str()
        .expect("the board decision id")
        .to_owned();
    let decision_meta: Value =
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(Uuid::parse_str(&decision_id).expect("the decision uuid"))
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("read the artefact board decision");
    assert_eq!(decision_meta["subject_kind"], "artifact", "{decision_meta}");
    assert_eq!(
        decision_meta["subject_id"],
        artifact_id.as_str(),
        "{decision_meta}"
    );

    let (status, approved) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": artifact_id }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(
        status, 200,
        "the distinct approver approves the catalogue: {approved}"
    );
    assert_eq!(approved["status"], "approved", "{approved}");

    // A board decision about this catalogue does not approve a DIFFERENT catalogue.
    let other = arch::artifact(
        &f.running,
        "preliminary",
        "psa",
        "principles_catalog",
        "Second Principles catalog",
        arch::artifact_extra(
            &f,
            &project,
            "principles_catalog",
            "principles_catalog",
            arch::type_id(&f.running, "principles_catalog").await,
        )
        .await,
    )
    .await;
    let other_id = arch::id_of(&other);
    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": other_id }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(
        status, 409,
        "a decision about another catalogue approved this one: {refused}"
    );
    assert_eq!(
        refused["type"], "architecture_board_decision_required",
        "{refused}"
    );
    let mut tx = conveyor_store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scope the subject-decision read");
    let missing = conveyor_store::architecture::principles_catalogs_missing_board_decision_tx(
        &mut tx,
        f.seeded.tenant,
    )
    .await
    .expect("read missing principles board decisions");
    tx.rollback().await.expect("rollback");
    assert!(
        missing.is_empty(),
        "the board-decided principles catalogue is still reported missing: {missing:?}"
    );
}
