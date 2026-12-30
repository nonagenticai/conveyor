//! C-U3 — model-backed ADM artefacts, phase-gate staleness and the Board `model` subject.
//!
//! Six scenarios:
//! - C-U3.1: an artefact binds a published model view and `artifacts_get` reports the binding.
//! - C-U3.2: a draft model or a model published at another `graph_hash` is refused 422
//!   `artifact_model_unpublished` / `artifact_model_stale` and writes no row.
//! - C-U3.3: a view from another model or another tenant is refused `artifact_view_mismatch`.
//! - C-U3.4: an artefact with no `meta.model_id` is accepted and reports `model_binding:
//!   unbacked`, never guessed.
//! - C-U3.5: `architecture.phases_advance` refuses a mandatory approved artefact whose bound
//!   model was superseded after approval, naming the artefact and leaving the phase open.
//! - C-U3.6: `architecture.board_decide` admits `subject_kind='model'`, names the published
//!   revision's `content_hash` in its evidence, and refuses an unpublished or missing model.
//!
//! `cargo test -p conveyor-actions --test arch_model_artefacts`.

use crate::arch;
use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

fn if_match(value: &Value) -> String {
    format!("\"{}\"", value["version"])
}

/// A model with one element and one view, published at its first revision.
struct PublishedModel {
    model_id: String,
    model_version: i64,
    view_id: String,
    revision_id: String,
    content_hash: String,
}

async fn published_model(f: &arch::Fixture, title: &str) -> PublishedModel {
    let created = arch::created(
        &f.running,
        "models.create",
        json!({"title": title, "language": "archimate", "language_version": "3.2"}),
        None,
    )
    .await;
    let model_id = arch::id_of(&created);
    arch::created(
        &f.running,
        "model_elements.create",
        json!({"model_id": model_id, "kind": "goal", "name": "Keep artefacts bound"}),
        None,
    )
    .await;
    let view = arch::created(
        &f.running,
        "model_views.create",
        json!({
            "model_id": model_id,
            "kind": "archimate_view",
            "name": "Overview",
            "meta": {"viewpoint": "Motivation", "metamodel": "ArchiMate 3.2"},
        }),
        None,
    )
    .await;
    let view_id = arch::id_of(&view);
    let publish = arch::created(
        &f.running,
        "models.publish",
        json!({"id": model_id}),
        Some(&if_match(&created)),
    )
    .await;
    PublishedModel {
        model_id,
        model_version: publish["model"]["version"]
            .as_i64()
            .unwrap_or_else(|| panic!("the published model version: {publish}")),
        view_id,
        revision_id: publish["revision_id"]
            .as_str()
            .unwrap_or_else(|| panic!("the published revision id: {publish}"))
            .to_owned(),
        content_hash: publish["content_hash"]
            .as_str()
            .unwrap_or_else(|| panic!("the published content hash: {publish}"))
            .to_owned(),
    }
}

/// Publish a new revision after changing the graph, so the old hash is superseded.
async fn republish_with_new_graph(f: &arch::Fixture, model: &PublishedModel) -> PublishedModel {
    arch::created(
        &f.running,
        "model_elements.create",
        json!({
            "model_id": model.model_id,
            "kind": "goal",
            "name": format!("Post-publish goal {}", Uuid::now_v7().simple()),
        }),
        None,
    )
    .await;
    let publish = arch::created(
        &f.running,
        "models.publish",
        json!({"id": model.model_id}),
        Some(&format!("\"{}\"", model.model_version)),
    )
    .await;
    PublishedModel {
        model_id: model.model_id.clone(),
        model_version: publish["model"]["version"]
            .as_i64()
            .unwrap_or_else(|| panic!("the republished model version: {publish}")),
        view_id: model.view_id.clone(),
        revision_id: publish["revision_id"]
            .as_str()
            .unwrap_or_else(|| panic!("the republished revision id: {publish}"))
            .to_owned(),
        content_hash: publish["content_hash"]
            .as_str()
            .unwrap_or_else(|| panic!("the republished content hash: {publish}"))
            .to_owned(),
    }
}

fn binding_meta(model: &PublishedModel) -> Value {
    json!({
        "model_id": model.model_id,
        "view_id": model.view_id,
        "graph_hash": model.content_hash,
    })
}

