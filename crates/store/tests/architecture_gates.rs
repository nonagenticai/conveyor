//! The tranche-4 architecture residuals (v1-p81-1/2/3; T9 · SPEC_V2 §8.1).
//!
//! The phase gate reads the adopted profile and falls back to the standard's mandatory rows;
//! Phase G is a real gate (live delivery contract + compliance review + waiver when the review
//! is non-conformant); an adopted profile is immutable and its adoption cites a real board
//! decision.
//!
//! `cargo test -p conveyor-store --test architecture_gates`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::architecture::{self, ArchitectureRule, ArchitectureStoreError, NewProfile};
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    project: Uuid,
    reviewer: Uuid,
}

async fn fixture(db: &support::TestDb, phases: &[(&str, i64)]) -> Fixture {
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ($1, 'Architecture gates') RETURNING id",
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
         VALUES ($1, $2, 'Architecture project', 'active') RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the project");
    // The phase nodes the gates advance over. Only the requested node is created per test, so
    // it is the first (and only) open phase and the order check passes by construction.
    for (code, position) in phases {
        sqlx::query(
            "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status, meta)
             VALUES ($1, $2, $3, 'phase', $4, 'open', $5)",
        )
        .bind(tenant_id)
        .bind(project)
        .bind(position)
        .bind(format!("Phase {}", code.to_uppercase()))
        .bind(json!({ "phase_code": code }))
        .execute(&db.super_pool)
        .await
        .expect("insert the phase node");
    }
    // The starter standard: phases preliminary–f carry their mandatory rows.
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

async fn upsert(
    db: &support::TestDb,
    f: &Fixture,
    key: &str,
    requirements: serde_json::Value,
) -> Result<architecture::ProfileRecord, ArchitectureStoreError> {
    upsert_with_contract_kinds(db, f, key, requirements, json!({})).await
}

async fn upsert_with_contract_kinds(
    db: &support::TestDb,
    f: &Fixture,
    key: &str,
    requirements: serde_json::Value,
    contract_kinds: serde_json::Value,
) -> Result<architecture::ProfileRecord, ArchitectureStoreError> {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let result = architecture::upsert_profile_tx(
        &mut tx,
        f.tenant,
        &NewProfile {
            key: key.to_owned(),
            name: format!("Profile {key}"),
            phase_set: json!({}),
            artifact_requirements: requirements,
            contract_kinds,
        },
    )
    .await;
    if result.is_ok() {
        tx.commit().await.expect("commit the profile");
    } else {
        tx.rollback().await.expect("rollback the profile");
    }
    result
}

async fn adopt(
    db: &support::TestDb,
    f: &Fixture,
    profile: &architecture::ProfileRecord,
    decision: Uuid,
) -> Result<architecture::ProfileRecord, ArchitectureStoreError> {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let result =
        architecture::adopt_profile_tx(&mut tx, f.tenant, profile.id, profile.version, decision)
            .await;
    if result.is_ok() {
        tx.commit().await.expect("commit the adoption");
    } else {
        tx.rollback().await.expect("rollback the adoption");
    }
    result
}

/// An approved architecture-board decision about this profile, recorded by an active,
/// non-stub architecture board.
async fn board_decision(db: &support::TestDb, f: &Fixture, profile: Uuid) -> Uuid {
    let body: Uuid = sqlx::query_scalar(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, status)
         VALUES ($1, 'architecture_board', $2, 'Architecture Board',
                 'Adopt the ADM profile', 'P0 programme board', $3, $4, 'active')
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(format!("gate-board-{}", Uuid::now_v7().simple()))
    .bind(json!({ "approval": "profiles" }))
    .bind(json!([{ "role": "chief architect" }]))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the active board");
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'architecture_board', 'architecture_board', 'approved', 1, $2)
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(json!({
        "body_id": body,
        "subject_kind": "adm_profile",
        "subject_id": profile.to_string(),
    }))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the board decision")
}

