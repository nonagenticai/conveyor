//! R7 of the research capability (conveyor#3423): the gated legal research profile — the
//! interpretation ceiling under the legal profile, ordinary legal sources captured without a
//! canonical regulatory model, the regulatory-model denylist and the terminology mapping.
//!
//! `cargo test -p conveyor-store --test integration research_legal`.
//!
//! The vantage points are the store's: fixtures run as the superuser (the positive control) and
//! every behaviour under test — profile seeding, the ceiling, evidence capture, the mapping and
//! its acceptance, the immutability triggers and RLS — runs as `conveyor_runtime` in a
//! tenant-scoped transaction.
//!
//! @verify=R7.1 a legal interpretation claim above machine_proposed is refused with the
//! interpretation ceiling (`409 interpretation_ceiling`) until a seated holder decides it.
//! @verify=R7.2 an ordinary regulation PDF captures as source + document + evidence with no
//! canonical regulatory row or table created (the DM-AT-18 positive control).
//! @verify=R7.3 a regulatory denylist token in an action input or profile schema is refused.

use crate::support;

use conveyor_domain::{Decision, TenantId};
use conveyor_store::approval::record_decision_tx;
use conveyor_store::begin_scoped;
use conveyor_store::research_claim::{
    NewClaimEvidenceLink, NewResearchClaim, ResearchClaimStoreError, apply_claim_accept_tx,
    claim_accept_check_tx, claim_link_evidence_tx, claim_propose_tx,
};
use conveyor_store::research_denylist::{
    REGULATORY_DENYLIST, ensure_no_denied_identifier, find_denied_identifier,
};
use conveyor_store::research_evidence::{NewResearchEvidence, evidence_capture_tx};
use conveyor_store::research_observation::{
    NewResearchObservation, ResearchObservationStoreError, apply_observation_accept_tx,
    observation_accept_check_tx, observation_propose_tx, observation_reject_tx,
};
use conveyor_store::research_profile::{
    NewResearchProfilePin, profile_active_version_tx, profile_get_by_key_tx, profile_pin_tx,
};
use conveyor_store::research_protocol::{
    NewResearchProtocol, NewResearchProtocolVersion, protocol_create_tx, protocol_version_create_tx,
};
use conveyor_store::research_source::{NewResearchSource, source_register_tx};
use conveyor_store::research_terminology_mapping::{
    MAPPING_RELATIONS, NewResearchMapping, ResearchMappingStoreError, mapping_for_term_tx,
    mapping_get_by_claim_tx, mapping_get_tx, mapping_list_tx, mapping_propose_tx,
};
use conveyor_store::seed_organisation::{
    LEGAL_RESEARCH_PROFILE_KEY, legal_research_profile_definition, seed_legal_research_profile,
    seed_research_organisation,
};
use serde_json::json;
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

/// A pending approval row on one gate, seeded as the superuser.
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
            locator: "p. 4".to_owned(),
            selector: json!({"page": 4}),
            quote: "Article 4 applies to the procedure.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(actor),
        },
    )
    .await
    .expect("capture the document evidence")
}

async fn link(
    tx: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
    evidence_id: Uuid,
    actor: Uuid,
) {
    claim_link_evidence_tx(
        tx,
        tenant,
        &NewClaimEvidenceLink {
            claim_id,
            evidence_id,
            relation: "supports".to_owned(),
            note: String::new(),
            created_by: Some(actor),
        },
    )
    .await
    .expect("link the evidence");
}

fn new_mapping(
    protocol_version_id: Uuid,
    project_id: Uuid,
    from_code: &str,
    to_code: &str,
) -> NewResearchMapping {
    NewResearchMapping {
        project_id,
        protocol_version_id,
        statement: format!("{from_code} maps to {to_code}"),
        assertion_basis: "evidence".to_owned(),
        basis_text: String::new(),
        supersedes_id: None,
        meta: json!({}),
        proposed_by: None,
        proposed_by_kind: "agent".to_owned(),
        from_vocabulary: "icd11".to_owned(),
        from_code: from_code.to_owned(),
        from_system: None,
        from_release: None,
        from_label: "source term".to_owned(),
        to_vocabulary: "snomed".to_owned(),
        to_code: to_code.to_owned(),
        to_system: None,
        to_release: None,
        to_label: "target term".to_owned(),
        relation: "exact".to_owned(),
        method: "expert_panel".to_owned(),
        confidence: 0.8,
        notes: String::new(),
        effective_from: None,
        effective_to: None,
        licence_class: None,
        display_class: None,
    }
}

