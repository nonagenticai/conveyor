//! R4 of the research capability (conveyor#3423): the PRISMA screening kernel — assignments,
//! blinded decisions, conflicts and adjudication, computed flow, the auto-exclusion policy and
//! score stream, the completion snapshot and the duplicate-cluster port.
//!
//! `cargo test -p conveyor-store --test integration research_screening`.
//!
//! Fixtures and the approved-gate rows run as the superuser (the positive control); the
//! behaviour under test runs as `conveyor_runtime` in a tenant-scoped transaction.
//!
//! @verify=R4.1 a blinded decision does not reveal the other reviewer's decision until conflict
//! unblinding; adjudication by the same seat is refused.
//! @verify=R4.2 research.flow counts equal the decision rows for the protocol version and
//! rebuild identically.
//! @verify=R4.3 with auto-exclusion off (default) no machine action can write an exclude
//! decision.
//! @verify=R4.4 enabling auto-exclusion without the policy fields is refused.

use crate::support;

use conveyor_domain::compare::content_hash;
use conveyor_domain::{DeciderKind, Decision, TenantId};
use conveyor_store::approval::{ApprovalStoreError, record_decision_tx};
use conveyor_store::begin_scoped;
use conveyor_store::research_dedupe::{
    NewDedupeCluster, NewDedupeClusters, NewDedupeMember, NewDedupeResolution,
    ResearchDedupeStoreError, cluster_list_tx, cluster_propose_tx, resolution_resolve_tx,
};
use conveyor_store::research_protocol::{
    NewResearchProtocol, NewResearchProtocolVersion, ResearchProtocolVersionRow,
    apply_protocol_lock_tx, protocol_create_tx, protocol_version_create_tx,
};
use conveyor_store::research_screening::{
    NewScreeningAdjudication, NewScreeningAssignment, NewScreeningDecision, NewScreeningPolicy,
    NewScreeningScore, NewScreeningUnblind, ResearchScreeningStoreError,
    apply_screening_complete_tx, assignment_assign_tx, assignment_get_tx, conflict_adjudicate_tx,
    conflict_get_tx, conflict_list_tx, conflict_unblind_tx, decision_decide_tx,
    decisions_current_tx, flow_tx, policy_get_tx, policy_set_tx, result_get_tx, score_list_tx,
    score_propose_tx, screen_complete_check_tx,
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

fn screening_definition(reviewers_required: i64) -> Value {
    json!({
        "question": {"population": "adults", "intervention": "screening programme"},
        "screening": {"reviewers_required": reviewers_required}
    })
}

/// Create a protocol, a version and lock it through the lock effect, inside the caller's tx.
async fn locked_protocol(
    db: &support::TestDb,
    tx: &mut PgConnection,
    tenant: TenantId,
    user: Uuid,
    reviewers_required: i64,
) -> ResearchProtocolVersionRow {
    let protocol = protocol_create_tx(
        &mut *tx,
        tenant,
        &NewResearchProtocol {
            key: format!("screening-{}", Uuid::now_v7().simple()),
            title: "Screening protocol".to_owned(),
            description: String::new(),
            project_id: None,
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
            definition: screening_definition(reviewers_required),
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

async fn register_source(tx: &mut PgConnection, tenant: TenantId, user: Uuid, title: &str) -> Uuid {
    let row = source_register_tx(
        &mut *tx,
        tenant,
        &NewResearchSource {
            kind: "report".to_owned(),
            title: title.to_owned(),
            authors: json!([]),
            year: Some(2025),
            meta: json!({}),
            rights: json!({}),
            origin: json!({}),
            source_id: None,
            document_id: None,
            created_by: Some(user),
            authority_level: None,
        },
    )
    .await
    .expect("register the research source");
    row.id
}

async fn assign(
    tx: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    source_id: Uuid,
    stage: &str,
    seat: Uuid,
    assigned_by: Uuid,
) -> Uuid {
    assignment_assign_tx(
        &mut *tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id,
            source_id,
            stage: stage.to_owned(),
            round_number: 1,
            reviewer_position_id: seat,
            assigned_by: Some(assigned_by),
        },
    )
    .await
    .expect("assign the seat")
    .id
}

async fn decide(
    tx: &mut PgConnection,
    tenant: TenantId,
    assignment_id: Uuid,
    decision: &str,
    reason_code: &str,
    decided_by: Uuid,
    supersedes: Option<Uuid>,
) -> conveyor_store::research_screening::ResearchScreeningDecisionRow {
    decision_decide_tx(
        &mut *tx,
        tenant,
        &NewScreeningDecision {
            assignment_id,
            decision: decision.to_owned(),
            reason_code: reason_code.to_owned(),
            rationale: "recorded".to_owned(),
            decided_by_user_id: Some(decided_by),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: supersedes,
        },
    )
    .await
    .expect("record the decision")
}

/// R4.1 — a disagreement opens a conflict; unblinding goes to a non-reviewer seat; the reviewer
/// seat cannot unblind or adjudicate; an adjudicated round is final; agreement resolves by
/// consensus.
#[tokio::test]
async fn blinded_decisions_open_a_conflict_and_adjudication_by_the_same_seat_is_refused() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-r41").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let reviewer_b = seeded.other_user;
    let adjudicator = seed_user(&db, "adjudicator").await;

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
    let version = locked_protocol(&db, &mut tx, tenant, reviewer_a, 2).await;
    let source = register_source(&mut tx, tenant, reviewer_a, "Trial A").await;
    let assign_a = assign(
        &mut tx,
        tenant,
        version.id,
        source,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let assign_b = assign(
        &mut tx,
        tenant,
        version.id,
        source,
        "title_abstract",
        seat_b,
        reviewer_a,
    )
    .await;

    // A includes; B excludes: the two current decisions disagree and open one conflict.
    let dec_a = decide(&mut tx, tenant, assign_a, "include", "", reviewer_a, None).await;
    assert_eq!(dec_a.decision, "include");
    assert!(
        conflict_list_tx(&mut tx, tenant, version.id, None)
            .await
            .expect("no conflict yet")
            .is_empty()
    );
    let dec_b = decide(
        &mut tx,
        tenant,
        assign_b,
        "exclude",
        "wrong_population",
        reviewer_b,
        None,
    )
    .await;
    assert_eq!(dec_b.decision, "exclude");
    let conflicts = conflict_list_tx(&mut tx, tenant, version.id, None)
        .await
        .expect("list conflicts");
    assert_eq!(conflicts.len(), 1, "one conflict for the disagreed item");
    let conflict = conflicts[0].clone();
    assert_eq!(conflict.status, "open");
    assert_eq!(conflict.round_number, 1);

    // A reviewer seat cannot be the unblinding target (same seat is refused).
    let refused = conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_b,
            actor: Some(reviewer_b),
            reason: "settle".to_owned(),
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(ResearchScreeningStoreError::AdjudicationSameSeat)
        ),
        "a reviewer seat cannot adjudicate its own item: {refused:?}"
    );

    // The disclosure target must be a seat the actor holds.
    let refused = conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            actor: Some(reviewer_a),
            reason: "settle".to_owned(),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::SeatNotHeld(_))),
        "the unblinding actor must hold the adjudicator seat: {refused:?}"
    );

    // Unblind to the adjudicator seat.
    let unblinded = conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            actor: Some(adjudicator),
            reason: "decisions disagree".to_owned(),
        },
    )
    .await
    .expect("unblind the conflict");
    assert_eq!(unblinded.status, "unblinded");
    assert_eq!(unblinded.unblinded_by_position_id, Some(seat_adv));
    assert_eq!(unblinded.unblinded_by, Some(adjudicator));

    // Adjudication must come from the unblinded seat, held by the actor.
    let refused = conflict_adjudicate_tx(
        &mut tx,
        tenant,
        &NewScreeningAdjudication {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_a,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: "A's inclusion holds".to_owned(),
            decided_by_user_id: reviewer_a,
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(ResearchScreeningStoreError::AdjudicatorNotUnblinded)
        ),
        "only the unblinded seat may adjudicate: {refused:?}"
    );

    let (adjudicated, adjudication) = conflict_adjudicate_tx(
        &mut tx,
        tenant,
        &NewScreeningAdjudication {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: "A's inclusion holds".to_owned(),
            decided_by_user_id: adjudicator,
        },
    )
    .await
    .expect("adjudicate the conflict");
    assert_eq!(adjudicated.status, "adjudicated");
    assert_eq!(adjudicated.closed_by_position_id, Some(seat_adv));
    assert_eq!(adjudication.adjudicator_position_id, seat_adv);
    assert_eq!(adjudication.decision, "include");

    // An adjudicated round is final: no further decision on the item.
    let refused = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assign_b,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: "changed my mind".to_owned(),
            decided_by_user_id: Some(reviewer_b),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: Some(dec_b.id),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::RoundAdjudicated)),
        "an adjudicated round is final: {refused:?}"
    );

    // Agreement resolves an open conflict by consensus (no adjudication needed).
    let source_two = register_source(&mut tx, tenant, reviewer_a, "Trial B").await;
    let a2 = assign(
        &mut tx,
        tenant,
        version.id,
        source_two,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let b2 = assign(
        &mut tx,
        tenant,
        version.id,
        source_two,
        "title_abstract",
        seat_b,
        reviewer_a,
    )
    .await;
    let _ = decide(&mut tx, tenant, a2, "include", "", reviewer_a, None).await;
    let db2 = decide(
        &mut tx,
        tenant,
        b2,
        "exclude",
        "wrong_population",
        reviewer_b,
        None,
    )
    .await;
    let open = conflict_list_tx(&mut tx, tenant, version.id, Some("open"))
        .await
        .expect("open conflicts");
    assert_eq!(open.len(), 1);
    let _ = decide(&mut tx, tenant, b2, "include", "", reviewer_b, Some(db2.id)).await;
    let resolved = conflict_get_tx(&mut tx, tenant, open[0].id)
        .await
        .expect("read the conflict");
    assert_eq!(resolved.status, "resolved_consensus");
    assert!(resolved.resolved_at.is_some());

    // The item's current decisions are the leaves only (the superseded B row is history).
    let current = decisions_current_tx(&mut tx, tenant, version.id, Some(source_two), None)
        .await
        .expect("current decisions");
    assert_eq!(current.len(), 2);
    assert!(current.iter().all(|row| row.decision == "include"));

    tx.commit().await.expect("commit");
}

