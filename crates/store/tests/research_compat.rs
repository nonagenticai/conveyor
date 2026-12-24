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
//! @verify=R12.3 the evidence-review compat gaps: the screening stage projection follows the
//! protocol definition and assignment/decision rows; an evidence snapshot pins the accepted
//! evidence spine by content hash, reads back and is append-only and tenant-isolated; a dedupe
//! run validates its protocol version and config, derives its counts and lists newest first.

use crate::support;

use conveyor_domain::compare::content_hash;
use conveyor_domain::{Decision, TenantId};
use conveyor_store::approval::record_decision_tx;
use conveyor_store::begin_scoped;
use conveyor_store::research_claim::{
    NewClaimEvidenceLink, NewResearchClaim, apply_claim_accept_tx, claim_link_evidence_tx,
    claim_propose_tx,
};
use conveyor_store::research_compat::{
    EVIDENCE_SNAPSHOT_SCHEMA, ResearchCompatStoreError, dedupe_run_create_tx, dedupe_run_list_tx,
    evidence_snapshot_create_tx, evidence_snapshot_get_tx, evidence_snapshot_list_tx,
    evidence_snapshot_manifest_tx, export_bundle_hash, export_create_tx, export_list_tx,
    export_verify_tx, import_batch_create_tx, import_batch_get_tx, import_list_tx,
    import_records_tx, quarantine_list_tx, screen_stages_tx, screening_queue_tx,
};
use conveyor_store::research_dedupe::{
    NewDedupeCluster, NewDedupeClusters, NewDedupeMember, cluster_propose_tx,
};
use conveyor_store::research_evidence::{NewResearchEvidence, evidence_capture_tx};
use conveyor_store::research_observation::{
    NewResearchObservation, apply_observation_accept_tx, observation_propose_tx,
};
use conveyor_store::research_reliability::{ResearchReliabilityError, reliability_compute_tx};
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
    let definition = json!({"question": "Does the intervention work?", "outcomes": ["primary"]});
    seed_protocol_version_with_definition(db, tenant, project, user, key, &definition).await
}

async fn seed_protocol_version_with_definition(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    user: Uuid,
    key: &str,
    definition: &Value,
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
    let hash = content_hash(definition);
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
    .bind(definition)
    .bind(&hash)
    .bind(user)
    .bind(approval_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol version")
}

/// A pending approval row on one gate, seeded as the superuser (no requester, so a human may
/// decide it without the sole-holder waiver).
async fn seed_pending_approval(db: &support::TestDb, tenant: Uuid, gate: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, $2, 'gate', 'pending')
         RETURNING id",
    )
    .bind(tenant)
    .bind(gate)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approval")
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

#[allow(clippy::too_many_arguments)]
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
    let projection = screening_queue_tx(&mut tx, tenant, version_id, None, None, Some(user1))
        .await
        .expect("queue projection");
    assert!(!projection.completed);
    assert!(projection.blinded, "the screening is still blinded");
    assert_eq!(
        projection.assignments.len(),
        1,
        "the blinded queue lists only the viewer's own assignments"
    );
    let row1 = projection
        .assignments
        .iter()
        .find(|row| row.assignment_id == assignment1)
        .expect("seat 1 assignment");
    assert!(!row1.decided, "seat 1 has not decided");
    assert_eq!(row1.decision, None);
    assert!(
        !projection
            .assignments
            .iter()
            .any(|row| row.assignment_id == assignment2),
        "another seat's assignment is not in the blinded queue"
    );
    assert!(
        projection.stages.is_empty(),
        "no aggregate stage count is returned while blinded"
    );

    // The deciding seat sees its own assignment and decision.
    let own = screening_queue_tx(&mut tx, tenant, version_id, None, None, Some(user2))
        .await
        .expect("queue projection for the deciding seat");
    assert!(own.blinded);
    assert_eq!(own.assignments.len(), 1);
    let own_row = own
        .assignments
        .iter()
        .find(|row| row.assignment_id == assignment2)
        .expect("seat 2 assignment");
    assert_eq!(own_row.decision.as_deref(), Some("include"));
    assert!(own.stages.is_empty());

    // Stage narrowing and seat narrowing filter the projection.
    let full_text = screening_queue_tx(
        &mut tx,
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
        screening_queue_tx(&mut tx, tenant, version_id, None, Some(seat1), Some(user1))
            .await
            .expect("seat filter");
    assert_eq!(seat_filtered.assignments.len(), 1);
    assert_eq!(seat_filtered.assignments[0].reviewer_position_id, seat1);
    let foreign_seat =
        screening_queue_tx(&mut tx, tenant, version_id, None, Some(seat2), Some(user1)).await;
    assert!(
        matches!(foreign_seat, Err(ResearchCompatStoreError::NotFound(_))),
        "a seat the viewer does not hold is not found while blinded, never forbidden: {foreign_seat:?}"
    );

    let bad_stage =
        screening_queue_tx(&mut tx, tenant, version_id, Some("chat"), None, Some(user1)).await;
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
        &mut other_tx,
        other_tenant,
        version_id,
        None,
        None,
        Some(other.user),
    )
    .await;
    assert!(matches!(cross, Err(ResearchCompatStoreError::NotFound(_))));
}