/// The seeded legal research profile is installed once and idempotent: a second run creates
/// nothing, and the active definition carries the legal vocabulary and the vocabulary-capped
/// ceiling.
#[tokio::test]
async fn legal_research_profile_seeds_idempotently() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-legal-seed").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);

    let first = seed_legal_research_profile(&db.super_pool, "research-legal-seed")
        .await
        .expect("install the legal research profile");
    assert!(first.profile_created);
    assert!(first.version_created);
    assert!(!first.skipped);

    let second = seed_legal_research_profile(&db.super_pool, "research-legal-seed")
        .await
        .expect("second install is a no-op");
    assert!(!second.profile_created);
    assert!(!second.version_created);
    assert!(second.skipped);

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = profile_get_by_key_tx(&mut tx, tenant, LEGAL_RESEARCH_PROFILE_KEY)
        .await
        .expect("the legal profile exists");
    let active = profile_active_version_tx(&mut tx, tenant, profile.id)
        .await
        .expect("read the active version")
        .expect("the profile has an active version");
    let definition = &active.definition;
    assert_eq!(definition["field"], "legal");
    assert_eq!(definition["interpretation_ceiling"], "authoritative");
    assert_eq!(definition["publication"]["dual_control"], true);
    let relations = definition["terminology_bindings"]["relations"]
        .as_array()
        .expect("terminology mapping relations");
    assert_eq!(relations.len(), MAPPING_RELATIONS.len());
    assert_eq!(definition, &legal_research_profile_definition());
}

/// R7.1 — a legal interpretation claim above machine_proposed is refused while the
/// legal-governance seat is vacant, and accepted once a seated holder with the authority
/// decides (the action-layer mapping of [`ResearchClaimStoreError::AboveCeiling`] is `409
/// interpretation_ceiling`).
#[tokio::test]
async fn legal_interpretation_above_machine_proposed_waits_for_a_seated_holder() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-legal-ceiling").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let other = seeded.other_user;

    seed_research_organisation(&db.super_pool, "research-legal-ceiling")
        .await
        .expect("install the research organisation");
    seed_legal_research_profile(&db.super_pool, "research-legal-ceiling")
        .await
        .expect("install the legal profile");
    let seat_id: Uuid = sqlx::query_scalar(
        "SELECT p.id FROM position p
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND j.job_key = 'legal_governance_owner'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the legal-governance seat is seeded");

    let document_id = seed_document(
        &db,
        seeded.tenant,
        "Regulation 2024/1",
        Some(&"41".repeat(32)),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = profile_get_by_key_tx(&mut tx, tenant, LEGAL_RESEARCH_PROFILE_KEY)
        .await
        .expect("the legal profile");
    let active = profile_active_version_tx(&mut tx, tenant, profile.id)
        .await
        .expect("active version")
        .expect("active version");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: active.id,
            pinned_by: Some(user),
        },
    )
    .await
    .expect("pin the project to the legal profile");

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
            definition: json!({"question": {"text": "does the regulation apply"}}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    let mut interpretation = new_claim("interpretation", "Regulation 2024/1 applies.");
    interpretation.protocol_version_id = Some(protocol_version.id);
    interpretation.interpretation_state = Some("non_authoritative_summary".to_owned());
    interpretation.proposed_by = Some(other);
    let interpretation = claim_propose_tx(&mut tx, tenant, &interpretation)
        .await
        .expect("propose the interpretation");
    link(&mut tx, tenant, interpretation.id, evidence.id, user).await;

    // Vacant seat: the profile ceiling is authoritative but the effective ceiling is capped.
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
        "a vacant legal-governance seat refuses the interpretation: {refused:?}"
    );

    // Seat a holder: the effective ceiling rises to the legal profile's ceiling and the
    // holder's human approve decision accepts the interpretation.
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
    let check = claim_accept_check_tx(&mut tx, tenant, interpretation.id)
        .await
        .expect("the seated ceiling admits the interpretation");
    assert_eq!(check.authority.effective_ceiling, "authoritative");

    let pending = seed_pending_approval(&db, seeded.tenant, "research.claim.accept").await;
    let decision = Decision::approve(user);
    record_decision_tx(&mut tx, tenant, pending, &decision, false)
        .await
        .expect("the holder's approve decision");
    let accepted = apply_claim_accept_tx(&mut tx, tenant, interpretation.id, pending, Some(user))
        .await
        .expect("accept the interpretation");
    assert_eq!(accepted.state, "accepted");
    assert_eq!(accepted.accepted_by, Some(user));
}