/// R4.2 — the flow counts equal the decision rows and rebuild identically.
#[tokio::test]
async fn flow_counts_equal_the_decision_rows_and_rebuild_identically() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-r42").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let reviewer_b = seeded.other_user;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;
    let seat_b = seed_seat(
        &db,
        seeded.tenant,
        "Reviewer B",
        Some(reviewer_b),
        Some(seat_a),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol(&db, &mut tx, tenant, reviewer_a, 2).await;
    let s1 = register_source(&mut tx, tenant, reviewer_a, "Included trial").await;
    let s2 = register_source(&mut tx, tenant, reviewer_a, "Excluded trial").await;
    let s3 = register_source(&mut tx, tenant, reviewer_a, "Disputed trial").await;
    let s4 = register_source(&mut tx, tenant, reviewer_a, "Unscreened trial").await;
    let s5 = register_source(&mut tx, tenant, reviewer_a, "Duplicate record").await;

    let a1 = assign(
        &mut tx,
        tenant,
        version.id,
        s1,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let b1 = assign(
        &mut tx,
        tenant,
        version.id,
        s1,
        "title_abstract",
        seat_b,
        reviewer_a,
    )
    .await;
    let a2 = assign(
        &mut tx,
        tenant,
        version.id,
        s2,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let b2 = assign(
        &mut tx,
        tenant,
        version.id,
        s2,
        "title_abstract",
        seat_b,
        reviewer_a,
    )
    .await;
    let a3 = assign(
        &mut tx,
        tenant,
        version.id,
        s3,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let b3 = assign(
        &mut tx,
        tenant,
        version.id,
        s3,
        "title_abstract",
        seat_b,
        reviewer_a,
    )
    .await;
    let _s4_a = assign(
        &mut tx,
        tenant,
        version.id,
        s4,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let _s5_a = assign(
        &mut tx,
        tenant,
        version.id,
        s5,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;

    // s1 included at both stages; s2 excluded at title/abstract; s3 disputed; s4/s5 undecided.
    let _ = decide(&mut tx, tenant, a1, "include", "", reviewer_a, None).await;
    let _ = decide(&mut tx, tenant, b1, "include", "", reviewer_b, None).await;
    let _ = decide(
        &mut tx,
        tenant,
        a2,
        "exclude",
        "not_population",
        reviewer_a,
        None,
    )
    .await;
    let _ = decide(
        &mut tx,
        tenant,
        b2,
        "exclude",
        "not_population",
        reviewer_b,
        None,
    )
    .await;
    let _ = decide(&mut tx, tenant, a3, "include", "", reviewer_a, None).await;
    let _ = decide(
        &mut tx,
        tenant,
        b3,
        "exclude",
        "not_population",
        reviewer_b,
        None,
    )
    .await;
    let f1_a = assign(
        &mut tx,
        tenant,
        version.id,
        s1,
        "full_text",
        seat_a,
        reviewer_a,
    )
    .await;
    let f1_b = assign(
        &mut tx,
        tenant,
        version.id,
        s1,
        "full_text",
        seat_b,
        reviewer_a,
    )
    .await;
    let _ = decide(&mut tx, tenant, f1_a, "include", "", reviewer_a, None).await;
    let _ = decide(&mut tx, tenant, f1_b, "include", "", reviewer_b, None).await;

    // A merged duplicate cluster removes s5 from the active screening population.
    cluster_propose_tx(
        &mut tx,
        tenant,
        &NewDedupeClusters {
            protocol_version_id: version.id,
            clusters: vec![NewDedupeCluster {
                cluster_key: "doi-dup".to_owned(),
                members: vec![
                    NewDedupeMember {
                        source_id: s1,
                        score: Some(1.0),
                        matched_on: "doi".to_owned(),
                    },
                    NewDedupeMember {
                        source_id: s5,
                        score: Some(0.98),
                        matched_on: "title".to_owned(),
                    },
                ],
            }],
            created_by: Some(reviewer_a),
        },
    )
    .await
    .expect("propose the duplicate cluster");
    let clusters = cluster_list_tx(&mut tx, tenant, version.id)
        .await
        .expect("list clusters");
    resolution_resolve_tx(
        &mut tx,
        tenant,
        &NewDedupeResolution {
            cluster_id: clusters[0].cluster.id,
            resolution: "merge".to_owned(),
            survivor_source_id: Some(s1),
            rationale: "same DOI".to_owned(),
            decided_by: Some(reviewer_a),
        },
    )
    .await
    .expect("resolve the duplicate cluster");

    let first = flow_tx(&mut tx, tenant, version.id).await.expect("flow");
    let second = flow_tx(&mut tx, tenant, version.id)
        .await
        .expect("rebuild flow");
    assert_eq!(first.counts, second.counts, "flow rebuilds identically");
    assert_eq!(
        first.content_hash, second.content_hash,
        "the canonical hash is stable"
    );
    assert_eq!(
        first.content_hash,
        content_hash(&first.counts),
        "the hash pins the counts"
    );
    let counts = &first.counts;
    assert_eq!(counts["records_identified"], json!(5));
    assert_eq!(counts["duplicates_removed"], json!(1));
    assert_eq!(counts["records_screened"], json!(3));
    assert_eq!(counts["not_yet_screened"], json!(1));
    assert_eq!(counts["records_included_title_abstract"], json!(1));
    assert_eq!(counts["records_excluded_title_abstract"], json!(1));
    assert_eq!(counts["records_unsettled_title_abstract"], json!(1));
    assert_eq!(counts["records_screened_full_text"], json!(1));
    assert_eq!(counts["records_included_full_text"], json!(1));
    assert_eq!(counts["included"], json!(1));
    assert_eq!(counts["excluded"], json!(1));
    assert_eq!(counts["unsettled"], json!(1));
    assert_eq!(counts["conflicts_open"], json!(1));
    assert_eq!(
        counts["exclusion_reasons_title_abstract"]["not_population"],
        json!(1)
    );
    assert_eq!(counts["reviewers_required"], json!(2));
    // The identity holds by construction.
    let identified = counts["records_identified"].as_i64().expect("identified");
    let removed = counts["duplicates_removed"].as_i64().expect("removed");
    let screened = counts["records_screened"].as_i64().expect("screened");
    let pending = counts["not_yet_screened"].as_i64().expect("pending");
    assert_eq!(identified, removed + screened + pending);

    tx.commit().await.expect("commit");
}

/// R4.1 audit — a conflict resolved by consensus and then re-opened by a fresh disagreement
/// clears its prior unblinding record and can be unblinded and adjudicated again.
#[tokio::test]
async fn a_reopened_conflict_can_be_unblinded_and_adjudicated_again() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-reopen").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let reviewer_b = seeded.other_user;
    let adjudicator = seed_user(&db, "adjudicator").await;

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
    let version = locked_protocol(&db, &mut tx, tenant, reviewer_a, 2).await;
    let source = register_source(&mut tx, tenant, reviewer_a, "Trial A").await;
    let assign_a = assign(
        &mut tx,
        tenant,
        version.id,
        source,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let assign_b = assign(
        &mut tx,
        tenant,
        version.id,
        source,
        "title_abstract",
        seat_b,
        reviewer_a,
    )
    .await;
    let _dec_a = decide(&mut tx, tenant, assign_a, "include", "", reviewer_a, None).await;
    let dec_b = decide(
        &mut tx,
        tenant,
        assign_b,
        "exclude",
        "wrong_population",
        reviewer_b,
        None,
    )
    .await;
    let conflict = conflict_list_tx(&mut tx, tenant, version.id, Some("open"))
        .await
        .expect("list conflicts")
        .into_iter()
        .next()
        .expect("one open conflict");

    // First disclosure, then consensus.
    let unblinded = conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            actor: Some(adjudicator),
            reason: "first disclosure".to_owned(),
        },
    )
    .await
    .expect("first unblinding");
    assert_eq!(unblinded.status, "unblinded");
    let agreed = decide(
        &mut tx,
        tenant,
        assign_b,
        "include",
        "",
        reviewer_b,
        Some(dec_b.id),
    )
    .await;
    let resolved = conflict_get_tx(&mut tx, tenant, conflict.id)
        .await
        .expect("read the conflict");
    assert_eq!(resolved.status, "resolved_consensus");
    assert!(resolved.resolved_at.is_some());
    assert!(resolved.unblinded_at.is_some());

    // A fresh disagreement re-opens the conflict and clears the prior disclosure record.
    let _disagreed = decide(
        &mut tx,
        tenant,
        assign_b,
        "exclude",
        "wrong_population",
        reviewer_b,
        Some(agreed.id),
    )
    .await;
    let reopened = conflict_get_tx(&mut tx, tenant, conflict.id)
        .await
        .expect("read the re-opened conflict");
    assert_eq!(reopened.status, "open");
    assert!(reopened.resolved_at.is_none(), "resolved_at is cleared");
    assert!(reopened.unblinded_at.is_none(), "unblinded_at is cleared");
    assert!(reopened.unblinded_by.is_none(), "unblinded_by is cleared");
    assert!(
        reopened.unblinded_by_position_id.is_none(),
        "the disclosed seat is cleared"
    );
    assert_eq!(reopened.unblinding_reason, "");

    // The re-opened conflict can be unblinded to the adjudicator and adjudicated.
    let unblinded_again = conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            actor: Some(adjudicator),
            reason: "second disclosure".to_owned(),
        },
    )
    .await
    .expect("the re-opened conflict unblinds again");
    assert_eq!(unblinded_again.status, "unblinded");
    assert_eq!(unblinded_again.unblinding_reason, "second disclosure");
    let (adjudicated, _adjudication) = conflict_adjudicate_tx(
        &mut tx,
        tenant,
        &NewScreeningAdjudication {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: "the re-opened disagreement is adjudicated".to_owned(),
            decided_by_user_id: adjudicator,
        },
    )
    .await
    .expect("adjudicate the re-opened conflict");
    assert_eq!(adjudicated.status, "adjudicated");
    assert_eq!(adjudicated.closed_by_position_id, Some(seat_adv));

    tx.commit().await.expect("commit");
}

/// R4.3 audit — a machine auto-exclusion can never supersede a human screening decision
/// (the current leaf or a named human row); it may only correct its own machine leaf.
#[tokio::test]
async fn machine_auto_exclusion_cannot_supersede_a_human_decision() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-machine-human").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol(&db, &mut tx, tenant, reviewer_a, 1).await;
    let source_a = register_source(&mut tx, tenant, reviewer_a, "Trial A").await;
    let source_b = register_source(&mut tx, tenant, reviewer_a, "Trial B").await;
    let assignment_a = assign(
        &mut tx,
        tenant,
        version.id,
        source_a,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let assignment_b = assign(
        &mut tx,
        tenant,
        version.id,
        source_b,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let active = policy_set_tx(
        &mut tx,
        tenant,
        &NewScreeningPolicy {
            protocol_id: None,
            status: "active".to_owned(),
            validation_set: Some(json!({"set_id": "validation-2026", "size": 200})),
            error_thresholds: Some(json!({"max_false_exclusion_rate": 0.5})),
            monitoring: Some(json!({"stopping_rule": "no count limit"})),
            verification_policy: Some(json!({"sample_rate": 0.1})),
            reversible_audit: Some(true),
            actor: Some(reviewer_a),
        },
    )
    .await
    .expect("activate the policy");
    assert_eq!(active.status, "active");

    let human = decide(
        &mut tx,
        tenant,
        assignment_a,
        "include",
        "",
        reviewer_a,
        None,
    )
    .await;
    for supersedes in [Some(human.id), None] {
        let refused = decision_decide_tx(
            &mut tx,
            tenant,
            &NewScreeningDecision {
                assignment_id: assignment_a,
                decision: "exclude".to_owned(),
                reason_code: "auto_not_population".to_owned(),
                rationale: "machine override".to_owned(),
                decided_by_user_id: None,
                decided_by_kind: "agent".to_owned(),
                supersedes_decision_id: supersedes,
            },
        )
        .await;
        assert!(
            matches!(refused, Err(ResearchScreeningStoreError::HumanRequired(_))),
            "a machine exclusion cannot supersede a human leaf: {refused:?}"
        );
    }
    let current = decisions_current_tx(&mut tx, tenant, version.id, Some(source_a), None)
        .await
        .expect("current decisions");
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].id, human.id);
    assert_eq!(current[0].decision, "include");

    // A machine may write its own exclusion and correct its own machine leaf.
    let machine = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment_b,
            decision: "exclude".to_owned(),
            reason_code: "auto_not_population".to_owned(),
            rationale: "below the threshold".to_owned(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("a machine exclusion on a fresh assignment is admitted");
    let corrected = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment_b,
            decision: "exclude".to_owned(),
            reason_code: "auto_not_population".to_owned(),
            rationale: "corrected machine exclusion".to_owned(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: Some(machine.id),
        },
    )
    .await
    .expect("a machine may correct its own machine leaf");
    assert_eq!(corrected.supersedes_decision_id, Some(machine.id));
    assert_eq!(corrected.decided_by_kind, "agent");

    tx.commit().await.expect("commit");
}