/// R9.4 audit — the queue blinds decision content with the same predicate as
/// `research.screen_decisions` (completed, recorded by the viewer, or unblinded/adjudicated);
/// holding the assignment's seat alone never reveals a decision another member recorded.
#[tokio::test]
async fn screening_queue_blinding_matches_screen_decisions_predicate() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-compat-queue-seat").await;
    member(&db, seeded.tenant, seeded.user).await;
    member(&db, seeded.tenant, seeded.other_user).await;
    let tenant = tenant_of(&seeded);
    let user1 = seeded.user;
    let user2 = seeded.other_user;

    let version_id = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        user1,
        "compat-queue-seat",
    )
    .await;
    let source_id = seed_source(&db, seeded.tenant, "Trial record").await;
    let seat = seed_seat(&db, seeded.tenant, "Reviewer 1", Some(user1), None).await;
    let assignment = seed_assignment(
        &db,
        seeded.tenant,
        version_id,
        source_id,
        "title_abstract",
        seat,
    )
    .await;
    // The viewer holds the seat, but the decision was recorded by another member.
    seed_decision(
        &db,
        seeded.tenant,
        assignment,
        version_id,
        source_id,
        "title_abstract",
        seat,
        "include",
        user2,
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let seat_holder = screening_queue_tx(&mut tx, tenant, version_id, None, None, Some(user1))
        .await
        .expect("queue projection for the seat holder");
    assert!(seat_holder.blinded);
    assert_eq!(seat_holder.assignments.len(), 1);
    assert!(seat_holder.assignments[0].decided);
    assert_eq!(
        seat_holder.assignments[0].decision, None,
        "holding the seat does not reveal a decision another member recorded"
    );
    let recorder = screening_queue_tx(&mut tx, tenant, version_id, None, None, Some(user2))
        .await
        .expect("queue projection for the recorder");
    assert!(recorder.blinded);
    assert_eq!(recorder.assignments.len(), 1);
    assert_eq!(
        recorder.assignments[0].decision.as_deref(),
        Some("include"),
        "the member who recorded the decision sees it"
    );
    let nobody = screening_queue_tx(&mut tx, tenant, version_id, None, None, None)
        .await
        .expect("an anonymous viewer gets the blinded empty queue");
    assert!(nobody.blinded);
    assert!(
        nobody.assignments.is_empty(),
        "a caller with no seat and no recorded decision sees no assignments while blinded"
    );
}