/// R7.2 — an ordinary regulation document captures as research_source + document + evidence
/// with no canonical regulatory row or table created anywhere in the schema.
#[tokio::test]
async fn a_regulation_document_captures_without_a_canonical_regulatory_model() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-legal-source").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let document_id = seed_document(
        &db,
        seeded.tenant,
        "Regulation (EU) 2024/1",
        Some(&"42".repeat(32)),
    )
    .await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let source = source_register_tx(
        &mut tx,
        tenant,
        &NewResearchSource {
            kind: "regulation".to_owned(),
            title: "Regulation (EU) 2024/1".to_owned(),
            authors: json!([]),
            year: Some(2024),
            meta: json!({"jurisdiction": "EU"}),
            rights: json!({}),
            origin: json!({}),
            source_id: None,
            document_id: Some(document_id),
            created_by: Some(user),
            authority_level: None,
        },
    )
    .await
    .expect("register the regulation as a research source");
    let evidence = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: Some(source.id),
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "Article 4".to_owned(),
            selector: json!({"page": 4}),
            quote: "Article 4 applies to the procedure.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await
    .expect("capture the regulation evidence");
    assert_eq!(evidence.research_source_id, Some(source.id));

    // No canonical regulatory table exists in the schema (DM-AT-18 positive control).
    for token in REGULATORY_DENYLIST {
        let exists: Option<String> = sqlx::query_scalar("SELECT to_regclass($1)::text")
            .bind(format!("public.{token}"))
            .fetch_one(&db.super_pool)
            .await
            .expect("schema lookup");
        assert!(
            exists.is_none(),
            "the canonical regulatory table {token} must not exist before the ADR gate"
        );
    }
}

/// R7.3 — the denylist refuses a denied identifier in a profile definition or request, the
/// seeded legal profile names none, and the repository's migrations, registry and catalogue
/// carry no denied canonical regulatory identifier.
#[test]
fn the_regulatory_denylist_refuses_identifiers_and_the_repository_is_clean() {
    // A request input naming a denied identifier is refused and names the token + path.
    let input = json!({
        "protocol_version_id": Uuid::nil(),
        "meta": {"table": "research_regulatory_provision"},
    });
    let denied = ensure_no_denied_identifier(&input).expect_err("the input names a denied id");
    assert_eq!(denied.token, "research_regulatory_provision");
    assert_eq!(denied.path, "$.meta.table");

    // A profile definition naming a denied identifier is refused (a key or a string value).
    let definition = json!({"sections": [{"schema": "research_mapping"}]});
    let denied =
        find_denied_identifier(&definition).expect("the profile definition names a denied id");
    assert_eq!(denied.token, "research_mapping");

    // The seeded legal profile definition is clean.
    ensure_no_denied_identifier(&legal_research_profile_definition())
        .expect("the seeded legal profile names no denied identifier");

    // Contract scan: no migration creates a denied table, no registry action is named after
    // one, and the data architecture catalogue carries no denied table.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
    let mut offenders: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(root.join("migrations")).expect("migrations dir") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("sql") {
            continue;
        }
        if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
            let lowered = name.to_ascii_lowercase().replace('-', "_");
            for token in REGULATORY_DENYLIST {
                if lowered.contains(token) {
                    offenders.push(format!("migration file {name} carries {token}"));
                }
            }
        }
        let text = std::fs::read_to_string(&path).expect("read migration");
        let lowercase = text.to_ascii_lowercase();
        for token in REGULATORY_DENYLIST {
            for needle in [
                format!("create table {token}"),
                format!("create table if not exists {token}"),
                format!("create table public.{token}"),
            ] {
                if lowercase.contains(&needle) {
                    offenders.push(format!("{}: {needle}", path.display()));
                }
            }
        }
    }
    // Source file names carry no denied identifier either (the migration and the store
    // module were renamed to `research_terminology_mapping`).
    for dir in ["crates/store/src", "crates/actions/src"] {
        for entry in std::fs::read_dir(root.join(dir)).expect("source dir") {
            let path = entry.expect("dir entry").path();
            if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                let lowered = name.to_ascii_lowercase().replace('-', "_");
                for token in REGULATORY_DENYLIST {
                    if lowered.contains(token) {
                        offenders.push(format!("source file {dir}/{name} carries {token}"));
                    }
                }
            }
        }
    }
    let actions = std::fs::read_to_string(root.join("crates/actions/src/research.rs"))
        .expect("read research actions");
    let catalogue =
        std::fs::read_to_string(root.join("docs/design/architecture/data-entities.json"))
            .expect("read the catalogue");
    for token in REGULATORY_DENYLIST {
        if actions.contains(&format!("name = \"{token}"))
            || actions.contains(&format!("\"{token}\""))
        {
            offenders.push(format!("crates/actions/src/research.rs names {token}"));
        }
        if catalogue.contains(&format!("\"table\": \"{token}\"")) {
            offenders.push(format!("data-entities.json catalogues the table {token}"));
        }
    }
    assert!(
        offenders.is_empty(),
        "the repository carries a denied canonical regulatory identifier: {offenders:?}"
    );
}

