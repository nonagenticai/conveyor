//! T9 / conveyor#1575 — an approved artefact carries its standard type.
//!
//! P2: `architecture.artifacts_approve` refuses an artefact whose `artifact_type_id` is null;
//! a typed artefact still approves.
//!
//! `cargo test -p conveyor-actions --test architecture_artifact_type`.

#[path = "support/mod.rs"]
mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use serde_json::json;

async fn create_typed(f: &arch::Fixture, project: &str) -> String {
    let artifact_type_id = arch::type_id(&f.running, "compliance_review").await;
    let created = arch::artifact(
        &f.running,
        "g",
        "hld",
        "catalog",
        "compliance_review",
        arch::artifact_extra(f, project, "compliance_review", "catalog", artifact_type_id).await,
    )
    .await;
    arch::id_of(&created)
}

#[tokio::test]
async fn approve_requires_a_type() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let id = create_typed(&f, &project).await;

    // The live record carries legacy untyped rows created before the create-time requirement;
    // the approve is the gate that must refuse them.
    sqlx::query("UPDATE architecture_artifact SET artifact_type_id = NULL WHERE id = $1")
        .bind(id.parse::<uuid::Uuid>().expect("the artefact id"))
        .execute(&f.pg.super_pool)
        .await
        .expect("clear the type");

    let (status, refused) = arch::call(
        &f.running,
        "architecture.artifacts_approve",
        json!({ "id": id }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 409, "an untyped artefact approved: {refused}");
    assert_eq!(
        refused["type"], "architecture_artifact_type_required",
        "{refused}"
    );
}

#[tokio::test]
async fn approve_with_type_succeeds() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let id = create_typed(&f, &project).await;

    let out = arch::approve_artifact(&f.running, &id).await;
    assert_eq!(out["status"], "approved", "{out}");
    assert!(
        out["artifact_type_id"]
            .as_str()
            .is_some_and(|v| !v.is_empty()),
        "the approved artefact lost its type: {out}"
    );
}