/// R20.12 — inter-rater reliability over screening decisions is refused while the screening is
/// blinded; after completion Cohen's kappa, Fleiss' kappa, ICC(1,1) and the agreement rate are
/// computed from the leaf decisions and appraisal drafts with no rater identity in the report.
#[tokio::test]
async fn reliability_computes_over_screening_after_completion_and_refuses_while_blinded() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-compat-reliability").await;
    member(&db, seeded.tenant, seeded.user).await;
    member(&db, seeded.tenant, seeded.other_user).await;
    let tenant = tenant_of(&seeded);
    let user1 = seeded.user;
    let user2 = seeded.other_user;

    let version_id = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        user1,
        "compat-reliability",
    )
    .await;
    let seat1 = seed_seat(&db, seeded.tenant, "Reviewer 1", Some(user1), None).await;
    let seat2 = seed_seat(&db, seeded.tenant, "Reviewer 2", Some(user2), Some(seat1)).await;

    // Four sources: three unanimous and one disagreement.
    for (title, first, second) in [
        ("Source A", "include", "include"),
        ("Source B", "exclude", "exclude"),
        ("Source C", "include", "include"),
        ("Source D", "include", "exclude"),
    ] {
        let source_id = seed_source(&db, seeded.tenant, title).await;
        let a1 = seed_assignment(
            &db,
            seeded.tenant,
            version_id,
            source_id,
            "title_abstract",
            seat1,
        )
        .await;
        let a2 = seed_assignment(
            &db,
            seeded.tenant,
            version_id,
            source_id,
            "title_abstract",
            seat2,
        )
        .await;
        seed_decision(
            &db,
            seeded.tenant,
            a1,
            version_id,
            source_id,
            "title_abstract",
            seat1,
            first,
            user1,
        )
        .await;
        seed_decision(
            &db,
            seeded.tenant,
            a2,
            version_id,
            source_id,
            "title_abstract",
            seat2,
            second,
            user2,
        )
        .await;
    }

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let blinded = reliability_compute_tx(&mut tx, tenant, version_id, "screening", None).await;
    assert!(
        matches!(blinded, Err(ResearchReliabilityError::Blinded)),
        "a blinded screening is refused: {blinded:?}"
    );
    let _ = tx.rollback().await;

    // Complete the screening (a result row pins the completed state).
    let approval = seed_pending_approval(&db, seeded.tenant, "research.screening.complete").await;
    sqlx::query(
        "INSERT INTO research_screening_result
             (tenant_id, protocol_version_id, flow, content_hash, approval_id)
         VALUES ($1, $2, '{}'::jsonb, $3, $4)",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind("0".repeat(64))
    .bind(approval)
    .execute(&db.super_pool)
    .await
    .expect("seed the completed screening result");

    // Two appraisal targets, two assessors: one unanimous low/low, one high/low.
    let target_one = Uuid::now_v7();
    let target_two = Uuid::now_v7();
    for (target, user, judgement) in [
        (target_one, user1, "low"),
        (target_one, user2, "low"),
        (target_two, user1, "high"),
        (target_two, user2, "low"),
    ] {
        sqlx::query(
            "INSERT INTO research_appraisal_draft
                 (tenant_id, project_id, protocol_version_id, target_kind, target_id, framework,
                  judgements, method, created_by, created_by_kind)
             VALUES ($1, $2, $3, 'document', $4, 'rob', $5, 'caller_supplied', $6, 'user')",
        )
        .bind(seeded.tenant)
        .bind(seeded.project)
        .bind(version_id)
        .bind(target)
        .bind(json!({"risk_of_bias": judgement}))
        .bind(user)
        .execute(&db.super_pool)
        .await
        .expect("seed appraisal draft");
    }

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let report = reliability_compute_tx(&mut tx, tenant, version_id, "screening", None)
        .await
        .expect("screening reliability report");
    assert_eq!(report.kind, "screening");
    assert_eq!(report.stage, None);
    assert_eq!(report.items, 4);
    assert_eq!(report.raters, 2);
    assert_eq!(report.pair_count, 1);
    assert_eq!(report.agreement_rate, Some(0.75));
    // po = 0.75; rater1 include/exclude 3/1, rater2 2/2 -> pe = 0.5 -> kappa = 0.5.
    assert_eq!(report.cohen_kappa, Some(0.5));
    // 3 unanimous items + 1 split; include 5 / exclude 3 -> pe = 0.53125 -> kappa = 0.4667.
    assert_eq!(report.fleiss_kappa, Some(0.4667));
    assert_eq!(report.icc_1_1, Some(0.5714));

    let appraisal = reliability_compute_tx(&mut tx, tenant, version_id, "appraisal", None)
        .await
        .expect("appraisal reliability report");
    assert_eq!(appraisal.kind, "appraisal");
    assert_eq!(appraisal.items, 2);
    assert_eq!(appraisal.raters, 2);
    assert_eq!(appraisal.agreement_rate, Some(0.5));
    assert_eq!(appraisal.cohen_kappa, Some(0.0));
    let serialized = format!("{report:?}{appraisal:?}");
    assert!(
        !serialized.contains(&user1.to_string()) && !serialized.contains(&user2.to_string()),
        "the report carries no rater identity"
    );

    let bad_kind = reliability_compute_tx(&mut tx, tenant, version_id, "kappa", None).await;
    assert!(matches!(
        bad_kind,
        Err(ResearchReliabilityError::Invalid(_))
    ));
    let missing = reliability_compute_tx(&mut tx, tenant, Uuid::now_v7(), "screening", None).await;
    assert!(matches!(
        missing,
        Err(ResearchReliabilityError::NotFound(_))
    ));
    let _ = tx.rollback().await;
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
        // A submitted non-object is quarantined as invalid_record, never a CHECK failure.
        json!(42),
    ];

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let outcome = import_batch_create_tx(
        &mut tx,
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
    assert_eq!(outcome.batch.record_count, 6);
    assert_eq!(outcome.batch.imported_count, 1);
    assert_eq!(outcome.batch.quarantined_count, 5);
    assert_eq!(outcome.imported_record_ids.len(), 1);
    assert_eq!(outcome.quarantined_record_ids.len(), 5);

    let imported = import_batch_get_tx(&mut tx, tenant, outcome.batch.id)
        .await
        .expect("batch read");
    assert_eq!(imported.source_system, "pubmed");
    assert_eq!(imported.created_by_kind, "agent");

    let records_out = import_records_tx(&mut tx, tenant, outcome.batch.id)
        .await
        .expect("records read");
    assert_eq!(records_out.len(), 6);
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
            "denied_identifier",
            "invalid_record"
        ]
    );
    let quarantined = quarantine_list_tx(&mut tx, tenant, Some(outcome.batch.id), None, 50)
        .await
        .expect("quarantine list");
    assert_eq!(quarantined.len(), 5);
    let by_protocol = quarantine_list_tx(&mut tx, tenant, None, Some(version_id), 50)
        .await
        .expect("quarantine list by protocol");
    assert_eq!(by_protocol.len(), 5);
    let batches = import_list_tx(&mut tx, tenant, Some(seeded.project), 20)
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
        &mut tx,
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
    let hidden = import_batch_get_tx(&mut other_tx, other_tenant, outcome.batch.id).await;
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
    let export = export_create_tx(&mut tx, tenant, published.output_id, "user", Some(user))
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
    let again = export_create_tx(&mut tx, tenant, published.output_id, "user", Some(user))
        .await
        .expect("repeat export");
    assert_eq!(again.id, export.id);
    // R18-D: the compat list read returns the sealed export, filtered or unfiltered.
    let listed = export_list_tx(&mut tx, tenant, Some(published.output_id), 10)
        .await
        .expect("list exports for the output");
    assert_eq!(listed.len(), 1, "one export for the output: {listed:?}");
    assert_eq!(listed[0].id, export.id);
    let all = export_list_tx(&mut tx, tenant, None, 10)
        .await
        .expect("list all exports");
    assert_eq!(all.len(), 1, "one export in the tenant: {all:?}");
    assert_eq!(all[0].id, export.id);

    let verified = export_verify_tx(&mut tx, tenant, export.id)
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
    let drifted_export = export_create_tx(&mut tx, tenant, drifted.output_id, "user", Some(user))
        .await
        .expect("export the inconsistent published output");
    let drift = export_verify_tx(&mut tx, tenant, drifted_export.id)
        .await
        .expect("verify the drifted export");
    assert_eq!(drift.verdict, "drifted");

    // An unpublished output is refused, with no export row written.
    let refused = export_create_tx(&mut tx, tenant, prepared, "user", Some(user)).await;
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
    let hidden = export_verify_tx(&mut other_tx, other_tenant, export.id).await;
    assert!(matches!(hidden, Err(ResearchCompatStoreError::NotFound(_))));
}

