//! conveyor#1628 — a supersede carries the artefact's entries onto the new draft.
//!
//! The store function inserts the new row and, in the same transaction, copies the source
//! `architecture_artifact_entry` rows (same axis_a/axis_b/value/position, new artifact_id), so
//! approving the new draft of a catalog/principles-catalog/matrix succeeds. The same file
//! asserts the three cases the copy's correctness rests on (queue-manager review, 2026-12-06):
//! a repeat supersede of a superseded source is refused, a concurrent entry edit is not
//! silently lost, and the entries' `(tenant_id, artifact_id, axis_a, axis_b)` uniqueness
//! refuses a duplicate cell on a draft.
//!
//! `cargo test -p conveyor-store --test architecture_supersede_entries`.

use crate::support;

use std::time::Duration;

use conveyor_domain::TenantId;
use conveyor_store::architecture::{
    self, ArchitectureStoreError, ArtifactPatch, NewArtifact, NewEntry,
};
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    project: Uuid,
    document: Uuid,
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
    let document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title, publishable, published_at)
         VALUES ($1, $2, 'Superseded catalogue document', true, now()) RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the catalogue document");
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    architecture::seed_standard_tx(&mut tx, tenant)
        .await
        .expect("seed the standard");
    tx.commit().await.expect("commit the standard");
    Fixture {
        tenant,
        project,
        document,
        reviewer,
    }
}

async fn artifact_type_id(db: &support::TestDb, tenant: TenantId) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM artifact_type
          WHERE tenant_id = $1 ORDER BY key, phase_code, plateau LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("a seeded artifact type")
}

fn new_artifact(f: &Fixture, artifact_type_id: Uuid, title: &str) -> NewArtifact {
    NewArtifact {
        project_id: Some(f.project),
        artifact_type_id: Some(artifact_type_id),
        phase_code: "a".to_owned(),
        plateau: "hld".to_owned(),
        artifact_kind: "catalog".to_owned(),
        title: title.to_owned(),
        change_initiative: Some("the architecture programme".to_owned()),
        purpose: Some("supersede the catalogue".to_owned()),
        stakeholders: Some(json!(["the architecture board"])),
        scope: Some("the delivery programme's architecture repository".to_owned()),
        document_id: Some(f.document),
        contract_id: None,
        meta: None,
        author_id: Some(f.reviewer),
    }
}

fn entry(axis_a: &str, value: Value, position: i32) -> NewEntry {
    NewEntry {
        axis_a: axis_a.to_owned(),
        axis_b: "owner".to_owned(),
        value,
        position,
    }
}

fn cells(entries: &[architecture::EntryRecord]) -> Vec<(&str, &str, &Value, i32)> {
    entries
        .iter()
        .map(|entry| {
            (
                entry.axis_a.as_str(),
                entry.axis_b.as_str(),
                &entry.value,
                entry.position,
            )
        })
        .collect()
}

/// @verify=arch-supersede-entries.1
#[tokio::test]
async fn the_supersede_copies_the_entries() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let artifact_type_id = artifact_type_id(&db, f.tenant).await;

    let entries = [
        entry("capability_a", json!("operations"), 0),
        entry("capability_b", json!({"seat": "delivery"}), 1),
    ];

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let created = architecture::create_artifact_tx(
        &mut tx,
        f.tenant,
        &new_artifact(&f, artifact_type_id, "Superseded catalogue"),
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
        None,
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
    assert_eq!(
        cells(&copied),
        cells(&source),
        "the draft's entries are the source's, cell for cell"
    );

    let reapproved = architecture::approve_artifact_tx(
        &mut tx,
        f.tenant,
        draft.id,
        draft.version,
        f.reviewer,
        None,
    )
    .await
    .expect("the superseded catalogue approves");
    assert_eq!(reapproved.status, "approved");
    tx.commit().await.expect("commit");
}

/// A superseded source is never superseded again, and a chained supersede (draft → draft)
/// carries the body again.
#[tokio::test]
async fn a_repeat_supersede_is_refused_and_a_chained_one_carries_the_body() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let artifact_type_id = artifact_type_id(&db, f.tenant).await;

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let created = architecture::create_artifact_tx(
        &mut tx,
        f.tenant,
        &new_artifact(&f, artifact_type_id, "Chained catalogue"),
        &[entry("capability_a", json!("operations"), 0)],
    )
    .await
    .expect("create the catalogue");
    let approved = architecture::approve_artifact_tx(
        &mut tx,
        f.tenant,
        created.id,
        created.version,
        f.reviewer,
        None,
    )
    .await
    .expect("approve the source catalogue");
    let second = architecture::supersede_artifact_tx(
        &mut tx,
        f.tenant,
        approved.id,
        approved.version,
        Some(f.reviewer),
    )
    .await
    .expect("the first supersede");

    // The predecessor row is unchanged (AS-06 svc-06.4) and a repeat must not mint a second
    // successor: the existing successor naming it is the durable refusal.
    let source = architecture::get_artifact_tx(&mut tx, f.tenant, approved.id)
        .await
        .expect("read the source")
        .expect("the source row");
    assert_eq!(source.status, "approved");
    assert_eq!(source.version, approved.version);
    assert_eq!(source.superseded_by_id, None);
    let repeat = architecture::supersede_artifact_tx(
        &mut tx,
        f.tenant,
        approved.id,
        source.version,
        Some(f.reviewer),
    )
    .await;
    assert!(
        matches!(repeat, Err(ArchitectureStoreError::Conflict { .. })),
        "a superseded source is not superseded again, got {repeat:?}"
    );

    // A chained supersede of the first draft is lawful and copies the body again.
    let third = architecture::supersede_artifact_tx(
        &mut tx,
        f.tenant,
        second.id,
        second.version,
        Some(f.reviewer),
    )
    .await
    .expect("the chained supersede");
    let carried = architecture::list_entries_tx(&mut tx, f.tenant, third.id)
        .await
        .expect("the chained draft's entries");
    assert_eq!(
        carried.len(),
        1,
        "the chained draft carries the body: {carried:?}"
    );
    tx.commit().await.expect("commit");
}

