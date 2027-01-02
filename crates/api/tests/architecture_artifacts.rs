//! T9 (#81) D1 — the artefact standard, the typed repository and reuse.
//!
//! `rbuild -- test -p conveyor-api --test architecture_artifacts`.

use crate::arch;
use crate::support;

use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn a_catalog_is_queryable_rows() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let document = arch::document(
        &f.pg,
        f.seeded.tenant_id,
        Some(&project),
        "Principles catalog",
    )
    .await;
    let entries: Vec<_> = (1..=10)
        .map(|i| {
            json!({
                "axis_a": format!("PR-{i}"),
                "value": { "statement": format!("Principle {i}"), "rationale": "because" },
                "position": i,
            })
        })
        .collect();
    let artifact_type_id = arch::type_id(&f.running, "principles_catalog").await;
    let created = arch::artifact(
        &f.running,
        "preliminary",
        "psa",
        "principles_catalog",
        "Principles catalog",
        json!({
            "project_id": project,
            "artifact_type_id": artifact_type_id,
            "change_initiative": "the architecture programme",
            "purpose": "catalogue the adopted principles",
            "stakeholders": ["the architecture board"],
            "scope": "the delivery programme's architecture repository",
            "document_id": document,
            "entries": entries,
        }),
    )
    .await;
    let id = arch::id_of(&created);
    arch::approve_artifact(&f, &id).await;

    let got = arch::ok(
        &f.running,
        "architecture.artifacts_get",
        json!({ "id": id }),
        None,
    )
    .await;
    assert_eq!(got["artifact_kind"], "principles_catalog", "{got}");
    assert_eq!(got["artifact_version"], 1, "{got}");
    assert_eq!(got["author_id"], f.seeded.user_id.to_string(), "{got}");
    assert!(
        got["reviewer_id"].is_string(),
        "the reviewer is not named after approval: {got}"
    );
    assert_eq!(got["document_id"], document, "{got}");

    let listed = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": id }),
        None,
    )
    .await;
    let rows = listed["items"].as_array().expect("entries");
    assert_eq!(rows.len(), 10, "{listed}");
    assert_eq!(rows[0]["axis_a"], "PR-1", "{listed}");
    assert_eq!(rows[0]["artifact_id"], id, "{listed}");
}

#[tokio::test]
async fn an_approved_artefact_is_immutable() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let document =
        arch::document(&f.pg, f.seeded.tenant_id, Some(&project), "Stakeholder map").await;
    let artifact_type_id = arch::type_id(&f.running, "stakeholder_map").await;
    let created = arch::artifact(
        &f.running,
        "a",
        "psa",
        "matrix",
        "Stakeholder map",
        json!({
            "project_id": project,
            "artifact_type_id": artifact_type_id,
            "change_initiative": "the architecture programme",
            "purpose": "map the stakeholders of the architecture",
            "stakeholders": ["the architecture board"],
            "scope": "the delivery programme's architecture repository",
            "document_id": document,
            "entries": [{ "axis_a": "Sponsor", "axis_b": "Interest", "value": "high" }],
        }),
    )
    .await;
    let id = arch::id_of(&created);
    arch::approve_artifact(&f, &id).await;

    let (status, refused) = arch::call(
        &f.running,
        "architecture.artifacts_update",
        json!({ "id": id, "title": "Changed after approval" }),
        Some("\"2\""),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_approved_immutable",
        "{refused}"
    );

    let next = arch::created(
        &f.running,
        "architecture.artifacts_supersede",
        json!({ "id": id }),
        Some("\"2\""),
    )
    .await;
    assert_eq!(next["artifact_version"], 2, "{next}");
    assert_eq!(next["status"], "draft", "{next}");
    assert_eq!(next["supersedes_id"], id, "{next}");

    let old = arch::ok(
        &f.running,
        "architecture.artifacts_get",
        json!({ "id": id }),
        None,
    )
    .await;
    assert_eq!(
        old["status"], "approved",
        "the predecessor row is unchanged by a supersede (AS-06 svc-06.4): {old}"
    );
    assert_eq!(old["title"], "Stakeholder map", "{old}");
    assert_eq!(old["superseded_by_id"], serde_json::Value::Null, "{old}");
}

