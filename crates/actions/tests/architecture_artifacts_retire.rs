//! #1243 — a legacy untyped approved row is retired against its typed replacement.
//!
//! `architecture.artifacts_supersede` copies the row's `artifact_type_id` into the new draft,
//! so a row created before the type binding was mandatory can never acquire one that way. The
//! retire action closes the old row against the typed row that already exists: one guarded
//! UPDATE, no new row, and `artifact_type_id` is left exactly as it was.
//!
//! `cargo test -p conveyor-actions --test architecture_artifacts_retire`.

mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use conveyor_store::architecture::{NewArtifact, NewEntry};
use serde_json::{Value, json};
use uuid::Uuid;

/// The row state every refusal must leave untouched.
struct Row {
    status: String,
    artifact_type_id: Option<Uuid>,
    superseded_by_id: Option<Uuid>,
    version: i64,
    meta: Value,
}

async fn artifact_row(f: &arch::Fixture, id: Uuid) -> Row {
    let (status, artifact_type_id, superseded_by_id, version, meta): (
        String,
        Option<Uuid>,
        Option<Uuid>,
        i64,
        Value,
    ) = sqlx::query_as(
        "SELECT status, artifact_type_id, superseded_by_id, version, meta
           FROM architecture_artifact WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("read the artefact row");
    Row {
        status,
        artifact_type_id,
        superseded_by_id,
        version,
        meta,
    }
}

async fn artifact_count(f: &arch::Fixture) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM architecture_artifact WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count the tenant's artefacts")
}