/// The terminology mapping: proposed with its mapping claim in one transaction, accepted
/// through the claim's human-only gate, immutable and tenant-scoped; invalid relation,
/// vocabulary, method and confidence are refused before any write.
#[tokio::test]
async fn a_terminology_mapping_is_proposed_accepted_and_immutable() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-legal-mapping").await;
    let other_tenant_seed = support::seed_tenant(&db.super_pool, "research-legal-other").await;
    member(&db, seeded.tenant, seeded.user).await;
    member(&db, other_tenant_seed.tenant, other_tenant_seed.user).await;
    let tenant = tenant_of(&seeded);
    let other_tenant = tenant_of(&other_tenant_seed);
    let user = seeded.user;

    let document_id = seed_document(
        &db,
        seeded.tenant,
        "Terminology note",
        Some(&"43".repeat(32)),
    )
    .await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "legal-mapping".to_owned(),
            title: "Legal mapping".to_owned(),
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
            definition: json!({"question": {"text": "which terms align"}}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    // Invalid mapping inputs are refused before any write.
    let mut bad = new_mapping(protocol_version.id, seeded.project, "C1", "S1");
    bad.relation = "identical".to_owned();
    assert!(matches!(
        mapping_propose_tx(&mut tx, tenant, &bad).await,
        Err(ResearchMappingStoreError::Invalid(_))
    ));
    let mut bad = new_mapping(protocol_version.id, seeded.project, "C1", "S1");
    bad.confidence = 1.5;
    assert!(matches!(
        mapping_propose_tx(&mut tx, tenant, &bad).await,
        Err(ResearchMappingStoreError::Invalid(_))
    ));
    let mut bad = new_mapping(protocol_version.id, seeded.project, "C1", "S1");
    bad.from_vocabulary = "  ".to_owned();
    assert!(matches!(
        mapping_propose_tx(&mut tx, tenant, &bad).await,
        Err(ResearchMappingStoreError::Invalid(_))
    ));
    let mut bad = new_mapping(protocol_version.id, seeded.project, "C1", "S1");
    bad.method = String::new();
    assert!(matches!(
        mapping_propose_tx(&mut tx, tenant, &bad).await,
        Err(ResearchMappingStoreError::Invalid(_))
    ));

    let (claim, row) = mapping_propose_tx(
        &mut tx,
        tenant,
        &new_mapping(protocol_version.id, seeded.project, "C1", "S1"),
    )
    .await
    .expect("propose the mapping");
    assert_eq!(claim.kind, "mapping");
    assert_eq!(claim.state, "proposed");
    assert_eq!(row.claim_id, claim.id);
    assert_eq!(row.relation, "exact");
    assert_eq!(row.from_vocabulary, "icd11");
    assert_eq!(row.to_vocabulary, "snomed");
    assert_eq!(row.project_id, seeded.project);
    link(&mut tx, tenant, claim.id, evidence.id, user).await;

    let view = mapping_get_tx(&mut tx, tenant, row.id)
        .await
        .expect("read the mapping");
    assert_eq!(view.claim_state, "proposed");
    assert_eq!(view.reviewer_user_id, None);
    assert_eq!(view.claim_statement, "C1 maps to S1");

    // Commit the setup: a probe transaction that references `claim.id` (its FK check) would
    // otherwise wait on this still-open transaction's uncommitted insert forever.
    tx.commit().await.expect("commit the mapping setup");

    // One mapping per mapping claim: the unique (tenant_id, claim_id) refuses a second row. A
    // unique violation aborts its transaction, so the probe runs in its own scoped transaction.
    let mut dup_tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let duplicate: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO research_terminology_mapping
             (tenant_id, project_id, claim_id, from_vocabulary, from_code, to_vocabulary, to_code,
              relation, method, confidence)
         VALUES ($1, $2, $3, 'v', 'a', 'v', 'b', 'exact', 'm', 0.5)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(claim.id)
    .fetch_one(&mut *dup_tx)
    .await;
    assert!(duplicate.is_err(), "one mapping per mapping claim");
    drop(dup_tx);

    // Accept through the claim's human-only gate: the reviewer is the accepting human.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let pending = seed_pending_approval(&db, seeded.tenant, "research.claim.accept").await;
    let decision = Decision::approve(user);
    record_decision_tx(&mut tx, tenant, pending, &decision, false)
        .await
        .expect("approve the mapping claim");
    let accepted = apply_claim_accept_tx(&mut tx, tenant, claim.id, pending, Some(user))
        .await
        .expect("accept the mapping claim");
    assert_eq!(accepted.state, "accepted");
    let view = mapping_get_tx(&mut tx, tenant, row.id)
        .await
        .expect("read the accepted mapping");
    assert_eq!(view.claim_state, "accepted");
    assert_eq!(view.reviewer_user_id, Some(user));
    assert_eq!(view.approval_id, Some(pending));

    // List filters by state and relation.
    let accepted_rows = mapping_list_tx(
        &mut tx,
        tenant,
        seeded.project,
        Some("accepted"),
        Some("exact"),
        50,
    )
    .await
    .expect("list accepted mappings");
    assert_eq!(accepted_rows.len(), 1);
    assert_eq!(accepted_rows[0].id, row.id);
    assert!(
        mapping_list_tx(&mut tx, tenant, seeded.project, Some("proposed"), None, 50)
            .await
            .expect("list proposed mappings")
            .is_empty()
    );
    assert!(
        mapping_list_tx(&mut tx, tenant, seeded.project, None, Some("broader"), 50)
            .await
            .expect("list broader mappings")
            .is_empty()
    );

    // The mapping row is immutable at the database too (runtime role: trigger refuses). Each
    // refused statement aborts its transaction, so each runs in its own scoped transaction.
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let updated =
        sqlx::query("UPDATE research_terminology_mapping SET relation = 'broader' WHERE id = $1")
            .bind(row.id)
            .execute(&mut *probe)
            .await;
    assert!(
        updated.is_err(),
        "an append-only mapping cannot be rewritten: {updated:?}"
    );
    drop(probe);
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let deleted = sqlx::query("DELETE FROM research_terminology_mapping WHERE id = $1")
        .bind(row.id)
        .execute(&mut *probe)
        .await;
    assert!(
        deleted.is_err(),
        "an append-only mapping cannot be deleted: {deleted:?}"
    );
    drop(probe);

    // RLS: another tenant cannot read the mapping.
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("other scope");
    let foreign = mapping_get_tx(&mut other_tx, other_tenant, row.id).await;
    assert!(matches!(
        foreign,
        Err(ResearchMappingStoreError::NotFound(_))
    ));

    // The project must exist in the calling tenant.
    let mut fresh = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let missing = mapping_propose_tx(
        &mut fresh,
        tenant,
        &new_mapping(protocol_version.id, Uuid::now_v7(), "C9", "S9"),
    )
    .await;
    assert!(matches!(
        missing,
        Err(ResearchMappingStoreError::NotFound("project"))
    ));
}