/// R4.3 — with auto-exclusion off (default) no machine action can write an exclude decision;
/// with a complete active policy a machine exclude is admitted naming the policy.
#[tokio::test]
async fn with_auto_exclusion_off_no_machine_action_can_write_an_exclude_decision() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-r43").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol(&db, &mut tx, tenant, reviewer_a, 1).await;
    let source = register_source(&mut tx, tenant, reviewer_a, "Trial A").await;
    let assignment = assign(
        &mut tx,
        tenant,
        version.id,
        source,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;

    // Default: no policy. A machine include is always refused; a machine exclude is refused
    // because auto-exclusion is off.
    let refused = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: String::new(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::HumanRequired(_))),
        "a machine actor cannot write an include decision: {refused:?}"
    );
    let refused = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment,
            decision: "exclude".to_owned(),
            reason_code: "auto_not_population".to_owned(),
            rationale: String::new(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(ResearchScreeningStoreError::AutoExclusionDisabled)
        ),
        "with auto-exclusion off a machine exclude is refused: {refused:?}"
    );
    assert!(
        decisions_current_tx(&mut tx, tenant, version.id, None, None)
            .await
            .expect("decisions")
            .is_empty(),
        "no decision was written while auto-exclusion is off"
    );

    tx.commit().await.expect("commit");
}