/// An approved `architecture.phases_advance` approval for this project and phase.
async fn phase_advance_approval(db: &support::TestDb, f: &Fixture, phase: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval
            (tenant_id, project_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, $2, 'architecture.phases_advance', 'architecture', 'approved', 1, $3)
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .bind(json!({
        "proposed_input": {
            "project_id": f.project.to_string(),
            "phase_code": phase,
        }
    }))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the phase-advance approval")
}

async fn advance(
    db: &support::TestDb,
    f: &Fixture,
    phase: &str,
    profile_key: Option<&str>,
) -> Result<architecture::PhaseAdvance, ArchitectureStoreError> {
    let approval = phase_advance_approval(db, f, phase).await;
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let result = architecture::advance_phase_tx(
        &mut tx,
        f.tenant,
        f.project,
        phase,
        profile_key,
        Some(approval),
    )
    .await;
    if result.is_ok() {
        tx.commit().await.expect("commit the advance");
    } else {
        tx.rollback().await.expect("rollback the advance");
    }
    result
}

/// An approved artefact of the standard's mandatory type for `phase`.
async fn approve_standard_artifact(
    db: &support::TestDb,
    f: &Fixture,
    phase: &str,
    key: &str,
) -> Uuid {
    let (type_id, plateau, kind): (Uuid, String, String) = sqlx::query_as(
        "SELECT id, plateau, artifact_kind FROM artifact_type
          WHERE tenant_id = $1 AND key = $2 AND phase_code = $3 LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .bind(key)
    .bind(phase)
    .fetch_one(&db.super_pool)
    .await
    .expect("the standard type");
    sqlx::query_scalar(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind,
             title, status, reviewer_id, reviewed_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'approved', $8, now())
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .bind(type_id)
    .bind(phase)
    .bind(plateau)
    .bind(kind)
    .bind(format!("{key} ({phase})"))
    .bind(f.reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the approved artefact")
}

/// The lane's standard carries a Phase-G `compliance_review` artefact row, so a G advance
/// needs that approved artefact before the design gate itself is evaluated.
async fn approve_compliance_review_artifact(db: &support::TestDb, f: &Fixture) {
    sqlx::query(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind,
              title, status, author_id)
         SELECT $1, $2, t.id, 'g', t.plateau, 'catalog',
                'Phase G compliance review', 'approved', $3
           FROM artifact_type t
          WHERE t.tenant_id = $1 AND t.key = 'compliance_review'
          LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .bind(f.reviewer)
    .execute(&db.super_pool)
    .await
    .expect("approve the Phase-G compliance-review artefact");
}

async fn live_contract(db: &support::TestDb, f: &Fixture) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO architecture_contract (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'delivery_contract', 'g', 'The delivery contract', 'live')
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the live delivery contract")
}

async fn statement_of_intent(db: &support::TestDb, f: &Fixture, status: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO architecture_contract (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'statement_of_intent', 'g', 'The statement of intent', $3)
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .bind(status)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a statement of intent")
}

async fn compliance_review(db: &support::TestDb, f: &Fixture, contract: Uuid, level: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO architecture_compliance_review
            (tenant_id, project_id, contract_id, level, reviewed_by)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .bind(contract)
    .bind(level)
    .bind(f.reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the compliance review")
}

async fn active_waiver(db: &support::TestDb, f: &Fixture, review: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO architecture_waiver
            (tenant_id, review_id, owner_user_id, reason, reassessment_at)
         VALUES ($1, $2, $3, 'The deviation is accepted until the reassessment',
                 now() + interval '30 days')
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(review)
    .bind(f.reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the waiver")
}

/// v1-p81-1: a named draft is refused; an absent phase key falls back to the standard's
/// mandatory rows, so a phase cannot close on nothing.
#[tokio::test]
async fn a_phase_closes_on_the_adopted_profile_or_the_standard() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[("a", 1)]).await;

    // A caller-named draft is not an authority.
    upsert(
        &db,
        &f,
        "draft",
        json!({ "a": { "psa": ["stakeholder_map"] } }),
    )
    .await
    .expect("insert the draft");
    let refused = advance(&db, &f, "a", Some("draft")).await;
    assert!(
        matches!(
            refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::ProfileNotAdopted
            ))
        ),
        "a draft profile cannot gate a phase: {refused:?}"
    );

    // An adopted profile that does not name phase A: the standard's mandatory set applies.
    let profile = upsert(&db, &f, "adopted", json!({}))
        .await
        .expect("insert the adopted draft");
    let decision = board_decision(&db, &f, profile.id).await;
    adopt(&db, &f, &profile, decision)
        .await
        .expect("adopt the profile");
    let refused = advance(&db, &f, "a", None).await;
    assert!(
        matches!(
            &refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::MissingMandatory(_)
            ))
        ),
        "the standard's mandatory artefact is required: {refused:?}"
    );

    // Every mandatory artefact of phase A's plateau is approved: the phase closes.
    for key in [
        "stakeholder_map",
        "driver_goal_objective",
        "requirements_catalog",
        "solution_concept",
    ] {
        approve_standard_artifact(&db, &f, "a", key).await;
    }
    let advanced = advance(&db, &f, "a", None).await;
    assert!(
        advanced.is_ok(),
        "the adopted profile plus the standard closes phase A: {advanced:?}"
    );
}