#[tokio::test]
async fn reuse_is_searchable_across_plateaus() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    // A link joins two artefacts of ONE project (#526); the reuse property under test is the
    // plateau search, not a project boundary.
    let project = arch::project(&f.running, "architecture").await;

    let enterprise_type = arch::type_id(&f.running, "business_capability_map").await;
    let enterprise = arch::artifact(
        &f.running,
        "b",
        "hld",
        "diagram",
        "Enterprise capability map",
        arch::artifact_extra(
            &f,
            &project,
            "business_capability_map",
            "diagram",
            enterprise_type,
        )
        .await,
    )
    .await;
    let enterprise_id = arch::id_of(&enterprise);
    arch::approve_artifact(&f, &enterprise_id).await;

    let solution_type = arch::type_id(&f.running, "solution_concept").await;
    let solution = arch::artifact(
        &f.running,
        "a",
        "sd",
        "diagram",
        "Solution concept reuse probe",
        arch::artifact_extra(&f, &project, "solution_concept", "diagram", solution_type).await,
    )
    .await;
    let solution_id = arch::id_of(&solution);
    arch::approve_artifact(&f, &solution_id).await;

    arch::ok(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": solution_id,
            "to_artifact_id": enterprise_id,
            "kind": "reuse",
        }),
        None,
    )
    .await;

    let found = arch::ok(
        &f.running,
        "architecture.repository_search",
        json!({ "query": "reuse probe", "plateau": "sd" }),
        None,
    )
    .await;
    let ids: Vec<&str> = found["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|row| row["id"].as_str())
        .collect();
    assert!(ids.contains(&solution_id.as_str()), "{found}");
    assert!(
        ids.contains(&enterprise_id.as_str()),
        "the reused HLD artefact is not returned across plateaus: {found}"
    );

    let links = arch::ok(
        &f.running,
        "architecture.artifacts_links",
        json!({ "id": solution_id }),
        None,
    )
    .await;
    assert_eq!(links["items"][0]["kind"], "reuse", "{links}");
}

/// Every link row of the tenant, read as the superuser so a refused insert cannot hide behind
/// the request's own scope.
async fn link_rows(f: &arch::Fixture) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM architecture_artifact_link WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count the tenant's links")
}

#[tokio::test]
async fn a_link_across_projects_is_refused() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let home = arch::project(&f.running, "architecture").await;
    let other = arch::project(&f.running, "architecture").await;
    let artifact_type_id = arch::type_id(&f.running, "solution_concept").await;
    let from = arch::artifact(
        &f.running,
        "a",
        "sd",
        "diagram",
        "Home solution",
        json!({ "project_id": home, "artifact_type_id": artifact_type_id }),
    )
    .await;
    let to = arch::artifact(
        &f.running,
        "a",
        "sd",
        "diagram",
        "Other project's solution",
        json!({ "project_id": other, "artifact_type_id": artifact_type_id }),
    )
    .await;

    let (status, refused) = arch::call(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": arch::id_of(&from),
            "to_artifact_id": arch::id_of(&to),
            "kind": "reuse",
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "a cross-project link was written: {refused}");
    assert_eq!(refused["type"], "conflict", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("same project"),
        "the refusal does not name the project boundary: {refused}"
    );
    assert_eq!(link_rows(&f).await, 0, "a refused link wrote a row");
}

#[tokio::test]
async fn a_link_across_tenants_is_refused() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let home = arch::project(&f.running, "architecture").await;
    let artifact_type_id = arch::type_id(&f.running, "solution_concept").await;
    let from = arch::artifact(
        &f.running,
        "a",
        "sd",
        "diagram",
        "Home solution",
        json!({ "project_id": home, "artifact_type_id": artifact_type_id }),
    )
    .await;

    // A second tenant's artefact is invisible to this request's scope: the join cannot see it,
    // so the link is refused exactly as a project-boundary crossing is.
    let foreign_tenant: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('link-foreign', 'Foreign') RETURNING id",
    )
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the foreign tenant");
    let foreign_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'FOREIGN', 'Foreign') RETURNING id",
    )
    .bind(foreign_tenant)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the foreign project");
    let foreign: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, $2, 'a', 'sd', 'diagram', 'Foreign solution')
         RETURNING id",
    )
    .bind(foreign_tenant)
    .bind(foreign_project)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the foreign artefact");

    let (status, refused) = arch::call(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": arch::id_of(&from),
            "to_artifact_id": foreign,
            "kind": "reuse",
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "a cross-tenant link was written: {refused}");
    assert_eq!(refused["type"], "conflict", "{refused}");
    assert_eq!(link_rows(&f).await, 0, "a refused link wrote a row");
}

