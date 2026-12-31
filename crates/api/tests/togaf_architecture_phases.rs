//! T9 (#81) D3 — the architecture project, its phase nodes and the contract gate.
//!
//! `rbuild -- test -p conveyor-api --test togaf_architecture_phases`.

use crate::arch;

use serde_json::json;
use uuid::Uuid;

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
    arch::approve_artifact(f, &id).await;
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
    let (status, out) = arch::advance(&f, &project, "preliminary").await;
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
    // join the set, so one approval does not satisfy the gate. A Preliminary advance with a
    // catalogue missing its derivation/realization evidence refuses 422 naming the defect.
    let (status, out) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(
        status, 422,
        "the mandatory principle diagrams are not approved yet: {out}"
    );
    assert_eq!(
        out["type"], "architecture_principles_evidence_missing",
        "{out}"
    );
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
    let (status, out) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 200, "Preliminary: {out}");
    assert_eq!(out["next_phase"], "a", "{out}");

    approved(&f, &project, "stakeholder_map", "a", "psa", "matrix").await;
    let (status, out) = arch::advance(&f, &project, "a").await;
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
    let (status, out) = arch::advance(&f, &project, "a").await;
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
    let (status, out) = arch::advance(&f, &project, "b").await;
    assert_eq!(status, 200, "B: {out}");
    assert_eq!(out["next_phase"], "c", "{out}");

    approved(&f, &project, "data_entity_catalog", "c", "hld", "catalog").await;
    let (status, out) = arch::advance(&f, &project, "c").await;
    assert_eq!(status, 200, "C: {out}");
    assert_eq!(out["next_phase"], "d", "{out}");

    approved(&f, &project, "technology_standards", "d", "hld", "catalog").await;
    let (status, out) = arch::advance(&f, &project, "d").await;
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
    let (status, out) = arch::advance(&f, &project, "e").await;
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
    let (status, out) = arch::advance(&f, &project, "f").await;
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
    let (status, _) = arch::advance(&f, &project, "preliminary").await;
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

    let (status, refused) = arch::advance(&f, &project, "a").await;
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
    let (status, _) = arch::advance(&f, &project, "preliminary").await;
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

    let (status, refused) = arch::advance(&f, &project, "a").await;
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
            "purpose": "revise the architecture work",
            "scope": "phase A replacement",
            "review_date": "2027-01-15",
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

    let (status, out) = arch::advance(&f, &project, "a").await;
    assert_eq!(status, 200, "the replacement contract is live: {out}");
    assert_eq!(out["closed_phase"], "a", "{out}");
}

// @verify=ART.8 — the phase gate refuses a draft artefact and a superseded contract and names
// the offending artefact and contract (v1-w2a-6 no longer reproduces).
// @verify=DESIGN-PUBLISH-01a2c136-aa5e-4 — the same generic fixture as ART.8, on no real project.
#[tokio::test]
async fn phase_progress_refuses_a_draft_artefact_and_a_superseded_contract() {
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
    let (status, _) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 200);

    let contract = arch::live_contract(&f, &project, "statement_of_architecture_work", "a").await;

    // A draft artefact is not evidence: the gate names it and writes nothing.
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
    let (status, refused) = arch::advance(&f, &project, "a").await;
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
        "the refusal does not name the draft artefact: {refused}"
    );

    // Approve the phase's set so nothing else is missing, then supersede its contract: the only
    // remaining obstacle is the contract, and the gate must name it.
    for (key, kind) in [
        ("stakeholder_map", "matrix"),
        ("driver_goal_objective", "catalog"),
        ("requirements_catalog", "catalog"),
        ("solution_concept", "diagram"),
    ] {
        approved(&f, &project, key, "a", "psa", kind).await;
    }
    arch::ok(
        &f.running,
        "architecture.contracts_supersede",
        json!({ "id": contract }),
        Some("\"2\""),
    )
    .await;
    let (status, refused) = arch::advance(&f, &project, "a").await;
    assert_eq!(
        status, 409,
        "a superseded contract opened the gate: {refused}"
    );
    assert_eq!(
        refused["type"], "architecture_contract_not_live",
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("statement_of_architecture_work"),
        "the refusal does not name the superseded contract: {refused}"
    );
}