/// R14.3 — mappings read back by term side and by mapping claim, with their claim state and
/// reviewer; invalid pairs, states and cross-tenant reads are refused or empty.
#[tokio::test]
async fn a_mapping_is_read_by_term_and_claim_with_state() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-legal-term").await;
    let other_seed = support::seed_tenant(&db.super_pool, "research-legal-term-other").await;
    member(&db, seeded.tenant, seeded.user).await;
    member(&db, other_seed.tenant, other_seed.user).await;
    let tenant = tenant_of(&seeded);
    let other_tenant = tenant_of(&other_seed);
    let user = seeded.user;

    let document_id = seed_document(
        &db,
        seeded.tenant,
        "Terminology note",
        Some(&"44".repeat(32)),
    )
    .await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "legal-term".to_owned(),
            title: "Legal terminology".to_owned(),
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
            definition: json!({"question": {"text": "which terms align"}}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    let (first_claim, first_row) = mapping_propose_tx(
        &mut tx,
        tenant,
        &new_mapping(protocol_version.id, seeded.project, "C1", "S1"),
    )
    .await
    .expect("propose the first mapping");
    link(&mut tx, tenant, first_claim.id, evidence.id, user).await;
    let (second_claim, _second_row) = mapping_propose_tx(
        &mut tx,
        tenant,
        &new_mapping(protocol_version.id, seeded.project, "C1", "S2"),
    )
    .await
    .expect("propose the second mapping");

    // Accept the first mapping claim through the human-only gate.
    let pending = seed_pending_approval(&db, seeded.tenant, "research.claim.accept").await;
    let decision = Decision::approve(user);
    record_decision_tx(&mut tx, tenant, pending, &decision, false)
        .await
        .expect("approve the mapping claim");
    apply_claim_accept_tx(&mut tx, tenant, first_claim.id, pending, Some(user))
        .await
        .expect("accept the mapping claim");

    // By claim id: the mapping row carries the claim state and the reviewer.
    let view = mapping_get_by_claim_tx(&mut tx, tenant, first_claim.id)
        .await
        .expect("read the mapping by claim id");
    assert_eq!(view.id, first_row.id);
    assert_eq!(view.claim_state, "accepted");
    assert_eq!(view.reviewer_user_id, Some(user));
    assert!(view.reviewed_at.is_some());

    // By term side: both mappings share the from term; the to term narrows to one.
    let by_from = mapping_for_term_tx(
        &mut tx,
        tenant,
        seeded.project,
        Some("icd11"),
        Some("C1"),
        None,
        None,
        None,
        50,
    )
    .await
    .expect("from-side lookup");
    assert_eq!(by_from.len(), 2);
    let accepted_only = mapping_for_term_tx(
        &mut tx,
        tenant,
        seeded.project,
        Some("icd11"),
        Some("C1"),
        None,
        None,
        Some("accepted"),
        50,
    )
    .await
    .expect("accepted-only lookup");
    assert_eq!(accepted_only.len(), 1);
    assert_eq!(accepted_only[0].claim_id, first_claim.id);
    let by_to = mapping_for_term_tx(
        &mut tx,
        tenant,
        seeded.project,
        None,
        None,
        Some("snomed"),
        Some("S2"),
        None,
        50,
    )
    .await
    .expect("to-side lookup");
    assert_eq!(by_to.len(), 1);
    assert_eq!(by_to[0].claim_id, second_claim.id);

    // Wrong project and another tenant return nothing.
    let wrong_project = mapping_for_term_tx(
        &mut tx,
        tenant,
        Uuid::now_v7(),
        Some("icd11"),
        Some("C1"),
        None,
        None,
        None,
        50,
    )
    .await
    .expect("wrong project lookup");
    assert!(wrong_project.is_empty());
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("scope");
    let cross_tenant = mapping_for_term_tx(
        &mut other_tx,
        other_tenant,
        seeded.project,
        Some("icd11"),
        Some("C1"),
        None,
        None,
        None,
        50,
    )
    .await
    .expect("cross-tenant lookup");
    assert!(cross_tenant.is_empty());
    assert!(matches!(
        mapping_get_by_claim_tx(&mut other_tx, other_tenant, first_claim.id).await,
        Err(ResearchMappingStoreError::NotFound(_))
    ));

    // Invalid pairs and states are refused before any query.
    for (from_vocab, from_code, to_vocab, to_code, state) in [
        (Some("icd11"), None, None, None, None),
        (Some("icd11"), Some("C1"), Some("snomed"), Some("S1"), None),
        (None, None, None, None, None),
        (Some("icd11"), Some("C1"), None, None, Some("unknown")),
    ] {
        let refused = mapping_for_term_tx(
            &mut tx,
            tenant,
            seeded.project,
            from_vocab,
            from_code,
            to_vocab,
            to_code,
            state,
            50,
        )
        .await;
        assert!(
            matches!(refused, Err(ResearchMappingStoreError::Invalid(_))),
            "invalid lookup refused: {from_vocab:?} {from_code:?} {to_vocab:?} {to_code:?} {state:?}"
        );
    }
}

