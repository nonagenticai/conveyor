//! R9-A of the research capability (conveyor#3423): the `strategy_claim` consumer link to
//! accepted research claims and evidence.
//!
//! `cargo test -p conveyor-store --test integration research_consumers`.
//!
//! The vantage points are the store's: fixtures run as the superuser (the positive control) and
//! every behaviour under test — citation validation, the accepted-only rule, the insert guard,
//! append-only immutability and RLS — runs as `conveyor_runtime` in a tenant-scoped
//! transaction.
//!
//! @verify=R9.3 a strategy claim citing an unaccepted research claim is refused (and no citation
//! is written); an accepted research claim and its linked evidence cite, an evidence row not
//! linked to the claim is refused and a later supersession is visible to the consumer.

use crate::support;

use conveyor_domain::{Decision, TenantId};
use conveyor_store::approval::record_decision_tx;
use conveyor_store::begin_scoped;
use conveyor_store::research_claim::{
    NewClaimEvidenceLink, NewResearchClaim, apply_claim_accept_tx, apply_claim_supersede_tx,
    claim_link_evidence_tx, claim_propose_tx, claim_reject_tx,
};
use conveyor_store::research_evidence::{NewResearchEvidence, evidence_capture_tx};
use conveyor_store::strategy_research::NewStrategyResearchCite;
use conveyor_store::strategy_research::{
    StrategyResearchStoreError, cite_research_tx, ensure_accepted_tx, list_by_research_claim_tx,
    list_by_strategy_claim_tx, list_strategy_claims_by_research_claim_tx,
    validate_research_cites_tx,
};
use serde_json::json;
use sqlx::{PgConnection, PgPool};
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