/// #1090 P2.1: a diagram is a document plus a viewpoint; no document means no approval.
#[tokio::test]
async fn a_diagram_without_a_document_is_refused() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let artifact_type_id = arch::type_id(&f.running, "solution_concept").await;
    let created = arch::artifact(
        &f.running,
        "a",
        "psa",
        "diagram",
        "Solution concept",
        json!({
            "project_id": project,
            "artifact_type_id": artifact_type_id,
            "change_initiative": "the architecture programme",
            "purpose": "show the solution concept",
            "stakeholders": ["the architecture board"],
            "scope": "the delivery programme's architecture repository",
            "meta": { "viewpoint": "the delivery chain" },
        }),
    )
    .await;
    let id = arch::id_of(&created);
    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": id }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_artifact_incomplete",
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("document_id"),
        "{refused}"
    );
}

/// #1090 P2.2: a diagram without a viewpoint is refused even when it has a document.
#[tokio::test]
async fn a_diagram_without_a_viewpoint_is_refused() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let document = arch::document(
        &f.pg,
        f.seeded.tenant_id,
        Some(&project),
        "Solution concept diagram",
    )
    .await;
    let artifact_type_id = arch::type_id(&f.running, "solution_concept").await;
    let created = arch::artifact(
        &f.running,
        "a",
        "psa",
        "diagram",
        "Solution concept",
        json!({
            "project_id": project,
            "artifact_type_id": artifact_type_id,
            "change_initiative": "the architecture programme",
            "purpose": "show the solution concept",
            "stakeholders": ["the architecture board"],
            "scope": "the delivery programme's architecture repository",
            "document_id": document,
        }),
    )
    .await;
    let id = arch::id_of(&created);
    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": id }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_artifact_incomplete",
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("meta.viewpoint"),
        "{refused}"
    );
}

/// #1090 P2.3: a catalogue with no entries is not a catalogue.
#[tokio::test]
async fn an_empty_catalogue_is_refused() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let document = arch::document(
        &f.pg,
        f.seeded.tenant_id,
        Some(&project),
        "Data entity catalog",
    )
    .await;
    let artifact_type_id = arch::type_id(&f.running, "data_entity_catalog").await;
    let created = arch::artifact(
        &f.running,
        "c",
        "hld",
        "catalog",
        "Data entity catalog",
        json!({
            "project_id": project,
            "artifact_type_id": artifact_type_id,
            "change_initiative": "the architecture programme",
            "purpose": "catalogue the data entities",
            "stakeholders": ["the architecture board"],
            "scope": "the delivery programme's architecture repository",
            "document_id": document,
        }),
    )
    .await;
    let id = arch::id_of(&created);
    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": id }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_artifact_incomplete",
        "{refused}"
    );
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("entries"),
        "{refused}"
    );
}

/// #1090 P2.4: a complete diagram is approved and its document is read back.
#[tokio::test]
async fn a_complete_diagram_is_approved() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let document = arch::document(
        &f.pg,
        f.seeded.tenant_id,
        Some(&project),
        "Solution concept diagram",
    )
    .await;
    let artifact_type_id = arch::type_id(&f.running, "solution_concept").await;
    let created = arch::artifact(
        &f.running,
        "a",
        "psa",
        "diagram",
        "Solution concept",
        json!({
            "project_id": project,
            "artifact_type_id": artifact_type_id,
            "change_initiative": "the architecture programme",
            "purpose": "show the solution concept",
            "stakeholders": ["the architecture board"],
            "scope": "the delivery programme's architecture repository",
            "document_id": document,
            "meta": { "viewpoint": "the delivery chain" },
        }),
    )
    .await;
    let id = arch::id_of(&created);
    let approved = arch::approve_artifact(&f, &id).await;
    assert_eq!(approved["status"], "approved", "{approved}");
    let got = arch::ok(
        &f.running,
        "architecture.artifacts_get",
        json!({ "id": id }),
        None,
    )
    .await;
    assert_eq!(got["document_id"], document, "{got}");
}