/// A source edited concurrently with its supersede is not silently lost: the supersede's
/// version guard refuses the moved source (`Stale`) instead of committing a draft whose copy
/// missed the concurrent cell.
#[tokio::test]
async fn a_concurrent_entry_edit_is_not_lost_by_the_supersede() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let artifact_type_id = artifact_type_id(&db, f.tenant).await;

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let draft = architecture::create_artifact_tx(
        &mut tx,
        f.tenant,
        &new_artifact(&f, artifact_type_id, "Concurrent catalogue"),
        &[entry("capability_a", json!("operations"), 0)],
    )
    .await
    .expect("create the catalogue");
    tx.commit().await.expect("commit");

    // The concurrent editor holds an uncommitted update carrying a second cell.
    let mut edit = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let patch = ArtifactPatch {
        entries: Some(vec![entry("capability_b", json!({"seat": "delivery"}), 1)]),
        ..ArtifactPatch::default()
    };
    let edited =
        architecture::update_artifact_tx(&mut edit, f.tenant, draft.id, draft.version, &patch)
            .await
            .expect("the concurrent edit");
    assert_eq!(edited.version, draft.version + 1);

    // The supersede starts against the pre-edit version and blocks on the source row.
    let pool = db.owner.clone();
    let tenant = f.tenant;
    let id = draft.id;
    let expected = draft.version;
    let supersede = tokio::spawn(async move {
        let mut tx = begin_scoped(&pool, tenant).await.expect("scope");
        architecture::supersede_artifact_tx(&mut tx, tenant, id, expected, None)
            .await
            .map(|record| record.id)
    });
    wait_for_a_waiting_lock(&db).await;
    edit.commit().await.expect("commit the concurrent edit");

    let outcome = supersede.await.expect("the supersede task");
    assert!(
        matches!(outcome, Err(ArchitectureStoreError::Stale(_))),
        "a source that moved under the supersede is refused, got {outcome:?}"
    );

    // Nothing was left behind: the source is still a draft carrying both cells, and the
    // refused supersede minted no successor row.
    let mut verify = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let source = architecture::get_artifact_tx(&mut verify, f.tenant, draft.id)
        .await
        .expect("read the source")
        .expect("the source row");
    assert_eq!(source.status, "draft", "the source is not superseded");
    assert_eq!(
        source.version,
        draft.version + 1,
        "the concurrent edit is the only write"
    );
    assert!(
        source.superseded_by_id.is_none(),
        "no successor is recorded on the source"
    );
    let entries = architecture::list_entries_tx(&mut verify, f.tenant, draft.id)
        .await
        .expect("the source's entries");
    assert_eq!(
        entries.len(),
        2,
        "the concurrent edit survives: {entries:?}"
    );
    let successors: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM architecture_artifact WHERE tenant_id = $1 AND supersedes_id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(draft.id)
    .fetch_one(&mut *verify)
    .await
    .expect("successor count");
    assert_eq!(successors, 0, "the refused supersede left no draft behind");
    verify.commit().await.expect("commit");
}

/// The copy into a fresh draft is safe because a draft cannot carry the same cell twice: the
/// entries' `(tenant_id, artifact_id, axis_a, axis_b)` uniqueness aborts a duplicate insert.
#[tokio::test]
async fn a_duplicate_entry_cell_on_a_draft_is_refused() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let artifact_type_id = artifact_type_id(&db, f.tenant).await;

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let created = architecture::create_artifact_tx(
        &mut tx,
        f.tenant,
        &new_artifact(&f, artifact_type_id, "Unique catalogue"),
        &[entry("capability_a", json!("operations"), 0)],
    )
    .await
    .expect("create the catalogue");
    let duplicate = sqlx::query(
        "INSERT INTO architecture_artifact_entry
            (tenant_id, artifact_id, axis_a, axis_b, value)
         VALUES ($1, $2, 'capability_a', 'owner', '{}'::jsonb)",
    )
    .bind(f.tenant.as_uuid())
    .bind(created.id)
    .execute(&mut *tx)
    .await;
    match duplicate {
        Err(sqlx::Error::Database(error)) => {
            assert_eq!(
                error.code().as_deref(),
                Some("23505"),
                "a duplicate cell is a unique violation: {error}"
            );
        }
        other => panic!("the duplicate cell must abort, got {other:?}"),
    }
    tx.rollback().await.expect("rollback");
}

/// Wait until some transaction in this test database is waiting on a lock.
async fn wait_for_a_waiting_lock(db: &support::TestDb) {
    for _ in 0..200 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*)
               FROM pg_locks locks
               JOIN pg_stat_activity activity ON activity.pid = locks.pid
              WHERE NOT locks.granted AND activity.datname = current_database()",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("pg_locks");
        if waiting > 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the supersede never waited on the source row");
}