/// A strategy set and one draft strategy claim citing `document_id`, seeded as the superuser.
async fn seed_strategy_claim(pool: &PgPool, tenant: Uuid, document_id: Uuid) -> Uuid {
    let set_id: Uuid = sqlx::query_scalar(
        "INSERT INTO strategy_set (tenant_id, subject, title, document_id)
         VALUES ($1, 'conveyor', 'Strategy', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(document_id)
    .fetch_one(pool)
    .await
    .expect("seed strategy set");
    sqlx::query_scalar(
        "INSERT INTO strategy_claim (tenant_id, strategy_set_id, text, source_document_id)
         VALUES ($1, $2, 'The market is growing.', $3) RETURNING id",
    )
    .bind(tenant)
    .bind(set_id)
    .bind(document_id)
    .fetch_one(pool)
    .await
    .expect("seed strategy claim")
}

/// One pending approval row on a gate, seeded as the superuser.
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
async fn capture_evidence(
    tx: &mut PgConnection,
    tenant: TenantId,
    document_id: Uuid,
    locator: &str,
    actor: Uuid,
) -> Uuid {
    evidence_capture_tx(
        tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: locator.to_owned(),
            selector: json!({"page": 1}),
            quote: "Demand rose twelve percent.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(actor),
        },
    )
    .await
    .expect("capture the evidence")
    .id
}

/// Link one evidence row to a proposed claim.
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

/// Propose a claim with one linked evidence row and accept it through its approval.
async fn accepted_claim(
    db: &support::TestDb,
    tx: &mut PgConnection,
    tenant: TenantId,
    tenant_id: Uuid,
    document_id: Uuid,
    statement: &str,
    actor: Uuid,
) -> (Uuid, Uuid) {
    let proposed = claim_propose_tx(tx, tenant, &new_claim("finding", statement))
        .await
        .expect("propose the research claim");
    let evidence_id = capture_evidence(tx, tenant, document_id, "p. 1", actor).await;
    link(tx, tenant, proposed.id, evidence_id, actor).await;
    let pending = seed_pending_approval(db, tenant_id, "research.claim.accept").await;
    let decision = Decision::approve(actor);
    record_decision_tx(tx, tenant, pending, &decision, false)
        .await
        .expect("decision");
    let accepted = apply_claim_accept_tx(tx, tenant, proposed.id, pending, Some(actor))
        .await
        .expect("accept the research claim");
    assert_eq!(accepted.state, "accepted");
    (proposed.id, evidence_id)
}

fn cite(
    claim_id: Uuid,
    evidence_id: Option<Uuid>,
    relation: Option<&str>,
) -> NewStrategyResearchCite {
    NewStrategyResearchCite {
        research_claim_id: claim_id,
        research_evidence_id: evidence_id,
        relation: relation.map(str::to_owned),
    }
}

/// R9.3 — citing an unaccepted research claim is refused (proposed, rejected or superseded);
/// citing an accepted claim and its linked evidence succeeds, and the citation records the
/// claim's current state.
#[tokio::test]
async fn a_strategy_claim_cites_only_accepted_research_claims() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-consumer").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let document_id = seed_document(&db, seeded.tenant, "Market report", &"51".repeat(32)).await;
    let strategy_claim_id = seed_strategy_claim(&db.super_pool, seeded.tenant, document_id).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    // A proposed research claim cannot be cited.
    let proposed = claim_propose_tx(&mut tx, tenant, &new_claim("finding", "Demand rose."))
        .await
        .expect("propose");
    let refused = cite_research_tx(
        &mut tx,
        tenant,
        strategy_claim_id,
        Some(user),
        &[cite(proposed.id, None, None)],
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(StrategyResearchStoreError::ClaimNotAccepted { claim_id, ref state })
                if claim_id == proposed.id && state == "proposed"
        ),
        "a proposed research claim is refused: {refused:?}"
    );
    let links: i64 =
        sqlx::query_scalar("SELECT count(*) FROM strategy_claim_research WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&mut *tx)
            .await
            .expect("count links");
    assert_eq!(links, 0, "a refused citation writes nothing");

    // A rejected research claim cannot be cited either.
    claim_reject_tx(&mut tx, tenant, proposed.id, Some(user), "off-topic")
        .await
        .expect("reject");
    let refused = cite_research_tx(
        &mut tx,
        tenant,
        strategy_claim_id,
        Some(user),
        &[cite(proposed.id, None, None)],
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(StrategyResearchStoreError::ClaimNotAccepted { ref state, .. })
                if state == "rejected"
        ),
        "a rejected research claim is refused: {refused:?}"
    );

    // An accepted claim cites, with and without its linked evidence.
    let (accepted_id, evidence_id) = accepted_claim(
        &db,
        &mut tx,
        tenant,
        seeded.tenant,
        document_id,
        "Demand rose twelve percent.",
        user,
    )
    .await;
    cite_research_tx(
        &mut tx,
        tenant,
        strategy_claim_id,
        Some(user),
        &[
            cite(accepted_id, Some(evidence_id), Some("supports")),
            cite(accepted_id, None, None),
        ],
    )
    .await
    .expect("an accepted claim and its evidence cite");

    let listed = list_by_strategy_claim_tx(&mut tx, tenant, strategy_claim_id)
        .await
        .expect("list citations");
    assert_eq!(listed.len(), 2);
    assert!(
        listed
            .iter()
            .all(|row| row.research_claim_state == "accepted")
    );
    assert!(
        listed
            .iter()
            .any(|row| row.research_evidence_id == Some(evidence_id) && row.relation == "supports")
    );
    assert!(
        listed
            .iter()
            .any(|row| row.research_evidence_id.is_none() && row.relation == "supports")
    );
    let reverse = list_by_research_claim_tx(&mut tx, tenant, accepted_id)
        .await
        .expect("reverse lookup");
    assert_eq!(reverse.len(), 2);

    // An evidence row not linked to the named claim is refused.
    let other_evidence = capture_evidence(&mut tx, tenant, document_id, "p. 9", user).await;
    let refused = validate_research_cites_tx(
        &mut tx,
        tenant,
        &[cite(accepted_id, Some(other_evidence), None)],
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(StrategyResearchStoreError::EvidenceNotLinked { claim_id, evidence_id })
                if claim_id == accepted_id && evidence_id == other_evidence
        ),
        "an unlinked evidence row is refused: {refused:?}"
    );

    // A relation outside the vocabulary and a duplicate citation are refused.
    let bad_relation = validate_research_cites_tx(
        &mut tx,
        tenant,
        &[cite(accepted_id, None, Some("disagrees"))],
    )
    .await;
    assert!(matches!(
        bad_relation,
        Err(StrategyResearchStoreError::Invalid(_))
    ));
    let duplicate = validate_research_cites_tx(
        &mut tx,
        tenant,
        &[cite(accepted_id, None, None), cite(accepted_id, None, None)],
    )
    .await;
    assert!(matches!(
        duplicate,
        Err(StrategyResearchStoreError::Invalid(_))
    ));

    // A claim in a research claim of another tenant is not found.
    let other = support::seed_tenant(&db.super_pool, "research-consumer-other").await;
    let other_document = seed_document(&db, other.tenant, "Other report", &"52".repeat(32)).await;
    let other_strategy_claim =
        seed_strategy_claim(&db.super_pool, other.tenant, other_document).await;
    let other_tenant = tenant_of(&other);
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("scope");
    let refused = cite_research_tx(
        &mut other_tx,
        other_tenant,
        other_strategy_claim,
        Some(other.user),
        &[cite(accepted_id, None, None)],
    )
    .await;
    assert!(
        matches!(refused, Err(StrategyResearchStoreError::NotFound(_))),
        "a cross-tenant research claim is invisible: {refused:?}"
    );
    let visible: i64 =
        sqlx::query_scalar("SELECT count(*) FROM strategy_claim_research WHERE tenant_id = $1")
            .bind(other.tenant)
            .fetch_one(&mut *other_tx)
            .await
            .expect("count other tenant rows");
    assert_eq!(visible, 0, "RLS hides another tenant's citations");

    // Superseding the accepted claim makes it no longer citable and fails the consumer check.
    let successor = claim_propose_tx(&mut tx, tenant, &new_claim("finding", "Demand rose 9%."))
        .await
        .expect("propose successor");
    let successor_evidence = capture_evidence(&mut tx, tenant, document_id, "p. 2", user).await;
    link(&mut tx, tenant, successor.id, successor_evidence, user).await;
    let pending = seed_pending_approval(&db, seeded.tenant, "research.claim.accept").await;
    record_decision_tx(&mut tx, tenant, pending, &Decision::approve(user), false)
        .await
        .expect("decision");
    apply_claim_accept_tx(&mut tx, tenant, successor.id, pending, Some(user))
        .await
        .expect("accept successor");
    let supersede_approval =
        seed_pending_approval(&db, seeded.tenant, "research.claim.supersede").await;
    apply_claim_supersede_tx(
        &mut tx,
        tenant,
        accepted_id,
        successor.id,
        supersede_approval,
    )
    .await
    .expect("supersede the accepted claim");
    let refused = cite_research_tx(
        &mut tx,
        tenant,
        strategy_claim_id,
        Some(user),
        &[cite(accepted_id, None, None)],
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(StrategyResearchStoreError::ClaimNotAccepted { ref state, .. })
                if state == "superseded"
        ),
        "a superseded research claim is refused: {refused:?}"
    );
    let stale = ensure_accepted_tx(&mut tx, tenant, strategy_claim_id).await;
    assert!(
        matches!(
            stale,
            Err(StrategyResearchStoreError::ClaimNotAccepted { ref state, .. })
                if state == "superseded"
        ),
        "the consumer sees the superseded citation: {stale:?}"
    );
    let archived = list_by_strategy_claim_tx(&mut tx, tenant, strategy_claim_id)
        .await
        .expect("list after supersession");
    assert!(
        archived
            .iter()
            .any(|row| row.research_claim_id == accepted_id
                && row.research_claim_state == "superseded"),
        "the citation records the claim's current state"
    );
    tx.commit().await.expect("commit");
}