// @verify=ART.1 — the type-create action returns the reusable artifact_type row it wrote, and
// refuses a reserved or malformed key (v1's missing type-create action no longer reproduces).
#[tokio::test]
async fn a_type_can_be_created() {
    let f = arch::fixture().await;
    let created = arch::created(
        &f.running,
        "architecture.types_create",
        json!({ "key": "capability_model", "name": "Capability Model" }),
        None,
    )
    .await;
    assert_eq!(created["key"], "capability_model", "{created}");
    assert_eq!(created["name"], "Capability Model", "{created}");
    assert_eq!(created["artifact_kind"], "catalog", "{created}");
    assert_eq!(created["mandatory"], false, "{created}");
    let id = arch::id_of(&created);

    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let rows = read["standard"].as_array().expect("the standard");
    assert!(
        rows.iter()
            .any(|row| row["id"].as_str() == Some(id.as_str()) && row["key"] == "capability_model"),
        "the created type is not in the tenant's standard: {read}"
    );

    // A key the standard already reserves is refused rather than shadowed by a second row.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.types_create",
        json!({ "key": "principles_catalog", "name": "Shadow" }),
        None,
    )
    .await;
    assert_eq!(status, 409, "a reserved key was written: {refused}");
    assert_eq!(refused["type"], "conflict", "{refused}");

    // A key that is not lower_snake_case could never resolve a requirement.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.types_create",
        json!({ "key": "Not A Key", "name": "Bad" }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
}

// @verify=ART.9 — unprojected rows written by tenant A are invisible to tenant B, so the v1
// finding v1-p81-5 no longer reproduces.
#[tokio::test]
async fn an_unprojected_artefact_refuses_another_tenant() {
    let f = arch::fixture().await;
    // The legacy defect's rows carry no project. The create action now requires one, so the
    // unprojected rows are written directly for tenant A.
    let first: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, NULL, 'a', 'psa', 'diagram', 'Unprojected A') RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the first unprojected artefact");
    let second: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, NULL, 'a', 'psa', 'diagram', 'Unprojected B') RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the second unprojected artefact");
    sqlx::query(
        "INSERT INTO architecture_artifact_link
             (tenant_id, from_artifact_id, to_artifact_id, kind)
         VALUES ($1, $2, $3, 'reuse')",
    )
    .bind(f.seeded.tenant_id)
    .bind(first)
    .bind(second)
    .execute(&f.pg.super_pool)
    .await
    .expect("insert the unprojected link");

    // Tenant B is a second tenant and principal.
    support::seed(&f.pg, "dev-b", "bob", "Bob").await;

    let (status, refused) = arch::call_as(
        &f.running,
        "dev:bob",
        "architecture.artifacts_get",
        json!({ "id": first }),
        None,
    )
    .await;
    assert_eq!(
        status, 404,
        "tenant B read tenant A's unprojected artefact: {refused}"
    );

    let (status, refused) = arch::call_as(
        &f.running,
        "dev:bob",
        "architecture.artifacts_links",
        json!({ "id": first }),
        None,
    )
    .await;
    assert!(
        status == 404
            || refused["items"]
                .as_array()
                .is_some_and(|items| items.is_empty()),
        "tenant B read tenant A's unprojected link: {refused}"
    );

    let (status, refused) = arch::call_as(
        &f.running,
        "dev:bob",
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": first,
            "to_artifact_id": second,
            "kind": "reuse",
        }),
        None,
    )
    .await;
    assert!(
        status == 404 || status == 409,
        "tenant B linked tenant A's unprojected artefacts: {refused}"
    );
    let written: i64 =
        sqlx::query_scalar("SELECT count(*) FROM architecture_artifact_link WHERE tenant_id = $1")
            .bind(f.seeded.tenant_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count tenant A's links");
    assert_eq!(written, 1, "a refused cross-tenant link wrote a row");
}