/// R4.4 — enabling auto-exclusion without the policy fields is refused; a complete policy
/// activates and admits a machine exclude naming the policy; revoking it turns it off again.
#[tokio::test]
async fn enabling_auto_exclusion_without_the_policy_fields_is_refused() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-r44").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol(&db, &mut tx, tenant, reviewer_a, 1).await;
    let source = register_source(&mut tx, tenant, reviewer_a, "Trial A").await;
    let source_two = register_source(&mut tx, tenant, reviewer_a, "Trial B").await;
    let assignment = assign(
        &mut tx,
        tenant,
        version.id,
        source,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let assignment_two = assign(
        &mut tx,
        tenant,
        version.id,
        source_two,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;

    // Activating an empty policy is refused.
    let refused = policy_set_tx(
        &mut tx,
        tenant,
        &NewScreeningPolicy {
            protocol_id: None,
            status: "active".to_owned(),
            validation_set: None,
            error_thresholds: None,
            monitoring: None,
            verification_policy: None,
            reversible_audit: None,
            actor: Some(reviewer_a),
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(ResearchScreeningStoreError::PolicyIncomplete(_))
        ),
        "an active policy with no fields is refused: {refused:?}"
    );

    // A draft carrying only the validation set still cannot activate.
    let draft = policy_set_tx(
        &mut tx,
        tenant,
        &NewScreeningPolicy {
            protocol_id: None,
            status: "draft".to_owned(),
            validation_set: Some(json!({"set_id": "validation-2026", "size": 200})),
            error_thresholds: None,
            monitoring: None,
            verification_policy: None,
            reversible_audit: None,
            actor: Some(reviewer_a),
        },
    )
    .await
    .expect("save the draft policy");
    assert_eq!(draft.status, "draft");
    let refused = policy_set_tx(
        &mut tx,
        tenant,
        &NewScreeningPolicy {
            protocol_id: None,
            status: "active".to_owned(),
            validation_set: None,
            error_thresholds: None,
            monitoring: None,
            verification_policy: None,
            reversible_audit: Some(true),
            actor: Some(reviewer_a),
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(ResearchScreeningStoreError::PolicyIncomplete(_))
        ),
        "a policy missing its thresholds cannot activate: {refused:?}"
    );

    // A complete policy activates.
    let active = policy_set_tx(
        &mut tx,
        tenant,
        &NewScreeningPolicy {
            protocol_id: None,
            status: "active".to_owned(),
            validation_set: Some(json!({"set_id": "validation-2026", "size": 200})),
            error_thresholds: Some(json!({"max_false_exclusion_rate": 0.02})),
            monitoring: Some(json!({"stopping_rule": "stop when false exclusions exceed 2%"})),
            verification_policy: Some(json!({"sample_rate": 0.1})),
            reversible_audit: Some(true),
            actor: Some(reviewer_a),
        },
    )
    .await
    .expect("activate the complete policy");
    assert_eq!(active.status, "active");
    assert_eq!(active.activated_by, Some(reviewer_a));
    let effective = policy_get_tx(&mut tx, tenant, None)
        .await
        .expect("read the policy")
        .expect("the tenant default policy exists");
    assert_eq!(effective.id, active.id);

    // A machine exclude is now admitted and names the policy that authorised it.
    let machine = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment,
            decision: "exclude".to_owned(),
            reason_code: "auto_not_population".to_owned(),
            rationale: "below the threshold".to_owned(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("the active policy admits a machine exclude");
    assert_eq!(machine.decision, "exclude");
    assert_eq!(machine.decided_by_kind, "agent");
    assert_eq!(machine.screening_policy_id, Some(active.id));

    // A machine include is still refused even with a policy active.
    let refused = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment_two,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: String::new(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::HumanRequired(_))),
        "a policy never admits a machine include: {refused:?}"
    );

    // Revoking the policy turns auto-exclusion off again.
    let revoked = policy_set_tx(
        &mut tx,
        tenant,
        &NewScreeningPolicy {
            protocol_id: None,
            status: "revoked".to_owned(),
            validation_set: None,
            error_thresholds: None,
            monitoring: None,
            verification_policy: None,
            reversible_audit: None,
            actor: Some(reviewer_a),
        },
    )
    .await
    .expect("revoke the policy");
    assert_eq!(revoked.status, "revoked");
    let refused = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment_two,
            decision: "exclude".to_owned(),
            reason_code: "auto_not_population".to_owned(),
            rationale: String::new(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(ResearchScreeningStoreError::AutoExclusionDisabled)
        ),
        "a revoked policy refuses a machine exclude: {refused:?}"
    );

    tx.commit().await.expect("commit");
}