/// v1-p81-2: Phase G needs the live contract, its compliance review and — for a
/// non-conformant review — an active waiver.
#[tokio::test]
async fn phase_g_needs_the_contract_the_review_and_a_waiver() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[("g", 7)]).await;
    approve_compliance_review_artifact(&db, &f).await;

    let refused = advance(&db, &f, "g", None).await;
    assert!(
        matches!(
            refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::DesignContractMissing
            ))
        ),
        "phase G without a live delivery contract is refused: {refused:?}"
    );

    let contract = live_contract(&db, &f).await;
    let refused = advance(&db, &f, "g", None).await;
    assert!(
        matches!(
            refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::ComplianceReviewMissing
            ))
        ),
        "phase G without a compliance review is refused: {refused:?}"
    );

    let review = compliance_review(&db, &f, contract, "non_conformant").await;
    let refused = advance(&db, &f, "g", None).await;
    assert!(
        matches!(
            refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::ComplianceWaiverMissing
            ))
        ),
        "a non-conformant review needs an active waiver: {refused:?}"
    );

    active_waiver(&db, &f, review).await;
    let refused = advance(&db, &f, "g", None).await;
    assert!(
        matches!(
            refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::StatementOfIntentMissing
            ))
        ),
        "phase G without a live statement of intent is refused: {refused:?}"
    );

    // An unlive Statement of Intent does not satisfy the gate; the live one does.
    statement_of_intent(&db, &f, "draft").await;
    let refused = advance(&db, &f, "g", None).await;
    assert!(
        matches!(
            refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::StatementOfIntentMissing
            ))
        ),
        "a draft statement of intent does not close phase G: {refused:?}"
    );
    statement_of_intent(&db, &f, "live").await;
    let advanced = advance(&db, &f, "g", None).await;
    assert!(
        advanced.is_ok(),
        "the live delivery contract, the review, the waiver and the live SoI close phase G: {advanced:?}"
    );
}