// @verify=ART.12 — a phase close emits its `architecture_phase.closed` lifecycle literal.
#[tokio::test]
async fn a_phase_close_emits_architecture_phase_closed() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        let artifact_type_id = arch::type_id(&f.running, key).await;
        let extra = arch::artifact_extra(&f, &project, key, kind, artifact_type_id).await;
        let created = arch::artifact(&f.running, "preliminary", "psa", kind, key, extra).await;
        let id = arch::id_of(&created);
        arch::approve_artifact(&f, &id).await;
    }
    let (status, out) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 200, "the phase did not close: {out}");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'architecture_phase.closed'",
    )
    .bind(f.seeded.tenant_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count the phase-close events");
    assert!(
        events >= 1,
        "the phase close emitted no architecture_phase.closed event"
    );
}

// @verify=ART.16 — the delete half of delete-or-supersede removes a duplicate while the
// superseded predecessor is retained, so the duplicate group no longer exists.
#[tokio::test]
async fn a_duplicate_is_deleted_and_the_superseded_row_retained() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let artifact_type_id = arch::type_id(&f.running, "principles_catalog").await;
    let extra = arch::artifact_extra(
        &f,
        &project,
        "PR-DUP",
        "principles_catalog",
        artifact_type_id,
    )
    .await;

    // The duplicate group: two rows carrying the same content.
    let keeper = arch::artifact(
        &f.running,
        "preliminary",
        "psa",
        "principles_catalog",
        "Principles catalog",
        extra.clone(),
    )
    .await;
    let keeper_id = arch::id_of(&keeper);
    let duplicate = arch::artifact(
        &f.running,
        "preliminary",
        "psa",
        "principles_catalog",
        "Principles catalog",
        extra,
    )
    .await;
    let duplicate_id = arch::id_of(&duplicate);

    // Supersede the keeper: the superseded predecessor row is retained.
    let successor = arch::created(
        &f.running,
        "architecture.artifacts_supersede",
        json!({ "id": keeper_id }),
        Some("\"1\""),
    )
    .await;
    let successor_id = arch::id_of(&successor);

    // Delete the duplicate outright. The action is destructive, so the call names an approved
    // gate for exactly this object (`artifact/<id>`); the engine refuses it otherwise.
    let gate = support::approved_gate(
        &f.pg,
        f.seeded.tenant,
        &f.running,
        "dev:alice",
        "architecture.artifacts_delete",
        &json!({ "id": duplicate_id }),
    )
    .await;
    let (status, body) = f
        .running
        .invoke_approved(
            "architecture.artifacts_delete",
            "dev:alice",
            json!({ "id": duplicate_id }),
            Some("\"1\""),
            gate,
        )
        .await;
    assert_eq!(status, 200, "the gated delete executes: {body}");
    let deleted = arch::output(&body);
    assert_eq!(deleted["id"], duplicate_id, "{deleted}");

    let (status, gone) = arch::call(
        &f.running,
        "architecture.artifacts_get",
        json!({ "id": duplicate_id }),
        None,
    )
    .await;
    assert_eq!(status, 404, "the duplicate survived the delete: {gone}");

    let retained = arch::ok(
        &f.running,
        "architecture.artifacts_get",
        json!({ "id": keeper_id }),
        None,
    )
    .await;
    assert_eq!(
        retained["status"], "draft",
        "the predecessor row is unchanged by a supersede (AS-06 svc-06.4): {retained}"
    );

    let listed = arch::ok(
        &f.running,
        "architecture.artifacts_list",
        json!({ "project_id": project }),
        None,
    )
    .await;
    let ids: Vec<&str> = listed["items"]
        .as_array()
        .expect("artefacts")
        .iter()
        .filter_map(|row| row["id"].as_str())
        .collect();
    assert!(
        ids.contains(&keeper_id.as_str()),
        "the superseded row was not retained: {listed}"
    );
    assert!(
        ids.contains(&successor_id.as_str()),
        "the successor row is missing: {listed}"
    );
    assert!(
        !ids.contains(&duplicate_id.as_str()),
        "the duplicate group still exists: {listed}"
    );
}