/// R14.3 — the legal profile carries its closed jurisdiction and authority-type vocabularies
/// (data only; no canonical regulatory table), and a mapping-kind claim that carries an
/// interpretation state above `machine_proposed` is refused while the seat is vacant.
#[tokio::test]
async fn legal_profile_vocabularies_and_mapping_kind_ceiling() {
    let definition = legal_research_profile_definition();
    let bindings = &definition["terminology_bindings"];
    for key in ["jurisdictions", "authority_types"] {
        let list = bindings[key]
            .as_array()
            .unwrap_or_else(|| panic!("{key} array"));
        assert!(!list.is_empty(), "{key} is a non-empty vocabulary");
        for entry in list {
            let text = entry.as_str().expect("a vocabulary string");
            assert!(!text.trim().is_empty(), "{key} entry is non-empty");
        }
    }
    assert!(
        find_denied_identifier(&definition).is_none(),
        "the legal profile names no denylisted regulatory identifier"
    );

    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-legal-ceiling-map").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    seed_research_organisation(&db.super_pool, "research-legal-ceiling-map")
        .await
        .expect("install the research organisation");
    seed_legal_research_profile(&db.super_pool, "research-legal-ceiling-map")
        .await
        .expect("install the legal profile");
    let document_id = seed_document(
        &db,
        seeded.tenant,
        "Regulation 2024/2",
        Some(&"45".repeat(32)),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = profile_get_by_key_tx(&mut tx, tenant, LEGAL_RESEARCH_PROFILE_KEY)
        .await
        .expect("the legal profile");
    let active = profile_active_version_tx(&mut tx, tenant, profile.id)
        .await
        .expect("active version")
        .expect("active version");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: active.id,
            pinned_by: Some(user),
        },
    )
    .await
    .expect("pin the project to the legal profile");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "legal-ceiling-map".to_owned(),
            title: "Legal ceiling".to_owned(),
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
            definition: json!({"question": {"text": "ceiling"}}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    let mut mapping_claim = new_claim("mapping", "C1 maps to S1");
    mapping_claim.protocol_version_id = Some(protocol_version.id);
    mapping_claim.assertion_basis = "expert_assertion".to_owned();
    mapping_claim.basis_text = "expert basis".to_owned();
    mapping_claim.interpretation_state = Some("non_authoritative_summary".to_owned());
    let claim = claim_propose_tx(&mut tx, tenant, &mapping_claim)
        .await
        .expect("propose the mapping-kind claim");
    link(&mut tx, tenant, claim.id, evidence.id, user).await;
    let refused = claim_accept_check_tx(&mut tx, tenant, claim.id).await;
    assert!(
        matches!(
            refused,
            Err(ResearchClaimStoreError::AboveCeiling { ref state, ref ceiling, seat_vacant: true })
                if state == "non_authoritative_summary" && ceiling == "machine_proposed"
        ),
        "a mapping-kind claim above machine_proposed is refused while the seat is vacant: {refused:?}"
    );
}

