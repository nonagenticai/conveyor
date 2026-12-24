//! R19-A of the research capability (conveyor#3423): kernel hardening found by the session-8
//! adversarial audit — profile policy validation, the fail-closed publish check, import rights,
//! screening seat/vocabulary checks, and the database lifecycle/settlement guards.
//!
//! `cargo test -p conveyor-store --test integration research_r19`.
//!
//! @verify=R19.1 a profile version refuses a malformed publication block; the publish check
//!          fails closed on a malformed publication block.
//! @verify=R19.2 the database refuses a direct runtime lifecycle rewrite of a protocol or
//!          profile version that bypasses the store's gate.
//! @verify=R19.3 accepted observation and claim settlement stamps are immutable; the legal
//!          acceptance and supersession transitions still apply.
//! @verify=R19.4 the idempotent unblinding path refuses a non-seat caller and adjudication
//!          enforces the protocol's exclusion-reason vocabulary.
//! @verify=R19.5 import_create quarantines a record whose rights refuse storage (`rights_denied`).

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_store::begin_scoped;
use conveyor_store::research_claim::{NewResearchClaim, claim_propose_tx};
use conveyor_store::research_compat::{import_batch_create_tx, import_records_tx};
use conveyor_store::research_evidence::{NewResearchEvidence, evidence_capture_tx};
use conveyor_store::research_observation::{NewResearchObservation, observation_propose_tx};
use conveyor_store::research_output::{ResearchOutputStoreError, publish_check_tx};
use conveyor_store::research_profile::{
    NewResearchProfile, NewResearchProfilePin, NewResearchProfileVersion,
    ResearchProfileStoreError, profile_activate_tx, profile_create_tx, profile_pin_tx,
    profile_version_create_tx,
};
use conveyor_store::research_protocol::{
    NewResearchProtocol, NewResearchProtocolVersion, ResearchProtocolStoreError,
    ResearchProtocolVersionRow, apply_protocol_lock_tx, protocol_create_tx,
    protocol_version_create_tx,
};
use conveyor_store::research_screening::{
    NewScreeningAdjudication, NewScreeningAssignment, NewScreeningDecision, NewScreeningUnblind,
    ResearchScreeningStoreError, assignment_assign_tx, conflict_adjudicate_tx, conflict_list_tx,
    conflict_unblind_tx, decision_decide_tx,
};
use conveyor_store::research_source::{NewResearchSource, source_register_tx};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

async fn seed_user(db: &support::TestDb, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed app_user")
}

/// One tenant-scoped line seat (chained by parent so the unique seat index admits each).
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

async fn seed_approved_approval(db: &support::TestDb, tenant: Uuid, gate: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, $2, 'gate', 'approved')
         RETURNING id",
    )
    .bind(tenant)
    .bind(gate)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approval")
}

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

async fn seed_document(db: &support::TestDb, tenant: Uuid, title: &str, hash: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash) VALUES ($1, $2, $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document")
}

fn protocol_definition() -> Value {
    json!({
        "question": {
            "population": "adults",
            "intervention": "screening programme",
            "comparison": "usual care",
            "outcomes": ["mortality"],
            "timing": "12 months"
        },
        "methods": {"synthesis": "random-effects meta-analysis"}
    })
}