/// #3152 METAENF.1 — approval refuses an artefact whose mandatory metadata is blank, and
/// approves one carrying all four fields. Every artefact kind is checked for each field.
#[tokio::test]
async fn approval_refuses_blank_mandatory_metadata_for_every_kind() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;

    let kinds = [
        ("catalog", "data_entity_catalog", "c", "hld"),
        (
            "principles_catalog",
            "principles_catalog",
            "preliminary",
            "psa",
        ),
        ("matrix", "stakeholder_map", "a", "psa"),
        ("diagram", "solution_concept", "a", "psa"),
    ];
    for (kind, key, phase, plateau) in kinds {
        let artifact_type_id = arch::type_id(&f.running, key).await;
        for field in ["change_initiative", "purpose", "stakeholders", "scope"] {
            let mut extra =
                arch::artifact_extra(&f, &project, key, kind, artifact_type_id.clone()).await;
            extra[field] = if field == "stakeholders" {
                json!([])
            } else {
                json!("   ")
            };
            let created = arch::artifact(&f.running, phase, plateau, kind, key, extra).await;
            let id = arch::id_of(&created);
            if kind == "principles_catalog" {
                arch::seed_artifact_board_decision(&f, &id).await;
            }
            let etag = format!("\"{}\"", created["version"]);
            let (status, refused) = arch::call_as(
                &f.running,
                support::REVIEWER,
                "architecture.artifacts_approve",
                json!({ "id": id }),
                Some(&etag),
            )
            .await;
            assert_eq!(
                status, 409,
                "a {kind} artefact with blank {field} was approved: {refused}"
            );
            assert_eq!(
                refused["type"], "architecture_artifact_incomplete",
                "{kind}/{field}: {refused}"
            );
            let detail = refused["detail"].as_str().unwrap_or_default();
            assert!(
                detail.contains(field),
                "the refusal for a blank {field} on a {kind} does not name the field: {refused}"
            );
        }

        // Carrying all four mandatory metadata fields and the kind content approves.
        let extra = arch::artifact_extra(&f, &project, key, kind, artifact_type_id).await;
        let created = arch::artifact(&f.running, phase, plateau, kind, key, extra).await;
        let approved = arch::approve_artifact(&f, &arch::id_of(&created)).await;
        assert_eq!(
            approved["status"], "approved",
            "a complete {kind} artefact was not approved: {approved}"
        );
    }

    // Omitted metadata is blank too: the refusal names every absent field.
    let artifact_type_id = arch::type_id(&f.running, "data_entity_catalog").await;
    let mut extra = arch::artifact_extra(
        &f,
        &project,
        "data_entity_catalog",
        "catalog",
        artifact_type_id,
    )
    .await;
    if let Some(map) = extra.as_object_mut() {
        for field in ["change_initiative", "purpose", "stakeholders", "scope"] {
            map.remove(field);
        }
    }
    let created = arch::artifact(
        &f.running,
        "c",
        "hld",
        "catalog",
        "data_entity_catalog",
        extra,
    )
    .await;
    let etag = format!("\"{}\"", created["version"]);
    let (status, refused) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": arch::id_of(&created) }),
        Some(&etag),
    )
    .await;
    assert_eq!(status, 409, "omitted metadata was approved: {refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    for field in ["change_initiative", "purpose", "stakeholders", "scope"] {
        assert!(
            detail.contains(field),
            "the refusal for omitted metadata does not name {field}: {refused}"
        );
    }
}