/// R3 hardening — acceptance verifies that every linked evidence row still resolves to the
/// content hash pinned at capture; a tampered target refuses both the pre-check and the gate
/// effect, while rejection of a proposed observation stays possible.
#[tokio::test]
async fn accept_refuses_evidence_that_no_longer_resolves() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-evidence-resolution").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let doc_hash = "77".repeat(32);
    let document_id = seed_document(&db, seeded.tenant, "Trial report", Some(&doc_hash)).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let evidence = capture_document_evidence(&mut tx, tenant, document_id, user).await;

    let claim = claim_propose_tx(&mut tx, tenant, &new_claim("finding", "Evidence changes."))
        .await
        .expect("propose the claim");
    link(&mut tx, tenant, claim.id, evidence.id, user).await;
    let observation = observation_propose_tx(
        &mut tx,
        tenant,
        &NewResearchObservation {
            protocol_version_id: None,
            evidence_id: evidence.id,
            subject: "intervention:telemonitoring".to_owned(),
            field: "mean_sbp_change_mmhg".to_owned(),
            value: json!(-5.2),
            supersedes_id: None,
            meta: json!({}),
            proposed_by: Some(user),
            proposed_by_kind: "user".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose the observation");

    // Before the target changes, both pre-checks admit the proposed rows.
    claim_accept_check_tx(&mut tx, tenant, claim.id)
        .await
        .expect("a resolving claim is acceptable");
    observation_accept_check_tx(&mut tx, tenant, observation.id)
        .await
        .expect("an observation over resolving evidence is acceptable");
    tx.commit().await.expect("commit");

    // Tamper the underlying document hash as the superuser: the evidence no longer resolves.
    sqlx::query("UPDATE document SET content_hash = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(document_id)
        .bind("88".repeat(32))
        .execute(&db.super_pool)
        .await
        .expect("tamper the target document");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused_claim = claim_accept_check_tx(&mut tx, tenant, claim.id).await;
    assert!(
        matches!(
            refused_claim,
            Err(ResearchClaimStoreError::UnresolvedEvidence(_))
        ),
        "the claim pre-check refuses unresolvable evidence: {refused_claim:?}"
    );
    tx.rollback().await.expect("rollback");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let pending = seed_pending_approval(&db, seeded.tenant, "research.claim.accept").await;
    let refused_apply = apply_claim_accept_tx(&mut tx, tenant, claim.id, pending, Some(user)).await;
    assert!(
        matches!(
            refused_apply,
            Err(ResearchClaimStoreError::UnresolvedEvidence(_))
        ),
        "the claim gate effect refuses unresolvable evidence: {refused_apply:?}"
    );
    tx.rollback().await.expect("rollback");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused_observation = observation_accept_check_tx(&mut tx, tenant, observation.id).await;
    assert!(
        matches!(
            refused_observation,
            Err(ResearchObservationStoreError::Invalid(_))
        ),
        "the observation pre-check refuses unresolvable evidence: {refused_observation:?}"
    );
    tx.rollback().await.expect("rollback");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let pending_observation =
        seed_pending_approval(&db, seeded.tenant, "research.observation.accept").await;
    let refused_obs_apply = apply_observation_accept_tx(
        &mut tx,
        tenant,
        observation.id,
        pending_observation,
        Some(user),
    )
    .await;
    assert!(
        matches!(
            refused_obs_apply,
            Err(ResearchObservationStoreError::Invalid(_))
        ),
        "the observation gate effect refuses unresolvable evidence: {refused_obs_apply:?}"
    );
    tx.rollback().await.expect("rollback");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rejected = observation_reject_tx(
        &mut tx,
        tenant,
        observation.id,
        Some(user),
        "stale evidence",
    )
    .await
    .expect("a proposed observation over stale evidence can still be rejected");
    assert_eq!(rejected.state, "rejected");
    tx.commit().await.expect("commit");
}

/// Research capability hardening (0270) — deleting a research profile, protocol or corpus
/// identity cannot cascade to its immutable version rows; the runtime role holds no DELETE on
/// the parent identities and the BEFORE DELETE triggers refuse the cascade for every role.
#[tokio::test]
async fn deleting_research_parents_cannot_cascade_to_immutable_versions() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-parent-delete").await;
    let tenant = tenant_of(&seeded);

    let profile_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_profile (tenant_id, key, name)
         VALUES ($1, 'immutable-parent', 'Immutable parent') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed profile");
    let profile_version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_profile_version
             (tenant_id, profile_id, version_no, definition, content_hash)
         VALUES ($1, $2, 1, '{}'::jsonb, $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(profile_id)
    .bind("11".repeat(32))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed profile version");

    let protocol_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title)
         VALUES ($1, 'immutable-parent', 'Immutable parent') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol");
    let protocol_version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash)
         VALUES ($1, $2, 1, '{}'::jsonb, $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(protocol_id)
    .bind("22".repeat(32))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol version");

    let corpus_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_corpus (tenant_id, key, title)
         VALUES ($1, 'immutable-parent', 'Immutable parent') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed corpus");
    let corpus_version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_corpus_version (tenant_id, corpus_id, version_no)
         VALUES ($1, $2, 1) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(corpus_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed corpus version");

    // Every version table refuses a direct DELETE, even as the superuser.
    for (table, id) in [
        ("research_profile_version", profile_version_id),
        ("research_protocol_version", protocol_version_id),
        ("research_corpus_version", corpus_version_id),
    ] {
        let sql = format!("DELETE FROM {table} WHERE id = $1");
        let refused = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .execute(&db.super_pool)
            .await;
        let message = format!("{refused:?}");
        assert!(
            refused.is_err() && message.contains("is refused"),
            "{table}: a version row cannot be deleted directly: {refused:?}"
        );
    }

    // Deleting each parent cannot cascade through the immutable version trigger.
    for (table, id) in [
        ("research_profile", profile_id),
        ("research_protocol", protocol_id),
        ("research_corpus", corpus_id),
    ] {
        let sql = format!("DELETE FROM {table} WHERE id = $1");
        let refused = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .execute(&db.super_pool)
            .await;
        let message = format!("{refused:?}");
        assert!(
            refused.is_err() && message.contains("is refused"),
            "{table}: deleting the parent cannot cascade to immutable versions: {refused:?}"
        );
    }

    // The runtime role holds no DELETE on the parent identities either.
    for (table, id) in [
        ("research_profile", profile_id),
        ("research_protocol", protocol_id),
        ("research_corpus", corpus_id),
    ] {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let sql = format!("DELETE FROM {table} WHERE tenant_id = $1 AND id = $2");
        let refused = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(seeded.tenant)
            .bind(id)
            .execute(&mut *tx)
            .await;
        assert!(
            refused.is_err(),
            "{table}: the runtime role cannot delete a research parent: {refused:?}"
        );
        tx.rollback().await.expect("rollback");
    }
}
