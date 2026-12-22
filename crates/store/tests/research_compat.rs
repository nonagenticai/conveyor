//! R9-B of the research capability (conveyor#3423): the `apps/scientific` evidence-review
//! compatibility primitives — the reviewer queue/stage projection, bulk import + quarantine and
//! the sealed export bundle.
//!
//! `cargo test -p conveyor-store --test integration research_compat`.
//!
//! Fixtures run as the superuser (the positive control); the behaviour under test — the blinded
//! queue projection, the import validation/quarantine, the published-only export and the hash
//! verification — runs as `conveyor_runtime` in a tenant-scoped transaction.
//!
//! @verify=R9.4 the queue/stage projection returns per-seat pending/decided counts over
//! assignments and never reveals another seat's blinded decision.
//! @verify=R9.5 an import of a mixed batch writes `research_source` rows for valid records and
//! quarantined records with a closed-set reason for invalid ones; append-only + RLS.
//! @verify=R9.6 an export of a published output pins a bundle hash, verifies unchanged and
//! reports drift on an inconsistent output; an unpublished output is refused.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_store::begin_scoped;
use conveyor_store::research_compat::{
    ResearchCompatStoreError, export_bundle_hash, export_create_tx, export_verify_tx,
    import_batch_create_tx, import_batch_get_tx, import_list_tx, import_records_tx,
    quarantine_list_tx, screening_queue_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

async fn member(db: &support::TestDb, tenant: Uuid, user: Uuid) {
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant)
    .bind(user)
    .execute(&db.super_pool)
    .await
    .expect("seed membership");
}

async fn seed_user(db: &support::TestDb, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed app_user")
}

async fn seed_seat(
    db: &support::TestDb,
    tenant: Uuid,
    title: &str,
    holder: Option<Uuid>,
    parent: Option<Uuid>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO position
             (tenant_id, chain, scope_kind, parent_position_id, holder_user_id, title)
         VALUES ($1, 'line', 'tenant', $2, $3, $4)
         RETURNING id",
    )
    .bind(tenant)
    .bind(parent)
    .bind(holder)
    .bind(title)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed seat")
}

async fn seed_protocol_version(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    user: Uuid,
    key: &str,
) -> Uuid {
    let protocol_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title, project_id)
         VALUES ($1, $2, 'Research protocol', $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(key)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol");
    let definition = json!({"question": "Does the intervention work?", "outcomes": ["primary"]});
    let hash = content_hash(&definition);
    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.protocol.lock', 'gate', 'approved')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approval");
    sqlx::query_scalar(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash, status,
              locked_by, locked_at, approval_id)
         VALUES ($1, $2, 1, $3, $4, 'locked', $5, now(), $6)
         RETURNING id",
    )
    .bind(tenant)
    .bind(protocol_id)
    .bind(&definition)
    .bind(&hash)
    .bind(user)
    .bind(approval_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol version")
}

async fn seed_source(db: &support::TestDb, tenant: Uuid, title: &str) -> Uuid {
    let hash = content_hash(&json!({"title": title}));
    sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash)
         VALUES ($1, 'other', $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(&hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed research source")
}

async fn seed_assignment(
    db: &support::TestDb,
    tenant: Uuid,
    protocol_version_id: Uuid,
    source_id: Uuid,
    stage: &str,
    seat: Uuid,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO research_screening_assignment
             (tenant_id, protocol_version_id, source_id, stage, round_number, reviewer_position_id)
         VALUES ($1, $2, $3, $4, 1, $5)
         RETURNING id",
    )
    .bind(tenant)
    .bind(protocol_version_id)
    .bind(source_id)
    .bind(stage)
    .bind(seat)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed assignment")
}

