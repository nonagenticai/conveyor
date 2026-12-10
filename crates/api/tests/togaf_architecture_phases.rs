//! T9 (#81) D3 — the architecture project, its phase nodes and the contract gate.
//!
//! `rbuild -- test -p conveyor-api --test togaf_architecture_phases`.

#[path = "architecture_support/mod.rs"]
mod arch;
#[path = "../../actions/tests/support/mod.rs"]
mod support;

use serde_json::json;

/// Create one artefact of a seeded standard type and approve it; returns its id.
async fn approved(
    f: &arch::Fixture,
    project: &str,
    key: &str,
    phase: &str,
    plateau: &str,
    kind: &str,
) -> String {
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
    let id = arch::id_of(&created);
    arch::approve_artifact(&f.running, &id).await;
    id
}

#[tokio::test]
async fn phases_a_to_f_pass_in_order() {
    let f = arch::fixture().await;
    arch::tailor(
        &f,
        json!({
            "preliminary": { "psa": ["principles_catalog"] },
            "a": { "psa": ["stakeholder_map"] },
            "b": { "hld": ["business_capability_map"] },
            "c": { "hld": ["data_entity_catalog"] },
            "d": { "hld": ["technology_standards"] },
            // A phase kept in the set keeps its mandatory rows (0102).
            "e": {
                "sd": ["solution_concept"],
                "hld": ["gap_analysis", "candidate_solutions", "project_context_diagram", "benefits_diagram"],
            },
            "f": { "sd": ["business_capability_map"], "hld": ["implementation_migration_plan"] },
        }),
        json!({
            "a": "statement_of_architecture_work",
            "f": "delivery_contract",
        }),
    )
    .await;
    let project = arch::project(&f.running, "architecture").await;

    // The project is born with its nine phase nodes; the first open phase is Preliminary.
    let (status, out) = arch::advance(&f.running, &project, "preliminary").await;
    assert_eq!(
        status, 409,
        "Preliminary's mandatory catalogue is not approved yet: {out}"
    );
    assert_eq!(out["type"], "architecture_artifact_missing", "{out}");
    approved(
        &f,
        &project,
        "principles_catalog",
        "preliminary",
        "psa",
        "principles_catalog",
    )
    .await;
    // The profile added the one type it tailored; the standard's other mandatory rows still
    // join the set, so one approval does not satisfy the gate.
    let (status, out) = arch::advance(&f.running, &project, "preliminary").await;
    assert_eq!(
        status, 409,
        "the mandatory principle diagrams are not approved yet: {out}"
    );
    assert_eq!(out["type"], "architecture_artifact_missing", "{out}");
    assert!(
        out["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("principle_derivation"),
        "artifact_type.mandatory was not read: {out}"
    );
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
    let (status, out) = arch::advance(&f.running, &project, "preliminary").await;
    assert_eq!(status, 200, "Preliminary: {out}");
    assert_eq!(out["next_phase"], "a", "{out}");

    approved(&f, &project, "stakeholder_map", "a", "psa", "matrix").await;
    let (status, out) = arch::advance(&f.running, &project, "a").await;
    assert_eq!(
        status, 409,
        "phase A's mandatory set is not approved yet: {out}"
    );
    assert!(
        out["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("driver_goal_objective"),
        "artifact_type.mandatory was not read: {out}"
    );
    approved(&f, &project, "driver_goal_objective", "a", "psa", "catalog").await;
    approved(&f, &project, "requirements_catalog", "a", "psa", "catalog").await;
    approved(&f, &project, "solution_concept", "a", "psa", "diagram").await;
    arch::live_contract(&f, &project, "statement_of_architecture_work", "a").await;
    let (status, out) = arch::advance(&f.running, &project, "a").await;
    assert_eq!(status, 200, "A: {out}");
    assert_eq!(out["closed_phase"], "a", "{out}");
    assert_eq!(out["next_phase"], "b", "{out}");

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
    assert_eq!(out["next_phase"], "c", "{out}");

    approved(&f, &project, "data_entity_catalog", "c", "hld", "catalog").await;
    let (status, out) = arch::advance(&f.running, &project, "c").await;
    assert_eq!(status, 200, "C: {out}");
    assert_eq!(out["next_phase"], "d", "{out}");

    approved(&f, &project, "technology_standards", "d", "hld", "catalog").await;
    let (status, out) = arch::advance(&f.running, &project, "d").await;
    assert_eq!(status, 200, "D: {out}");
    assert_eq!(out["next_phase"], "e", "{out}");

    // E and F borrow a seeded type: a tailored requirement may name any standard type, and an
    // absent set is refused rather than treated as satisfied.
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
    assert_eq!(out["next_phase"], "f", "{out}");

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
    arch::live_contract(&f, &project, "delivery_contract", "f").await;
    let (status, out) = arch::advance(&f.running, &project, "f").await;
    assert_eq!(status, 200, "F: {out}");
    assert_eq!(out["next_phase"], "g", "{out}");
}

#[tokio::test]
async fn a_draft_artefact_refuses_the_contract() {
    let f = arch::fixture().await;
    arch::tailor(
        &f,
        json!({ "a": { "psa": ["stakeholder_map"] } }),
        json!({ "a": "statement_of_architecture_work" }),
    )
    .await;
    let project = arch::project(&f.running, "architecture").await;
    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        approved(&f, &project, key, "preliminary", "psa", kind).await;
    }
    let (status, _) = arch::advance(&f.running, &project, "preliminary").await;
    assert_eq!(status, 200);

    // The artefact exists but is still a draft: the gate names it and writes nothing.
    let artifact_type_id = arch::type_id(&f.running, "stakeholder_map").await;
    arch::artifact(
        &f.running,
        "a",
        "psa",
        "matrix",
        "Stakeholder map",
        json!({ "project_id": project, "artifact_type_id": artifact_type_id }),
    )
    .await;
    let contract = arch::live_contract(&f, &project, "statement_of_architecture_work", "a").await;

    let (status, refused) = arch::advance(&f.running, &project, "a").await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_artifact_missing",
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("stakeholder_map"),
        "the refusal does not name the missing artefact: {refused}"
    );

    let listed = arch::ok(
        &f.running,
        "architecture.contracts_list",
        json!({ "project_id": project }),
        None,
    )
    .await;
    assert_eq!(
        listed["items"].as_array().expect("contracts").len(),
        1,
        "the refused advance wrote a contract row: {listed}"
    );
    let _ = contract;
}