// @verify=ART.6 — a draft board with an empty charter cannot be convened, so v1-p81-4 no longer
// reproduces.
#[tokio::test]
async fn a_draft_board_refuses_an_empty_charter() {
    let f = arch::fixture().await;
    let board = arch::created(
        &f.running,
        "architecture.board_open",
        json!({
            "kind": "architecture_board",
            "key": "empty-charter-board",
            "name": "Empty charter board",
        }),
        None,
    )
    .await;
    assert_eq!(board["status"], "draft", "{board}");
    let id = arch::id_of(&board);
    let (status, refused) = arch::call(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": id,
            "decision": "approved",
            "subject_kind": "board",
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "an empty charter convened a board: {refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("charter"),
        "the refusal does not name the charter: {refused}"
    );
    let read = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "id": id }),
        None,
    )
    .await;
    assert_eq!(
        read["status"], "draft",
        "the refused board left draft: {read}"
    );
}

/// ADMP3.1 — every architecture-governed project carries the nine ADM phase nodes exactly once:
/// for `project_type_code='architecture'` and for a project declaring `meta.adm_phase` (written
/// lowercase on write, case-insensitive on read), with no duplicates on reconcile.
#[tokio::test]
async fn phase_nodes_are_materialised_for_architecture_and_declared_projects() {
    let f = arch::fixture().await;
    let expected = ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"];

    async fn phase_nodes(
        f: &arch::Fixture,
        project: &str,
    ) -> Vec<(Option<String>, String, String)> {
        sqlx::query_as(
            "SELECT meta->>'phase_code', title, status FROM wbs_node
              WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
              ORDER BY position, created_at, id",
        )
        .bind(f.seeded.tenant_id)
        .bind(uuid::Uuid::parse_str(project).expect("a project id"))
        .fetch_all(&f.pg.super_pool)
        .await
        .expect("read the phase nodes")
    }

    let architecture = arch::project(&f.running, "architecture").await;
    let rows = phase_nodes(&f, &architecture).await;
    assert_eq!(
        rows.len(),
        9,
        "an architecture project has nine phase nodes: {rows:?}"
    );
    let codes: Vec<String> = rows
        .iter()
        .map(|(code, _, _)| code.clone().unwrap_or_default())
        .collect();
    assert_eq!(
        codes,
        expected.to_vec(),
        "phase codes are lowercase Preliminary + A–H"
    );
    for (code, title, status) in &rows {
        assert_eq!(status, "open", "{title}");
        assert_eq!(
            title,
            &format!("Phase {}", code.as_deref().unwrap_or_default())
        );
    }

    // Reconciling through projects.update adds no duplicate.
    let (status, _) = arch::call(
        &f.running,
        "projects.update",
        json!({"id": architecture, "description": "reconciled"}),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(phase_nodes(&f, &architecture).await.len(), 9);

    // A delivery project declaring meta.adm_phase gets the nine nodes on the write.
    let delivery = arch::created(
        &f.running,
        "projects.create",
        json!({"title": "Declared ADM delivery", "project_type_code": "delivery"}),
        None,
    )
    .await;
    let delivery_id = arch::id_of(&delivery);
    assert!(
        phase_nodes(&f, &delivery_id).await.is_empty(),
        "a project neither type architecture nor declaring adm_phase gets no phase nodes"
    );
    let (status, out) = arch::call(
        &f.running,
        "projects.programme_meta",
        json!({"id": delivery_id, "meta": {"adm_phase": "Preliminary"}}),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 200, "{out}");
    assert_eq!(
        out["project"]["meta"]["adm_phase"], "preliminary",
        "meta.adm_phase is written lowercase: {out}"
    );
    let rows = phase_nodes(&f, &delivery_id).await;
    assert_eq!(
        rows.len(),
        9,
        "the declared project has nine phase nodes: {rows:?}"
    );
    assert_eq!(
        rows.iter()
            .map(|(code, _, _)| code.clone().unwrap_or_default())
            .collect::<Vec<_>>(),
        expected.to_vec()
    );

    let version: i64 =
        sqlx::query_scalar("SELECT version FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(uuid::Uuid::parse_str(&delivery_id).expect("a project id"))
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("read the project version");
    let etag = format!("\"{version}\"");
    let (status, out) = arch::call(
        &f.running,
        "projects.programme_meta",
        json!({"id": delivery_id, "meta": {"adm_phase": "B"}}),
        Some(&etag),
    )
    .await;
    assert_eq!(status, 200, "{out}");
    assert_eq!(out["project"]["meta"]["adm_phase"], "b", "{out}");
    assert_eq!(
        phase_nodes(&f, &delivery_id).await.len(),
        9,
        "a second reconcile did not duplicate a phase node"
    );
}

/// ADMP3.1 backfill/reconciliation: `reconcile_adm_phases_tx` materialises the nine phase nodes
/// for every existing architecture-governed project (project_type_code='architecture' or a valid
/// meta.adm_phase) and is idempotent. This is the cold path the CLI
/// `conveyor migrate --tenant <slug> --reconcile-adm-phases` runs after deploy.
#[tokio::test]
async fn reconcile_adm_phases_backfills_existing_declared_projects() {
    let f = arch::fixture().await;
    let declared: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, meta)
         VALUES ($1, $2, 'Declared project', $3)
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(format!("DECL-{}", Uuid::now_v7().simple()))
    .bind(json!({"adm_phase": "Preliminary"}))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert a declared project");
    let architecture: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, project_type_code)
         VALUES ($1, $2, 'Architecture project', 'architecture')
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(format!("ARCH-{}", Uuid::now_v7().simple()))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert an architecture project");
    let neither: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Ordinary project')
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(format!("ORD-{}", Uuid::now_v7().simple()))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert an ordinary project");

    let mut tx = conveyor_store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scope the reconciliation");
    let reconciled =
        conveyor_store::architecture::reconcile_adm_phases_tx(&mut tx, f.seeded.tenant)
            .await
            .expect("reconcile the ADM phase nodes");
    tx.commit().await.expect("commit the reconciliation");
    let declared_ids = reconciled
        .iter()
        .find(|(id, _)| *id == declared)
        .map(|(_, ids)| ids.clone())
        .expect("the declared project is reconciled");
    let architecture_ids = reconciled
        .iter()
        .find(|(id, _)| *id == architecture)
        .map(|(_, ids)| ids.clone())
        .expect("the architecture project is reconciled");
    assert_eq!(
        declared_ids.len(),
        9,
        "declared project nodes: {declared_ids:?}"
    );
    assert_eq!(
        architecture_ids.len(),
        9,
        "architecture project nodes: {architecture_ids:?}"
    );
    assert!(
        reconciled.iter().all(|(id, _)| *id != neither),
        "an ordinary project was given phase nodes"
    );
    assert_eq!(
        phase_node_count(&f.pg.super_pool, f.seeded.tenant_id, declared).await,
        9
    );
    assert_eq!(
        phase_node_count(&f.pg.super_pool, f.seeded.tenant_id, architecture).await,
        9
    );
    assert_eq!(
        phase_node_count(&f.pg.super_pool, f.seeded.tenant_id, neither).await,
        0
    );

    let mut tx = conveyor_store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scope the second reconciliation");
    let second = conveyor_store::architecture::reconcile_adm_phases_tx(&mut tx, f.seeded.tenant)
        .await
        .expect("reconcile a second time");
    tx.commit().await.expect("commit the second reconciliation");
    assert!(
        second.iter().all(|(_, ids)| ids.is_empty()),
        "a second reconciliation inserted duplicate phase nodes: {second:?}"
    );
    assert_eq!(
        phase_node_count(&f.pg.super_pool, f.seeded.tenant_id, declared).await,
        9
    );
    assert_eq!(
        phase_node_count(&f.pg.super_pool, f.seeded.tenant_id, architecture).await,
        9
    );
}

async fn phase_node_count(pool: &sqlx::PgPool, tenant_id: Uuid, project_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'",
    )
    .bind(tenant_id)
    .bind(project_id)
    .fetch_one(pool)
    .await
    .expect("count phase nodes")
}