/// R12.3 + R20-B — the screening stage projection follows the protocol's declared stages and
/// reviewer requirement, withholds its counts while the screening is still blinded, and refuses
/// an unknown protocol version.
#[tokio::test]
async fn screen_stages_projects_declared_stages_and_pending_counts() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-compat-stages").await;
    member(&db, seeded.tenant, seeded.user).await;
    member(&db, seeded.tenant, seeded.other_user).await;
    let tenant = tenant_of(&seeded);
    let user1 = seeded.user;
    let user2 = seeded.other_user;

    let definition = json!({
        "question": "Does the intervention work?",
        "screening": {
            "stages": ["title_abstract", "full_text"],
            "reviewers_required": 2
        }
    });
    let version_id = seed_protocol_version_with_definition(
        &db,
        seeded.tenant,
        seeded.project,
        user1,
        "compat-stages",
        &definition,
    )
    .await;
    let source_id = seed_source(&db, seeded.tenant, "Trial record").await;
    let seat1 = seed_seat(&db, seeded.tenant, "Reviewer 1", Some(user1), None).await;
    let seat2 = seed_seat(&db, seeded.tenant, "Reviewer 2", Some(user2), Some(seat1)).await;

    let _undecided = seed_assignment(
        &db,
        seeded.tenant,
        version_id,
        source_id,
        "title_abstract",
        seat1,
    )
    .await;
    let decided_title = seed_assignment(
        &db,
        seeded.tenant,
        version_id,
        source_id,
        "title_abstract",
        seat2,
    )
    .await;
    let decided_full = seed_assignment(
        &db,
        seeded.tenant,
        version_id,
        source_id,
        "full_text",
        seat1,
    )
    .await;
    seed_decision(
        &db,
        seeded.tenant,
        decided_title,
        version_id,
        source_id,
        "title_abstract",
        seat2,
        "include",
        user2,
    )
    .await;
    seed_decision(
        &db,
        seeded.tenant,
        decided_full,
        version_id,
        source_id,
        "full_text",
        seat1,
        "include",
        user1,
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let projection = screen_stages_tx(&mut tx, tenant, version_id)
        .await
        .expect("stage projection");
    assert!(!projection.completed, "screening is not complete");
    assert!(
        projection.blinded,
        "the screening is still blinded: no aggregate is returned"
    );
    assert_eq!(projection.stages.len(), 2);
    let title = &projection.stages[0];
    assert_eq!(title.stage, "title_abstract");
    assert_eq!(title.reviewers_required, 2);
    assert_eq!(title.total, 0, "count withheld while blinded");
    assert_eq!(title.decided, 0, "count withheld while blinded");
    assert_eq!(title.pending, 0, "count withheld while blinded");
    let full = &projection.stages[1];
    assert_eq!(full.stage, "full_text");
    assert_eq!(full.reviewers_required, 2);
    assert_eq!(full.total, 0, "count withheld while blinded");
    assert_eq!(full.decided, 0, "count withheld while blinded");
    assert_eq!(full.pending, 0, "count withheld while blinded");

    let missing = screen_stages_tx(&mut tx, tenant, Uuid::now_v7()).await;
    assert!(matches!(
        missing,
        Err(ResearchCompatStoreError::NotFound(_))
    ));
    let _ = tx.rollback().await;
}