#[tokio::test]
async fn a_contract_change_reopens_the_gate() {
    let f = arch::fixture().await;
    arch::tailor(
        &f,
        json!({ "a": { "psa": ["stakeholder_map"] } }),
        json!({ "a": "statement_of_architecture_work" }),
    )
    .await;
    let project = arch::project(&f.running, "architecture").await;
    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        approved(&f, &project, key, "preliminary", "psa", kind).await;
    }
    let (status, _) = arch::advance(&f.running, &project, "preliminary").await;
    assert_eq!(status, 200);
    for (key, kind) in [
        ("stakeholder_map", "matrix"),
        ("driver_goal_objective", "catalog"),
        ("requirements_catalog", "catalog"),
        ("solution_concept", "diagram"),
    ] {
        approved(&f, &project, key, "a", "psa", kind).await;
    }
    let contract = arch::live_contract(&f, &project, "statement_of_architecture_work", "a").await;

    let retired = arch::ok(
        &f.running,
        "architecture.contracts_supersede",
        json!({ "id": contract }),
        Some("\"2\""),
    )
    .await;
    assert_eq!(retired["status"], "superseded", "{retired}");

    let (status, refused) = arch::advance(&f.running, &project, "a").await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_contract_not_live",
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("statement_of_architecture_work"),
        "the refusal does not name the contract that reopens the gate: {refused}"
    );

    let replacement = arch::created(
        &f.running,
        "architecture.contracts_request",
        json!({
            "project_id": project,
            "kind": "statement_of_architecture_work",
            "phase_code": "a",
            "title": "Statement of architecture work — A (v2)",
            "body": {
                "assignment": "revised",
                "enacting_actions": ["architecture.contracts_approve"],
            },
            "supersedes_id": contract,
        }),
        None,
    )
    .await;
    let replacement_id = arch::id_of(&replacement);
    let old = arch::ok(
        &f.running,
        "architecture.contracts_get",
        json!({ "id": contract }),
        None,
    )
    .await;
    assert_eq!(old["superseded_by_id"], replacement_id, "{old}");
    arch::approve_contract(&f, &replacement_id).await;

    let (status, out) = arch::advance(&f.running, &project, "a").await;
    assert_eq!(status, 200, "the replacement contract is live: {out}");
    assert_eq!(out["closed_phase"], "a", "{out}");
}