/// #3153 P2: the live profile maps Phase G to `statement_of_intent`; when the Statement of
/// Intent is missing or unlive the phase advance refuses with `StatementOfIntentMissing`
/// (`architecture_soi_missing`), never the profile's `ContractNotLive("statement_of_intent")`.
#[tokio::test]
async fn phase_g_profile_soi_missing_refuses_as_statement_of_intent_missing() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[("g", 7)]).await;
    approve_compliance_review_artifact(&db, &f).await;

    let profile = upsert_with_contract_kinds(
        &db,
        &f,
        "live-mapping",
        json!({}),
        json!({ "g": "statement_of_intent" }),
    )
    .await
    .expect("insert the profile mapping g -> statement_of_intent");
    let decision = board_decision(&db, &f, profile.id).await;
    adopt(&db, &f, &profile, decision)
        .await
        .expect("adopt the profile");

    // The design gate's other conditions hold: live delivery contract, its review, and an
    // active waiver for the non-conformant verdict. Only the SoI is missing.
    let contract = live_contract(&db, &f).await;
    let review = compliance_review(&db, &f, contract, "non_conformant").await;
    active_waiver(&db, &f, review).await;

    let refused = advance(&db, &f, "g", Some("live-mapping")).await;
    assert!(
        matches!(
            refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::StatementOfIntentMissing
            ))
        ),
        "the live profile's g contract_kinds check must not shadow the SoI refusal: {refused:?}"
    );

    // A draft SoI is still unlive: the refusal stays StatementOfIntentMissing.
    statement_of_intent(&db, &f, "draft").await;
    let refused = advance(&db, &f, "g", Some("live-mapping")).await;
    assert!(
        matches!(
            refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::StatementOfIntentMissing
            ))
        ),
        "a draft SoI under the profile mapping refuses as StatementOfIntentMissing: {refused:?}"
    );

    // A live SoI satisfies both the Phase-G gate and the profile's required-kind check.
    statement_of_intent(&db, &f, "live").await;
    let advanced = advance(&db, &f, "g", Some("live-mapping")).await;
    assert!(
        advanced.is_ok(),
        "the live profile plus a live SoI closes phase G: {advanced:?}"
    );
}

/// v1-p81-3: an adopted profile is immutable, and an adoption cites an approved board decision
/// about that profile.
#[tokio::test]
async fn an_adopted_profile_is_immutable_and_adoption_needs_its_decision() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[("a", 1)]).await;

    let profile = upsert(&db, &f, "p3", json!({}))
        .await
        .expect("insert the draft");
    let refused = adopt(&db, &f, &profile, Uuid::now_v7()).await;
    assert!(
        matches!(refused, Err(ArchitectureStoreError::Conflict { .. })),
        "a random approval id is not an adoption decision: {refused:?}"
    );

    let decision = board_decision(&db, &f, profile.id).await;
    adopt(&db, &f, &profile, decision)
        .await
        .expect("the real board decision adopts the profile");

    let refused = upsert(
        &db,
        &f,
        "p3",
        json!({ "a": { "psa": ["stakeholder_map"] } }),
    )
    .await;
    assert!(
        matches!(refused, Err(ArchitectureStoreError::Conflict { .. })),
        "an adopted profile cannot be rewritten: {refused:?}"
    );
}

/// #1090: the standard carries SPEC_V2 §8.1's Phase C data/application set, non-mandatory
/// until the rework evidence exists.
#[tokio::test]
async fn the_phase_c_catalogue_is_seeded() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[]).await;
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let standard = architecture::list_standard_tx(&mut tx, f.tenant)
        .await
        .expect("read the standard");
    tx.commit().await.expect("commit the read");

    const EXPECTED: [&str; 16] = [
        "data_entity_business_function",
        "application_data",
        "conceptual_data",
        "logical_data",
        "data_dissemination",
        "application_portfolio",
        "interface_catalog",
        "application_organization",
        "role_application",
        "application_function",
        "application_interaction",
        "application_communication",
        "application_use_case",
        "process_application_realization",
        "application_migration",
        "software_distribution",
    ];
    for key in EXPECTED {
        let row = standard
            .iter()
            .find(|row| row.key == key)
            .unwrap_or_else(|| panic!("the standard is missing {key}"));
        assert_eq!(row.phase_code, "c", "{key} is not a Phase C artefact");
        assert_eq!(row.plateau, "hld", "{key} is not an HLD artefact");
        assert!(
            !row.mandatory,
            "{key} must stay non-mandatory until the rework evidence exists"
        );
    }
}

