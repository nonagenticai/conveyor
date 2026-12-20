//! #1355 — an architecture mutation refreshes the served standards record.
//!
//! The served standards record's `architecture-artifact-instance` pages derive from the artefact
//! rows (Metadata, Entries, Links, Document). A create, edit, link, approve, supersede or retire
//! must therefore advance `record_state.version` and write one durable `record_refresh` row in
//! the same transaction, exactly as a register write or a document publish does. Measured before
//! the fix: the live record stayed at version 4 while 186 entries and one link were written.
//!
//! `cargo test -p conveyor-actions --test architecture_record_refresh`.

#[path = "support/mod.rs"]
mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use conveyor_store::architecture::{NewArtifact, NewEntry};
use serde_json::json;
use uuid::Uuid;

async fn seed_artifact(f: &arch::Fixture, project: Uuid, title: &str) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scope the artefact seed");
    let record = conveyor_store::architecture::create_artifact_tx(
        &mut tx,
        f.seeded.tenant,
        &NewArtifact {
            project_id: Some(project),
            artifact_type_id: None,
            phase_code: "preliminary".to_owned(),
            plateau: "psa".to_owned(),
            artifact_kind: "catalog".to_owned(),
            title: title.to_owned(),
            change_initiative: None,
            purpose: Some("record refresh".to_owned()),
            stakeholders: None,
            scope: None,
            document_id: None,
            contract_id: None,
            meta: None,
            author_id: Some(f.seeded.user_id),
        },
        &[NewEntry {
            axis_a: "row".to_owned(),
            axis_b: String::new(),
            value: json!("present"),
            position: 0,
        }],
    )
    .await
    .expect("seed an artefact");
    tx.commit().await.expect("commit the artefact seed");
    record.id
}

async fn record_version(f: &arch::Fixture) -> i64 {
    sqlx::query_scalar("SELECT version FROM record_state WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .fetch_optional(&f.pg.super_pool)
        .await
        .expect("read the record state")
        .unwrap_or(0)
}

async fn refresh_rows(f: &arch::Fixture) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM record_refresh WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count the refresh outbox")
}

#[tokio::test]
async fn an_artefact_edit_and_link_advance_the_served_record() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::raw_project(&f.pg, f.seeded.tenant_id, "Record refresh").await;
    let target = seed_artifact(&f, project, "Target").await;
    let other = seed_artifact(&f, project, "Other").await;
    let version_before = record_version(&f).await;
    let refreshes_before = refresh_rows(&f).await;

    let (status, out) = arch::call(
        &f.running,
        "architecture.artifacts_update",
        json!({ "id": target.to_string(), "scope": "edited" }),
        Some("\"1\""),
    )
    .await;
    assert_eq!(status, 200, "edit the artefact: {out}");
    assert_eq!(out["version"], 2, "{out}");
    assert_eq!(
        record_version(&f).await,
        version_before + 1,
        "the edit must advance the served record"
    );
    assert_eq!(
        refresh_rows(&f).await,
        refreshes_before + 1,
        "the edit must write one durable refresh row"
    );

    let (status, out) = arch::call(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": target.to_string(),
            "to_artifact_id": other.to_string(),
            "kind": "derivation",
        }),
        None,
    )
    .await;
    assert_eq!(status, 200, "link the artefact: {out}");
    assert_eq!(
        record_version(&f).await,
        version_before + 2,
        "the link must advance the served record"
    );
    assert_eq!(
        refresh_rows(&f).await,
        refreshes_before + 2,
        "the link must write one durable refresh row"
    );
}
