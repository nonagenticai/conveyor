//! R3 of the research capability (conveyor#3423): the evidence spine — the hash-pinned
//! evidence location, the typed observation, the typed claim, its evidence links and the
//! interpretation ceiling.
//!
//! `cargo test -p conveyor-store --test integration research_evidence`.
//!
//! The vantage points are the store's: fixtures and the approved-gate rows run as the superuser
//! (the positive control), and every behaviour under test — RLS visibility, the acceptance
//! effects, the interpretation ceiling, the immutability grants and triggers — runs as
//! `conveyor_runtime` in a tenant-scoped transaction.
//!
//! @verify=R3.1 a claim with a locator resolves to the exact document hash; a claim without one
//! is refused unless it is an expert assertion.
//! @verify=R3.2 a machine-proposed observation is not accepted without an approval decision;
//! the decision row names the decider and decided_by_kind.
//! @verify=R3.3 a legal interpretation above machine_proposed is refused while the seat is
//! vacant, and accepted once a seated holder with the authority decides.
//! @verify=R3.4 accepted rows cannot be edited; a correction creates a superseding version.

use crate::support;

use conveyor_domain::compare::content_hash;
use conveyor_domain::{DeciderKind, Decision, TenantId};
use conveyor_store::approval::{ApprovalStoreError, record_decision_tx};
use conveyor_store::begin_scoped;
use conveyor_store::research_claim::{
    NewClaimEvidenceLink, NewResearchClaim, ResearchClaimStoreError, apply_claim_accept_tx,
    apply_claim_supersede_tx, approver_holds_interpretation_authority_tx, claim_accept_check_tx,
    claim_get_tx, claim_link_evidence_tx, claim_links_list_tx, claim_list_as_of_tx,
    claim_propose_tx, claim_supersede_check_tx, interpretation_authority_tx,
};
use conveyor_store::research_evidence::{
    NewFieldProvenance, NewResearchEvidence, ResearchEvidenceStoreError, evidence_capture_tx,
    evidence_get_tx, evidence_locator_resolve_tx, evidence_resolution_tx, field_provenance_get_tx,
    field_provenance_list_tx, field_provenance_set_tx, quoted_text_digest, validate_selector,
};
use conveyor_store::research_observation::{
    NewResearchObservation, ResearchObservationStoreError, apply_observation_accept_tx,
    apply_observation_supersede_tx, observation_accept_check_tx, observation_list_as_of_tx,
    observation_propose_tx, observation_reject_tx,
};
use conveyor_store::research_profile::{
    NewResearchProfile, NewResearchProfilePin, NewResearchProfileVersion, profile_activate_tx,
    profile_create_tx, profile_pin_tx, profile_version_create_tx,
};
use conveyor_store::research_protocol::{
    NewResearchProtocol, NewResearchProtocolVersion, protocol_create_tx, protocol_version_create_tx,
};
use conveyor_store::seed_organisation::seed_research_organisation;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// One active membership for the seeded user — the actor a seeded authority row records.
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

/// A document with a fixed content hash, seeded as the superuser.
async fn seed_document(
    db: &support::TestDb,
    tenant: Uuid,
    title: &str,
    hash: Option<&str>,
) -> Uuid {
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

/// Capture one document evidence location with a page locator.
async fn capture_document_evidence(
    tx: &mut PgConnection,
    tenant: TenantId,
    document_id: Uuid,
    actor: Uuid,
) -> conveyor_store::research_evidence::ResearchEvidenceRow {
    evidence_capture_tx(
        tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "p. 12".to_owned(),
            selector: json!({"page": 12, "char_start": 400, "char_end": 520}),
            quote: "The intervention reduced systolic blood pressure.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(actor),
        },
    )
    .await
    .expect("capture the document evidence")
}

/// One evidence-basis claim with no evidence yet.
fn new_claim(kind: &str, statement: &str) -> NewResearchClaim {
    NewResearchClaim {
        protocol_version_id: None,
        kind: kind.to_owned(),
        statement: statement.to_owned(),
        assertion_basis: "evidence".to_owned(),
        basis_text: String::new(),
        interpretation_state: None,
        supersedes_id: None,
        meta: json!({}),
        proposed_by: None,
        proposed_by_kind: "agent".to_owned(),
        bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
    }
}

/// One observation on one evidence row.
fn new_observation(evidence_id: Uuid, field: &str, value: Value) -> NewResearchObservation {
    NewResearchObservation {
        protocol_version_id: None,
        evidence_id,
        subject: "intervention:telemonitoring".to_owned(),
        field: field.to_owned(),
        value,
        supersedes_id: None,
        meta: json!({}),
        proposed_by: None,
        proposed_by_kind: "agent".to_owned(),
        bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
    }
}