/// R12.3 — an evidence snapshot pins the accepted observation, claim and evidence spine by
/// content hash, reads back through get/list, is append-only and is tenant-isolated.
#[tokio::test]
async fn an_evidence_snapshot_pins_the_accepted_spine_and_is_append_only_and_tenant_isolated() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-compat-snapshot").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let version_id =
        seed_protocol_version(&db, seeded.tenant, seeded.project, user, "compat-snapshot").await;
    let source_id = seed_source(&db, seeded.tenant, "Trial record").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let evidence = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: Some(source_id),
            document_id: None,
            source_id: None,
            passage_id: None,
            locator: "p. 12".to_owned(),
            selector: json!({"page": 12}),
            quote: "The intervention reduced systolic blood pressure.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await
    .expect("capture the evidence");

    let observation = observation_propose_tx(
        &mut tx,
        tenant,
        &NewResearchObservation {
            protocol_version_id: Some(version_id),
            evidence_id: evidence.id,
            subject: "intervention:telemonitoring".to_owned(),
            field: "mean_sbp_change_mmhg".to_owned(),
            value: json!(-5.2),
            supersedes_id: None,
            meta: json!({}),
            proposed_by: Some(user),
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose the observation");
    let observation_approval =
        seed_pending_approval(&db, seeded.tenant, "research.observation.accept").await;
    record_decision_tx(
        &mut tx,
        tenant,
        observation_approval,
        &Decision::approve(user),
        false,
    )
    .await
    .expect("approve the observation");
    let observation = apply_observation_accept_tx(
        &mut tx,
        tenant,
        observation.id,
        observation_approval,
        Some(user),
    )
    .await
    .expect("accept the observation");
    assert_eq!(observation.state, "accepted");

    let claim = claim_propose_tx(
        &mut tx,
        tenant,
        &NewResearchClaim {
            protocol_version_id: Some(version_id),
            kind: "finding".to_owned(),
            statement: "Telemonitoring lowers systolic blood pressure.".to_owned(),
            assertion_basis: "evidence".to_owned(),
            basis_text: String::new(),
            interpretation_state: None,
            supersedes_id: None,
            meta: json!({}),
            proposed_by: Some(user),
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose the claim");
    claim_link_evidence_tx(
        &mut tx,
        tenant,
        &NewClaimEvidenceLink {
            claim_id: claim.id,
            evidence_id: evidence.id,
            relation: "supports".to_owned(),
            note: "primary outcome".to_owned(),
            created_by: Some(user),
        },
    )
    .await
    .expect("link the evidence");
    let claim_approval = seed_pending_approval(&db, seeded.tenant, "research.claim.accept").await;
    record_decision_tx(
        &mut tx,
        tenant,
        claim_approval,
        &Decision::approve(user),
        false,
    )
    .await
    .expect("approve the claim");
    let claim = apply_claim_accept_tx(&mut tx, tenant, claim.id, claim_approval, Some(user))
        .await
        .expect("accept the claim");
    assert_eq!(claim.state, "accepted");

    // A proposed (not accepted) observation of the same protocol version is NOT part of the
    // pinned accepted spine: the manifest and member count below stay at the three accepted rows.
    let _proposed = observation_propose_tx(
        &mut tx,
        tenant,
        &NewResearchObservation {
            protocol_version_id: Some(version_id),
            evidence_id: evidence.id,
            subject: "intervention:telemonitoring".to_owned(),
            field: "mean_dbp_change_mmhg".to_owned(),
            value: json!(-2.1),
            supersedes_id: None,
            meta: json!({}),
            proposed_by: Some(user),
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose a second observation that is never accepted");

    let (manifest, member_count) =
        evidence_snapshot_manifest_tx(&mut tx, tenant, version_id, Some("submission"))
            .await
            .expect("manifest");
    assert_eq!(
        member_count, 3,
        "one accepted observation, one accepted claim, one evidence row (the proposed row is excluded)"
    );
    assert_eq!(manifest["schema"], json!(EVIDENCE_SNAPSHOT_SCHEMA));
    assert_eq!(manifest["protocol_version_id"], json!(version_id));
    assert_eq!(manifest["intended_use"], "submission");
    // R20.6: the snapshot records the gates it evaluated and the protocol pin; the screening is
    // not complete in this fixture, so the snapshot is not fully gated.
    assert_eq!(
        manifest["gates_evaluated"],
        json!(["screening_complete", "protocol_pinned", "evidence_present"])
    );
    assert_eq!(manifest["gates"]["screening_complete"], json!(false));
    assert_eq!(manifest["gates"]["protocol_pinned"], json!(true));
    assert_eq!(manifest["gates"]["evidence_present"], json!(true));
    assert_eq!(manifest["fully_gated"], json!(false));
    assert_eq!(manifest["protocol"]["version_id"], json!(version_id));
    assert!(
        manifest["protocol"]["content_hash"]
            .as_str()
            .is_some_and(|hash| hash.len() == 64)
    );
    let observations = manifest["observations"].as_array().expect("observations");
    assert_eq!(observations.len(), 1);
    assert_eq!(observations[0]["id"], json!(observation.id));
    assert_eq!(
        observations[0]["content_hash"],
        json!(observation.content_hash)
    );
    let claims = manifest["claims"].as_array().expect("claims");
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0]["id"], json!(claim.id));
    assert_eq!(claims[0]["content_hash"], json!(claim.content_hash));
    let evidence_rows = manifest["evidence"].as_array().expect("evidence");
    assert_eq!(evidence_rows.len(), 1);
    assert_eq!(evidence_rows[0]["id"], json!(evidence.id));
    assert_eq!(
        evidence_rows[0]["content_hash"],
        json!(evidence.content_hash)
    );

    let snapshot = evidence_snapshot_create_tx(
        &mut tx,
        tenant,
        version_id,
        Some("submission"),
        "user",
        Some(user),
    )
    .await
    .expect("create the snapshot");
    assert_eq!(snapshot.protocol_version_id, version_id);
    assert_eq!(snapshot.manifest, manifest);
    assert_eq!(snapshot.content_hash, content_hash(&snapshot.manifest));
    assert_eq!(snapshot.member_count, 3);
    assert_eq!(snapshot.created_by_kind, "user");
    assert_eq!(snapshot.created_by, Some(user));

    let read = evidence_snapshot_get_tx(&mut tx, tenant, snapshot.id)
        .await
        .expect("read the snapshot");
    assert_eq!(read.id, snapshot.id);
    assert_eq!(read.content_hash, snapshot.content_hash);
    assert_eq!(read.member_count, 3);
    let listed = evidence_snapshot_list_tx(&mut tx, tenant, version_id, 50)
        .await
        .expect("list snapshots");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, snapshot.id);
    assert_eq!(listed[0].content_hash, snapshot.content_hash);
    tx.commit().await.expect("commit");

    // Append-only: the runtime role cannot UPDATE or DELETE a snapshot. A refused statement
    // aborts its transaction, so each probe runs in its own transaction.
    let mut update_tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let update = sqlx::query(
        "UPDATE research_evidence_snapshot SET member_count = 0 WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(snapshot.id)
    .execute(&mut *update_tx)
    .await;
    assert!(
        update.is_err(),
        "an evidence snapshot is append-only: UPDATE refused"
    );
    drop(update_tx);
    let mut delete_tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let delete =
        sqlx::query("DELETE FROM research_evidence_snapshot WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant)
            .bind(snapshot.id)
            .execute(&mut *delete_tx)
            .await;
    assert!(
        delete.is_err(),
        "an evidence snapshot is append-only: DELETE refused"
    );
    drop(delete_tx);

    // RLS: another tenant cannot read the snapshot through get or list, and sees no rows.
    let other = support::seed_tenant(&db.super_pool, "research-compat-snapshot-other").await;
    let other_tenant = tenant_of(&other);
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("scope other");
    let hidden = evidence_snapshot_get_tx(&mut other_tx, other_tenant, snapshot.id).await;
    assert!(matches!(hidden, Err(ResearchCompatStoreError::NotFound(_))));
    let hidden_list = evidence_snapshot_list_tx(&mut other_tx, other_tenant, version_id, 50)
        .await
        .expect("list other tenant");
    assert!(hidden_list.is_empty(), "another tenant lists no snapshots");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM research_evidence_snapshot")
        .fetch_one(&mut *other_tx)
        .await
        .expect("count other tenant snapshots");
    assert_eq!(count, 0);
    let _ = other_tx.rollback().await;
}

/// R12.3 — a dedupe run validates its protocol version and object config, pins the config hash,
/// derives candidate/cluster counts from the protocol version and lists newest first.
#[tokio::test]
async fn dedupe_runs_validate_hash_count_and_list_newest_first() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-compat-dedupe").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let version_id =
        seed_protocol_version(&db, seeded.tenant, seeded.project, user, "compat-dedupe").await;
    let s1 = seed_source(&db, seeded.tenant, "Paper one").await;
    let s2 = seed_source(&db, seeded.tenant, "Paper one (preprint)").await;
    let s3 = seed_source(&db, seeded.tenant, "Paper three").await;
    let s4 = seed_source(&db, seeded.tenant, "Paper four").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let unknown_version = dedupe_run_create_tx(
        &mut tx,
        tenant,
        Uuid::now_v7(),
        &json!({"threshold": 0.9}),
        "user",
        Some(user),
    )
    .await;
    assert!(matches!(
        unknown_version,
        Err(ResearchCompatStoreError::NotFound(_))
    ));
    let non_object = dedupe_run_create_tx(
        &mut tx,
        tenant,
        version_id,
        &json!(["not", "an", "object"]),
        "user",
        Some(user),
    )
    .await;
    assert!(matches!(
        non_object,
        Err(ResearchCompatStoreError::Invalid(_))
    ));

    let clusters = cluster_propose_tx(
        &mut tx,
        tenant,
        &NewDedupeClusters {
            protocol_version_id: version_id,
            clusters: vec![
                NewDedupeCluster {
                    cluster_key: "doi-1".to_owned(),
                    members: vec![
                        NewDedupeMember {
                            source_id: s1,
                            score: Some(0.96),
                            matched_on: "doi".to_owned(),
                        },
                        NewDedupeMember {
                            source_id: s2,
                            score: Some(0.91),
                            matched_on: "title".to_owned(),
                        },
                    ],
                },
                NewDedupeCluster {
                    cluster_key: "doi-2".to_owned(),
                    members: vec![
                        NewDedupeMember {
                            source_id: s3,
                            score: None,
                            matched_on: String::new(),
                        },
                        NewDedupeMember {
                            source_id: s4,
                            score: None,
                            matched_on: String::new(),
                        },
                    ],
                },
            ],
            created_by: Some(user),
        },
    )
    .await
    .expect("propose the clusters");
    assert_eq!(clusters.len(), 2);

    let config = json!({"threshold": 0.9, "fields": ["title", "doi"]});
    let first_run = dedupe_run_create_tx(&mut tx, tenant, version_id, &config, "user", Some(user))
        .await
        .expect("create the first run");
    assert_eq!(first_run.config, config);
    assert_eq!(first_run.config_hash, content_hash(&config));
    assert_eq!(first_run.candidate_count, 4);
    assert_eq!(first_run.cluster_count, 2);
    assert_eq!(first_run.created_by_kind, "user");
    assert_eq!(first_run.created_by, Some(user));
    tx.commit().await.expect("commit the first run");

    // A later transaction gets a distinct `now()`, so the newest-first order is deterministic.
    sqlx::query("SELECT pg_sleep(0.005)")
        .execute(&db.super_pool)
        .await
        .expect("wait for the next transaction start");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let second_config = json!({"threshold": 0.8});
    let second_run = dedupe_run_create_tx(
        &mut tx,
        tenant,
        version_id,
        &second_config,
        "agent",
        Some(user),
    )
    .await
    .expect("create the second run");
    assert_eq!(second_run.config_hash, content_hash(&second_config));
    assert_eq!(second_run.created_by_kind, "agent");

    let runs = dedupe_run_list_tx(&mut tx, tenant, version_id, 50)
        .await
        .expect("list dedupe runs");
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].id, second_run.id, "newest run first");
    assert_eq!(runs[1].id, first_run.id);
    let _ = tx.commit().await;

    // Append-only: a dedupe run cannot be UPDATEd or DELETEd (each probe in its own transaction
    // because a refused statement aborts the transaction).
    let mut update_tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let update = sqlx::query(
        "UPDATE research_dedupe_run SET candidate_count = 0 WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(first_run.id)
    .execute(&mut *update_tx)
    .await;
    assert!(
        update.is_err(),
        "a dedupe run is append-only: UPDATE refused"
    );
    drop(update_tx);
    let mut delete_tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let delete = sqlx::query("DELETE FROM research_dedupe_run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(first_run.id)
        .execute(&mut *delete_tx)
        .await;
    assert!(
        delete.is_err(),
        "a dedupe run is append-only: DELETE refused"
    );
    drop(delete_tx);
}

/// R15.1 — an export bundle refuses an output whose referenced evidence rights snapshot denies
/// export (explicit `export: false`, `display: false` or the `restricted` display class) with a
/// typed error; an unrestricted snapshot exports. The rights predicates agree.
#[tokio::test]
async fn export_refuses_evidence_whose_rights_snapshot_denies_export() {
    use conveyor_store::research_rights::{display_allowed, export_allowed};

    assert!(export_allowed(&json!({})));
    assert!(export_allowed(
        &json!({"default_display": "internal", "export": true})
    ));
    assert!(!export_allowed(&json!({"export": false})));
    assert!(!export_allowed(&json!({"default_display": "restricted"})));
    assert!(!export_allowed(&json!({"display": false})));
    assert!(!display_allowed(&json!({"display": false})));
    assert!(
        display_allowed(&json!({"default_display": "restricted"})),
        "the restricted class stays readable on the gated read surface"
    );

    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-compat-export-rights").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let version_id = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        user,
        "compat-export-rights",
    )
    .await;

    async fn seed_published_with_claim(
        db: &support::TestDb,
        tenant: Uuid,
        project: Uuid,
        version_id: Uuid,
        user: Uuid,
        key: &str,
        rights: Value,
    ) -> Uuid {
        let evidence_doc: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, title, content_hash)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(tenant)
        .bind(format!("Evidence document {key}"))
        .bind(content_hash(&json!({"evidence_doc": key})))
        .fetch_one(&db.super_pool)
        .await
        .expect("seed evidence document");
        let evidence_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_evidence (tenant_id, document_id, locator, content_hash, rights)
             VALUES ($1, $2, 'p. 1', $3, $4)
             RETURNING id",
        )
        .bind(tenant)
        .bind(evidence_doc)
        .bind(content_hash(&json!({"evidence": key})))
        .bind(&rights)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed evidence");
        let claim_approval: Uuid = sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, gate, kind, status)
             VALUES ($1, 'research.claim.accept', 'gate', 'approved')
             RETURNING id",
        )
        .bind(tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed claim approval");
        let claim_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_claim
                 (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash,
                  state)
             VALUES ($1, $2, 'finding', $3, 'evidence', $4, 'proposed')
             RETURNING id",
        )
        .bind(tenant)
        .bind(version_id)
        .bind(format!("Claim {key}"))
        .bind(content_hash(&json!({"statement": key})))
        .fetch_one(&db.super_pool)
        .await
        .expect("seed claim");
        sqlx::query(
            "INSERT INTO research_claim_evidence (tenant_id, claim_id, evidence_id, relation)
             VALUES ($1, $2, $3, 'supports')",
        )
        .bind(tenant)
        .bind(claim_id)
        .bind(evidence_id)
        .execute(&db.super_pool)
        .await
        .expect("link evidence to the claim");
        sqlx::query(
            "UPDATE research_claim
                SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant)
        .bind(claim_id)
        .bind(user)
        .bind(claim_approval)
        .execute(&db.super_pool)
        .await
        .expect("accept claim");

        let document_id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, title, content_hash)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(tenant)
        .bind(format!("Output artifact {key}"))
        .bind(content_hash(&json!({"artifact": key})))
        .fetch_one(&db.super_pool)
        .await
        .expect("seed output document");
        let asset_id: Uuid = sqlx::query_scalar(
            "INSERT INTO governed_asset (tenant_id, kind, key, title)
             VALUES ($1, 'publication', $2, 'Published research output') RETURNING id",
        )
        .bind(tenant)
        .bind(key)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed governed asset");
        let publication_approval: Uuid = sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, gate, kind, status)
             VALUES ($1, 'research.output.publish', 'gate', 'approved') RETURNING id",
        )
        .bind(tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed publication approval");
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
        let manifest_hash = content_hash(&manifest);
        sqlx::query_scalar(
            "INSERT INTO research_output
                 (tenant_id, project_id, protocol_version_id, claim_ids, snapshot, snapshot_hash,
                  template_name, status, documents, artifact_hash, manifest, manifest_hash,
                  governed_asset_id, publication_approval_id, published_by, published_at,
                  created_by_kind)
             VALUES ($1, $2, $3, ARRAY[$4]::uuid[], $5, $6, 'default', 'published', $7, $8, $9,
                     $10, $11, $12, $13, now(), 'user')
             RETURNING id",
        )
        .bind(tenant)
        .bind(project)
        .bind(version_id)
        .bind(claim_id)
        .bind(&snapshot)
        .bind(&snapshot_hash)
        .bind(&documents)
        .bind(&artifact_hash)
        .bind(&manifest)
        .bind(&manifest_hash)
        .bind(asset_id)
        .bind(publication_approval)
        .bind(user)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed published output with the claim")
    }

    let restricted = seed_published_with_claim(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        user,
        "restricted",
        json!({"default_display": "restricted", "export": false}),
    )
    .await;
    let open = seed_published_with_claim(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        user,
        "open",
        json!({"default_display": "internal", "export": true}),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = export_create_tx(&mut tx, tenant, restricted, "user", Some(user)).await;
    assert!(
        matches!(
            refused,
            Err(ResearchCompatStoreError::RightsDenied(evidence_id))
                if evidence_id != Uuid::nil()
        ),
        "an evidence snapshot that refuses export refuses the bundle: {refused:?}"
    );
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM research_export WHERE tenant_id = $1 AND output_id = $2",
    )
    .bind(seeded.tenant)
    .bind(restricted)
    .fetch_one(&mut *tx)
    .await
    .expect("count exports");
    assert_eq!(count, 0, "no export row is written when the rights refuse");
    let allowed = export_create_tx(&mut tx, tenant, open, "user", Some(user))
        .await
        .expect("an unrestricted evidence snapshot exports");
    assert_eq!(allowed.output_id, open);
    tx.commit().await.expect("commit");
}