/// Completion — refused while an assignment is undecided or a conflict is open; the human-only
/// gate writes the immutable snapshot and freezes the protocol version's screening.
#[tokio::test]
async fn completion_is_refused_until_settled_and_freezes_the_screening() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-complete").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let reviewer_b = seeded.other_user;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;
    let seat_b = seed_seat(
        &db,
        seeded.tenant,
        "Reviewer B",
        Some(reviewer_b),
        Some(seat_a),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol(&db, &mut tx, tenant, reviewer_a, 2).await;
    let source = register_source(&mut tx, tenant, reviewer_a, "Trial A").await;
    let source_two = register_source(&mut tx, tenant, reviewer_a, "Trial B").await;
    let a1 = assign(
        &mut tx,
        tenant,
        version.id,
        source,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let b1 = assign(
        &mut tx,
        tenant,
        version.id,
        source,
        "title_abstract",
        seat_b,
        reviewer_a,
    )
    .await;

    // Undecided assignments block completion.
    let refused = screen_complete_check_tx(&mut tx, tenant, version.id).await;
    assert!(
        matches!(
            refused,
            Err(ResearchScreeningStoreError::AssignmentsPending(2))
        ),
        "undecided assignments block completion: {refused:?}"
    );

    let _ = decide(&mut tx, tenant, a1, "include", "", reviewer_a, None).await;
    let dec_b = decide(
        &mut tx,
        tenant,
        b1,
        "exclude",
        "not_population",
        reviewer_b,
        None,
    )
    .await;

    // An open conflict blocks completion.
    let refused = screen_complete_check_tx(&mut tx, tenant, version.id).await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::ConflictOpen(1))),
        "an open conflict blocks completion: {refused:?}"
    );

    // B corrects to include: consensus settles the item.
    let _ = decide(
        &mut tx,
        tenant,
        b1,
        "include",
        "",
        reviewer_b,
        Some(dec_b.id),
    )
    .await;
    let checked = screen_complete_check_tx(&mut tx, tenant, version.id)
        .await
        .expect("a settled screening passes the pre-check");
    assert_eq!(checked.status, "locked");

    // The completion gate is human-only. Tolerate the row from the tenant fixture: the gate
    // decision writer refuses a machine approve for research.screening.complete.
    let approval = seed_pending_approval(&db, seeded.tenant, "research.screening.complete").await;
    let mut machine = Decision::approve(reviewer_a);
    machine.decided_by_kind = DeciderKind::Agent;
    let refused = record_decision_tx(&mut tx, tenant, approval, &machine, false).await;
    assert!(
        matches!(refused, Err(ApprovalStoreError::HumanOnlyGate { .. })),
        "a machine cannot decide the screening-complete gate: {refused:?}"
    );
    record_decision_tx(
        &mut tx,
        tenant,
        approval,
        &Decision::approve(reviewer_a),
        false,
    )
    .await
    .expect("a human approves the completion gate");

    let result =
        apply_screening_complete_tx(&mut tx, tenant, version.id, approval, Some(reviewer_a))
            .await
            .expect("apply the completion effect");
    assert_eq!(result.protocol_version_id, version.id);
    assert_eq!(result.approval_id, approval);
    assert_eq!(result.decided_by, Some(reviewer_a));
    let flow = flow_tx(&mut tx, tenant, version.id).await.expect("flow");
    assert_eq!(
        result.flow, flow.counts,
        "the snapshot pins the flow counts"
    );
    assert_eq!(result.content_hash, flow.content_hash);

    // The effect is idempotent.
    let again =
        apply_screening_complete_tx(&mut tx, tenant, version.id, approval, Some(reviewer_a))
            .await
            .expect("second apply is a no-op");
    assert_eq!(again.id, result.id);
    let stored = result_get_tx(&mut tx, tenant, version.id)
        .await
        .expect("read the result")
        .expect("the result exists");
    assert_eq!(stored.id, result.id);

    // Assignment and decisions are frozen once the completion exists.
    let refused = assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version.id,
            source_id: source_two,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat_a,
            assigned_by: Some(reviewer_a),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::ScreeningFrozen)),
        "a completed protocol version refuses new assignments: {refused:?}"
    );
    let refused = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: a1,
            decision: "exclude".to_owned(),
            reason_code: "retraction".to_owned(),
            rationale: String::new(),
            decided_by_user_id: Some(reviewer_a),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::ScreeningFrozen)),
        "a completed protocol version refuses new decisions: {refused:?}"
    );
    let refused = screen_complete_check_tx(&mut tx, tenant, version.id).await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::ResultExists)),
        "a second completion is refused: {refused:?}"
    );

    // Dedupe proposals and scores are frozen too.
    let refused = cluster_propose_tx(
        &mut tx,
        tenant,
        &NewDedupeClusters {
            protocol_version_id: version.id,
            clusters: vec![NewDedupeCluster {
                cluster_key: "late-dup".to_owned(),
                members: vec![
                    NewDedupeMember {
                        source_id: source,
                        score: Some(0.9),
                        matched_on: "title".to_owned(),
                    },
                    NewDedupeMember {
                        source_id: source_two,
                        score: Some(0.9),
                        matched_on: "title".to_owned(),
                    },
                ],
            }],
            created_by: Some(reviewer_a),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchDedupeStoreError::ScreeningFrozen)),
        "a completed protocol version refuses new dedupe clusters: {refused:?}"
    );

    tx.commit().await.expect("commit");

    // The database trigger refuses a forged decision insert into the completed screening.
    let mut forged = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = sqlx::query(
        "INSERT INTO research_screening_decision
             (tenant_id, assignment_id, protocol_version_id, source_id, stage, round_number,
              reviewer_position_id, decision, reason_code)
         VALUES ($1, $2, $3, $4, 'title_abstract', 1, $5, 'maybe', '')",
    )
    .bind(tenant.as_uuid())
    .bind(b1)
    .bind(version.id)
    .bind(source)
    .bind(seat_b)
    .execute(&mut *forged)
    .await;
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.to_string().contains("frozen")),
        "the completion trigger refuses a forged decision: {refused:?}"
    );
    let _ = forged.rollback().await;
}