/// R3.1 — a claim with a locator resolves to the exact document hash; a claim without one is
/// refused unless it is an expert assertion.
#[tokio::test]
async fn evidence_resolves_to_the_exact_document_hash_and_a_claim_without_one_is_refused() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-evidence").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let doc_hash = "cd".repeat(32);
    let document_id = seed_document(&db, seeded.tenant, "Trial report", Some(&doc_hash)).await;
    let unhashed = seed_document(&db, seeded.tenant, "Pending upload", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    // Evidence needs a target and a locator; a document with no content hash cannot be pinned.
    let no_locator = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "   ".to_owned(),
            selector: json!({}),
            quote: String::new(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(no_locator, Err(ResearchEvidenceStoreError::Invalid(_))),
        "evidence without a locator is refused: {no_locator:?}"
    );
    let no_target = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: None,
            source_id: None,
            passage_id: None,
            locator: "p. 1".to_owned(),
            selector: json!({}),
            quote: String::new(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(no_target, Err(ResearchEvidenceStoreError::Invalid(_))),
        "evidence without a target is refused: {no_target:?}"
    );
    let unhashed_capture = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(unhashed),
            source_id: None,
            passage_id: None,
            locator: "p. 1".to_owned(),
            selector: json!({}),
            quote: String::new(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(
            unhashed_capture,
            Err(ResearchEvidenceStoreError::DocumentWithoutHash)
        ),
        "a document with no content hash cannot be pinned: {unhashed_capture:?}"
    );

    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;
    assert_eq!(
        evidence.content_hash, doc_hash,
        "the evidence pins the exact document hash"
    );
    assert_eq!(evidence.locator, "p. 12");
    assert_eq!(evidence.document_id, Some(document_id));

    // The resolution walks evidence -> document -> hash and still matches.
    let resolution = evidence_resolution_tx(&mut tx, tenant, &evidence)
        .await
        .expect("resolve the evidence");
    assert!(
        resolution.resolves,
        "the evidence resolves to the pinned hash"
    );
    assert_eq!(
        resolution.document_hash.as_deref(),
        Some(doc_hash.as_str()),
        "the resolution names the document hash"
    );
    assert_eq!(resolution.resolved_hash.as_deref(), Some(doc_hash.as_str()));

    // A claim with the locator-bearing evidence is acceptable.
    let claim = claim_propose_tx(
        &mut tx,
        tenant,
        &new_claim("finding", "Telemonitoring lowers systolic blood pressure."),
    )
    .await
    .expect("propose the claim");
    assert_eq!(claim.state, "proposed");
    assert_eq!(claim.proposed_by_kind, "agent");
    let link = claim_link_evidence_tx(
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
    assert_eq!(link.evidence_id, evidence.id);
    let links = claim_links_list_tx(&mut tx, tenant, claim.id)
        .await
        .expect("list the links");
    assert_eq!(links.len(), 1);
    let check = claim_accept_check_tx(&mut tx, tenant, claim.id)
        .await
        .expect("a claim with evidence is acceptable");
    assert_eq!(check.claim.id, claim.id);
    assert_eq!(check.authority.effective_ceiling, "machine_proposed");

    // A claim with no evidence is refused — unless it is an expert assertion.
    let bare = claim_propose_tx(
        &mut tx,
        tenant,
        &new_claim("finding", "An unsupported assertion."),
    )
    .await
    .expect("propose the bare claim");
    let refused = claim_accept_check_tx(&mut tx, tenant, bare.id).await;
    assert!(
        matches!(refused, Err(ResearchClaimStoreError::WithoutEvidence)),
        "a claim with no locator is refused: {refused:?}"
    );

    let mut expert_input = new_claim("recommendation", "Panel recommendation.");
    expert_input.assertion_basis = "expert_assertion".to_owned();
    expert_input.basis_text = "Panel consensus, 2026-12".to_owned();
    let expert = claim_propose_tx(&mut tx, tenant, &expert_input)
        .await
        .expect("propose the expert assertion");
    let expert_check = claim_accept_check_tx(&mut tx, tenant, expert.id)
        .await
        .expect("an expert assertion needs no evidence");
    assert_eq!(expert_check.claim.assertion_basis, "expert_assertion");
    assert!(expert_check.claim.basis_text.contains("Panel consensus"));

    let mut basisless = new_claim("recommendation", "Basisless expert claim.");
    basisless.assertion_basis = "expert_assertion".to_owned();
    basisless.basis_text = "   ".to_owned();
    let refused_expert = claim_propose_tx(&mut tx, tenant, &basisless).await;
    assert!(
        matches!(refused_expert, Err(ResearchClaimStoreError::Invalid(_))),
        "an expert assertion carries its basis_text: {refused_expert:?}"
    );

    // A document whose bytes changed no longer resolves the pinned evidence.
    sqlx::query("UPDATE document SET content_hash = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(document_id)
        .bind("ef".repeat(32))
        .execute(&db.super_pool)
        .await
        .expect("tamper the document");
    let broken = evidence_resolution_tx(&mut tx, tenant, &evidence)
        .await
        .expect("resolve again");
    assert!(
        !broken.resolves,
        "a document whose hash changed no longer resolves the pinned evidence"
    );
    tx.commit().await.expect("commit");

    // Cross-tenant: another tenant's scoped transaction sees no evidence of this tenant.
    let other = support::seed_tenant(&db.super_pool, "research-evidence-other").await;
    let other_tenant = TenantId::from_uuid(other.tenant).expect("other tenant");
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("other scope");
    let hidden = evidence_get_tx(&mut other_tx, other_tenant, evidence.id).await;
    assert!(
        matches!(hidden, Err(ResearchEvidenceStoreError::NotFound(_))),
        "evidence is invisible across tenants: {hidden:?}"
    );
    other_tx
        .rollback()
        .await
        .expect("rollback the other tenant");
}

/// R3.2 — a machine-proposed observation is not accepted without an approval decision; the
/// decision row names the decider and decided_by_kind.
#[tokio::test]
async fn a_machine_proposed_observation_needs_a_human_approval_decision_to_accept() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-observation").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let doc_hash = "12".repeat(32);
    let document_id = seed_document(&db, seeded.tenant, "Trial report", Some(&doc_hash)).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    let mut input = new_observation(evidence.id, "mean_sbp_change_mmhg", json!(-5.2));
    input.proposed_by = Some(seeded.other_user);
    let observation = observation_propose_tx(&mut tx, tenant, &input)
        .await
        .expect("propose the observation");
    assert_eq!(observation.state, "proposed");
    assert_eq!(observation.proposed_by_kind, "agent");
    assert!(
        observation.accepted_by.is_none() && observation.approval_id.is_none(),
        "a machine proposal is not accepted on write"
    );
    assert_eq!(
        observation.content_hash,
        conveyor_store::research_observation::observation_content_hash(&input),
        "the observation pins the canonical content hash"
    );

    // The acceptance request checks the row is still proposed.
    let checked = observation_accept_check_tx(&mut tx, tenant, observation.id)
        .await
        .expect("a proposed observation is acceptable");
    assert_eq!(checked.id, observation.id);

    // A machine decision on the acceptance gate is refused and writes no decision row.
    let pending = seed_pending_approval(&db, seeded.tenant, "research.observation.accept").await;
    let mut machine = Decision::approve(seeded.other_user);
    machine.decided_by_kind = DeciderKind::Agent;
    let refused = record_decision_tx(&mut tx, tenant, pending, &machine, false).await;
    assert!(
        matches!(refused, Err(ApprovalStoreError::HumanOnlyGate { ref gate }) if gate == "research.observation.accept"),
        "a machine cannot decide the acceptance gate: {refused:?}"
    );
    let written: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant)
    .bind(pending)
    .fetch_one(&mut *tx)
    .await
    .expect("count decisions");
    assert_eq!(written, 0, "the refused machine decision wrote no row");

    // A human approve decision is recorded, naming the decider and decided_by_kind.
    let decision = Decision::approve(user);
    record_decision_tx(&mut tx, tenant, pending, &decision, false)
        .await
        .expect("the human approve decision");
    let (approver_id, kind): (Uuid, String) = sqlx::query_as(
        "SELECT approver_id, decided_by_kind FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'",
    )
    .bind(seeded.tenant)
    .bind(pending)
    .fetch_one(&mut *tx)
    .await
    .expect("the decision row");
    assert_eq!(approver_id, user, "the decision names the decider");
    assert_eq!(kind, "human", "the decision names decided_by_kind");

    // The approved gate's effect accepts the observation, naming the decider and the approval.
    let accepted =
        apply_observation_accept_tx(&mut tx, tenant, observation.id, pending, Some(user))
            .await
            .expect("apply the accepted gate");
    assert_eq!(accepted.state, "accepted");
    assert_eq!(accepted.accepted_by, Some(user));
    assert_eq!(accepted.approval_id, Some(pending));
    assert!(
        accepted.accepted_at.is_some(),
        "acceptance records its instant"
    );
    assert_eq!(
        accepted.content_hash, observation.content_hash,
        "the content hash is unchanged"
    );

    // An already accepted row is a no-op; a rejected row refuses acceptance.
    let again = apply_observation_accept_tx(&mut tx, tenant, observation.id, pending, Some(user))
        .await
        .expect("a repeated apply is a no-op");
    assert_eq!(again.state, "accepted");

    let second = observation_propose_tx(
        &mut tx,
        tenant,
        &new_observation(evidence.id, "study_n", json!(412)),
    )
    .await
    .expect("propose a second observation");
    let rejected = observation_reject_tx(&mut tx, tenant, second.id, Some(user), "out of scope")
        .await
        .expect("reject the second observation");
    assert_eq!(rejected.state, "rejected");
    assert_eq!(rejected.rejected_by, Some(user));
    assert_eq!(rejected.rejection_reason, "out of scope");
    let after_reject =
        apply_observation_accept_tx(&mut tx, tenant, second.id, pending, Some(user)).await;
    assert!(
        matches!(
            after_reject,
            Err(ResearchObservationStoreError::NotProposed(_))
        ),
        "a rejected observation cannot be accepted: {after_reject:?}"
    );
    tx.commit().await.expect("commit");
}