/// Create one `driver_goal_objective` catalogue at phase A/PSA, with the given meta.
async fn create_bound_catalogue(
    f: &arch::Fixture,
    project: &str,
    meta: Option<Value>,
) -> (u16, Value) {
    let artifact_type_id = arch::type_id(&f.running, "driver_goal_objective").await;
    let mut input = json!({
        "project_id": project,
        "artifact_type_id": artifact_type_id,
        "phase_code": "a",
        "plateau": "psa",
        "artifact_kind": "catalog",
        "title": format!("Driver goals {}", Uuid::now_v7().simple()),
        "entries": [{"axis_a": "goal-1", "axis_b": "value", "value": "bound"}],
    });
    if let Some(meta) = meta {
        input["meta"] = meta;
    }
    arch::call(&f.running, "architecture.artifacts_create", input, None).await
}

async fn artefact_count(f: &arch::Fixture, project: &str) -> i64 {
    let project_id: Uuid = project.parse().expect("the project id");
    sqlx::query_scalar(
        "SELECT count(*) FROM architecture_artifact WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count the project's artefacts")
}

async fn phase_status(f: &arch::Fixture, project: &str, phase: &str) -> String {
    let project_id: Uuid = project.parse().expect("the project id");
    sqlx::query_scalar(
        "SELECT status FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = $3",
    )
    .bind(f.seeded.tenant_id)
    .bind(project_id)
    .bind(phase)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the phase row")
}

/// C-U3.1 — an artefact binds a published model view and `artifacts_get` reports the binding.
#[tokio::test]
async fn artefact_binds_published_model_view_and_get_reports_binding() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let model = published_model(&f, "Bound model").await;
    let artifact_type_id = arch::type_id(&f.running, "driver_goal_objective").await;

    let created = arch::created(
        &f.running,
        "architecture.artifacts_create",
        json!({
            "project_id": project,
            "artifact_type_id": artifact_type_id,
            "phase_code": "a",
            "plateau": "psa",
            "artifact_kind": "catalog",
            "title": "Driver/Goal/Objective catalog",
            "meta": binding_meta(&model),
            "entries": [{"axis_a": "goal-1", "axis_b": "value", "value": "bound"}],
        }),
        None,
    )
    .await;
    assert_eq!(
        created["model_binding"]["model_id"],
        json!(model.model_id),
        "the create response does not report the bound model: {created}"
    );

    let id = arch::id_of(&created);
    let read = arch::ok(
        &f.running,
        "architecture.artifacts_get",
        json!({"id": id}),
        None,
    )
    .await;
    let binding = &read["model_binding"];
    assert_eq!(binding["model_id"], json!(model.model_id), "{read}");
    assert_eq!(binding["view_id"], json!(model.view_id), "{read}");
    assert_eq!(binding["graph_hash"], json!(model.content_hash), "{read}");
    assert_eq!(binding["state"], "published", "{read}");
    assert_eq!(binding["revision_id"], json!(model.revision_id), "{read}");
    assert_eq!(binding["content_hash"], json!(model.content_hash), "{read}");
}

/// C-U3.2 — a draft model or a stale `graph_hash` is refused 422 without writing a row.
#[tokio::test]
async fn draft_or_stale_model_binding_is_refused_without_a_row() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;

    // A draft model: created but never published.
    let draft = arch::created(
        &f.running,
        "models.create",
        json!({"title": "Draft model", "language": "archimate", "language_version": "3.2"}),
        None,
    )
    .await;
    let draft_id = arch::id_of(&draft);
    let draft_view = arch::created(
        &f.running,
        "model_views.create",
        json!({
            "model_id": draft_id,
            "kind": "archimate_view",
            "name": "Draft view",
            "meta": {"viewpoint": "Motivation"},
        }),
        None,
    )
    .await;
    let before = artefact_count(&f, &project).await;
    let (status, refused) = create_bound_catalogue(
        &f,
        &project,
        Some(json!({
            "model_id": draft_id,
            "view_id": arch::id_of(&draft_view),
            "graph_hash": "0".repeat(64),
        })),
    )
    .await;
    assert_eq!(status, 422, "a draft model binding was accepted: {refused}");
    assert_eq!(refused["type"], "artifact_model_unpublished", "{refused}");
    assert_eq!(
        artefact_count(&f, &project).await,
        before,
        "the refused draft binding wrote an artefact row"
    );

    // A model published at one graph hash, then republished at another.
    let model = published_model(&f, "Movable model").await;
    let stale_meta = binding_meta(&model);
    let republished = republish_with_new_graph(&f, &model).await;
    assert_ne!(
        republished.content_hash, model.content_hash,
        "the second publish did not move the graph hash"
    );
    let before = artefact_count(&f, &project).await;
    let (status, refused) = create_bound_catalogue(&f, &project, Some(stale_meta)).await;
    assert_eq!(status, 422, "a stale model binding was accepted: {refused}");
    assert_eq!(refused["type"], "artifact_model_stale", "{refused}");
    assert_eq!(
        artefact_count(&f, &project).await,
        before,
        "the refused stale binding wrote an artefact row"
    );
}