/// Dedupe — cluster validation, membership uniqueness and append-only superseding resolution.
#[tokio::test]
async fn dedupe_clusters_validate_membership_and_resolutions_supersede() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-dedupe").await;
    let tenant = tenant_of(&seeded);
    let reviewer = seeded.user;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol(&db, &mut tx, tenant, reviewer, 2).await;
    let s1 = register_source(&mut tx, tenant, reviewer, "Paper one").await;
    let s2 = register_source(&mut tx, tenant, reviewer, "Paper one (preprint)").await;
    let s3 = register_source(&mut tx, tenant, reviewer, "Paper three").await;

    // A one-member cluster is refused.
    let refused = cluster_propose_tx(
        &mut tx,
        tenant,
        &NewDedupeClusters {
            protocol_version_id: version.id,
            clusters: vec![NewDedupeCluster {
                cluster_key: "solo".to_owned(),
                members: vec![NewDedupeMember {
                    source_id: s1,
                    score: None,
                    matched_on: String::new(),
                }],
            }],
            created_by: Some(reviewer),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchDedupeStoreError::Invalid(_))),
        "a cluster names at least two members: {refused:?}"
    );

    let views = cluster_propose_tx(
        &mut tx,
        tenant,
        &NewDedupeClusters {
            protocol_version_id: version.id,
            clusters: vec![NewDedupeCluster {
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
            }],
            created_by: Some(reviewer),
        },
    )
    .await
    .expect("propose the cluster");
    assert_eq!(views.len(), 1);
    let cluster = &views[0];
    assert_eq!(cluster.members.len(), 2);
    assert!(cluster.current_resolution.is_none());
    let first_member = cluster
        .members
        .iter()
        .find(|member| member.research_source_id == s1)
        .expect("s1 is a member");
    assert_eq!(first_member.score, Some(0.96));
    assert_eq!(first_member.matched_on, "doi");

    // A source already in a cluster is refused in any other cluster of the protocol version.
    let refused = cluster_propose_tx(
        &mut tx,
        tenant,
        &NewDedupeClusters {
            protocol_version_id: version.id,
            clusters: vec![NewDedupeCluster {
                cluster_key: "doi-2".to_owned(),
                members: vec![
                    NewDedupeMember {
                        source_id: s2,
                        score: None,
                        matched_on: String::new(),
                    },
                    NewDedupeMember {
                        source_id: s3,
                        score: None,
                        matched_on: String::new(),
                    },
                ],
            }],
            created_by: Some(reviewer),
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(ResearchDedupeStoreError::SourceAlreadyClustered(id)) if id == s2
        ),
        "a source belongs to one cluster only: {refused:?}"
    );

    // merge requires a member survivor; a non-member survivor is refused.
    let refused = resolution_resolve_tx(
        &mut tx,
        tenant,
        &NewDedupeResolution {
            cluster_id: cluster.cluster.id,
            resolution: "merge".to_owned(),
            survivor_source_id: None,
            rationale: "duplicate".to_owned(),
            decided_by: Some(reviewer),
        },
    )
    .await;
    assert!(matches!(refused, Err(ResearchDedupeStoreError::Invalid(_))));
    let refused = resolution_resolve_tx(
        &mut tx,
        tenant,
        &NewDedupeResolution {
            cluster_id: cluster.cluster.id,
            resolution: "merge".to_owned(),
            survivor_source_id: Some(s3),
            rationale: "duplicate".to_owned(),
            decided_by: Some(reviewer),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchDedupeStoreError::Invalid(_))),
        "the survivor must be a cluster member: {refused:?}"
    );

    let resolved = resolution_resolve_tx(
        &mut tx,
        tenant,
        &NewDedupeResolution {
            cluster_id: cluster.cluster.id,
            resolution: "merge".to_owned(),
            survivor_source_id: Some(s1),
            rationale: "same DOI".to_owned(),
            decided_by: Some(reviewer),
        },
    )
    .await
    .expect("merge the cluster");
    let first = resolved.current_resolution.clone().expect("a resolution");
    assert_eq!(first.resolution, "merge");
    assert_eq!(first.survivor_source_id, Some(s1));
    assert!(first.supersedes_resolution_id.is_none());

    // A correction is a superseding row.
    let corrected = resolution_resolve_tx(
        &mut tx,
        tenant,
        &NewDedupeResolution {
            cluster_id: cluster.cluster.id,
            resolution: "split".to_owned(),
            survivor_source_id: None,
            rationale: "different populations".to_owned(),
            decided_by: Some(reviewer),
        },
    )
    .await
    .expect("split the cluster");
    let second = corrected.current_resolution.clone().expect("a resolution");
    assert_eq!(second.resolution, "split");
    assert_eq!(second.supersedes_resolution_id, Some(first.id));

    let listed = cluster_list_tx(&mut tx, tenant, version.id)
        .await
        .expect("list clusters");
    assert_eq!(listed.len(), 1);
    assert_eq!(
        listed[0].current_resolution.as_ref().map(|row| row.id),
        Some(second.id)
    );

    tx.commit().await.expect("commit");
}