// @verify=ART.6
#[tokio::test]
async fn a_draft_board_refuses_an_empty_charter() {
    // #2089 ART.6 / v1-p81-4: a board with no charter cannot govern anything; its own approval
    // is refused and it stays in draft.
    let f = arch::fixture().await;
    let (status, opened) = f
        .running
        .invoke(
            "architecture.board_open",
            arch::TOKEN,
            json!({
                "kind": "architecture_board",
                "key": format!("draft-board-{}", uuid::Uuid::now_v7().simple()),
                "name": "Draft board",
                "charter": "",
                "commissioning_authority": "P0 programme board",
                "decision_limits": {},
                "members": [{ "role": "chief architect" }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{opened}");
    let id = arch::id_of(arch::output(&opened));

    let (status, refused) = f
        .running
        .invoke(
            "architecture.board_decide",
            arch::TOKEN,
            json!({
                "body_id": id,
                "decision": "approved",
                "subject_kind": "board",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "an empty charter does not convene: {refused}");
    assert!(
        refused.to_string().contains("needs a charter"),
        "the refusal names the missing charter: {refused}"
    );

    let read = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "id": id }),
        None,
    )
    .await;
    assert_eq!(read["status"], "draft", "the board was activated: {read}");
}

// @verify=ART.8
#[tokio::test]
async fn phase_progress_refuses_a_draft_artefact_and_a_superseded_contract() {
    // #2089 ART.8 / v1-w2a-6: the gate names the offending row and its state, not only the
    // artefact-type key or the contract kind.
    let f = arch::fixture().await;
    arch::tailor(
        &f,
        json!({}),
        json!({ "a": "statement_of_architecture_work" }),
    )
    .await;
    let project = arch::project(&f.running, "architecture").await;

    // Two Preliminary artefacts approved; the third exists as a draft.
    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
    ] {
        approved(&f, &project, key, "preliminary", "psa", kind).await;
    }
    let type_id = arch::type_id(&f.running, "principle_realization").await;
    let extra =
        arch::artifact_extra(&f, &project, "principle_realization", "diagram", type_id).await;
    let draft = arch::artifact(
        &f.running,
        "preliminary",
        "psa",
        "diagram",
        "Principle realization (draft)",
        extra,
    )
    .await;
    let draft_id = arch::id_of(&draft);
    let (status, refused) = arch::advance(&f.running, &project, "preliminary").await;
    assert_eq!(status, 409, "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&draft_id),
        "the refusal does not name the draft artefact row: {refused}"
    );
    assert!(
        detail.contains("draft"),
        "the refusal does not name the artefact's state: {refused}"
    );

    // Close Preliminary, satisfy A, then supersede A's live contract.
    arch::approve_artifact(&f.running, &draft_id).await;
    let (status, out) = arch::advance(&f.running, &project, "preliminary").await;
    assert_eq!(status, 200, "preliminary closes: {out}");
    for (key, kind) in [
        ("stakeholder_map", "matrix"),
        ("driver_goal_objective", "catalog"),
        ("requirements_catalog", "catalog"),
        ("solution_concept", "diagram"),
    ] {
        approved(&f, &project, key, "a", "psa", kind).await;
    }
    let contract = arch::live_contract(&f, &project, "statement_of_architecture_work", "a").await;
    let retired = arch::ok(
        &f.running,
        "architecture.contracts_supersede",
        json!({ "id": contract }),
        Some("\"2\""),
    )
    .await;
    assert_eq!(retired["status"], "superseded", "{retired}");

    let (status, refused) = arch::advance(&f.running, &project, "a").await;
    assert_eq!(status, 409, "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&contract),
        "the refusal does not name the superseded contract row: {refused}"
    );
    assert!(
        detail.contains("superseded"),
        "the refusal does not name the contract's state: {refused}"
    );
}