/// One artefact inserted through the store, which still accepts the legacy untyped row a
/// served `artifacts_create` now refuses.
async fn seed_artifact(
    f: &arch::Fixture,
    project: Uuid,
    artifact_type_id: Option<Uuid>,
    title: &str,
) -> Uuid {
    let document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(project)
    .bind(format!("{title} document"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the artefact document");
    let mut tx = conveyor_store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scope the artefact seed");
    let record = conveyor_store::architecture::create_artifact_tx(
        &mut tx,
        f.seeded.tenant,
        &NewArtifact {
            project_id: Some(project),
            artifact_type_id,
            phase_code: "preliminary".to_owned(),
            plateau: "psa".to_owned(),
            artifact_kind: "catalog".to_owned(),
            title: title.to_owned(),
            change_initiative: Some("the architecture programme".to_owned()),
            purpose: Some("retire a legacy artefact".to_owned()),
            stakeholders: Some(json!(["the architecture board"])),
            scope: Some("the delivery programme's architecture repository".to_owned()),
            document_id: Some(document),
            contract_id: None,
            meta: None,
            author_id: Some(f.seeded.user_id),
        },
        &[NewEntry {
            axis_a: "retire".to_owned(),
            axis_b: "value".to_owned(),
            value: json!("present"),
            position: 0,
        }],
    )
    .await
    .expect("seed an artefact");
    tx.commit().await.expect("commit the artefact seed");
    record.id
}

/// The seeded standard type the replacement binds; the standard is seeded explicitly, so the
/// lookup does not depend on a tailored profile.
async fn standard_type(f: &arch::Fixture, key: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM artifact_type WHERE tenant_id = $1 AND key = $2 LIMIT 1")
        .bind(f.seeded.tenant_id)
        .bind(key)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("read the seeded artifact_type")
}

/// Approve a legacy untyped row directly. The served action and the store both refuse an
/// untyped artefact since conveyor#1575 P2; a row approved before that gate is exactly the
/// state `artifacts_retire` exists to close, so the fixture reproduces it with the same UPDATE
/// `approve_artifact_tx` runs, without the type gate.
async fn approve_legacy(f: &arch::Fixture, id: Uuid) {
    sqlx::query(
        "UPDATE architecture_artifact
            SET status = 'approved', reviewer_id = $3, reviewed_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = 1",
    )
    .bind(f.seeded.tenant_id)
    .bind(id)
    .bind(f.seeded.user_id)
    .execute(&f.pg.super_pool)
    .await
    .expect("approve the legacy untyped row");
}

#[tokio::test]
async fn a_legacy_row_is_retired_against_its_typed_replacement() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::raw_project(&f.pg, f.seeded.tenant_id, "Retire a legacy row").await;
    let type_id = standard_type(&f, "principles_catalog").await;

    let target = seed_artifact(&f, project, None, "Legacy untyped").await;
    let replacement = seed_artifact(&f, project, Some(type_id), "Typed replacement").await;

    // Both are approved and rest at version 2. The typed replacement goes through the served
    // gate; the legacy untyped row can only carry an approval from before conveyor#1575 P2, so
    // its approval is fixture state seeded directly.
    approve_legacy(&f, target).await;
    arch::approve_artifact(&f.running, &replacement.to_string()).await;
    let replacement_before = artifact_row(&f, replacement).await;
    let count_before = artifact_count(&f).await;

    let (status, out) = arch::call(
        &f.running,
        "architecture.artifacts_retire",
        json!({
            "id": target.to_string(),
            "replaced_by_id": replacement.to_string(),
            "reason": "created before the type binding",
        }),
        Some("\"2\""),
    )
    .await;
    assert_eq!(status, 200, "retire the legacy row: {out}");
    assert_eq!(out["status"], "superseded", "{out}");
    assert_eq!(
        out["superseded_by_id"],
        json!(replacement.to_string()),
        "{out}"
    );
    assert_eq!(out["version"], 3, "{out}");

    let retired = artifact_row(&f, target).await;
    assert_eq!(retired.status, "superseded");
    assert_eq!(retired.superseded_by_id, Some(replacement));
    assert_eq!(retired.version, 3);
    assert_eq!(
        retired.artifact_type_id, None,
        "retirement must not invent a type on the legacy row"
    );
    assert_eq!(
        retired.meta["retirement"]["reason"], "created before the type binding",
        "{:?}",
        retired.meta
    );
    assert_eq!(
        retired.meta["retirement"]["by"],
        json!(f.seeded.user_id.to_string()),
        "{:?}",
        retired.meta
    );
    assert!(
        retired.meta["retirement"]["at"].is_string(),
        "the retirement carries its time: {:?}",
        retired.meta
    );

    assert_eq!(
        artifact_count(&f).await,
        count_before,
        "retirement wrote a new artefact row"
    );

    let replacement_after = artifact_row(&f, replacement).await;
    assert_eq!(replacement_after.status, "approved");
    assert_eq!(replacement_after.version, 2);
    assert_eq!(replacement_after.superseded_by_id, None);
    assert_eq!(replacement_after.artifact_type_id, Some(type_id));
    assert_eq!(replacement_after.meta, replacement_before.meta);
}

#[tokio::test]
async fn every_invalid_retirement_is_refused_without_a_write() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::raw_project(&f.pg, f.seeded.tenant_id, "Retire refusals").await;
    let other_project = arch::raw_project(&f.pg, f.seeded.tenant_id, "Another project").await;
    let type_id = standard_type(&f, "principles_catalog").await;

    let target = seed_artifact(&f, project, None, "Legacy row").await;
    let typed = seed_artifact(&f, project, Some(type_id), "Typed sibling").await;
    let draft = seed_artifact(&f, project, Some(type_id), "Draft replacement").await;
    let untyped = seed_artifact(&f, project, None, "Untyped sibling").await;
    let foreign = seed_artifact(&f, other_project, Some(type_id), "Foreign typed").await;
    let draft_target = seed_artifact(&f, project, Some(type_id), "Draft target").await;

    // The untyped rows carry approvals from before conveyor#1575 P2, so those are seeded
    // directly; the typed rows approve through the served gate.
    approve_legacy(&f, target).await;
    arch::approve_artifact(&f.running, &typed.to_string()).await;
    approve_legacy(&f, untyped).await;
    arch::approve_artifact(&f.running, &foreign.to_string()).await;

    // The draft replacement and the draft target stay at version 1.
    let expected = [
        (
            "a missing replacement",
            json!({"id": target.to_string(), "replaced_by_id": Uuid::now_v7().to_string()}),
            Some("\"2\""),
            409,
        ),
        (
            "a self replacement",
            json!({"id": target.to_string(), "replaced_by_id": target.to_string()}),
            Some("\"2\""),
            409,
        ),
        (
            "a non-approved replacement",
            json!({"id": target.to_string(), "replaced_by_id": draft.to_string()}),
            Some("\"2\""),
            409,
        ),
        (
            "an untyped replacement",
            json!({"id": target.to_string(), "replaced_by_id": untyped.to_string()}),
            Some("\"2\""),
            409,
        ),
        (
            "a replacement in another project",
            json!({"id": target.to_string(), "replaced_by_id": foreign.to_string()}),
            Some("\"2\""),
            409,
        ),
        (
            "a stale precondition",
            json!({"id": target.to_string(), "replaced_by_id": typed.to_string()}),
            Some("\"1\""),
            412,
        ),
    ];
    let before = artifact_row(&f, target).await;
    let count_before = artifact_count(&f).await;
    for (case, input, if_match, want) in expected {
        let (status, out) =
            arch::call(&f.running, "architecture.artifacts_retire", input, if_match).await;
        assert_eq!(status, want, "{case}: {out}");
        let after = artifact_row(&f, target).await;
        assert_eq!(after.status, before.status, "{case} wrote the status");
        assert_eq!(after.version, before.version, "{case} wrote the version");
        assert_eq!(
            after.superseded_by_id, before.superseded_by_id,
            "{case} wrote superseded_by_id"
        );
        assert_eq!(after.artifact_type_id, before.artifact_type_id, "{case}");
        assert_eq!(after.meta, before.meta, "{case} wrote meta");
    }
    assert_eq!(
        artifact_count(&f).await,
        count_before,
        "a refused retirement wrote an artefact row"
    );

    // The guarded UPDATE admits only an approved row: a draft target at the version the
    // caller presents is a Stale refusal, and it is left alone.
    let draft_before = artifact_row(&f, draft_target).await;
    let (status, out) = arch::call(
        &f.running,
        "architecture.artifacts_retire",
        json!({"id": draft_target.to_string(), "replaced_by_id": typed.to_string()}),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 412, "a draft target was retired: {out}");
    let draft_after = artifact_row(&f, draft_target).await;
    assert_eq!(draft_after.status, draft_before.status);
    assert_eq!(draft_after.version, draft_before.version);

    // An already-retired row is a conflict, not a second write.
    let (status, out) = arch::call(
        &f.running,
        "architecture.artifacts_retire",
        json!({"id": target.to_string(), "replaced_by_id": typed.to_string()}),
        Some("\"2\""),
    )
    .await;
    assert_eq!(status, 200, "first retirement: {out}");
    let (status, out) = arch::call(
        &f.running,
        "architecture.artifacts_retire",
        json!({"id": target.to_string(), "replaced_by_id": typed.to_string()}),
        Some("\"3\""),
    )
    .await;
    assert_eq!(status, 409, "a second retirement was accepted: {out}");
    let retired = artifact_row(&f, target).await;
    assert_eq!(retired.status, "superseded");
    assert_eq!(retired.version, 3, "the conflict wrote the row");
    assert_eq!(retired.superseded_by_id, Some(typed));
}