/// Scores — a proposal-only score is appended and never writes a decision.
#[tokio::test]
async fn screen_scores_are_proposals_only_and_never_write_a_decision() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-score").await;
    let tenant = tenant_of(&seeded);
    let reviewer = seeded.user;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol(&db, &mut tx, tenant, reviewer, 2).await;
    let source = register_source(&mut tx, tenant, reviewer, "Trial A").await;

    let score = score_propose_tx(
        &mut tx,
        tenant,
        &NewScreeningScore {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            score: 0.82,
            rank: Some(1),
            scorer: "laya-ranker/v1".to_owned(),
            rationale: "title and abstract match".to_owned(),
            features: json!({"title_similarity": 0.8}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
        },
    )
    .await
    .expect("propose the score");
    assert!((score.score - 0.82).abs() < 1e-6);
    assert_eq!(score.rank, Some(1));
    assert_eq!(score.proposed_by_kind, "agent");

    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_screening_decision WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_one(&mut *tx)
            .await
            .expect("count decisions");
    assert_eq!(decisions, 0, "a score never writes a decision");

    let refused = score_propose_tx(
        &mut tx,
        tenant,
        &NewScreeningScore {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            score: 1.5,
            rank: None,
            scorer: "laya-ranker/v1".to_owned(),
            rationale: String::new(),
            features: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::Invalid(_))),
        "a score above 1 is refused: {refused:?}"
    );

    let listed = score_list_tx(&mut tx, tenant, version.id, None, None)
        .await
        .expect("list scores");
    assert_eq!(listed.len(), 1);

    tx.commit().await.expect("commit");
}

/// RLS — the ten new tables carry ENABLE + FORCE RLS and the tenant_isolation policy; a
/// cross-tenant read is invisible.
#[tokio::test]
async fn research_screening_tables_force_rls() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "research-screening-rls-a").await;
    let b = support::seed_tenant(&db.super_pool, "research-screening-rls-b").await;
    for table in [
        "research_screening_policy",
        "research_screening_assignment",
        "research_screening_decision",
        "research_screening_conflict",
        "research_screening_adjudication",
        "research_screening_score",
        "research_screening_result",
        "research_dedupe_cluster",
        "research_dedupe_member",
        "research_dedupe_resolution",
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

    // Tenant A creates an assignment; tenant B's scoped transaction cannot read it.
    let tenant_a = tenant_of(&a);
    let tenant_b = tenant_of(&b);
    let seat_a = seed_seat(&db, a.tenant, "Reviewer A", Some(a.user), None).await;
    let mut tx = begin_scoped(&db.runtime, tenant_a).await.expect("scope A");
    let version = locked_protocol(&db, &mut tx, tenant_a, a.user, 2).await;
    let source = register_source(&mut tx, tenant_a, a.user, "A report").await;
    let assignment = assign(
        &mut tx,
        tenant_a,
        version.id,
        source,
        "title_abstract",
        seat_a,
        a.user,
    )
    .await;
    tx.commit().await.expect("commit A");

    let mut tx_b = begin_scoped(&db.runtime, tenant_b).await.expect("scope B");
    let hidden = assignment_get_tx(&mut tx_b, tenant_b, assignment).await;
    assert!(
        matches!(hidden, Err(ResearchScreeningStoreError::NotFound(_))),
        "a screening assignment is invisible across tenants: {hidden:?}"
    );
}

/// R13 audit — the database CHECK refuses an active auto-exclusion policy that carries an
/// empty required field, even for a direct write that skips the store validation.
#[tokio::test]
async fn the_database_refuses_an_active_policy_with_an_empty_required_field() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-policy-check").await;
    let refused = sqlx::query(
        "INSERT INTO research_screening_policy
             (tenant_id, status, validation_set, error_thresholds, monitoring,
              verification_policy, reversible_audit, activated_at)
         VALUES ($1, 'active', '{}'::jsonb, '{\"max\": 0.1}'::jsonb, '{\"on\": true}'::jsonb,
                 '{\"verify\": true}'::jsonb, true, now())",
    )
    .bind(seeded.tenant)
    .execute(&db.super_pool)
    .await;
    assert!(
        refused.is_err(),
        "an active policy with an empty validation_set is refused by the CHECK: {refused:?}"
    );
    let complete = sqlx::query(
        "INSERT INTO research_screening_policy
             (tenant_id, status, validation_set, error_thresholds, monitoring,
              verification_policy, reversible_audit, activated_at)
         VALUES ($1, 'active', '{\"set_id\": \"v1\"}'::jsonb, '{\"max\": 0.1}'::jsonb,
                 '{\"on\": true}'::jsonb, '{\"verify\": true}'::jsonb, true, now())",
    )
    .bind(seeded.tenant)
    .execute(&db.super_pool)
    .await;
    assert!(
        complete.is_ok(),
        "a complete active policy is admitted: {complete:?}"
    );
}