/// The citation rows are append-only, the database insert guard refuses an unaccepted claim
/// even when the store check is bypassed, and no row is visible outside its tenant.
#[tokio::test]
async fn citations_are_append_only_guarded_and_tenant_scoped() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-consumer-guard").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let document_id = seed_document(&db, seeded.tenant, "Report", &"53".repeat(32)).await;
    let strategy_claim_id = seed_strategy_claim(&db.super_pool, seeded.tenant, document_id).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (accepted_id, evidence_id) = accepted_claim(
        &db,
        &mut tx,
        tenant,
        seeded.tenant,
        document_id,
        "The finding holds.",
        user,
    )
    .await;
    let proposed = claim_propose_tx(&mut tx, tenant, &new_claim("finding", "Unaccepted."))
        .await
        .expect("propose an unaccepted claim");
    cite_research_tx(
        &mut tx,
        tenant,
        strategy_claim_id,
        Some(user),
        &[cite(accepted_id, Some(evidence_id), None)],
    )
    .await
    .expect("cite the accepted claim");

    tx.commit().await.expect("commit");

    // The database insert guard refuses an unaccepted research claim when the store is bypassed
    // (the superuser runs the statement, so RLS does not mask the trigger).
    let bypass = sqlx::query(
        "INSERT INTO strategy_claim_research
             (tenant_id, strategy_claim_id, research_claim_id)
         VALUES ($1, $2, $3)",
    )
    .bind(seeded.tenant)
    .bind(strategy_claim_id)
    .bind(proposed.id)
    .execute(&db.super_pool)
    .await;
    let message = bypass
        .expect_err("the insert guard refuses an unaccepted claim")
        .to_string();
    assert!(
        message.contains("only an accepted research claim"),
        "the guard names the rule: {message}"
    );

    // The insert guard refuses an evidence row not linked to the named claim.
    let other_evidence = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash) VALUES ($1, 'Other', $2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind("54".repeat(32))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed second document");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let unlinked_evidence = capture_evidence(&mut tx, tenant, other_evidence, "p. 1", user).await;
    tx.commit().await.expect("commit");
    let bypass = sqlx::query(
        "INSERT INTO strategy_claim_research
             (tenant_id, strategy_claim_id, research_claim_id, research_evidence_id)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(seeded.tenant)
    .bind(strategy_claim_id)
    .bind(accepted_id)
    .bind(unlinked_evidence)
    .execute(&db.super_pool)
    .await;
    let message = bypass
        .expect_err("the insert guard refuses unlinked evidence")
        .to_string();
    assert!(
        message.contains("is not linked to research claim"),
        "the guard names the rule: {message}"
    );

    // Append-only: UPDATE and DELETE are refused at the database. A refused statement aborts the
    // transaction, so the probes run last and in their own transaction — the committed citation
    // is the row they target.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let update =
        sqlx::query("UPDATE strategy_claim_research SET relation = 'refutes' WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .execute(&mut *tx)
            .await;
    assert!(update.is_err(), "an UPDATE of a citation is refused");
    drop(tx);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let delete = sqlx::query("DELETE FROM strategy_claim_research WHERE tenant_id = $1")
        .bind(seeded.tenant)
        .execute(&mut *tx)
        .await;
    assert!(delete.is_err(), "a DELETE of a citation is refused");
    drop(tx);

    // Another tenant sees none of the citations.
    let other = support::seed_tenant(&db.super_pool, "research-consumer-rls").await;
    let other_tenant = tenant_of(&other);
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("scope");
    let visible: i64 =
        sqlx::query_scalar("SELECT count(*) FROM strategy_claim_research WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&mut *other_tx)
            .await
            .expect("count");
    assert_eq!(visible, 0, "RLS hides the citation from another tenant");
    other_tx.commit().await.expect("commit");
}

/// R14.1 — the reverse lookup lists every strategy claim citing a research claim, carries the
/// strategy claim's approval columns, filters by evidence id and stays tenant-scoped.
#[tokio::test]
async fn reverse_lookup_lists_strategy_claims_with_approval_and_evidence_filter() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-reverse").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let document_id = seed_document(&db, seeded.tenant, "Market report", &"61".repeat(32)).await;
    let first_claim = seed_strategy_claim(&db.super_pool, seeded.tenant, document_id).await;
    let second_claim = seed_strategy_claim(&db.super_pool, seeded.tenant, document_id).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (accepted_id, evidence_id) = accepted_claim(
        &db,
        &mut tx,
        tenant,
        seeded.tenant,
        document_id,
        "Demand rose twelve percent.",
        user,
    )
    .await;
    cite_research_tx(
        &mut tx,
        tenant,
        first_claim,
        Some(user),
        &[cite(accepted_id, Some(evidence_id), Some("supports"))],
    )
    .await
    .expect("cite with evidence");
    cite_research_tx(
        &mut tx,
        tenant,
        second_claim,
        Some(user),
        &[cite(accepted_id, None, Some("context"))],
    )
    .await
    .expect("cite without evidence");

    let rows = list_strategy_claims_by_research_claim_tx(&mut tx, tenant, accepted_id, None)
        .await
        .expect("reverse lookup");
    assert_eq!(rows.len(), 2, "both citing strategy claims are listed");
    for row in &rows {
        assert_eq!(row.research_claim_id, accepted_id);
        assert_eq!(row.research_claim_state, "accepted");
        assert_eq!(row.subject, "conveyor");
        assert!(!row.set_title.is_empty());
        assert_eq!(row.status, "draft");
        assert!(row.approval_id.is_none());
    }
    assert!(
        rows.iter()
            .any(|row| row.relation == "supports" && row.research_evidence_id == Some(evidence_id))
    );
    assert!(
        rows.iter()
            .any(|row| row.relation == "context" && row.research_evidence_id.is_none())
    );

    let filtered =
        list_strategy_claims_by_research_claim_tx(&mut tx, tenant, accepted_id, Some(evidence_id))
            .await
            .expect("filtered lookup");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].strategy_claim_id, first_claim);

    // Approve the first strategy claim; the reverse lookup reflects its approval columns.
    let approval_id = seed_pending_approval(&db, seeded.tenant, "strategy.claim.approve").await;
    sqlx::query(
        "UPDATE strategy_claim
            SET status = 'approved', approval_id = $2, approved_by = $3,
                approved_version = 1, approved_at = now()
          WHERE tenant_id = $1 AND id = $4",
    )
    .bind(seeded.tenant)
    .bind(approval_id)
    .bind(user)
    .bind(first_claim)
    .execute(&db.super_pool)
    .await
    .expect("approve the strategy claim");
    let rows = list_strategy_claims_by_research_claim_tx(&mut tx, tenant, accepted_id, None)
        .await
        .expect("reverse lookup after approval");
    let approved = rows
        .iter()
        .find(|row| row.strategy_claim_id == first_claim)
        .expect("the approved claim row");
    assert_eq!(approved.status, "approved");
    assert_eq!(approved.approval_id, Some(approval_id));
    assert_eq!(approved.approved_by, Some(user));
    assert_eq!(approved.approved_version, Some(1));
    assert!(approved.approved_at.is_some());

    // An unknown research claim lists nothing.
    let empty = list_strategy_claims_by_research_claim_tx(&mut tx, tenant, Uuid::now_v7(), None)
        .await
        .expect("unknown claim lookup");
    assert!(empty.is_empty());
}