async fn seed_decision(
    db: &support::TestDb,
    tenant: Uuid,
    assignment_id: Uuid,
    protocol_version_id: Uuid,
    source_id: Uuid,
    stage: &str,
    seat: Uuid,
    decision: &str,
    decider: Uuid,
) {
    sqlx::query(
        "INSERT INTO research_screening_decision
             (tenant_id, assignment_id, protocol_version_id, source_id, stage, round_number,
              reviewer_position_id, decision, reason_code, decided_by_user_id, decided_by_kind)
         VALUES ($1, $2, $3, $4, $5, 1, $6, $7, 'eligible', $8, 'user')",
    )
    .bind(tenant)
    .bind(assignment_id)
    .bind(protocol_version_id)
    .bind(source_id)
    .bind(stage)
    .bind(seat)
    .bind(decision)
    .bind(decider)
    .execute(&db.super_pool)
    .await
    .expect("seed decision");
}

/// One published output's document, asset and approval rows seeded as the superuser.
struct PublishedOutput {
    output_id: Uuid,
    document_id: Uuid,
}

async fn seed_published_output(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    protocol_version_id: Uuid,
    user: Uuid,
    key: &str,
    consistent: bool,
) -> PublishedOutput {
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("Output artifact {key}"))
    .bind(content_hash(&json!({"artifact": key})))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document");
    let asset_id: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title)
         VALUES ($1, 'publication', $2, 'Published research output') RETURNING id",
    )
    .bind(tenant)
    .bind(key)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed governed asset");
    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.output.publish', 'gate', 'approved') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approval");
    let snapshot = json!({"schema": "conveyor.research.output_snapshot/1", "key": key});
    let snapshot_hash = content_hash(&snapshot);
    let artifact_hash = content_hash(&json!({"artifact": key}));
    let documents = json!({
        "json": {"document_id": document_id, "content_hash": artifact_hash},
        "html": {"document_id": document_id, "content_hash": artifact_hash},
        "csv": {"document_id": document_id, "content_hash": artifact_hash},
    });
    let manifest = json!({
        "schema": "conveyor.research.output_manifest/1",
        "snapshot_hash": snapshot_hash,
        "artifact_hash": artifact_hash,
        "documents": {"json": artifact_hash, "html": artifact_hash, "csv": artifact_hash},
    });
    // A drifted fixture carries a manifest_hash that does not match the manifest body.
    let manifest_hash = if consistent {
        content_hash(&manifest)
    } else {
        content_hash(&json!({"tampered": key}))
    };
    let output_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_output
             (tenant_id, project_id, protocol_version_id, snapshot, snapshot_hash, template_name,
              status, documents, artifact_hash, manifest, manifest_hash, governed_asset_id,
              publication_approval_id, published_by, published_at, created_by_kind)
         VALUES ($1, $2, $3, $4, $5, 'default', 'published', $6, $7, $8, $9, $10, $11, $12,
                 now(), 'user')
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(protocol_version_id)
    .bind(&snapshot)
    .bind(&snapshot_hash)
    .bind(&documents)
    .bind(&artifact_hash)
    .bind(&manifest)
    .bind(&manifest_hash)
    .bind(asset_id)
    .bind(approval_id)
    .bind(user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed published output");
    PublishedOutput {
        output_id,
        document_id,
    }
}