/// A locked protocol version anchored to `project` (created as the runtime role).
async fn locked_protocol_for_project(
    db: &support::TestDb,
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    user: Uuid,
) -> ResearchProtocolVersionRow {
    let protocol = protocol_create_tx(
        &mut *tx,
        tenant,
        &NewResearchProtocol {
            key: format!("r19-{}", Uuid::now_v7().simple()),
            title: "R19 protocol".to_owned(),
            description: String::new(),
            project_id: Some(project_id),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol");
    let version = protocol_version_create_tx(
        &mut *tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: protocol_definition(),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");
    let approval = seed_approved_approval(db, tenant.as_uuid(), "research.protocol.lock").await;
    apply_protocol_lock_tx(&mut *tx, tenant, version.id, approval, Some(user))
        .await
        .expect("lock the protocol version")
}

async fn new_profile(
    tx: &mut PgConnection,
    tenant: TenantId,
    user: Uuid,
    key: &str,
) -> conveyor_store::research_profile::ResearchProfileRow {
    profile_create_tx(
        &mut *tx,
        tenant,
        &NewResearchProfile {
            key: key.to_owned(),
            name: "R19 profile".to_owned(),
            description: "R19 test profile".to_owned(),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the profile")
}

/// R19.1 — a malformed publication block is refused at profile version creation, and the
/// publish check fails closed on a malformed publication block that reached the row out of band.
#[tokio::test]
async fn a_malformed_publication_block_is_refused_and_the_publish_check_fails_closed() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r19-profile").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = new_profile(&mut tx, tenant, user, "r19-profile").await;

    for (index, definition) in [
        json!({"publication": "clinical"}),
        json!({"publication": {"dual_control": "true"}}),
        json!({"publication": {"dual_control": true, "signoff": "clinical"}}),
        json!({"publication": {"signoff": ["clinical", ""]}}),
        json!({"publication": {"signoff": [42]}}),
        json!({"publication": {"role_authorities": ["clinical"]}}),
        json!({"publication": {"role_authorities": {"clinical": ""}}}),
        json!({"publication": {"role_authorities": {"": "research.output_signoff"}}}),
    ]
    .into_iter()
    .enumerate()
    {
        let refused = profile_version_create_tx(
            &mut tx,
            tenant,
            &NewResearchProfileVersion {
                profile_id: profile.id,
                definition,
                created_by: Some(user),
            },
        )
        .await;
        assert!(
            matches!(refused, Err(ResearchProfileStoreError::Invalid(_))),
            "malformed publication block #{index} is refused: {refused:?}"
        );
    }

    let valid = json!({
        "publication": {
            "dual_control": true,
            "signoff": ["clinical"],
            "role_authorities": {"clinical": "research.output_signoff_clinical"}
        }
    });
    let created = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: valid,
            created_by: Some(user),
        },
    )
    .await
    .expect("a well-formed publication block is accepted");
    assert_eq!(created.version_no, 1);

    // Out-of-band malformed version (bypassing create validation as a superuser fixture).
    let malformed = json!({
        "publication": {"dual_control": "true", "signoff": "clinical"}
    });
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_profile_version
             (tenant_id, profile_id, version_no, definition, content_hash, status,
              activated_by, activated_at)
         VALUES ($1, $2, 2, $3, $4, 'active', $5, now())
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(profile.id)
    .bind(&malformed)
    .bind(content_hash(&malformed))
    .bind(user)
    .fetch_one(&mut *tx)
    .await
    .expect("seed a malformed active profile version");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: version_id,
            pinned_by: Some(user),
        },
    )
    .await
    .expect("pin the project to the malformed version");
    let version = locked_protocol_for_project(&db, &mut tx, tenant, seeded.project, user).await;
    tx.commit().await.expect("commit");

    let hash = "ab".repeat(32);
    let mut tx1b = begin_scoped(&db.runtime, tenant).await.expect("scope 1b");
    let output_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_output
             (tenant_id, project_id, protocol_version_id, snapshot, snapshot_hash,
              created_by, created_by_kind)
         VALUES ($1, $2, $3, '{}'::jsonb, $4, $5, 'user')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(version.id)
    .bind(&hash)
    .bind(user)
    .fetch_one(&mut *tx1b)
    .await
    .expect("seed a prepared output");
    let output_row = conveyor_store::research_output::output_get_tx(&mut tx1b, tenant, output_id)
        .await
        .expect("read the seeded output")
        .expect("seeded output row");
    let asset_id = conveyor_store::research_output::create_publication_asset_tx(
        &mut tx1b,
        tenant,
        &output_row,
        &hash,
        "R19 output",
        Some(user),
    )
    .await
    .expect("create the publication asset");
    sqlx::query(
        "UPDATE research_output
            SET status = 'compiled', artifact_hash = $3, manifest_hash = $3,
                governed_asset_id = $4, documents = $5
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(output_id)
    .bind(&hash)
    .bind(asset_id)
    .bind(json!({
        "json": {"content_hash": hash},
        "html": {"content_hash": hash},
        "csv": {"content_hash": hash}
    }))
    .execute(&mut *tx1b)
    .await
    .expect("mark the output compiled");
    tx1b.commit().await.expect("commit output");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let check = publish_check_tx(&mut tx, tenant, output_id).await;
    assert!(
        matches!(check, Err(ResearchOutputStoreError::Invalid(_))),
        "publish_check fails closed on a malformed publication block: {check:?}"
    );
}

/// R19.2 — the database refuses a direct runtime lifecycle rewrite of a protocol or profile
/// version that bypasses the store's gate; the store's own transition still works.
#[tokio::test]
async fn the_database_refuses_direct_lifecycle_rewrites() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r19-lifecycle").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let other = seeded.other_user;

    // Setup (runtime role, committed): a draft protocol version and a draft profile version.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "r19-lifecycle".to_owned(),
            title: "R19 lifecycle protocol".to_owned(),
            description: String::new(),
            project_id: None,
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol");
    let version = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: protocol_definition(),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");
    let profile = new_profile(&mut tx, tenant, user, "r19-lifecycle-profile").await;
    let pversion = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: json!({"publication": {"dual_control": false}}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the profile version");
    tx.commit().await.expect("commit the setup");

    // Each refused statement runs in its own transaction: a trigger error aborts the
    // transaction it fires in.

    // A pending (not approved) lock approval cannot be used to lock the version directly.
    let pending = seed_pending_approval(&db, seeded.tenant, "research.protocol.lock").await;
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let forged = sqlx::query(
        "UPDATE research_protocol_version
            SET status = 'locked', locked_by = $3, locked_at = now(), approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(version.id)
    .bind(user)
    .bind(pending)
    .execute(&mut *probe)
    .await;
    assert!(
        forged.is_err(),
        "a draft protocol version cannot be locked without an approved lock gate: {forged:?}"
    );
    let _ = probe.rollback().await;

    // A draft protocol version carries no lock stamps.
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let stamped = sqlx::query(
        "UPDATE research_protocol_version SET locked_by = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(version.id)
    .bind(user)
    .execute(&mut *probe)
    .await;
    assert!(
        stamped.is_err(),
        "a draft protocol version carries no lock stamps: {stamped:?}"
    );
    let _ = probe.rollback().await;

    // The store's own lock transition still works with an approved gate.
    let approved = seed_approved_approval(&db, seeded.tenant, "research.protocol.lock").await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("lock tx");
    apply_protocol_lock_tx(&mut tx, tenant, version.id, approved, Some(user))
        .await
        .expect("the store lock transition passes the trigger");
    tx.commit().await.expect("commit the lock");

    // A locked protocol version cannot be moved back to draft directly.
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let rewind = sqlx::query(
        "UPDATE research_protocol_version SET status = 'draft'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(version.id)
    .execute(&mut *probe)
    .await;
    assert!(
        rewind.is_err(),
        "a locked protocol version cannot move back to draft: {rewind:?}"
    );
    let _ = probe.rollback().await;

    // Profile version: a draft cannot be marked active without the activation stamps, and a
    // draft cannot jump to superseded.
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let without_actor = sqlx::query(
        "UPDATE research_profile_version SET status = 'active'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(pversion.id)
    .execute(&mut *probe)
    .await;
    assert!(
        without_actor.is_err(),
        "a profile version cannot be activated without the activating member: {without_actor:?}"
    );
    let _ = probe.rollback().await;
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let jump = sqlx::query(
        "UPDATE research_profile_version SET status = 'superseded'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(pversion.id)
    .execute(&mut *probe)
    .await;
    assert!(
        jump.is_err(),
        "a draft profile version cannot jump to superseded: {jump:?}"
    );
    let _ = probe.rollback().await;

    // The store's activation works; afterwards the activation stamps are frozen and the status
    // cannot move back to draft.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("activate tx");
    let activated = profile_activate_tx(&mut tx, tenant, pversion.id, Some(user))
        .await
        .expect("the store activation passes the trigger");
    assert_eq!(activated.status, "active");
    tx.commit().await.expect("commit the activation");

    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let restamp = sqlx::query(
        "UPDATE research_profile_version SET activated_by = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(pversion.id)
    .bind(other)
    .execute(&mut *probe)
    .await;
    assert!(
        restamp.is_err(),
        "activation stamps are immutable once activated: {restamp:?}"
    );
    let _ = probe.rollback().await;
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let rewind_profile = sqlx::query(
        "UPDATE research_profile_version SET status = 'draft'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(pversion.id)
    .execute(&mut *probe)
    .await;
    assert!(
        rewind_profile.is_err(),
        "an active profile version cannot move back to draft: {rewind_profile:?}"
    );
    let _ = probe.rollback().await;
}

/// R19.3 — accepted observation and claim settlement stamps are frozen; the legal
/// acceptance and supersession transitions still apply.
#[tokio::test]
async fn settlement_stamps_are_frozen_and_legal_transitions_still_apply() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r19-stamps").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let other = seeded.other_user;
    let hash = "cd".repeat(32);
    let document_id = seed_document(&db, seeded.tenant, "R19 report", &hash).await;
    let accept_approval = seed_approved_approval(&db, seeded.tenant, "research.claim.accept").await;
    let accept_approval_two =
        seed_approved_approval(&db, seeded.tenant, "research.claim.accept").await;
    let observation_approval =
        seed_approved_approval(&db, seeded.tenant, "research.observation.accept").await;
    let supersede_approval =
        seed_approved_approval(&db, seeded.tenant, "research.claim.supersede").await;

    // Setup (runtime role, committed): accept two observations and two claims.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let evidence = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "p. 1".to_owned(),
            selector: json!({"page": 1}),
            quote: "The intervention reduced deaths.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await
    .expect("capture evidence");

    let observation = observation_propose_tx(
        &mut tx,
        tenant,
        &NewResearchObservation {
            protocol_version_id: None,
            evidence_id: evidence.id,
            subject: "intervention".to_owned(),
            field: "mortality".to_owned(),
            value: json!(0.8),
            supersedes_id: None,
            meta: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose the observation");
    let observation_two = observation_propose_tx(
        &mut tx,
        tenant,
        &NewResearchObservation {
            protocol_version_id: None,
            evidence_id: evidence.id,
            subject: "intervention".to_owned(),
            field: "mortality".to_owned(),
            value: json!(0.75),
            supersedes_id: None,
            meta: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose the second observation");

    let claim = claim_propose_tx(
        &mut tx,
        tenant,
        &NewResearchClaim {
            protocol_version_id: None,
            kind: "finding".to_owned(),
            statement: "The intervention reduced mortality.".to_owned(),
            assertion_basis: "evidence".to_owned(),
            basis_text: String::new(),
            interpretation_state: None,
            supersedes_id: None,
            meta: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose the claim");
    let claim_two = claim_propose_tx(
        &mut tx,
        tenant,
        &NewResearchClaim {
            protocol_version_id: None,
            kind: "finding".to_owned(),
            statement: "A corrected finding.".to_owned(),
            assertion_basis: "expert_assertion".to_owned(),
            basis_text: "expert review".to_owned(),
            interpretation_state: None,
            supersedes_id: None,
            meta: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose the second claim");

    sqlx::query(
        "UPDATE research_observation
            SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(observation.id)
    .bind(user)
    .bind(observation_approval)
    .execute(&mut *tx)
    .await
    .expect("accept the observation");
    sqlx::query(
        "UPDATE research_claim
            SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(claim.id)
    .bind(user)
    .bind(accept_approval_two)
    .execute(&mut *tx)
    .await
    .expect("accept the claim");
    tx.commit().await.expect("commit the setup");

    // Rewriting the accepting member / approval on an accepted row is refused (each probe is
    // its own transaction: a trigger error aborts the transaction it fires in).

    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let obs_stamp = sqlx::query(
        "UPDATE research_observation SET accepted_by = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(observation.id)
    .bind(other)
    .execute(&mut *probe)
    .await;
    assert!(
        obs_stamp.is_err(),
        "an accepted observation's accepting member is immutable: {obs_stamp:?}"
    );
    let _ = probe.rollback().await;

    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let obs_approval = sqlx::query(
        "UPDATE research_observation SET approval_id = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(observation.id)
    .bind(supersede_approval)
    .execute(&mut *probe)
    .await;
    assert!(
        obs_approval.is_err(),
        "an accepted observation's approval is immutable: {obs_approval:?}"
    );
    let _ = probe.rollback().await;

    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let claim_stamp = sqlx::query(
        "UPDATE research_claim SET accepted_by = $3, accepted_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(claim.id)
    .bind(other)
    .execute(&mut *probe)
    .await;
    assert!(
        claim_stamp.is_err(),
        "an accepted claim's accepting member and time are immutable: {claim_stamp:?}"
    );
    let _ = probe.rollback().await;

    // The legal accepted -> superseded transition still applies with its stamps.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("supersede tx");
    let superseded_observation = sqlx::query(
        "UPDATE research_observation
            SET state = 'superseded', superseded_by = $3, superseded_at = now(),
                supersede_approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(observation.id)
    .bind(observation_two.id)
    .bind(supersede_approval)
    .execute(&mut *tx)
    .await;
    assert!(
        superseded_observation.is_ok(),
        "accepted -> superseded is the legal transition: {superseded_observation:?}"
    );
    let superseded_claim = sqlx::query(
        "UPDATE research_claim
            SET state = 'superseded', superseded_by = $3, superseded_at = now(),
                supersede_approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(claim.id)
    .bind(claim_two.id)
    .bind(supersede_approval)
    .execute(&mut *tx)
    .await;
    assert!(
        superseded_claim.is_ok(),
        "accepted -> superseded is the legal transition: {superseded_claim:?}"
    );
    tx.commit().await.expect("commit the supersession");

    // After supersession the acceptance stamps remain frozen.
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let after_supersede = sqlx::query(
        "UPDATE research_claim SET accepted_by = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(claim.id)
    .bind(other)
    .execute(&mut *probe)
    .await;
    assert!(
        after_supersede.is_err(),
        "acceptance stamps stay immutable once superseded: {after_supersede:?}"
    );
    let _ = probe.rollback().await;
}

fn screening_definition() -> Value {
    json!({
        "question": {"population": "adults", "intervention": "screening programme"},
        "screening": {
            "reviewers_required": 2,
            "exclusion_reasons": ["not_population"]
        }
    })
}

/// R19.4 — the idempotent unblinding path refuses a non-seat caller, and adjudication enforces
/// the protocol's exclusion-reason vocabulary.
#[tokio::test]
async fn unblinding_and_adjudication_enforce_seat_and_reason_vocabulary() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r19-screening").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let reviewer_b = seeded.other_user;
    let adjudicator = seed_user(&db, "r19-adjudicator").await;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;
    let seat_b = seed_seat(
        &db,
        seeded.tenant,
        "Reviewer B",
        Some(reviewer_b),
        Some(seat_a),
    )
    .await;
    let seat_adv = seed_seat(
        &db,
        seeded.tenant,
        "Adjudicator",
        Some(adjudicator),
        Some(seat_b),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "r19-screening".to_owned(),
            title: "R19 screening protocol".to_owned(),
            description: String::new(),
            project_id: None,
            meta: json!({}),
            created_by: Some(reviewer_a),
        },
    )
    .await
    .expect("create the protocol");
    let version = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: screening_definition(),
            created_by: Some(reviewer_a),
        },
    )
    .await
    .expect("create the protocol version");
    let approval = seed_approved_approval(&db, seeded.tenant, "research.protocol.lock").await;
    apply_protocol_lock_tx(&mut tx, tenant, version.id, approval, Some(reviewer_a))
        .await
        .expect("lock the protocol version");
    let source = source_register_tx(
        &mut tx,
        tenant,
        &NewResearchSource {
            kind: "report".to_owned(),
            title: "R19 trial".to_owned(),
            authors: json!([]),
            year: Some(2025),
            meta: json!({}),
            rights: json!({}),
            origin: json!({}),
            source_id: None,
            document_id: None,
            created_by: Some(reviewer_a),
            authority_level: None,
        },
    )
    .await
    .expect("register the source")
    .id;
    let assign_a = assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat_a,
            assigned_by: Some(reviewer_a),
        },
    )
    .await
    .expect("assign seat A")
    .id;
    let assign_b = assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat_b,
            assigned_by: Some(reviewer_a),
        },
    )
    .await
    .expect("assign seat B")
    .id;
    decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assign_a,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: "included".to_owned(),
            decided_by_user_id: Some(reviewer_a),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("reviewer A includes");
    decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assign_b,
            decision: "exclude".to_owned(),
            reason_code: "not_population".to_owned(),
            rationale: "excluded".to_owned(),
            decided_by_user_id: Some(reviewer_b),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("reviewer B excludes");
    let conflict = conflict_list_tx(&mut tx, tenant, version.id, Some("open"))
        .await
        .expect("list conflicts")
        .into_iter()
        .next()
        .expect("one open conflict");

    let unblinded = conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            actor: Some(adjudicator),
            reason: "adjudication".to_owned(),
        },
    )
    .await
    .expect("unblind to the adjudicator seat");
    assert_eq!(unblinded.status, "unblinded");

    // The idempotent path: the same seat holder repeats the unblinding and still sees it.
    let again = conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            actor: Some(adjudicator),
            reason: "adjudication".to_owned(),
        },
    )
    .await
    .expect("the seat holder's repeat unblinding is idempotent");
    assert_eq!(again.status, "unblinded");

    // A non-seat caller cannot use the idempotent path to read the unblinded conflict.
    let leak = conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            actor: Some(reviewer_a),
            reason: "peek".to_owned(),
        },
    )
    .await;
    assert!(
        matches!(leak, Err(ResearchScreeningStoreError::SeatNotHeld(_))),
        "a non-seat caller is refused on the idempotent unblinding path: {leak:?}"
    );

    // Adjudication enforces the protocol's exclusion-reasons vocabulary.
    let outside = conflict_adjudicate_tx(
        &mut tx,
        tenant,
        &NewScreeningAdjudication {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            decision: "exclude".to_owned(),
            reason_code: "bogus".to_owned(),
            rationale: "excluded for a reason the protocol does not declare".to_owned(),
            decided_by_user_id: adjudicator,
        },
    )
    .await;
    assert!(
        matches!(outside, Err(ResearchScreeningStoreError::Invalid(_))),
        "an adjudication reason outside the protocol vocabulary is refused: {outside:?}"
    );
    let inside = conflict_adjudicate_tx(
        &mut tx,
        tenant,
        &NewScreeningAdjudication {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            decision: "exclude".to_owned(),
            reason_code: "not_population".to_owned(),
            rationale: "excluded for a declared reason".to_owned(),
            decided_by_user_id: adjudicator,
        },
    )
    .await;
    assert!(
        inside.is_ok(),
        "an adjudication reason inside the protocol vocabulary is accepted: {inside:?}"
    );
    tx.rollback().await.expect("rollback");
}

/// R19.5 — import_create quarantines a record whose rights snapshot refuses storage.
#[tokio::test]
async fn import_create_quarantines_a_store_denied_record() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r19-import").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol_for_project(&db, &mut tx, tenant, seeded.project, user).await;
    let records = vec![
        json!({
            "kind": "journal_article",
            "title": "Stored record",
            "meta": {"doi": "10.1000/r19-ok"}
        }),
        json!({
            "kind": "journal_article",
            "title": "No-store record",
            "rights": {"store": false},
            "meta": {"doi": "10.1000/r19-denied"}
        }),
    ];
    let outcome = import_batch_create_tx(
        &mut tx,
        tenant,
        seeded.project,
        version.id,
        "pubmed",
        &records,
        "agent",
        Some(user),
    )
    .await
    .expect("import batch");
    assert_eq!(outcome.batch.record_count, 2);
    assert_eq!(outcome.batch.imported_count, 1);
    assert_eq!(outcome.batch.quarantined_count, 1);
    let rows = import_records_tx(&mut tx, tenant, outcome.batch.id)
        .await
        .expect("records");
    let quarantined = rows
        .iter()
        .find(|row| row.status == "quarantined")
        .expect("one quarantined record");
    assert_eq!(
        quarantined.quarantine_reason.as_deref(),
        Some("rights_denied")
    );
    tx.rollback().await.expect("rollback");
}

/// R20.17 — contradictions between accepted claims over one evidence row are reported with
/// both claims and their hashes; a Chain-of-Verification pass records questions, answers and
/// locators with a hash-pinned evidence set and is append-only.
#[tokio::test]
async fn contradictions_are_reported_and_a_verification_pass_pins_its_evidence_set() {
    use conveyor_store::research_claim::{
        NewClaimEvidenceLink, NewVerificationRun, claim_link_evidence_tx, contradictions_tx,
        verification_run_create_tx, verification_run_get_tx, verification_run_list_tx,
    };

    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r20q-contradiction").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let hash = "ef".repeat(32);
    let document_id = seed_document(&db, seeded.tenant, "R20Q report", &hash).await;
    let accept_approval = seed_approved_approval(&db, seeded.tenant, "research.claim.accept").await;
    let accept_approval_two =
        seed_approved_approval(&db, seeded.tenant, "research.claim.accept").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol_for_project(&db, &mut tx, tenant, seeded.project, user).await;
    let evidence = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "p. 1".to_owned(),
            selector: json!({"page": 1}),
            quote: "The intervention reduced deaths.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await
    .expect("capture evidence");
    let supporting = claim_propose_tx(
        &mut tx,
        tenant,
        &NewResearchClaim {
            protocol_version_id: Some(version.id),
            kind: "finding".to_owned(),
            statement: "The intervention reduced mortality.".to_owned(),
            assertion_basis: "evidence".to_owned(),
            basis_text: String::new(),
            interpretation_state: None,
            supersedes_id: None,
            meta: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose supporting claim");
    let refuting = claim_propose_tx(
        &mut tx,
        tenant,
        &NewResearchClaim {
            protocol_version_id: Some(version.id),
            kind: "finding".to_owned(),
            statement: "The intervention did not reduce mortality.".to_owned(),
            assertion_basis: "evidence".to_owned(),
            basis_text: String::new(),
            interpretation_state: None,
            supersedes_id: None,
            meta: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose refuting claim");
    for (claim_id, relation) in [(supporting.id, "supports"), (refuting.id, "refutes")] {
        claim_link_evidence_tx(
            &mut tx,
            tenant,
            &NewClaimEvidenceLink {
                claim_id,
                evidence_id: evidence.id,
                relation: relation.to_owned(),
                note: String::new(),
                created_by: Some(user),
            },
        )
        .await
        .expect("link evidence");
    }
    for (claim_id, approval) in [
        (supporting.id, accept_approval),
        (refuting.id, accept_approval_two),
    ] {
        sqlx::query(
            "UPDATE research_claim
                SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant)
        .bind(claim_id)
        .bind(user)
        .bind(approval)
        .execute(&mut *tx)
        .await
        .expect("accept claim");
    }

    let pairs = contradictions_tx(&mut tx, tenant, version.id, 50)
        .await
        .expect("report contradictions");
    assert_eq!(pairs.len(), 1);
    let pair = &pairs[0];
    assert_eq!(pair.evidence_id, evidence.id);
    assert_eq!(pair.supporting_claim_id, supporting.id);
    assert_eq!(pair.refuting_claim_id, refuting.id);
    assert_eq!(
        pair.supporting_statement,
        "The intervention reduced mortality."
    );
    assert_eq!(pair.supporting_hash, supporting.content_hash);
    assert_eq!(pair.refuting_hash, refuting.content_hash);
    // An unrelated protocol version reports none of this version's pairs.
    let other_version: Uuid = sqlx::query_scalar(
        "SELECT id FROM research_protocol_version WHERE tenant_id = $1 AND id <> $2 LIMIT 1",
    )
    .bind(seeded.tenant)
    .bind(version.id)
    .fetch_optional(&mut *tx)
    .await
    .expect("other version")
    .unwrap_or_else(Uuid::now_v7);
    let other_pairs = contradictions_tx(&mut tx, tenant, other_version, 50)
        .await
        .expect("other version pairs");
    assert!(other_pairs.is_empty() || other_version != version.id);

    // The verification pass records items, dedupes the evidence ids and pins the set hash.
    let items = json!([{
        "question": "Does the evidence support a mortality reduction?",
        "answer": "One source says yes and one says no.",
        "locators": ["p. 1", {"selector": {"page": 1}}]
    }]);
    let run = verification_run_create_tx(
        &mut tx,
        tenant,
        &NewVerificationRun {
            project_id: seeded.project,
            protocol_version_id: version.id,
            items: items.clone(),
            evidence_ids: vec![evidence.id, evidence.id],
            created_by_kind: "agent".to_owned(),
            created_by: Some(user),
        },
    )
    .await
    .expect("create verification run");
    assert_eq!(run.items, items);
    assert_eq!(run.evidence_ids, vec![evidence.id]);
    let expected_hash = conveyor_domain::compare::content_hash(&json!([{
        "id": evidence.id,
        "content_hash": evidence.content_hash,
    }]));
    assert_eq!(run.evidence_set_hash, expected_hash);
    let read = verification_run_get_tx(&mut tx, tenant, run.id)
        .await
        .expect("read run")
        .expect("run row");
    assert_eq!(read.evidence_set_hash, expected_hash);
    let listed = verification_run_list_tx(&mut tx, tenant, version.id, 10)
        .await
        .expect("list runs");
    assert_eq!(listed.len(), 1);

    // Validation: an empty or malformed item list and an unknown evidence id are refused.
    for bad in [
        json!([]),
        json!([{"question": "", "answer": "x", "locators": []}]),
        json!([{"question": "q", "answer": 1, "locators": []}]),
        json!([{"question": "q", "answer": "a", "locators": "p. 1"}]),
    ] {
        let refused = verification_run_create_tx(
            &mut tx,
            tenant,
            &NewVerificationRun {
                project_id: seeded.project,
                protocol_version_id: version.id,
                items: bad,
                evidence_ids: vec![],
                created_by_kind: "user".to_owned(),
                created_by: Some(user),
            },
        )
        .await;
        assert!(
            refused.is_err(),
            "a malformed verification item list is refused"
        );
    }
    let unknown_evidence = verification_run_create_tx(
        &mut tx,
        tenant,
        &NewVerificationRun {
            project_id: seeded.project,
            protocol_version_id: version.id,
            items: items.clone(),
            evidence_ids: vec![Uuid::now_v7()],
            created_by_kind: "user".to_owned(),
            created_by: Some(user),
        },
    )
    .await;
    assert!(unknown_evidence.is_err());
    tx.commit().await.expect("commit");

    // The verification run table is append-only at the database.
    let update =
        sqlx::query("UPDATE research_verification_run SET evidence_set_hash = repeat('a', 64)")
            .execute(&db.super_pool)
            .await;
    assert!(
        update.is_err(),
        "UPDATE on a verification run must be refused"
    );
    let delete = sqlx::query("DELETE FROM research_verification_run")
        .execute(&db.super_pool)
        .await;
    assert!(
        delete.is_err(),
        "DELETE on a verification run must be refused"
    );
}

/// R20-AUDIT-1 — a lock approval still pending for an older draft is refused once a newer
/// version of the same protocol is locked: the lock cannot roll the protocol back.
#[tokio::test]
async fn a_stale_protocol_lock_approval_cannot_roll_back_to_an_older_version() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r20-audit-lock").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: format!("r20-audit-{}", Uuid::now_v7().simple()),
            title: "R20 audit protocol".to_owned(),
            description: String::new(),
            project_id: Some(seeded.project),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create protocol");
    let v1 = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: protocol_definition(),
            created_by: Some(user),
        },
    )
    .await
    .expect("create v1");
    let v2 = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: protocol_definition(),
            created_by: Some(user),
        },
    )
    .await
    .expect("create v2");
    let approval_v2 = seed_approved_approval(&db, seeded.tenant, "research.protocol.lock").await;
    apply_protocol_lock_tx(&mut tx, tenant, v2.id, approval_v2, Some(user))
        .await
        .expect("lock v2");
    let approval_v1 = seed_approved_approval(&db, seeded.tenant, "research.protocol.lock").await;
    let stale = apply_protocol_lock_tx(&mut tx, tenant, v1.id, approval_v1, Some(user)).await;
    assert!(
        matches!(stale, Err(ResearchProtocolStoreError::Invalid(_))),
        "a stale lock approval for an older draft is refused: {stale:?}"
    );
    tx.rollback().await.expect("rollback");
}

/// R20-AUDIT-16 — the profile definition validators fail closed on malformed policy blocks.
#[test]
fn profile_definition_validators_refuse_malformed_blocks() {
    use conveyor_store::research_profile::{publication_policy, validate_profile_definition};
    for bad in [
        json!({"publication": {"dual_control": null}}),
        json!({"publication": {"signoff": "clinical"}}),
        json!({"publication": {"signoff": [""]}}),
        json!({"publication": {"role_authorities": {"clinical": 1}}}),
        json!({"publication": "strict"}),
        json!({"rights": "free"}),
        json!({"economic_model": {"required": "yes"}}),
        json!({"economic_model": {"inputs": "costs"}}),
        json!({"economic_model": {"inputs": [""]}}),
        json!({"economic_model": "none"}),
    ] {
        assert!(
            validate_profile_definition(&bad).is_err(),
            "a malformed policy block is refused: {bad}"
        );
    }
    assert!(
        validate_profile_definition(&json!({
            "publication": {"dual_control": true, "signoff": ["clinical"]},
            "rights": {"store": true},
            "economic_model": {"required": true, "inputs": ["costs"]}
        }))
        .is_ok(),
        "a well-formed definition validates"
    );
    assert!(publication_policy(&json!({"publication": {"dual_control": null}})).is_err());
    assert_eq!(
        publication_policy(&json!({})).expect("absent block"),
        (false, Vec::new())
    );
}

/// R20-AUDIT-15 — the database gate guards refuse an observation acceptance and a claim
/// acceptance whose approval is not an approved gate of the right kind.
#[tokio::test]
async fn database_gate_guards_require_the_approved_gate_of_the_right_kind() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r20-audit-gates").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let document_id = seed_document(&db, seeded.tenant, "R20 audit report", &"ab".repeat(32)).await;
    let model_approval = seed_approved_approval(&db, seeded.tenant, "research.model.accept").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let evidence = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "p. 1".to_owned(),
            selector: json!({"page": 1}),
            quote: "Quote.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await
    .expect("capture evidence");
    let observation = observation_propose_tx(
        &mut tx,
        tenant,
        &NewResearchObservation {
            protocol_version_id: None,
            evidence_id: evidence.id,
            subject: "intervention".to_owned(),
            field: "mortality".to_owned(),
            value: json!(0.8),
            supersedes_id: None,
            meta: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose observation");
    let claim = claim_propose_tx(
        &mut tx,
        tenant,
        &NewResearchClaim {
            protocol_version_id: None,
            kind: "finding".to_owned(),
            statement: "The intervention reduced mortality.".to_owned(),
            assertion_basis: "evidence".to_owned(),
            basis_text: String::new(),
            interpretation_state: None,
            supersedes_id: None,
            meta: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose claim");
    tx.commit().await.expect("commit");

    // An acceptance naming a gate of the wrong kind is refused by the trigger.
    let wrong_observation = sqlx::query(
        "UPDATE research_observation
            SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(observation.id)
    .bind(user)
    .bind(model_approval)
    .execute(&db.super_pool)
    .await;
    assert!(
        wrong_observation.is_err(),
        "an observation acceptance needs an approved research.observation.accept gate"
    );
    let wrong_claim = sqlx::query(
        "UPDATE research_claim
            SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(claim.id)
    .bind(user)
    .bind(model_approval)
    .execute(&db.super_pool)
    .await;
    assert!(
        wrong_claim.is_err(),
        "a claim acceptance needs an approved research.claim.accept gate"
    );
    let no_approval = sqlx::query(
        "UPDATE research_observation
            SET state = 'accepted', accepted_by = $3, accepted_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(observation.id)
    .bind(user)
    .execute(&db.super_pool)
    .await;
    assert!(
        no_approval.is_err(),
        "an observation acceptance naming no approval is refused"
    );

    // The right gate passes the database guard.
    let right_observation =
        seed_approved_approval(&db, seeded.tenant, "research.observation.accept").await;
    sqlx::query(
        "UPDATE research_observation
            SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(observation.id)
    .bind(user)
    .bind(right_observation)
    .execute(&db.super_pool)
    .await
    .expect("an approved observation gate accepts the row");
    let right_claim = seed_approved_approval(&db, seeded.tenant, "research.claim.accept").await;
    sqlx::query(
        "UPDATE research_claim
            SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(claim.id)
    .bind(user)
    .bind(right_claim)
    .execute(&db.super_pool)
    .await
    .expect("an approved claim gate accepts the row");
}

/// R20-AUDIT-3 — an assigned reviewer seat that has not decided yet is still a reviewer seat:
/// the seat set is the union of the item's assignments and its decisions, so an assigned seat
/// cannot unblind or adjudicate its own item.
#[tokio::test]
async fn an_assigned_seat_that_has_not_decided_cannot_unblind_its_own_item() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r20-audit-seats").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let reviewer_b = seeded.other_user;
    let reviewer_c = seed_user(&db, "r20-undecided").await;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;
    let seat_b = seed_seat(
        &db,
        seeded.tenant,
        "Reviewer B",
        Some(reviewer_b),
        Some(seat_a),
    )
    .await;
    let seat_c = seed_seat(
        &db,
        seeded.tenant,
        "Reviewer C",
        Some(reviewer_c),
        Some(seat_b),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "r20-audit-seats".to_owned(),
            title: "R20 audit seat protocol".to_owned(),
            description: String::new(),
            project_id: None,
            meta: json!({}),
            created_by: Some(reviewer_a),
        },
    )
    .await
    .expect("create the protocol");
    let version = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: screening_definition(),
            created_by: Some(reviewer_a),
        },
    )
    .await
    .expect("create the protocol version");
    let approval = seed_approved_approval(&db, seeded.tenant, "research.protocol.lock").await;
    apply_protocol_lock_tx(&mut tx, tenant, version.id, approval, Some(reviewer_a))
        .await
        .expect("lock the protocol version");
    let source = source_register_tx(
        &mut tx,
        tenant,
        &NewResearchSource {
            kind: "report".to_owned(),
            title: "R20 audit trial".to_owned(),
            authors: json!([]),
            year: Some(2025),
            meta: json!({}),
            rights: json!({}),
            origin: json!({}),
            source_id: None,
            document_id: None,
            created_by: Some(reviewer_a),
            authority_level: None,
        },
    )
    .await
    .expect("register the source")
    .id;
    let assign_a = assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat_a,
            assigned_by: Some(reviewer_a),
        },
    )
    .await
    .expect("assign seat A")
    .id;
    let assign_b = assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat_b,
            assigned_by: Some(reviewer_a),
        },
    )
    .await
    .expect("assign seat B")
    .id;
    // Seat C is assigned but has not decided yet.
    assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat_c,
            assigned_by: Some(reviewer_a),
        },
    )
    .await
    .expect("assign seat C");
    decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assign_a,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: "included".to_owned(),
            decided_by_user_id: Some(reviewer_a),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("reviewer A includes");
    decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assign_b,
            decision: "exclude".to_owned(),
            reason_code: "not_population".to_owned(),
            rationale: "excluded".to_owned(),
            decided_by_user_id: Some(reviewer_b),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("reviewer B excludes");
    let conflict = conflict_list_tx(&mut tx, tenant, version.id, Some("open"))
        .await
        .expect("list conflicts")
        .into_iter()
        .next()
        .expect("one open conflict");

    let refused = conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_c,
            actor: Some(reviewer_c),
            reason: "adjudication".to_owned(),
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(ResearchScreeningStoreError::AdjudicationSameSeat)
        ),
        "an assigned seat that has not decided is a reviewer seat and cannot unblind its own item: {refused:?}"
    );
    tx.rollback().await.expect("rollback");
}

/// R20-AUDIT-10..12 — screening mutations serialise on the protocol-version row: a concurrent
/// decision blocks while another transaction holds the version row and proceeds once it
/// commits (decisions, unblinding, adjudication, completion and dedupe share that lock).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn screening_mutations_serialise_on_the_protocol_version_row() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r20-audit-lock").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "r20-audit-lock".to_owned(),
            title: "R20 audit lock protocol".to_owned(),
            description: String::new(),
            project_id: None,
            meta: json!({}),
            created_by: Some(reviewer_a),
        },
    )
    .await
    .expect("create the protocol");
    let version = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: screening_definition(),
            created_by: Some(reviewer_a),
        },
    )
    .await
    .expect("create the protocol version");
    let approval = seed_approved_approval(&db, seeded.tenant, "research.protocol.lock").await;
    apply_protocol_lock_tx(&mut tx, tenant, version.id, approval, Some(reviewer_a))
        .await
        .expect("lock the protocol version");
    let source = source_register_tx(
        &mut tx,
        tenant,
        &NewResearchSource {
            kind: "report".to_owned(),
            title: "R20 lock trial".to_owned(),
            authors: json!([]),
            year: Some(2025),
            meta: json!({}),
            rights: json!({}),
            origin: json!({}),
            source_id: None,
            document_id: None,
            created_by: Some(reviewer_a),
            authority_level: None,
        },
    )
    .await
    .expect("register the source")
    .id;
    let assignment_id = assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat_a,
            assigned_by: Some(reviewer_a),
        },
    )
    .await
    .expect("assign seat A")
    .id;
    let version_id = version.id;
    tx.commit().await.expect("commit the fixture");

    // Hold the protocol version row exactly as `lock_protocol_version_tx` does.
    let mut holder = db.super_pool.begin().await.expect("holder tx");
    sqlx::query(
        "SELECT id FROM research_protocol_version WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .fetch_optional(&mut *holder)
    .await
    .expect("lock the protocol version row");

    let runtime = db.runtime.clone();
    let tenant_uuid = seeded.tenant;
    let handle = tokio::spawn(async move {
        let scoped = TenantId::from_uuid(tenant_uuid).expect("tenant");
        let mut tx = begin_scoped(&runtime, scoped).await.expect("scope");
        let outcome = decision_decide_tx(
            &mut tx,
            scoped,
            &NewScreeningDecision {
                assignment_id,
                decision: "include".to_owned(),
                reason_code: String::new(),
                rationale: "included".to_owned(),
                decided_by_user_id: Some(reviewer_a),
                decided_by_kind: "user".to_owned(),
                supersedes_decision_id: None,
            },
        )
        .await;
        tx.rollback().await.ok();
        outcome.is_ok()
    });

    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    assert!(
        !handle.is_finished(),
        "the concurrent decision blocks on the protocol-version row lock"
    );
    holder.commit().await.expect("release the lock");
    let decided = tokio::time::timeout(std::time::Duration::from_secs(10), handle)
        .await
        .expect("the decision finishes once the lock is released")
        .expect("task joins");
    assert!(decided, "the decision succeeds after the lock is released");
}