/// #3152 METAENF.2 — approval refuses a non-diagram artefact naming neither a published document
/// nor an approved contract, and approves the same artefact document-backed or contract-backed.
#[tokio::test]
async fn approval_requires_a_document_or_contract_for_non_diagrams() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let project_uuid = Uuid::parse_str(&project).expect("the project id");
    let contract: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
            (tenant_id, project_id, kind, phase_code, title, status, approved_at)
         VALUES ($1, $2, 'statement_of_architecture_work', 'preliminary', $3, 'live', now())
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(project_uuid)
    .bind("Artefact metadata contract")
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the architecture contract");

    let kinds = [
        ("catalog", "data_entity_catalog", "c", "hld"),
        (
            "principles_catalog",
            "principles_catalog",
            "preliminary",
            "psa",
        ),
        ("matrix", "stakeholder_map", "a", "psa"),
    ];
    for (kind, key, phase, plateau) in kinds {
        let artifact_type_id = arch::type_id(&f.running, key).await;

        // Neither document nor contract: refused naming the missing metadata.
        let mut extra =
            arch::artifact_extra(&f, &project, key, kind, artifact_type_id.clone()).await;
        extra["document_id"] = json!(null);
        let created = arch::artifact(&f.running, phase, plateau, kind, key, extra).await;
        let id = arch::id_of(&created);
        if kind == "principles_catalog" {
            arch::seed_artifact_board_decision(&f, &id).await;
        }
        let etag = format!("\"{}\"", created["version"]);
        let (status, refused) = arch::call_as(
            &f.running,
            support::REVIEWER,
            "architecture.artifacts_approve",
            json!({ "id": id }),
            Some(&etag),
        )
        .await;
        assert_eq!(
            status, 409,
            "a {kind} without document or contract was approved: {refused}"
        );
        assert_eq!(
            refused["type"], "architecture_artifact_incomplete",
            "{kind}: {refused}"
        );
        let detail = refused["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains("document_id") && detail.contains("contract_id"),
            "the refusal does not name the document-or-contract metadata: {refused}"
        );

        // Document-backed: approved.
        let extra = arch::artifact_extra(&f, &project, key, kind, artifact_type_id.clone()).await;
        let created = arch::artifact(&f.running, phase, plateau, kind, key, extra).await;
        let approved = arch::approve_artifact(&f, &arch::id_of(&created)).await;
        assert_eq!(
            approved["status"], "approved",
            "a document-backed {kind} was not approved: {approved}"
        );

        // Contract-backed: approved.
        let mut extra = arch::artifact_extra(&f, &project, key, kind, artifact_type_id).await;
        extra["document_id"] = json!(null);
        extra["contract_id"] = json!(contract.to_string());
        let created = arch::artifact(&f.running, phase, plateau, kind, key, extra).await;
        let approved = arch::approve_artifact(&f, &arch::id_of(&created)).await;
        assert_eq!(
            approved["status"], "approved",
            "a contract-backed {kind} was not approved: {approved}"
        );
    }

    // A diagram stays document-backed and approves with its document and viewpoint.
    let diagram_type = arch::type_id(&f.running, "solution_concept").await;
    let extra =
        arch::artifact_extra(&f, &project, "solution_concept", "diagram", diagram_type).await;
    let created =
        arch::artifact(&f.running, "a", "psa", "diagram", "solution_concept", extra).await;
    let approved = arch::approve_artifact(&f, &arch::id_of(&created)).await;
    assert_eq!(
        approved["status"], "approved",
        "a document-backed diagram was not approved: {approved}"
    );
}

/// Ask the reviewer to approve version 1 of an artefact.
async fn try_approve(f: &arch::Fixture, id: &str) -> (u16, serde_json::Value) {
    arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": id }),
        Some("\"1\""),
    )
    .await
}

