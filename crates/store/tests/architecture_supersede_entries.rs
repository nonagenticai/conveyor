//! conveyor#1628 — a supersede carries the artefact's entries onto the new draft.
//!
//! The store function inserts the new row and, in the same transaction, copies the source
//! `architecture_artifact_entry` rows (same axis_a/axis_b/value/position, new artifact_id), so
//! approving the new draft of a catalog/principles-catalog/matrix succeeds.
//!
//! `cargo test -p conveyor-store --test architecture_supersede_entries`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::architecture::{self, NewArtifact, NewEntry};
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    project: Uuid,
    reviewer: Uuid,
}

async fn fixture(db: &support::TestDb) -> Fixture {
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ($1, 'Supersede entries') RETURNING id",
    )
    .bind(format!("arch-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant id");
    let reviewer: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, 'reviewer@dev.invalid', 'Reviewer') RETURNING id",
    )
    .bind(format!("reviewer-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the reviewer");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status)
         VALUES ($1, $2, 'Supersede project', 'active') RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the project");
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    architecture::seed_standard_tx(&mut tx, tenant)
        .await
        .expect("seed the standard");
    tx.commit().await.expect("commit the standard");
    Fixture {
        tenant,
        project,
        reviewer,
    }
}

/// @verify=arch-supersede-entries.1
#[tokio::test]
async fn the_supersede_copies_the_entries() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let artifact_type_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM artifact_type
          WHERE tenant_id = $1 ORDER BY key, phase_code, plateau LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("a seeded artifact type");

    let entries = [
        NewEntry {
            axis_a: "capability_a".to_owned(),
            axis_b: "owner".to_owned(),
            value: json!("operations"),
            position: 0,
        },
        NewEntry {
            axis_a: "capability_b".to_owned(),
            axis_b: "owner".to_owned(),
            value: json!({"seat": "delivery"}),
            position: 1,
        },
    ];

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let created = architecture::create_artifact_tx(
        &mut tx,
        f.tenant,
        &NewArtifact {
            project_id: Some(f.project),
            artifact_type_id: Some(artifact_type_id),
            phase_code: "a".to_owned(),
            plateau: "hld".to_owned(),
            artifact_kind: "catalog".to_owned(),
            title: "Superseded catalogue".to_owned(),
            change_initiative: None,
            purpose: None,
            stakeholders: None,
            scope: None,
            document_id: None,
            contract_id: None,
            meta: None,
            author_id: Some(f.reviewer),
        },
        &entries,
    )
    .await
    .expect("create the catalogue");
    let approved = architecture::approve_artifact_tx(
        &mut tx,
        f.tenant,
        created.id,
        created.version,
        f.reviewer,
    )
    .await
    .expect("approve the source catalogue");

    let draft = architecture::supersede_artifact_tx(
        &mut tx,
        f.tenant,
        approved.id,
        approved.version,
        Some(f.reviewer),
    )
    .await
    .expect("supersede the catalogue");

    let copied = architecture::list_entries_tx(&mut tx, f.tenant, draft.id)
        .await
        .expect("the draft's entries");
    assert_eq!(
        copied.len(),
        2,
        "the new draft carries the source body: {copied:?}"
    );
    let source = architecture::list_entries_tx(&mut tx, f.tenant, approved.id)
        .await
        .expect("the source's entries");
    let source_cells: Vec<(&str, &str, &serde_json::Value, i32)> = source
        .iter()
        .map(|entry| {
            (
                entry.axis_a.as_str(),
                entry.axis_b.as_str(),
                &entry.value,
                entry.position,
            )
        })
        .collect();
    let copied_cells: Vec<(&str, &str, &serde_json::Value, i32)> = copied
        .iter()
        .map(|entry| {
            (
                entry.axis_a.as_str(),
                entry.axis_b.as_str(),
                &entry.value,
                entry.position,
            )
        })
        .collect();
    assert_eq!(
        copied_cells, source_cells,
        "the draft's entries are the source's, cell for cell"
    );

    let reapproved =
        architecture::approve_artifact_tx(&mut tx, f.tenant, draft.id, draft.version, f.reviewer)
            .await
            .expect("the superseded catalogue approves");
    assert_eq!(reapproved.status, "approved");
    tx.commit().await.expect("commit");
}