/// R15.4 — a recorded brand fact cites only accepted research claims (an unaccepted claim is
/// refused and no citation is written); an evidence row not linked to the claim is refused; the
/// citation is append-only and guarded at the database; the reverse lookup lists the brand
/// facts citing a research claim.
#[tokio::test]
async fn a_brand_fact_cites_only_accepted_research_claims_and_links_are_append_only() {
    use conveyor_store::strategy_research::{
        cite_brand_fact_research_tx, list_by_brand_fact_tx, list_by_research_claim_brand_facts_tx,
    };
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-brand-fact").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let document_id = seed_document(&db, seeded.tenant, "Brand report", &"52".repeat(32)).await;
    let set_id: Uuid = sqlx::query_scalar(
        "INSERT INTO strategy_set (tenant_id, subject, title, document_id)
         VALUES ($1, 'conveyor', 'Strategy', $2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(document_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed strategy set");
    let brand_fact_id: Uuid = sqlx::query_scalar(
        "INSERT INTO strategy_brand_fact (tenant_id, strategy_set_id, brand_facts, provenance)
         VALUES ($1, $2,
                 '{\"voice\": {\"required_terms\": [\"evidence\"]}}'::jsonb,
                 '{\"source\": \"caller\"}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(set_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed brand fact");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let proposed = claim_propose_tx(
        &mut tx,
        tenant,
        &new_claim("finding", "Trust follows evidence."),
    )
    .await
    .expect("propose");
    let refused = cite_brand_fact_research_tx(
        &mut tx,
        tenant,
        brand_fact_id,
        Some(user),
        &[cite(proposed.id, None, None)],
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(StrategyResearchStoreError::ClaimNotAccepted { claim_id, .. })
                if claim_id == proposed.id
        ),
        "an unaccepted claim is refused: {refused:?}"
    );
    let (accepted_id, evidence_id) = accepted_claim(
        &db,
        &mut tx,
        tenant,
        seeded.tenant,
        document_id,
        "Governed delivery builds trust.",
        user,
    )
    .await;
    let other_evidence = capture_evidence(&mut tx, tenant, document_id, "p. 9", user).await;
    let refused = cite_brand_fact_research_tx(
        &mut tx,
        tenant,
        brand_fact_id,
        Some(user),
        &[cite(accepted_id, Some(other_evidence), None)],
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(StrategyResearchStoreError::EvidenceNotLinked { .. })
        ),
        "evidence not linked to the claim is refused: {refused:?}"
    );
    cite_brand_fact_research_tx(
        &mut tx,
        tenant,
        brand_fact_id,
        Some(user),
        &[cite(accepted_id, Some(evidence_id), Some("supports"))],
    )
    .await
    .expect("cite the accepted claim");
    cite_brand_fact_research_tx(
        &mut tx,
        tenant,
        brand_fact_id,
        Some(user),
        &[cite(accepted_id, Some(evidence_id), Some("supports"))],
    )
    .await
    .expect("a repeat cite is a no-op");
    let cites = list_by_brand_fact_tx(&mut tx, tenant, brand_fact_id)
        .await
        .expect("cites");
    assert_eq!(cites.len(), 1);
    assert_eq!(cites[0].research_claim_id, accepted_id);
    assert_eq!(cites[0].research_claim_state, "accepted");
    let reverse = list_by_research_claim_brand_facts_tx(&mut tx, tenant, accepted_id)
        .await
        .expect("reverse lookup");
    assert_eq!(reverse.len(), 1);
    assert_eq!(reverse[0].strategy_brand_fact_id, brand_fact_id);
    tx.commit().await.expect("commit");

    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let deleted = sqlx::query(
        "DELETE FROM strategy_brand_fact_research
          WHERE tenant_id = $1 AND strategy_brand_fact_id = $2",
    )
    .bind(seeded.tenant)
    .bind(brand_fact_id)
    .execute(&mut *probe)
    .await;
    assert!(
        deleted.is_err(),
        "the brand-fact citation cannot be deleted at runtime"
    );
    probe.rollback().await.expect("rollback probe");
}

/// R15.4 — the ordinary guideline registry validates its anchor and scope, pins canonicity to
/// `ordinary`, reads back, is tenant-scoped and is append-only at the database.
#[tokio::test]
async fn ordinary_guidelines_validate_anchor_canonicity_and_are_append_only() {
    use conveyor_store::research_guideline::{
        NewResearchGuideline, ResearchGuidelineStoreError, guideline_get_tx, guideline_list_tx,
        guideline_register_tx,
    };
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-guideline").await;
    let tenant = tenant_of(&seeded);
    let document_id = seed_document(&db, seeded.tenant, "Guideline text", &"53".repeat(32)).await;
    let protocol_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title, project_id)
         VALUES ($1, 'guideline-protocol', 'Guideline protocol', $2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol");
    let definition = json!({"question": "What does the guideline recommend?"});
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash, status)
         VALUES ($1, $2, 1, $3, $4, 'draft') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(protocol_id)
    .bind(&definition)
    .bind(conveyor_domain::compare::content_hash(&definition))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol version");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let input = |document_id: Option<Uuid>| NewResearchGuideline {
        project_id: seeded.project,
        protocol_version_id: version_id,
        document_id,
        research_source_id: None,
        title: "Polish clinical guideline".to_owned(),
        issuer: "AOTMiT".to_owned(),
        jurisdiction: "PL".to_owned(),
        authority_type: "guideline".to_owned(),
        published_year: Some(2026),
        meta: json!({}),
        created_by: Some(seeded.user),
        bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
    };
    let refused = guideline_register_tx(&mut tx, tenant, &input(None)).await;
    assert!(
        matches!(refused, Err(ResearchGuidelineStoreError::Invalid(_))),
        "an unanchored guideline is refused: {refused:?}"
    );
    let row = guideline_register_tx(&mut tx, tenant, &input(Some(document_id)))
        .await
        .expect("register the guideline");
    assert_eq!(row.canonicity, "ordinary");
    let read = guideline_get_tx(&mut tx, tenant, row.id)
        .await
        .expect("get")
        .expect("the guideline exists");
    assert_eq!(read.jurisdiction, "PL");
    let listed = guideline_list_tx(&mut tx, tenant, Some(seeded.project), 10)
        .await
        .expect("list");
    assert_eq!(listed.len(), 1);
    tx.commit().await.expect("commit");

    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("probe");
    let deleted = sqlx::query("DELETE FROM research_guideline WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(row.id)
        .execute(&mut *probe)
        .await;
    assert!(
        deleted.is_err(),
        "the guideline entry cannot be deleted at runtime"
    );
    probe.rollback().await.expect("rollback probe");
}