/// R3.3 — a legal interpretation above machine_proposed is refused while the seat is vacant,
/// and accepted once a seated holder with the authority decides.
#[tokio::test]
async fn an_interpretation_above_machine_proposed_needs_a_seated_authority_holder() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-interpretation").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let other = seeded.other_user;

    // The research organisation seeds the legal-governance seat vacant with its authority rows.
    let counts = seed_research_organisation(&db.super_pool, "research-interpretation")
        .await
        .expect("install the research organisation");
    assert_eq!(counts.authority_created, 5);
    let seat_id: Uuid = sqlx::query_scalar(
        "SELECT p.id FROM position p
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND j.job_key = 'legal_governance_owner'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the legal-governance seat is seeded");
    let holder: Option<Uuid> =
        sqlx::query_scalar("SELECT holder_user_id FROM position WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant)
            .bind(seat_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the seat");
    assert!(holder.is_none(), "the seat is vacant by default");

    let doc_hash = "34".repeat(32);
    let document_id = seed_document(&db, seeded.tenant, "Statute", Some(&doc_hash)).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    // A pinned profile whose ceiling admits authoritative interpretations, on the project.
    let profile = profile_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfile {
            key: "legal-research".to_owned(),
            name: "Legal research".to_owned(),
            description: "Legal research profile".to_owned(),
            meta: json!({"field": "legal"}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the profile");
    let version = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: json!({"interpretation_ceiling": "authoritative"}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the profile version");
    let version = profile_activate_tx(&mut tx, tenant, version.id, Some(user))
        .await
        .expect("activate the profile version");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: version.id,
            pinned_by: Some(user),
        },
    )
    .await
    .expect("pin the project");

    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "legal-review".to_owned(),
            title: "Legal review".to_owned(),
            description: String::new(),
            project_id: Some(seeded.project),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol");
    let protocol_version = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: json!({"question": {"text": "does the statute apply"}}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    // Vacant seat: the effective ceiling is machine_proposed despite the profile.
    let authority = interpretation_authority_tx(&mut tx, tenant, Some(protocol_version.id))
        .await
        .expect("read the authority");
    assert_eq!(authority.profile_ceiling, "authoritative");
    assert_eq!(authority.effective_ceiling, "machine_proposed");
    assert!(
        authority.seat_holder_user_id.is_none(),
        "the seat is vacant"
    );
    assert_eq!(authority.profile_version_id, Some(version.id));
    assert_eq!(authority.seat_position_id, Some(seat_id));

    let mut interpretation = new_claim("interpretation", "The statute applies to the procedure.");
    interpretation.protocol_version_id = Some(protocol_version.id);
    interpretation.interpretation_state = Some("non_authoritative_summary".to_owned());
    interpretation.proposed_by = Some(other);
    let interpretation = claim_propose_tx(&mut tx, tenant, &interpretation)
        .await
        .expect("propose the interpretation");
    claim_link_evidence_tx(
        &mut tx,
        tenant,
        &NewClaimEvidenceLink {
            claim_id: interpretation.id,
            evidence_id: evidence.id,
            relation: "supports".to_owned(),
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await
    .expect("link the evidence");
    let refused = claim_accept_check_tx(&mut tx, tenant, interpretation.id).await;
    assert!(
        matches!(
            refused,
            Err(ResearchClaimStoreError::AboveCeiling {
                ref state,
                ref ceiling,
                seat_vacant: true,
            }) if state == "non_authoritative_summary" && ceiling == "machine_proposed"
        ),
        "a vacant seat caps the ceiling at machine_proposed: {refused:?}"
    );

    // machine_proposed sits at the floor and is acceptable while vacant.
    let mut floor_input = new_claim("interpretation", "Machine summary of the statute.");
    floor_input.interpretation_state = Some("machine_proposed".to_owned());
    let floor_claim = claim_propose_tx(&mut tx, tenant, &floor_input)
        .await
        .expect("propose the floor interpretation");
    claim_link_evidence_tx(
        &mut tx,
        tenant,
        &NewClaimEvidenceLink {
            claim_id: floor_claim.id,
            evidence_id: evidence.id,
            relation: "supports".to_owned(),
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await
    .expect("link the floor claim");
    claim_accept_check_tx(&mut tx, tenant, floor_claim.id)
        .await
        .expect("machine_proposed sits at the floor");

    // An interpretation claim must carry its interpretation state.
    let mut stateless = new_claim("interpretation", "No state.");
    stateless.interpretation_state = None;
    let refused_state = claim_propose_tx(&mut tx, tenant, &stateless).await;
    assert!(
        matches!(refused_state, Err(ResearchClaimStoreError::Invalid(_))),
        "an interpretation claim carries its interpretation_state: {refused_state:?}"
    );

    // Seat a holder: the effective ceiling rises to the pinned profile's ceiling.
    sqlx::query(
        "UPDATE position
            SET holder_user_id = $3, status = 'active', updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(seat_id)
    .bind(user)
    .execute(&db.super_pool)
    .await
    .expect("seat the holder");
    let authority = interpretation_authority_tx(&mut tx, tenant, Some(protocol_version.id))
        .await
        .expect("read the authority");
    assert_eq!(authority.effective_ceiling, "authoritative");
    assert_eq!(authority.seat_holder_user_id, Some(user));
    assert_eq!(authority.seat_position_id, Some(seat_id));

    let check = claim_accept_check_tx(&mut tx, tenant, interpretation.id)
        .await
        .expect("the seated ceiling admits the interpretation");
    assert_eq!(check.authority.effective_ceiling, "authoritative");

    // Only the seated holder holds the interpretation authority.
    assert!(
        approver_holds_interpretation_authority_tx(&mut tx, tenant, user)
            .await
            .expect("holder lookup")
    );
    assert!(
        !approver_holds_interpretation_authority_tx(&mut tx, tenant, other)
            .await
            .expect("non-holder lookup")
    );

    // The seated holder's human approve decision accepts it.
    let pending = seed_pending_approval(&db, seeded.tenant, "research.claim.accept").await;
    let decision = Decision::approve(user);
    record_decision_tx(&mut tx, tenant, pending, &decision, false)
        .await
        .expect("the holder's human approve decision");
    let accepted = apply_claim_accept_tx(&mut tx, tenant, interpretation.id, pending, Some(user))
        .await
        .expect("accept the interpretation");
    assert_eq!(accepted.state, "accepted");
    assert_eq!(accepted.accepted_by, Some(user));
    assert_eq!(accepted.approval_id, Some(pending));
    assert_eq!(
        accepted.interpretation_state.as_deref(),
        Some("non_authoritative_summary")
    );

    // An unpinned project stays at the default ceiling even with the seat seated.
    let mut unpinned = new_claim("interpretation", "An unpinned interpretation.");
    unpinned.interpretation_state = Some("non_authoritative_summary".to_owned());
    let unpinned = claim_propose_tx(&mut tx, tenant, &unpinned)
        .await
        .expect("propose the unpinned interpretation");
    claim_link_evidence_tx(
        &mut tx,
        tenant,
        &NewClaimEvidenceLink {
            claim_id: unpinned.id,
            evidence_id: evidence.id,
            relation: "supports".to_owned(),
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await
    .expect("link the unpinned claim");
    let refused = claim_accept_check_tx(&mut tx, tenant, unpinned.id).await;
    assert!(
        matches!(
            refused,
            Err(ResearchClaimStoreError::AboveCeiling {
                seat_vacant: false,
                ..
            })
        ),
        "an unpinned project defaults to machine_proposed: {refused:?}"
    );
    tx.commit().await.expect("commit");
}

/// R3.4 — accepted rows cannot be edited; a correction creates a superseding version through
/// its own gate.
#[tokio::test]
async fn accepted_rows_are_append_only_and_a_correction_supersedes_through_its_gate() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-supersede").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let doc_hash = "56".repeat(32);
    let document_id = seed_document(&db, seeded.tenant, "Report", Some(&doc_hash)).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    // Claim v1: propose, link, accept.
    let claim_v1 = claim_propose_tx(
        &mut tx,
        tenant,
        &new_claim("finding", "Version one finding."),
    )
    .await
    .expect("propose claim v1");
    claim_link_evidence_tx(
        &mut tx,
        tenant,
        &NewClaimEvidenceLink {
            claim_id: claim_v1.id,
            evidence_id: evidence.id,
            relation: "supports".to_owned(),
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await
    .expect("link v1");
    let approval_v1 = seed_pending_approval(&db, seeded.tenant, "research.claim.accept").await;
    record_decision_tx(
        &mut tx,
        tenant,
        approval_v1,
        &Decision::approve(user),
        false,
    )
    .await
    .expect("approve v1");
    let accepted_v1 = apply_claim_accept_tx(&mut tx, tenant, claim_v1.id, approval_v1, Some(user))
        .await
        .expect("accept v1");
    assert_eq!(accepted_v1.state, "accepted");

    // Evidence links freeze once the claim leaves proposed.
    let frozen = claim_link_evidence_tx(
        &mut tx,
        tenant,
        &NewClaimEvidenceLink {
            claim_id: claim_v1.id,
            evidence_id: evidence.id,
            relation: "context".to_owned(),
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(frozen, Err(ResearchClaimStoreError::EvidenceFrozen(_))),
        "a settled claim refuses new evidence links: {frozen:?}"
    );

    // Correction v2: propose naming v1, link, accept; supersession is its own gate.
    let mut v2_input = new_claim("finding", "Version two finding (corrected).");
    v2_input.supersedes_id = Some(claim_v1.id);
    let claim_v2 = claim_propose_tx(&mut tx, tenant, &v2_input)
        .await
        .expect("propose claim v2");
    assert_eq!(claim_v2.supersedes_id, Some(claim_v1.id));
    claim_link_evidence_tx(
        &mut tx,
        tenant,
        &NewClaimEvidenceLink {
            claim_id: claim_v2.id,
            evidence_id: evidence.id,
            relation: "supports".to_owned(),
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await
    .expect("link v2");
    let too_early = claim_supersede_check_tx(&mut tx, tenant, claim_v1.id, claim_v2.id).await;
    assert!(
        matches!(
            too_early,
            Err(ResearchClaimStoreError::SupersedeRequiresAccepted {
                role: "successor",
                ..
            })
        ),
        "the correction must be accepted before it supersedes: {too_early:?}"
    );
    let approval_v2 = seed_pending_approval(&db, seeded.tenant, "research.claim.accept").await;
    record_decision_tx(
        &mut tx,
        tenant,
        approval_v2,
        &Decision::approve(user),
        false,
    )
    .await
    .expect("approve v2");
    let accepted_v2 = apply_claim_accept_tx(&mut tx, tenant, claim_v2.id, approval_v2, Some(user))
        .await
        .expect("accept v2");
    assert_eq!(accepted_v2.state, "accepted");

    // v1 stays accepted until the supersede gate is approved.
    let still_v1 = claim_get_tx(&mut tx, tenant, claim_v1.id)
        .await
        .expect("read v1");
    assert_eq!(
        still_v1.state, "accepted",
        "the prior row flips only when the supersede gate is approved"
    );
    let (old, successor) = claim_supersede_check_tx(&mut tx, tenant, claim_v1.id, claim_v2.id)
        .await
        .expect("the supersede check");
    assert_eq!(old.id, claim_v1.id);
    assert_eq!(successor.id, claim_v2.id);
    let same = claim_supersede_check_tx(&mut tx, tenant, claim_v1.id, claim_v1.id).await;
    assert!(
        matches!(same, Err(ResearchClaimStoreError::SupersedeSameRow)),
        "a row cannot supersede itself: {same:?}"
    );
    let approval_supersede =
        seed_pending_approval(&db, seeded.tenant, "research.claim.supersede").await;
    record_decision_tx(
        &mut tx,
        tenant,
        approval_supersede,
        &Decision::approve(user),
        false,
    )
    .await
    .expect("approve the supersede gate");
    let superseded = apply_claim_supersede_tx(
        &mut tx,
        tenant,
        claim_v1.id,
        claim_v2.id,
        approval_supersede,
    )
    .await
    .expect("supersede v1");
    assert_eq!(superseded.state, "superseded");
    assert_eq!(superseded.superseded_by, Some(claim_v2.id));
    assert_eq!(superseded.supersede_approval_id, Some(approval_supersede));
    assert_eq!(
        superseded.statement, "Version one finding.",
        "history keeps its statement"
    );
    assert_eq!(
        superseded.content_hash, claim_v1.content_hash,
        "history keeps its hash"
    );
    assert!(superseded.superseded_at.is_some());

    // Observations: accept v1, accept v2, supersede through the separate check/apply.
    let obs_v1 = observation_propose_tx(
        &mut tx,
        tenant,
        &new_observation(evidence.id, "sbp", json!(1)),
    )
    .await
    .expect("propose observation v1");
    let approval_obs_v1 =
        seed_pending_approval(&db, seeded.tenant, "research.observation.accept").await;
    record_decision_tx(
        &mut tx,
        tenant,
        approval_obs_v1,
        &Decision::approve(user),
        false,
    )
    .await
    .expect("approve observation v1");
    apply_observation_accept_tx(&mut tx, tenant, obs_v1.id, approval_obs_v1, Some(user))
        .await
        .expect("accept observation v1");
    let mut obs_v2_input = new_observation(evidence.id, "sbp", json!(2));
    obs_v2_input.supersedes_id = Some(obs_v1.id);
    let obs_v2 = observation_propose_tx(&mut tx, tenant, &obs_v2_input)
        .await
        .expect("propose observation v2");
    let approval_obs_v2 =
        seed_pending_approval(&db, seeded.tenant, "research.observation.accept").await;
    record_decision_tx(
        &mut tx,
        tenant,
        approval_obs_v2,
        &Decision::approve(user),
        false,
    )
    .await
    .expect("approve observation v2");
    apply_observation_accept_tx(&mut tx, tenant, obs_v2.id, approval_obs_v2, Some(user))
        .await
        .expect("accept observation v2");
    let approval_obs_supersede =
        seed_pending_approval(&db, seeded.tenant, "research.observation.supersede").await;
    record_decision_tx(
        &mut tx,
        tenant,
        approval_obs_supersede,
        &Decision::approve(user),
        false,
    )
    .await
    .expect("approve the observation supersede gate");
    let obs_superseded = apply_observation_supersede_tx(
        &mut tx,
        tenant,
        obs_v1.id,
        obs_v2.id,
        approval_obs_supersede,
    )
    .await
    .expect("supersede observation v1");
    assert_eq!(obs_superseded.state, "superseded");
    assert_eq!(obs_superseded.superseded_by, Some(obs_v2.id));
    assert_eq!(obs_superseded.value, json!(1), "history keeps its value");
    tx.commit().await.expect("commit");

    // The runtime role cannot rewrite accepted content, rewind a transition, or extend a
    // settled claim's evidence set — the grants and the 0249 triggers refuse all four. Each
    // refused statement aborts its transaction, so each probe opens its own scope.
    let mut probe = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope rewrite");
    let rewrite = sqlx::query(
        "UPDATE research_claim SET statement = 'tampered' WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(claim_v2.id)
    .execute(&mut *probe)
    .await;
    assert!(
        rewrite.is_err(),
        "accepted claim content is immutable: {rewrite:?}"
    );
    probe.rollback().await.expect("rollback rewrite");

    let mut probe = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope rewind");
    let rewind = sqlx::query(
        "UPDATE research_claim SET state = 'proposed' WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(claim_v2.id)
    .execute(&mut *probe)
    .await;
    assert!(
        rewind.is_err(),
        "an accepted claim cannot move back to proposed: {rewind:?}"
    );
    probe.rollback().await.expect("rollback rewind");

    let mut probe = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope observation");
    let obs_rewrite = sqlx::query(
        "UPDATE research_observation SET value = '99'::jsonb WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(obs_v2.id)
    .execute(&mut *probe)
    .await;
    assert!(
        obs_rewrite.is_err(),
        "accepted observation content is immutable: {obs_rewrite:?}"
    );
    probe.rollback().await.expect("rollback observation");

    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("scope link");
    let frozen_link = sqlx::query(
        "INSERT INTO research_claim_evidence (tenant_id, claim_id, evidence_id, relation)
         VALUES ($1, $2, $3, 'context')",
    )
    .bind(seeded.tenant)
    .bind(claim_v2.id)
    .bind(evidence.id)
    .execute(&mut *probe)
    .await;
    assert!(
        frozen_link.is_err(),
        "a settled claim's evidence set is frozen at the database: {frozen_link:?}"
    );
    probe.rollback().await.expect("rollback link");
}

/// R3 (schema) — the four evidence-spine tables carry ENABLE + FORCE RLS and the
/// tenant_isolation policy; the evidence content hash is the document's canonical hash.
#[tokio::test]
async fn research_evidence_tables_force_rls() {
    let db = support::TestDb::fresh().await;
    for table in [
        "research_evidence",
        "research_observation",
        "research_claim",
        "research_claim_evidence",
    ] {
        let (enabled, forced): (bool, bool) = sqlx::query_as(
            "SELECT relrowsecurity, relforcerowsecurity FROM pg_class
              WHERE relname = $1 AND relnamespace = 'public'::regnamespace",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: pg_class: {error}"));
        assert!(enabled, "{table}: ENABLE ROW LEVEL SECURITY is missing");
        assert!(forced, "{table}: FORCE ROW LEVEL SECURITY is missing");
        let policies: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_policies
              WHERE schemaname = 'public' AND tablename = $1
                AND policyname = 'tenant_isolation'",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .expect("pg_policies");
        assert_eq!(
            policies, 1,
            "{table}: the tenant_isolation policy is missing"
        );
    }
    // The canonical hash helper the claims use is the domain's content hash.
    let claim = new_claim("finding", "Hash shape.");
    let hash = conveyor_store::research_claim::claim_content_hash(&claim);
    assert_eq!(hash.len(), 64);
    assert_eq!(
        hash,
        content_hash(&json!({
            "protocol_version_id": null,
            "kind": "finding",
            "statement": "Hash shape.",
            "assertion_basis": "evidence",
            "basis_text": "",
            "interpretation_state": null,
            "supersedes_id": null,
        }))
    );
}

/// R20.5 — the typed evidence selector union validates its kinds, pins the quoted-text
/// digest at capture and round-trips through the locator resolve; legacy free-form selectors
/// stay accepted and an unknown kind or a mismatched digest is refused.
#[tokio::test]
async fn locator_selector_union_validates_and_round_trips_with_quoted_text_digest() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-evidence-locator").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let doc_hash = "ef".repeat(32);
    let document_id =
        seed_document(&db, seeded.tenant, "Clinical guideline", Some(&doc_hash)).await;

    let quote = "The intervention reduced admissions.";
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let captured = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "p. 4–5".to_owned(),
            selector: json!({"kind": "page", "page": 4, "end_page": 5}),
            quote: quote.to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await
    .expect("typed page selector capture");
    assert_eq!(
        captured
            .selector
            .get("quoted_text_digest")
            .and_then(Value::as_str),
        Some(quoted_text_digest(quote).as_str()),
        "the quoted-text digest is pinned at capture"
    );
    assert_eq!(
        captured.selector.get("kind").and_then(Value::as_str),
        Some("page")
    );

    let resolved = evidence_locator_resolve_tx(&mut tx, tenant, captured.id)
        .await
        .expect("locator resolve round-trip");
    assert_eq!(resolved.selector_kind.as_deref(), Some("page"));
    assert!(resolved.selector_valid);
    assert_eq!(resolved.quoted_text_digest_matches, Some(true));
    assert!(
        resolved.resolution.resolves,
        "the document hash still resolves"
    );

    // An explicit digest that matches the quoted text is accepted.
    let matching_selector = json!({
        "kind": "quote",
        "quote": quote,
        "quoted_text_digest": quoted_text_digest(quote),
    });
    assert!(validate_selector(&matching_selector).is_ok());
    let matching = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "quote".to_owned(),
            selector: matching_selector,
            quote: String::new(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await
    .expect("matching explicit digest is accepted");
    assert_eq!(
        matching
            .selector
            .get("quoted_text_digest")
            .and_then(Value::as_str),
        Some(quoted_text_digest(quote).as_str())
    );

    // A mismatched digest, an unknown kind and a bad char range are refused.
    let mismatched = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "quote".to_owned(),
            selector: json!({
                "kind": "quote",
                "quote": quote,
                "quoted_text_digest": "00".repeat(32),
            }),
            quote: String::new(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(mismatched, Err(ResearchEvidenceStoreError::Invalid(_))),
        "a mismatched digest is refused: {mismatched:?}"
    );
    let unknown_kind = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "x. 1".to_owned(),
            selector: json!({"kind": "chapter", "chapter": 1}),
            quote: String::new(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(unknown_kind, Err(ResearchEvidenceStoreError::Invalid(_))),
        "an unknown selector kind is refused: {unknown_kind:?}"
    );
    let bad_range = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "chars".to_owned(),
            selector: json!({"kind": "char_range", "start": 10, "end": 5}),
            quote: String::new(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(bad_range, Err(ResearchEvidenceStoreError::Invalid(_))),
        "a reversed char_range is refused: {bad_range:?}"
    );

    // Every typed kind validates its own required field.
    for (kind, selector) in [
        ("section", json!({"kind": "section", "section": "3.2"})),
        ("paragraph", json!({"kind": "paragraph", "paragraph": 2})),
        ("figure", json!({"kind": "figure", "figure": "Figure 1"})),
        ("table", json!({"kind": "table", "table": "Table 2"})),
        ("xpath", json!({"kind": "xpath", "xpath": "//p[1]"})),
        ("time", json!({"kind": "time", "start": "2024-01-01"})),
        ("doi", json!({"kind": "doi", "doi": "10.1000/xyz"})),
        (
            "char_range",
            json!({"kind": "char_range", "start": 0, "end": 12}),
        ),
        ("page", json!({"kind": "page", "page": 1})),
        ("quote", json!({"kind": "quote", "quote": "a quote"})),
    ] {
        assert!(
            validate_selector(&selector).is_ok(),
            "{kind}: {selector} is a valid typed selector"
        );
    }
    assert!(
        validate_selector(&json!({})).is_ok(),
        "an empty selector is legacy"
    );
    assert!(
        validate_selector(&json!({"page": 12, "char_start": 400, "char_end": 520})).is_ok(),
        "a legacy free-form selector stays accepted"
    );
    let _ = tx.rollback().await;
}

/// R20.13 — a field-provenance row pins a JSON pointer with presence or typed absence, a
/// completeness claim and its evidence; the store refuses a malformed pointer, an untyped
/// absence, a reason on a present field and an unknown completeness claim.
#[tokio::test]
async fn field_provenance_records_typed_absence_and_refuses_malformed_input() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-field-provenance").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let document_id =
        seed_document(&db, seeded.tenant, "Trial report", Some(&"ac".repeat(32))).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "field-provenance".to_owned(),
            title: "Field provenance".to_owned(),
            description: String::new(),
            project_id: Some(seeded.project),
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
            definition: json!({"question": {"text": "which fields are absent"}}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    let input =
        |field_path: &str, presence: &str, absence_reason: Option<&str>, completeness: &str| {
            NewFieldProvenance {
                project_id: seeded.project,
                protocol_version_id: version.id,
                target_kind: "evidence".to_owned(),
                target_id: evidence.id,
                field_path: field_path.to_owned(),
                presence: presence.to_owned(),
                absence_reason: absence_reason.map(str::to_owned),
                completeness: completeness.to_owned(),
                evidence_id: Some(evidence.id),
                locator: json!({"page": 12}),
                note: String::new(),
                created_by: Some(user),
                created_by_kind: "user".to_owned(),
            }
        };

    let absent = field_provenance_set_tx(
        &mut tx,
        tenant,
        &input(
            "/population/size",
            "absent",
            Some("not_reported"),
            "partial",
        ),
    )
    .await
    .expect("record the typed absence");
    assert_eq!(absent.field_path, "/population/size");
    assert_eq!(absent.presence, "absent");
    assert_eq!(absent.absence_reason.as_deref(), Some("not_reported"));
    assert_eq!(absent.completeness, "partial");
    assert_eq!(absent.evidence_id, Some(evidence.id));

    let present = field_provenance_set_tx(
        &mut tx,
        tenant,
        &input("/population/description", "present", None, "complete"),
    )
    .await
    .expect("record the present field");
    assert_eq!(present.absence_reason, None);

    let read = field_provenance_get_tx(&mut tx, tenant, absent.id)
        .await
        .expect("read the provenance row")
        .expect("the row exists");
    assert_eq!(read.id, absent.id);

    let all = field_provenance_list_tx(&mut tx, tenant, "evidence", evidence.id, None, 50)
        .await
        .expect("list the target's provenance");
    assert_eq!(all.len(), 2);
    let one = field_provenance_list_tx(
        &mut tx,
        tenant,
        "evidence",
        evidence.id,
        Some("/population/size"),
        50,
    )
    .await
    .expect("filter by pointer");
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].id, absent.id);

    for (label, bad) in [
        (
            "pointer without a leading slash",
            input("population/size", "present", None, "complete"),
        ),
        (
            "bad pointer escape",
            input("/population~2size", "present", None, "complete"),
        ),
        (
            "absent without a reason",
            input("/population/size", "absent", None, "partial"),
        ),
        (
            "unknown absence reason",
            input("/population/size", "absent", Some("gone"), "partial"),
        ),
        (
            "reason on a present field",
            input(
                "/population/size",
                "present",
                Some("not_reported"),
                "complete",
            ),
        ),
        (
            "unknown completeness claim",
            input("/population/size", "present", None, "full"),
        ),
    ] {
        let refused = field_provenance_set_tx(&mut tx, tenant, &bad).await;
        assert!(
            matches!(refused, Err(ResearchEvidenceStoreError::Invalid(_))),
            "{label} is refused: {refused:?}"
        );
    }
    tx.rollback().await.expect("rollback");
}

/// R20.14 — the bitemporal intervals round-trip on an observation and a claim, a reversed
/// interval is refused, and the `as_of` / `valid_at` list reads honour half-open windows
/// (`from <= t < to`) while a retroactive correction keeps its past `valid_from`. The record's own
/// stamp is the database clock, never the caller's time.
/// @verify=REMED-REAUDIT.1
#[tokio::test]
async fn bitemporal_intervals_round_trip_and_as_of_views_are_half_open() {
    use chrono::{DateTime, Utc};
    use conveyor_store::research_bitemporal::BitemporalInterval;

    let at = |text: &str| -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text)
            .expect("rfc3339")
            .with_timezone(&Utc)
    };

    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-bitemporal").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let document_id =
        seed_document(&db, seeded.tenant, "Trial report", Some(&"ad".repeat(32))).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "bitemporal".to_owned(),
            title: "Bitemporal".to_owned(),
            description: String::new(),
            project_id: Some(seeded.project),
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
            definition: json!({"question": {"text": "when did it hold"}}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    let mut observation = new_observation(evidence.id, "mortality", json!({"value": 0.8}));
    observation.protocol_version_id = Some(version.id);
    observation.bitemporal = BitemporalInterval {
        valid_from: Some(at("2026-01-01T00:00:00Z")),
        valid_to: Some(at("2026-06-01T00:00:00Z")),
        known_from: Some(at("2026-02-01T00:00:00Z")),
        known_to: None,
    };
    let proposed = observation_propose_tx(&mut tx, tenant, &observation)
        .await
        .expect("propose the bitemporal observation");
    assert_eq!(proposed.valid_from, at("2026-01-01T00:00:00Z"));
    assert_eq!(proposed.valid_to, Some(at("2026-06-01T00:00:00Z")));
    assert_eq!(proposed.known_from, at("2026-02-01T00:00:00Z"));
    assert_eq!(proposed.known_to, None);
    // The caller's knowledge time never becomes the record's own stamp: that is the database clock.
    let recorded_at: DateTime<Utc> = sqlx::query_scalar("SELECT now()")
        .fetch_one(&mut *tx)
        .await
        .expect("read the transaction clock");
    assert_eq!(proposed.created_at, recorded_at);

    // A reversed window is refused by store validation.
    let mut bad = new_observation(evidence.id, "mortality", json!({"value": 0.7}));
    bad.protocol_version_id = Some(version.id);
    bad.bitemporal = BitemporalInterval {
        valid_from: Some(at("2026-06-01T00:00:00Z")),
        valid_to: Some(at("2026-01-01T00:00:00Z")),
        known_from: None,
        known_to: None,
    };
    let refused = observation_propose_tx(&mut tx, tenant, &bad).await;
    assert!(
        matches!(refused, Err(ResearchObservationStoreError::Invalid(_))),
        "a reversed valid interval is refused: {refused:?}"
    );

    // Half-open knowledge window: excluded before known_from and after known_to.
    let before = observation_list_as_of_tx(
        &mut tx,
        tenant,
        Some(version.id),
        None,
        None,
        Some(at("2026-01-15T00:00:00Z")),
        None,
        50,
    )
    .await
    .expect("list before known_from");
    assert!(before.is_empty(), "not yet known before known_from");
    let at_known = observation_list_as_of_tx(
        &mut tx,
        tenant,
        Some(version.id),
        None,
        None,
        Some(at("2026-03-01T00:00:00Z")),
        None,
        50,
    )
    .await
    .expect("list at known time");
    assert_eq!(at_known.len(), 1);
    let after_valid = observation_list_as_of_tx(
        &mut tx,
        tenant,
        Some(version.id),
        None,
        None,
        None,
        Some(at("2026-07-01T00:00:00Z")),
        50,
    )
    .await
    .expect("list after valid_to");
    assert!(after_valid.is_empty(), "the valid window ended at valid_to");
    let inside_valid = observation_list_as_of_tx(
        &mut tx,
        tenant,
        Some(version.id),
        None,
        None,
        None,
        Some(at("2026-05-31T23:59:59Z")),
        50,
    )
    .await
    .expect("list inside the valid window");
    assert_eq!(inside_valid.len(), 1);

    // Retroactive correction: a superseding claim may carry a past valid_from.
    let mut claim = new_claim("finding", "the correction holds since 2025");
    claim.protocol_version_id = Some(version.id);
    claim.bitemporal = BitemporalInterval {
        valid_from: Some(at("2025-01-01T00:00:00Z")),
        valid_to: None,
        known_from: Some(at("2026-03-01T00:00:00Z")),
        known_to: None,
    };
    let retro = claim_propose_tx(&mut tx, tenant, &claim)
        .await
        .expect("propose the retroactive claim");
    assert_eq!(retro.valid_from, at("2025-01-01T00:00:00Z"));
    assert_eq!(retro.known_from, at("2026-03-01T00:00:00Z"));
    let claims_before = claim_list_as_of_tx(
        &mut tx,
        tenant,
        Some(version.id),
        None,
        None,
        Some(at("2026-02-01T00:00:00Z")),
        None,
        50,
    )
    .await
    .expect("claims before it was known");
    assert!(claims_before.is_empty());
    let claims_after = claim_list_as_of_tx(
        &mut tx,
        tenant,
        Some(version.id),
        None,
        None,
        Some(at("2026-04-01T00:00:00Z")),
        Some(at("2025-06-01T00:00:00Z")),
        50,
    )
    .await
    .expect("claims known then and valid then");
    assert_eq!(claims_after.len(), 1);
    tx.rollback().await.expect("rollback");
}