/// #1090: migration 0117 backfills an existing tenant and is idempotent — applying it twice
/// restores one row per key.
#[tokio::test]
async fn migration_0117_is_idempotent() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[]).await;
    // The fixture's seed already carries the new rows; delete them so the migration's backfill
    // path is what the assertion measures, not the seed path.
    sqlx::query(
        "DELETE FROM artifact_type
          WHERE tenant_id = $1 AND phase_code = 'c' AND mandatory = false",
    )
    .bind(f.tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("clear the seeded Phase C rows");

    const MIGRATION: &str = include_str!("../../../migrations/0117_phase_c_artifacts.sql");
    sqlx::raw_sql(MIGRATION)
        .execute(&db.super_pool)
        .await
        .expect("apply 0117 the first time");
    sqlx::raw_sql(MIGRATION)
        .execute(&db.super_pool)
        .await
        .expect("apply 0117 the second time");

    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM artifact_type
          WHERE tenant_id = $1 AND phase_code = 'c' AND mandatory = false",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count the backfilled keys");
    assert_eq!(count, 16, "0117 did not restore the full Phase C set");
    let conceptual: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM artifact_type
          WHERE tenant_id = $1 AND key = 'conceptual_data'
            AND phase_code = 'c' AND plateau = 'hld'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count the seeded key");
    assert_eq!(conceptual, 1, "0117 is not idempotent");
}

/// #1103: the standard carries the Phase B notation types the UML and BPMN skills consume,
/// non-mandatory so no live phase gate grows.
#[tokio::test]
async fn the_phase_b_notation_types_are_seeded() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[]).await;
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let standard = architecture::list_standard_tx(&mut tx, f.tenant)
        .await
        .expect("read the standard");
    tx.commit().await.expect("commit the read");

    for (key, name) in [
        ("business_use_case", "Business Use Case Diagram"),
        ("process_flow", "Process Flow Diagram"),
    ] {
        let row = standard
            .iter()
            .find(|row| row.key == key)
            .unwrap_or_else(|| panic!("the standard is missing {key}"));
        assert_eq!(row.name, name, "{key} has the wrong display name");
        assert_eq!(row.artifact_kind, "diagram", "{key} is not a diagram");
        assert_eq!(row.phase_code, "b", "{key} is not a Phase B artefact");
        assert_eq!(row.plateau, "hld", "{key} is not an HLD artefact");
        assert!(
            !row.mandatory,
            "{key} must stay non-mandatory so no live phase gate grows"
        );
    }
}

/// #1103: migration 0118 backfills an existing tenant and is idempotent — applying it twice
/// restores one row per key.
#[tokio::test]
async fn migration_0118_phase_b_is_idempotent() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[]).await;
    sqlx::query(
        "DELETE FROM artifact_type
          WHERE tenant_id = $1 AND key IN ('business_use_case', 'process_flow')
            AND phase_code = 'b' AND plateau = 'hld'",
    )
    .bind(f.tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("clear the seeded Phase B rows");

    const MIGRATION: &str = include_str!("../../../migrations/0118_phase_b_notation_artifacts.sql");
    sqlx::raw_sql(MIGRATION)
        .execute(&db.super_pool)
        .await
        .expect("apply 0118 the first time");
    sqlx::raw_sql(MIGRATION)
        .execute(&db.super_pool)
        .await
        .expect("apply 0118 the second time");

    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM artifact_type
          WHERE tenant_id = $1 AND key IN ('business_use_case', 'process_flow')
            AND phase_code = 'b' AND plateau = 'hld'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count the backfilled keys");
    assert_eq!(count, 2, "0118 did not restore both Phase B types");

    let process_flow: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM artifact_type
          WHERE tenant_id = $1 AND key = 'process_flow'
            AND phase_code = 'b' AND plateau = 'hld'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count the seeded key");
    assert_eq!(process_flow, 1, "0118 is not idempotent");
}

