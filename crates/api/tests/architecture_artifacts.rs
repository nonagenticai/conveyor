//! T9 (#81) D1 — the artefact standard, the typed repository and reuse.
//!
//! `rbuild -- test -p conveyor-api --test architecture_artifacts`.

#[path = "architecture_support/mod.rs"]
mod arch;
#[path = "../../actions/tests/support/mod.rs"]
mod support;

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
            "document_id": document,
            "entries": entries,
        }),
    )
    .await;
    let id = arch::id_of(&created);
    arch::approve_artifact(&f.running, &id).await;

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
            "entries": [{ "axis_a": "Sponsor", "axis_b": "Interest", "value": "high" }],
        }),
    )
    .await;
    let id = arch::id_of(&created);
    arch::approve_artifact(&f.running, &id).await;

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
    assert_eq!(old["status"], "superseded", "{old}");
    assert_eq!(old["title"], "Stakeholder map", "{old}");
    assert_eq!(old["superseded_by_id"], arch::id_of(&next), "{old}");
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
    arch::approve_artifact(&f.running, &enterprise_id).await;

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
    arch::approve_artifact(&f.running, &solution_id).await;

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
            "meta": { "viewpoint": "the delivery chain" },
        }),
    )
    .await;
    let id = arch::id_of(&created);
    let (status, refused) = arch::call(
        &f.running,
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
            "document_id": document,
        }),
    )
    .await;
    let id = arch::id_of(&created);
    let (status, refused) = arch::call(
        &f.running,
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
        }),
    )
    .await;
    let id = arch::id_of(&created);
    let (status, refused) = arch::call(
        &f.running,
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
            "document_id": document,
            "meta": { "viewpoint": "the delivery chain" },
        }),
    )
    .await;
    let id = arch::id_of(&created);
    let approved = arch::approve_artifact(&f.running, &id).await;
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
        json!({ "key": "capability-model", "name": "Capability Model" }),
        None,
    )
    .await;
    assert_eq!(created["key"], "capability-model", "{created}");
    assert_eq!(created["name"], "Capability Model", "{created}");
    assert_eq!(created["artifact_kind"], "catalog", "{created}");
    assert_eq!(created["mandatory"], false, "{created}");
    let id = arch::id_of(&created);

    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let rows = read["standard"].as_array().expect("the standard");
    assert!(
        rows.iter()
            .any(|row| row["id"].as_str() == Some(id.as_str()) && row["key"] == "capability-model"),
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
        arch::approve_artifact(&f.running, &id).await;
    }
    let (status, out) = arch::advance(&f.running, &project, "preliminary").await;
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

    // `architecture.artifacts_delete` is destructive and declares its target, so a direct call
    // needs the gate satisfied. This test exercises the artefact lifecycle, not the gate, so it
    // seeds the earned waiver the same way the MCP task fixture does for `projects.close`.
    let mut tx = conveyor_store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scope the policy write");
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions, expires_at)
         VALUES ($1, 'architecture.artifacts_delete', 'waived', 'forbidden', 'auto',
                 '{\"max_reverts\": 0}'::jsonb, now() + interval '1 day')
         ON CONFLICT (tenant_id, action) DO UPDATE
            SET approval = 'waived',
                approver_kind = 'auto',
                conditions = '{\"max_reverts\": 0}'::jsonb,
                expires_at = now() + interval '1 day'",
    )
    .bind(f.seeded.tenant_id)
    .execute(&mut *tx)
    .await
    .expect("seed the waiver for architecture.artifacts_delete");
    tx.commit().await.expect("commit the waiver");

    // Delete the duplicate outright.
    let deleted = arch::ok(
        &f.running,
        "architecture.artifacts_delete",
        json!({ "id": duplicate_id }),
        Some("\"1\""),
    )
    .await;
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
    assert_eq!(retained["status"], "superseded", "{retained}");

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