/// #3152: whatever document an artefact names must be published. The same row is refused, then
/// approved once its document is published, and stays approved when the document is withdrawn.
///
/// @verify=ARCHPK.130
#[tokio::test]
async fn approval_refuses_an_artefact_on_an_unpublished_document() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    for (kind, key, phase, plateau) in [
        ("catalog", "data_entity_catalog", "c", "hld"),
        (
            "principles_catalog",
            "principles_catalog",
            "preliminary",
            "psa",
        ),
        ("matrix", "stakeholder_map", "a", "psa"),
        ("diagram", "solution_concept", "a", "psa"),
    ] {
        let document =
            arch::unpublished_document(&f.pg, f.seeded.tenant_id, Some(&project), key).await;
        let type_id = arch::type_id(&f.running, key).await;
        let mut extra = arch::artifact_extra(&f, &project, key, kind, type_id).await;
        extra["document_id"] = json!(document);
        let id = arch::id_of(&arch::artifact(&f.running, phase, plateau, kind, key, extra).await);
        if kind == "principles_catalog" {
            arch::seed_artifact_board_decision(&f, &id).await;
        }

        let (status, refused) = try_approve(&f, &id).await;
        assert_eq!(status, 409, "{kind}: {refused}");
        assert_eq!(
            refused["type"], "architecture_artifact_source_unpublished",
            "{kind}: {refused}"
        );
        let detail = refused["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains(&document) && detail.contains("not published"),
            "the refusal does not name the document and its state: {refused}"
        );

        arch::publish_document_row(&f.pg, &document).await;
        let approved = arch::approve_artifact(&f, &id).await;
        assert_eq!(approved["status"], "approved", "{kind}: {approved}");

        sqlx::query("UPDATE document SET published_at = NULL WHERE id = $1")
            .bind(Uuid::parse_str(&document).expect("the document id"))
            .execute(&f.pg.super_pool)
            .await
            .expect("withdraw the document");
        let read = arch::ok(
            &f.running,
            "architecture.artifacts_get",
            json!({ "id": id }),
            None,
        )
        .await;
        assert_eq!(read["status"], "approved", "{kind}: {read}");
    }
}

/// #3152: a contract an artefact names must be approved, also beside a published document. A
/// deleted document and a replaced contract are refused like the others.
///
/// @verify=ARCHPK.131
#[tokio::test]
async fn approval_refuses_an_artefact_on_a_contract_that_is_not_live() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let requested =
        arch::request_contract(&f.running, &project, "statement_of_architecture_work", "a").await;
    let contract = arch::id_of(&requested);
    let type_id = arch::type_id(&f.running, "stakeholder_map").await;
    let base = arch::artifact_extra(&f, &project, "stakeholder_map", "matrix", type_id).await;

    let mut ids = Vec::new();
    for document_backed in [false, true] {
        let mut extra = base.clone();
        extra["contract_id"] = json!(contract);
        if !document_backed {
            extra["document_id"] = json!(null);
        }
        let created = arch::artifact(&f.running, "a", "psa", "matrix", "Stakeholders", extra).await;
        let id = arch::id_of(&created);
        let (status, refused) = try_approve(&f, &id).await;
        assert_eq!(status, 409, "{refused}");
        assert_eq!(
            refused["type"], "architecture_artifact_source_unpublished",
            "{refused}"
        );
        let detail = refused["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains(&contract) && detail.contains("not approved"),
            "{refused}"
        );
        ids.push(id);
    }
    arch::approve_contract(&f, &contract).await;
    let approved = arch::approve_artifact(&f, &ids[0]).await;
    assert_eq!(approved["status"], "approved", "{approved}");

    sqlx::query("UPDATE architecture_contract SET status = 'superseded' WHERE id = $1")
        .bind(Uuid::parse_str(&contract).expect("the contract id"))
        .execute(&f.pg.super_pool)
        .await
        .expect("replace the contract");
    let (status, refused) = try_approve(&f, &ids[1]).await;
    assert_eq!(status, 409, "{refused}");
    assert!(refused.to_string().contains("superseded"), "{refused}");

    let document = base["document_id"].as_str().expect("the document id");
    let created = arch::artifact(
        &f.running,
        "a",
        "psa",
        "matrix",
        "Deleted body",
        base.clone(),
    )
    .await;
    sqlx::query("UPDATE document SET status = 'deleted' WHERE id = $1")
        .bind(Uuid::parse_str(document).expect("the document id"))
        .execute(&f.pg.super_pool)
        .await
        .expect("delete the document");
    let (status, refused) = try_approve(&f, &arch::id_of(&created)).await;
    assert_eq!(status, 409, "{refused}");
    assert!(refused.to_string().contains("deleted"), "{refused}");
}