/// conveyor#2014: the standard carries the UML class and sequence diagram types, non-mandatory
/// at C/HLD so no live phase gate grows.
///
/// @verify=UMLKEYS.1 — the catalogue seed (and migration 0168, tested below) restores the two
/// keys for a tenant, with the C/HLD, non-mandatory shape the standard declares.
/// @verify=UMLKEYS.2 — the modelling lists: `scripts/ci/check-modelling-skills.py --all` reads
/// the seeded keys and the skills' owning tables (run at the PR head).
/// @verify=UMLKEYS.3 — the BLOG register check: `scripts/model-artefacts.py --check --project
/// BLOG-PROGRAMME` (run at the PR head).
/// @verify=UMLKEYS.4 — the two models' shapes (5 classes/4 associations, 8 lifelines/7 messages)
/// are asserted by that same check and visible in this PR's restored model files.
/// @verify=UMLKEYS.5 — the register and standards surfaces:
/// `scripts/ci/tests/blog_programme_register.sh`, `scripts/check-registry-invariants.py`,
/// `check-output-standard.py` and `check-standards-served.py` (the last in the design-pack job).
#[tokio::test]
async fn the_uml_class_and_sequence_types_are_seeded() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[]).await;
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let standard = architecture::list_standard_tx(&mut tx, f.tenant)
        .await
        .expect("read the standard");
    tx.commit().await.expect("commit the read");

    for (key, name) in [
        ("class_diagram", "Class Diagram"),
        ("sequence_diagram", "Sequence Diagram"),
    ] {
        let row = standard
            .iter()
            .find(|row| row.key == key)
            .unwrap_or_else(|| panic!("the standard is missing {key}"));
        assert_eq!(row.name, name, "{key} has the wrong display name");
        assert_eq!(row.artifact_kind, "diagram", "{key} is not a diagram");
        assert_eq!(row.phase_code, "c", "{key} is not a Phase C artefact");
        assert_eq!(row.plateau, "hld", "{key} is not an HLD artefact");
        assert!(
            !row.mandatory,
            "{key} must stay non-mandatory so no live phase gate grows"
        );
    }
}

/// conveyor#2014: migration 0168 backfills an existing tenant and is idempotent — applying it
/// twice restores one row per key.
#[tokio::test]
async fn migration_0168_uml_class_and_sequence_is_idempotent() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[]).await;
    // The fixture's seed already carries the new rows; delete them so the migration's backfill
    // path is what the assertion measures, not the seed path.
    sqlx::query(
        "DELETE FROM artifact_type
          WHERE tenant_id = $1 AND key IN ('class_diagram', 'sequence_diagram')
            AND phase_code = 'c' AND plateau = 'hld'",
    )
    .bind(f.tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("clear the seeded UML diagram rows");

    const MIGRATION: &str =
        include_str!("../../../migrations/0168_uml_class_sequence_artifacts.sql");
    sqlx::raw_sql(MIGRATION)
        .execute(&db.super_pool)
        .await
        .expect("apply 0168 the first time");
    sqlx::raw_sql(MIGRATION)
        .execute(&db.super_pool)
        .await
        .expect("apply 0168 the second time");

    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM artifact_type
          WHERE tenant_id = $1 AND key IN ('class_diagram', 'sequence_diagram')
            AND phase_code = 'c' AND plateau = 'hld'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count the backfilled keys");
    assert_eq!(count, 2, "0168 did not restore both UML diagram types");

    let class_diagram: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM artifact_type
          WHERE tenant_id = $1 AND key = 'class_diagram'
            AND phase_code = 'c' AND plateau = 'hld'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count the seeded key");
    assert_eq!(class_diagram, 1, "0168 is not idempotent");
}