/// C-U3.3 — a view from another model or another tenant is refused `artifact_view_mismatch`.
#[tokio::test]
async fn view_from_another_model_or_tenant_is_refused() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let model = published_model(&f, "Bound model").await;

    // Same tenant, a different model's view.
    let other = published_model(&f, "Other model").await;
    let before = artefact_count(&f, &project).await;
    let (status, refused) = create_bound_catalogue(
        &f,
        &project,
        Some(json!({
            "model_id": model.model_id,
            "view_id": other.view_id,
            "graph_hash": model.content_hash,
        })),
    )
    .await;
    assert_eq!(
        status, 422,
        "a foreign model's view was accepted: {refused}"
    );
    assert_eq!(refused["type"], "artifact_view_mismatch", "{refused}");
    assert_eq!(
        artefact_count(&f, &project).await,
        before,
        "the refused foreign-model view wrote an artefact row"
    );

    // Another tenant's view.
    let _tenant_b = support::seed(&f.pg, "dev-b", "bob", "Bob").await;
    let (status, body) = f
        .running
        .invoke(
            "models.create",
            "dev:bob",
            json!({"title": "Tenant B model", "language": "archimate", "language_version": "3.2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create in tenant B: {body}");
    let b_model = arch::output(&body)["id"]
        .as_str()
        .unwrap_or_else(|| panic!("tenant B model id: {body}"))
        .to_owned();
    let (status, body) = f
        .running
        .invoke(
            "model_views.create",
            "dev:bob",
            json!({
                "model_id": b_model,
                "kind": "archimate_view",
                "name": "Tenant B view",
                "meta": {"viewpoint": "Motivation"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_views.create in tenant B: {body}");
    let b_view = arch::output(&body)["id"]
        .as_str()
        .unwrap_or_else(|| panic!("tenant B view id: {body}"))
        .to_owned();

    let before = artefact_count(&f, &project).await;
    let (status, refused) = create_bound_catalogue(
        &f,
        &project,
        Some(json!({
            "model_id": model.model_id,
            "view_id": b_view,
            "graph_hash": model.content_hash,
        })),
    )
    .await;
    assert_eq!(
        status, 422,
        "a foreign tenant's view was accepted: {refused}"
    );
    assert_eq!(refused["type"], "artifact_view_mismatch", "{refused}");
    assert_eq!(
        artefact_count(&f, &project).await,
        before,
        "the refused foreign-tenant view wrote an artefact row"
    );
}

/// C-U3.4 — an artefact with no `meta.model_id` is accepted and reports `unbacked`.
#[tokio::test]
async fn unbacked_artefact_creates_and_reports_unbacked() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;

    let (status, created) = create_bound_catalogue(&f, &project, None).await;
    assert_eq!(status, 201, "an unbacked artefact was refused: {created}");
    assert_eq!(
        created["model_binding"], "unbacked",
        "the create response did not report an unbacked artefact: {created}"
    );
    let id = arch::id_of(&created);
    let read = arch::ok(
        &f.running,
        "architecture.artifacts_get",
        json!({"id": id}),
        None,
    )
    .await;
    assert_eq!(
        read["model_binding"], "unbacked",
        "artifacts_get guessed a binding for an unbacked artefact: {read}"
    );
    assert!(
        read["meta"].get("model_id").is_none(),
        "the unbacked artefact gained a model_id: {read}"
    );
}

/// C-U3.5 — phase advance refuses a stale bound mandatory artefact and leaves the phase open.
// @verify=PGST.1
// @verify=PGST.2
#[tokio::test]
async fn phase_advance_refuses_stale_bound_mandatory_artefact() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let model = published_model(&f, "Phase model").await;

    // The bound mandatory catalogue: `principles_catalog` at Preliminary/PSA.
    let artifact_type_id = arch::type_id(&f.running, "principles_catalog").await;
    let mut extra = arch::artifact_extra(
        &f,
        &project,
        "principles_catalog",
        "principles_catalog",
        artifact_type_id,
    )
    .await;
    let mut meta = binding_meta(&model);
    meta["snapshot_sha256"] = json!(arch::principles_snapshot_sha256());
    extra["meta"] = meta;
    let bound = arch::artifact(
        &f.running,
        "preliminary",
        "psa",
        "principles_catalog",
        "Principles catalog",
        extra,
    )
    .await;
    let bound_id = arch::id_of(&bound);
    arch::approve_artifact(&f, &bound_id).await;

    // The rest of Preliminary's mandatory set, unbacked and approved.
    for (key, kind) in [
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        let type_id = arch::type_id(&f.running, key).await;
        let extra = arch::artifact_extra(&f, &project, key, kind, type_id).await;
        let created = arch::artifact(&f.running, "preliminary", "psa", kind, key, extra).await;
        arch::approve_artifact(&f, &arch::id_of(&created)).await;
    }

    // Supersede the bound model after the artefact's approval.
    let republished = republish_with_new_graph(&f, &model).await;

    let (status, refused) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 409, "a stale binding advanced the phase: {refused}");
    assert_eq!(
        refused["type"], "architecture_artifact_model_stale",
        "{refused}"
    );
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&bound_id),
        "the refusal does not name the artefact {bound_id}: {refused}"
    );
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "open",
        "the refused advance closed Preliminary"
    );

    // PGST.2: re-bind the artefact to the model's new published revision and hash; the advance
    // accepts again.
    let mut rebound_meta = binding_meta(&republished);
    rebound_meta["snapshot_sha256"] = json!(arch::principles_snapshot_sha256());
    sqlx::query("UPDATE architecture_artifact SET meta = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(f.seeded.tenant_id)
        .bind(Uuid::parse_str(&bound_id).expect("the bound artefact id"))
        .bind(rebound_meta)
        .execute(&f.pg.super_pool)
        .await
        .expect("re-bind the artefact to the new published revision");
    let (status, accepted) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(
        status, 200,
        "re-binding did not restore the advance: {accepted}"
    );
    assert_eq!(
        phase_status(&f, &project, "preliminary").await,
        "accepted",
        "the restored advance left Preliminary open"
    );
}