async fn seed_prepared_output(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    protocol_version_id: Uuid,
    key: &str,
) -> Uuid {
    let snapshot = json!({"schema": "conveyor.research.output_snapshot/1", "key": key});
    let snapshot_hash = content_hash(&snapshot);
    sqlx::query_scalar(
        "INSERT INTO research_output
             (tenant_id, project_id, protocol_version_id, snapshot, snapshot_hash, template_name)
         VALUES ($1, $2, $3, $4, $5, 'default') RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(protocol_version_id)
    .bind(&snapshot)
    .bind(&snapshot_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed prepared output")
}

/// R9.4 — the queue/stage projection reports per-seat pending/decided counts and never reveals
/// another seat's blinded decision.
#[tokio::test]
async fn the_screening_queue_projects_stages_and_blinds_other_seats() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-compat-queue").await;
    member(&db, seeded.tenant, seeded.user).await;
    member(&db, seeded.tenant, seeded.other_user).await;
    let tenant = tenant_of(&seeded);
    let user1 = seeded.user;
    let user2 = seeded.other_user;

    let version_id =
        seed_protocol_version(&db, seeded.tenant, seeded.project, user1, "compat-queue").await;
    let source_id = seed_source(&db, seeded.tenant, "Trial record").await;
    let seat1 = seed_seat(&db, seeded.tenant, "Reviewer 1", Some(user1), None).await;
    let seat2 = seed_seat(&db, seeded.tenant, "Reviewer 2", Some(user2), Some(seat1)).await;
    let assignment1 = seed_assignment(
        &db,
        seeded.tenant,
        version_id,
        source_id,
        "title_abstract",
        seat1,
    )
    .await;
    let assignment2 = seed_assignment(
        &db,
        seeded.tenant,
        version_id,
        source_id,
        "title_abstract",
        seat2,
    )
    .await;
    // Seat 2 has decided include; seat 1 has not decided.
    seed_decision(
        &db,
        seeded.tenant,
        assignment2,
        version_id,
        source_id,
        "title_abstract",
        seat2,
        "include",
        user2,
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let projection = screening_queue_tx(&mut *tx, tenant, version_id, None, None, Some(user1))
        .await
        .expect("queue projection");
    assert!(!projection.completed);
    assert_eq!(projection.assignments.len(), 2);
    let row1 = projection
        .assignments
        .iter()
        .find(|row| row.assignment_id == assignment1)
        .expect("seat 1 assignment");
    let row2 = projection
        .assignments
        .iter()
        .find(|row| row.assignment_id == assignment2)
        .expect("seat 2 assignment");
    assert!(!row1.decided, "seat 1 has not decided");
    assert_eq!(row1.decision, None);
    assert!(row2.decided, "seat 2 decided");
    assert_eq!(
        row2.decision, None,
        "another seat's decision is blinded to the viewer"
    );
    assert_eq!(projection.stages.len(), 1);
    assert_eq!(projection.stages[0].stage, "title_abstract");
    assert_eq!(projection.stages[0].total, 2);
    assert_eq!(projection.stages[0].decided, 1);
    assert_eq!(projection.stages[0].pending, 1);

    // The seat holder sees its own decision.
    let own = screening_queue_tx(&mut *tx, tenant, version_id, None, None, Some(user2))
        .await
        .expect("queue projection for the deciding seat");
    let own_row = own
        .assignments
        .iter()
        .find(|row| row.assignment_id == assignment2)
        .expect("seat 2 assignment");
    assert_eq!(own_row.decision.as_deref(), Some("include"));

    // Stage narrowing and seat narrowing filter the projection.
    let full_text = screening_queue_tx(
        &mut *tx,
        tenant,
        version_id,
        Some("full_text"),
        None,
        Some(user1),
    )
    .await
    .expect("stage filter");
    assert!(full_text.assignments.is_empty());
    let seat_filtered =
        screening_queue_tx(&mut *tx, tenant, version_id, None, Some(seat1), Some(user1))
            .await
            .expect("seat filter");
    assert_eq!(seat_filtered.assignments.len(), 1);
    assert_eq!(seat_filtered.assignments[0].reviewer_position_id, seat1);

    let bad_stage = screening_queue_tx(
        &mut *tx,
        tenant,
        version_id,
        Some("chat"),
        None,
        Some(user1),
    )
    .await;
    assert!(matches!(
        bad_stage,
        Err(ResearchCompatStoreError::Invalid(_))
    ));

    // Another tenant cannot see the protocol version's queue.
    let other = support::seed_tenant(&db.super_pool, "research-compat-queue-other").await;
    let other_tenant = tenant_of(&other);
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("scope other");
    let cross = screening_queue_tx(
        &mut *other_tx,
        other_tenant,
        version_id,
        None,
        None,
        Some(other.user),
    )
    .await;
    assert!(matches!(cross, Err(ResearchCompatStoreError::NotFound(_))));
}

/// R9.5 — a mixed import batch imports valid records as `research_source` rows and quarantines
/// invalid ones with a closed-set reason; the tables are append-only and tenant-isolated.
#[tokio::test]
async fn an_import_batch_imports_valid_records_and_quarantines_invalid_ones() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-compat-import").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let version_id =
        seed_protocol_version(&db, seeded.tenant, seeded.project, user, "compat-import").await;

    let records: Vec<Value> = vec![
        json!({
            "kind": "journal_article",
            "title": "Telemonitoring reduces admissions",
            "authors": ["A. Author"],
            "year": 2024,
            "meta": {"doi": "10.1000/abc123"}
        }),
        json!({"kind": "journal_article", "meta": {"doi": "10.1000/no-title"}}),
        json!({"kind": "journal_article", "title": "No identifier at all"}),
        json!({"kind": "journal_article", "title": "Duplicate DOI", "meta": {"doi": "10.1000/ABC123"}}),
        json!({
            "kind": "report",
            "title": "Denied token",
            "meta": {"doi": "10.1000/denied", "note": "research_recommendation"}
        }),
    ];

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let outcome = import_batch_create_tx(
        &mut *tx,
        tenant,
        seeded.project,
        version_id,
        "pubmed",
        &records,
        "agent",
        Some(user),
    )
    .await
    .expect("import batch");
    assert_eq!(outcome.batch.record_count, 5);
    assert_eq!(outcome.batch.imported_count, 1);
    assert_eq!(outcome.batch.quarantined_count, 4);
    assert_eq!(outcome.imported_record_ids.len(), 1);
    assert_eq!(outcome.quarantined_record_ids.len(), 4);

    let imported = import_batch_get_tx(&mut *tx, tenant, outcome.batch.id)
        .await
        .expect("batch read");
    assert_eq!(imported.source_system, "pubmed");
    assert_eq!(imported.created_by_kind, "agent");

    let records_out = import_records_tx(&mut *tx, tenant, outcome.batch.id)
        .await
        .expect("records read");
    assert_eq!(records_out.len(), 5);
    let imported_record = records_out
        .iter()
        .find(|row| row.status == "imported")
        .expect("one imported record");
    let source_id = imported_record
        .research_source_id
        .expect("imported record names its research_source");
    let source_title: String =
        sqlx::query_scalar("SELECT title FROM research_source WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant)
            .bind(source_id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the imported research source");
    assert_eq!(source_title, "Telemonitoring reduces admissions");

    let reasons: Vec<String> = records_out
        .iter()
        .filter(|row| row.status == "quarantined")
        .filter_map(|row| row.quarantine_reason.clone())
        .collect();
    assert_eq!(
        reasons,
        vec![
            "missing_title",
            "missing_identifier",
            "duplicate_in_batch",
            "denied_identifier"
        ]
    );
    let quarantined = quarantine_list_tx(&mut *tx, tenant, Some(outcome.batch.id), None, 50)
        .await
        .expect("quarantine list");
    assert_eq!(quarantined.len(), 4);
    let by_protocol = quarantine_list_tx(&mut *tx, tenant, None, Some(version_id), 50)
        .await
        .expect("quarantine list by protocol");
    assert_eq!(by_protocol.len(), 4);
    let batches = import_list_tx(&mut *tx, tenant, Some(seeded.project), 20)
        .await
        .expect("list batches");
    assert_eq!(batches.len(), 1);

    // The batch is refused when the protocol version is not the project's.
    let other_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'compat-import-other-project', 'Other project', $2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the other project");
    let other_version =
        seed_protocol_version(&db, seeded.tenant, other_project, user, "compat-import-2").await;
    let mismatch = import_batch_create_tx(
        &mut *tx,
        tenant,
        seeded.project,
        other_version,
        "pubmed",
        &[json!({"title": "T", "meta": {"doi": "10.1/x"}})],
        "user",
        Some(user),
    )
    .await;
    assert!(
        matches!(mismatch, Err(ResearchCompatStoreError::Invalid(_))),
        "a protocol version of another project is refused: {mismatch:?}"
    );

    // Append-only: the runtime role cannot rewrite an import record.
    let rewrite = sqlx::query(
        "UPDATE research_import_record SET status = 'imported' WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(imported_record.id)
    .execute(&mut *tx)
    .await;
    assert!(rewrite.is_err(), "an import record is append-only");

    // RLS: another tenant reads nothing.
    let other = support::seed_tenant(&db.super_pool, "research-compat-import-other").await;
    let other_tenant = tenant_of(&other);
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("scope other");
    let hidden = import_batch_get_tx(&mut *other_tx, other_tenant, outcome.batch.id).await;
    assert!(matches!(hidden, Err(ResearchCompatStoreError::NotFound(_))));
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_import_batch WHERE tenant_id = $1")
            .bind(other.tenant)
            .fetch_one(&mut *other_tx)
            .await
            .expect("count other tenant batches");
    assert_eq!(count, 0);
}

/// R9.6 — an export of a published output pins a bundle hash, verifies unchanged and reports
/// drift on an inconsistent output; an unpublished output is refused.
#[tokio::test]
async fn an_export_bundle_pins_a_published_output_and_reports_drift() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-compat-export").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let version_id =
        seed_protocol_version(&db, seeded.tenant, seeded.project, user, "compat-export").await;
    let published = seed_published_output(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        user,
        "verified",
        true,
    )
    .await;
    let drifted = seed_published_output(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        user,
        "drifted",
        false,
    )
    .await;
    let prepared =
        seed_prepared_output(&db, seeded.tenant, seeded.project, version_id, "prepared").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    // Export of a published output pins the bundle manifest and its hash.
    let export = export_create_tx(&mut *tx, tenant, published.output_id, "user", Some(user))
        .await
        .expect("export the published output");
    assert_eq!(export.output_id, published.output_id);
    assert_eq!(export.document_id, published.document_id);
    let expected_hash = export_bundle_hash(&export.bundle_manifest);
    assert_eq!(export.bundle_hash, expected_hash);
    assert_eq!(
        export.bundle_manifest["schema"],
        json!("conveyor.research.export_bundle/1")
    );
    // The content-addressed export resolves to the same row on repeat.
    let again = export_create_tx(&mut *tx, tenant, published.output_id, "user", Some(user))
        .await
        .expect("repeat export");
    assert_eq!(again.id, export.id);

    let verified = export_verify_tx(&mut *tx, tenant, export.id)
        .await
        .expect("verify the export");
    assert_eq!(verified.verdict, "verified");
    assert_eq!(verified.stored_hash, export.bundle_hash);
    assert_eq!(
        verified.recomputed_hash.as_deref(),
        Some(expected_hash.as_str())
    );
    assert_eq!(verified.output_status.as_deref(), Some("published"));

    // A drifted output (manifest body no longer matches its recorded manifest hash) drifts.
    let drifted_export = export_create_tx(&mut *tx, tenant, drifted.output_id, "user", Some(user))
        .await
        .expect("export the inconsistent published output");
    let drift = export_verify_tx(&mut *tx, tenant, drifted_export.id)
        .await
        .expect("verify the drifted export");
    assert_eq!(drift.verdict, "drifted");

    // An unpublished output is refused, with no export row written.
    let refused = export_create_tx(&mut *tx, tenant, prepared, "user", Some(user)).await;
    assert!(
        matches!(refused, Err(ResearchCompatStoreError::OutputNotPublished(ref state)) if state == "prepared"),
        "an unpublished output is refused: {refused:?}"
    );
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_export WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&mut *tx)
            .await
            .expect("count exports");
    assert_eq!(count, 2, "only the two published outputs produced exports");

    // The database guard refuses a direct export row over an unpublished output.
    let guard = sqlx::query(
        "INSERT INTO research_export (tenant_id, output_id, document_id, bundle_manifest,
                                      bundle_hash)
         VALUES ($1, $2, $3, '{}'::jsonb, $4)",
    )
    .bind(seeded.tenant)
    .bind(prepared)
    .bind(published.document_id)
    .bind("a".repeat(64))
    .execute(&db.super_pool)
    .await;
    assert!(
        guard.is_err(),
        "the guard refuses an unpublished output export"
    );

    // RLS: another tenant cannot read the export.
    let other = support::seed_tenant(&db.super_pool, "research-compat-export-other").await;
    let other_tenant = tenant_of(&other);
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("scope other");
    let hidden = export_verify_tx(&mut *other_tx, other_tenant, export.id).await;
    assert!(matches!(hidden, Err(ResearchCompatStoreError::NotFound(_))));
}