/// ADMP2.1 — an approved principles catalogue cites an approved architecture-board decision
/// naming it (subject_kind `artifact`, subject_id the artefact, recorded by an active non-stub
/// board), and approval validates a cited decision.
#[tokio::test]
async fn principles_catalog_needs_a_subject_bound_board_decision() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[]).await;
    let type_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM artifact_type
          WHERE tenant_id = $1 AND key = 'principles_catalog'
            AND phase_code = 'preliminary'
          ORDER BY plateau LIMIT 1",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("a principles_catalog type");
    let approved_id: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind,
             title, status)
         VALUES ($1, $2, $3, 'preliminary', 'psa', 'principles_catalog', 'PF-1', 'approved')
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .bind(type_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert an approved principles catalogue");

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let missing = architecture::principles_catalogs_missing_board_decision_tx(&mut tx, f.tenant)
        .await
        .expect("read missing decisions");
    assert_eq!(
        missing,
        vec![approved_id],
        "an unbound approved catalogue must be reported"
    );

    // An approval recorded by a stub board does not satisfy the rule.
    let stub: Uuid = sqlx::query_scalar(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, status)
         VALUES ($1, 'architecture_board', 'stub-board', 'Stub Board', 'Decides',
                 '', '{}'::jsonb, '[]'::jsonb, 'active')
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert a stub board");
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'architecture_board', 'architecture_board', 'approved', 1, $2)",
    )
    .bind(f.tenant.as_uuid())
    .bind(json!({
        "body_id": stub,
        "subject_kind": "artifact",
        "subject_id": approved_id.to_string(),
    }))
    .execute(&mut *tx)
    .await
    .expect("insert the stub decision");
    let missing = architecture::principles_catalogs_missing_board_decision_tx(&mut tx, f.tenant)
        .await
        .expect("read missing decisions");
    assert_eq!(
        missing,
        vec![approved_id],
        "a stub board's decision must not count"
    );

    // A complete active board's approved decision naming the artefact satisfies it.
    let body: Uuid = sqlx::query_scalar(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, status)
         VALUES ($1, 'architecture_board', 'conveyor-architecture-board',
                 'Conveyor Architecture Board', 'Governs the architecture', 'Programme owner',
                 $2, $3, 'active')
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(json!({ "approves": ["principles_catalog"] }))
    .bind(json!([{ "role": "chief architect" }]))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the complete board");
    let decision: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'architecture_board', 'architecture_board', 'approved', 1, $2)
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(json!({
        "body_id": body,
        "subject_kind": "artifact",
        "subject_id": approved_id.to_string(),
    }))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the subject-bound decision");
    let missing = architecture::principles_catalogs_missing_board_decision_tx(&mut tx, f.tenant)
        .await
        .expect("read missing decisions");
    assert!(
        missing.is_empty(),
        "the subject-bound decision did not satisfy: {missing:?}"
    );

    // Approving a principles catalogue with a decision about something else is refused.
    let draft: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind,
             title, status)
         VALUES ($1, $2, $3, 'preliminary', 'psa', 'principles_catalog', 'PF-1 draft', 'draft')
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .bind(type_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert a draft principles catalogue");
    let refused =
        architecture::approve_artifact_tx(&mut tx, f.tenant, draft, 1, f.reviewer, Some(decision))
            .await;
    assert!(
        matches!(
            refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::ArtifactBoardDecisionRequired
            ))
        ),
        "a decision about another artefact approved the catalogue: {refused:?}"
    );
    tx.rollback().await.expect("rollback");
}

/// A cancelled earlier phase node blocks a later phase's advance, exactly as it blocks the
/// snapshot's phase_progress: only an accepted earlier node lets a later phase advance.
#[tokio::test]
async fn a_cancelled_earlier_phase_node_blocks_advance() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db, &[("preliminary", 0), ("a", 1), ("b", 2)]).await;
    sqlx::query(
        "UPDATE wbs_node SET status = 'cancelled'
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = 'preliminary'",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .execute(&db.super_pool)
    .await
    .expect("cancel the Preliminary phase node");
    let profile = upsert(&db, &f, "adopted", json!({}))
        .await
        .expect("insert the adopted draft");
    let decision = board_decision(&db, &f, profile.id).await;
    adopt(&db, &f, &profile, decision)
        .await
        .expect("adopt the profile");
    approve_standard_artifact(&db, &f, "b", "business_capability_map").await;

    let refused = advance(&db, &f, "b", None).await;
    assert!(
        matches!(
            &refused,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::PhaseOutOfOrder { current, .. }
            )) if current == "preliminary"
        ),
        "a cancelled earlier phase did not block the advance: {refused:?}"
    );
    let b_status: String = sqlx::query_scalar(
        "SELECT status FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = 'b'",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the b node");
    assert_eq!(b_status, "open", "a refused advance must leave b open");
}