/// C-U3.6 — the Board decides a model subject by its published revision hash.
#[tokio::test]
async fn board_decides_model_subject_by_published_content_hash() {
    let f = arch::fixture().await;
    let board = arch::open_board(&f.running).await;
    let board_id = arch::id_of(&board);
    let model = published_model(&f, "Board model").await;
    let approve = json!({
        "body_id": board_id,
        "decision": "approved",
        "evidence": {"note": "the published graph is approved"},
        "subject_kind": "model",
        "subject_id": model.model_id,
    });

    // AP-03 — whoever published the model cannot approve it for the Board.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.board_decide",
        approve.clone(),
        None,
    )
    .await;
    assert_eq!(status, 409, "the publisher approved the model: {refused}");
    assert_eq!(refused["type"], "requester_is_approver", "{refused}");
    let written: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND meta->>'subject_kind' = 'model'",
    )
    .bind(f.seeded.tenant_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count the model decisions");
    assert_eq!(written, 0, "the refusal wrote no decision");

    let decision = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.board_decide",
        approve,
        None,
    )
    .await;
    let approval_id = decision["approval_id"]
        .as_str()
        .unwrap_or_else(|| panic!("the approval id: {decision}"))
        .to_owned();
    let approval_uuid: Uuid = approval_id.parse().expect("the approval uuid");

    let subject_kind: Option<String> = sqlx::query_scalar(
        "SELECT meta->>'subject_kind' FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the decision row");
    assert_eq!(subject_kind.as_deref(), Some("model"));
    let evidence: Value = sqlx::query_scalar(
        "SELECT meta->'evidence' FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the decision evidence");
    assert_eq!(
        evidence["content_hash"],
        json!(model.content_hash),
        "{evidence}"
    );
    assert_eq!(
        evidence["revision_id"],
        json!(model.revision_id),
        "{evidence}"
    );
    assert_eq!(evidence["model_id"], json!(model.model_id), "{evidence}");
    assert_eq!(
        evidence["note"], "the published graph is approved",
        "{evidence}"
    );

    // An unpublished model is refused.
    let draft = arch::created(
        &f.running,
        "models.create",
        json!({"title": "Draft board model", "language": "archimate", "language_version": "3.2"}),
        None,
    )
    .await;
    let draft_id = arch::id_of(&draft);
    let (status, refused) = arch::call(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
            "decision": "approved",
            "evidence": {},
            "subject_kind": "model",
            "subject_id": draft_id,
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "an unpublished model was decided: {refused}");
    assert_eq!(refused["type"], "conflict", "{refused}");

    // A missing model is refused.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
            "decision": "approved",
            "evidence": {},
            "subject_kind": "model",
            "subject_id": Uuid::now_v7().to_string(),
        }),
        None,
    )
    .await;
    assert_eq!(status, 404, "a missing model was decided: {refused}");
}