/// R15.1 — a validation set bound to a corpus version must name a sealed corpus version of the
/// tenant; the monitoring stopping rule stops machine exclusions at its declared count; and an
/// overridden machine exclusion counts against the declared false-exclusion threshold.
#[tokio::test]
async fn screening_policy_binds_a_sealed_corpus_and_enforces_thresholds_and_stopping_rule() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-r151").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol(&db, &mut tx, tenant, reviewer_a, 1).await;
    let source_a = register_source(&mut tx, tenant, reviewer_a, "Trial A").await;
    let source_b = register_source(&mut tx, tenant, reviewer_a, "Trial B").await;
    let assignment_a = assign(
        &mut tx,
        tenant,
        version.id,
        source_a,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let assignment_b = assign(
        &mut tx,
        tenant,
        version.id,
        source_b,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;

    // An open corpus version cannot be the bound (locked) validation set.
    let corpus_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_corpus (tenant_id, key, title)
         VALUES ($1, 'r151-validation', 'Validation corpus')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed corpus");
    let corpus_version: Uuid = sqlx::query_scalar(
        "INSERT INTO research_corpus_version (tenant_id, corpus_id, version_no)
         VALUES ($1, $2, 1)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(corpus_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed corpus version");
    let refused = policy_set_tx(
        &mut tx,
        tenant,
        &NewScreeningPolicy {
            protocol_id: None,
            status: "active".to_owned(),
            validation_set: Some(json!({
                "set_id": "validation-2026",
                "size": 200,
                "corpus_version_id": corpus_version
            })),
            error_thresholds: Some(json!({"max_false_exclusion_rate": 0.5})),
            monitoring: Some(json!({"stopping_rule": "stop at one exclusion",
                                     "max_machine_exclusions": 1})),
            verification_policy: Some(json!({"sample_rate": 0.1})),
            reversible_audit: Some(true),
            actor: Some(reviewer_a),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchScreeningStoreError::Invalid(_))),
        "an open corpus version cannot be the bound validation set: {refused:?}"
    );

    // Seal the version: the same policy now activates.
    sqlx::query(
        "UPDATE research_corpus_version
            SET status = 'sealed', sealed_by = $3, sealed_at = now(), content_hash = $4,
                member_hashes = '[1]'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(corpus_version)
    .bind(seeded.user)
    .bind("dd".repeat(32))
    .execute(&db.super_pool)
    .await
    .expect("seal the validation corpus version");
    let active = policy_set_tx(
        &mut tx,
        tenant,
        &NewScreeningPolicy {
            protocol_id: None,
            status: "active".to_owned(),
            validation_set: Some(json!({
                "set_id": "validation-2026",
                "size": 200,
                "corpus_version_id": corpus_version
            })),
            error_thresholds: Some(json!({"max_false_exclusion_rate": 0.5})),
            monitoring: Some(json!({"stopping_rule": "stop at one exclusion",
                                     "max_machine_exclusions": 1})),
            verification_policy: Some(json!({"sample_rate": 0.1})),
            reversible_audit: Some(true),
            actor: Some(reviewer_a),
        },
    )
    .await
    .expect("activate the policy bound to a sealed validation set");
    assert_eq!(active.status, "active");

    // The first machine exclusion is admitted; the second is stopped by the stopping rule.
    let machine = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment_a,
            decision: "exclude".to_owned(),
            reason_code: "auto_not_population".to_owned(),
            rationale: "below the threshold".to_owned(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("the first machine exclude is admitted");
    let stopped = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment_b,
            decision: "exclude".to_owned(),
            reason_code: "auto_not_population".to_owned(),
            rationale: String::new(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await;
    assert!(
        matches!(
            stopped,
            Err(ResearchScreeningStoreError::PolicyStoppingRuleReached(_))
        ),
        "the stopping rule stops the second machine exclude: {stopped:?}"
    );

    // A human overrides the machine exclusion with an include: one false exclusion. With the
    // stopping rule removed, the declared false-exclusion threshold now refuses the next
    // machine exclude.
    let overridden = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment_a,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: "the machine exclusion was wrong".to_owned(),
            decided_by_user_id: Some(reviewer_a),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: Some(machine.id),
        },
    )
    .await
    .expect("a human decision supersedes the machine exclude");
    assert_eq!(overridden.decision, "include");
    let _updated = policy_set_tx(
        &mut tx,
        tenant,
        &NewScreeningPolicy {
            protocol_id: None,
            status: "active".to_owned(),
            validation_set: None,
            error_thresholds: Some(json!({"max_false_exclusion_rate": 0.5,
                                          "max_false_exclusions": 1})),
            monitoring: Some(json!({"stopping_rule": "no count limit"})),
            verification_policy: None,
            reversible_audit: None,
            actor: Some(reviewer_a),
        },
    )
    .await
    .expect("update the policy thresholds");
    let threshold = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment_b,
            decision: "exclude".to_owned(),
            reason_code: "auto_not_population".to_owned(),
            rationale: String::new(),
            decided_by_user_id: None,
            decided_by_kind: "agent".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await;
    assert!(
        matches!(
            threshold,
            Err(ResearchScreeningStoreError::PolicyThresholdExceeded(_))
        ),
        "the overridden machine exclusion reaches the false-exclusion threshold: {threshold:?}"
    );

    tx.commit().await.expect("commit");
}

/// R15.3 — `research.flow` ties the PRISMA identification counts to the executed search runs of
/// the protocol version: the sources the runs registered, the run count and the hit count;
/// sources assigned without a recorded search run count as other identified sources.
#[tokio::test]
async fn flow_identification_counts_tie_to_search_runs() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-screening-r153").await;
    let tenant = tenant_of(&seeded);
    let reviewer_a = seeded.user;
    let seat_a = seed_seat(&db, seeded.tenant, "Reviewer A", Some(reviewer_a), None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let version = locked_protocol(&db, &mut tx, tenant, reviewer_a, 1).await;
    let from_search = register_source(&mut tx, tenant, reviewer_a, "Search hit").await;
    let other_source = register_source(&mut tx, tenant, reviewer_a, "Hand assigned").await;
    let _ = assign(
        &mut tx,
        tenant,
        version.id,
        from_search,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;
    let _ = assign(
        &mut tx,
        tenant,
        version.id,
        other_source,
        "title_abstract",
        seat_a,
        reviewer_a,
    )
    .await;

    // Commit the setup: the superuser seed below references the protocol version, which an
    // uncommitted transaction is invisible to.
    tx.commit().await.expect("commit");

    let strategy_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_search_strategy
             (tenant_id, project_id, protocol_version_id, name, databases, queries)
         VALUES ($1, $2, $3, 'R15.3 strategy', '[\"openalex\"]'::jsonb,
                 '[{\"text\": \"telemonitoring\"}]'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(version.id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed search strategy");
    let results = json!([
        {
            "query": "telemonitoring",
            "hit_count": 10,
            "source_ids": [from_search.to_string()]
        },
        {"query": "remote monitoring", "hit_count": 2, "source_ids": []}
    ]);
    sqlx::query(
        "INSERT INTO research_search_run
             (tenant_id, project_id, protocol_version_id, strategy_id, status, results,
              hit_count, source_count, input_hash)
         VALUES ($1, $2, $3, $4, 'completed', $5, 12, 1, $6)",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(version.id)
    .bind(strategy_id)
    .bind(&results)
    .bind("aa".repeat(32))
    .execute(&db.super_pool)
    .await
    .expect("seed search run");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let flow = flow_tx(&mut tx, tenant, version.id).await.expect("flow");
    assert_eq!(flow.counts["records_identified"], 2);
    assert_eq!(
        flow.counts["records_identified_search"], 1,
        "the source registered by the search run is a search identification"
    );
    assert_eq!(
        flow.counts["records_identified_other"], 1,
        "the hand-assigned source is an other identification"
    );
    assert_eq!(flow.counts["search_runs"], 1);
    assert_eq!(flow.counts["search_hits"], 12);
    tx.commit().await.expect("commit");
}
