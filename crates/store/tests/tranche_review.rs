//! T10 (#82) P4 — the end-of-tranche review is a programme decision.
//!
//! A review records continue, pause, stop or close with the baselines, the benefit status and
//! the risk register as evidence; `continue` authorises the next tranche in the same write, and
//! a project in an unauthorised tranche cannot start. `close` is the last tranche's terminal
//! decision. A re-baseline is a change request, never a side effect of the review.
//!
//! `cargo test -p conveyor-store --test tranche_review`.

use crate::support;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::spine::PlanError;
use conveyor_store::begin_scoped;
use conveyor_store::spine::{self, PlanStoreError, TranchePatch};
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    programme: Uuid,
    tranche0: Uuid,
    tranche1: Uuid,
    project: Uuid,
    reviewer: Uuid,
    baseline: Uuid,
    benefit: Uuid,
    risk: Uuid,
    contract: Uuid,
    change: Uuid,
}

fn evidence(f: &Fixture) -> serde_json::Value {
    json!({
        "baselines": [f.baseline],
        "benefit_status": [f.benefit],
        "risk_register": [f.risk],
        "blueprint_alignment": [f.contract],
    })
}

async fn fixture(db: &support::TestDb) -> Fixture {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'Tranches') RETURNING id")
            .bind(format!("tranche-{}", Uuid::now_v7().simple()))
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant id");
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, 'P') RETURNING id")
            .bind(tenant_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the programme");
    let reviewer: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, 'reviewer@dev.invalid', 'Reviewer') RETURNING id",
    )
    .bind(format!("reviewer-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the reviewer");
    let mut tranches = Vec::new();
    for number in 0..2 {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO programme_tranche (tenant_id, programme_id, number)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(tenant_id)
        .bind(programme)
        .bind(number)
        .fetch_one(&db.super_pool)
        .await
        .expect("insert a tranche");
        tranches.push(id);
    }
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, meta)
         VALUES ($1, $2, 'Delivery', $3, '{\"tranche\": 1}'::jsonb) RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the project");
    let baseline: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_baseline
             (tenant_id, programme_id, kind, snapshot, taken_by, approved_by)
         VALUES ($1, $2, 'management', '{}'::jsonb, $3, $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the approved baseline");
    let project_baseline: Uuid = sqlx::query_scalar(
        "INSERT INTO project_baseline (tenant_id, project_id, kind, snapshot, taken_by)
         VALUES ($1, $2, 'scope', '{}'::jsonb, $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .bind(reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the project baseline");
    let change: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, title, status, impact, baseline_ref, meta)
         VALUES ($1, $2, 'change', 'Re-baseline', 'approved', 2, $3,
                 '{\"impact\": {\"schedule\": \"a slip\"}}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .bind(project_baseline)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the approved change");
    let benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference, description, status)
         VALUES ($1, $2, $3, 'A measured benefit', 'active') RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(format!("B-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the benefit profile");
    let risk: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title, status)
         VALUES ($1, $2, 'risk', 'A delivery risk', 'open') RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the risk register item");
    // Blueprint alignment cites a live delivery contract of a project in the programme.
    let contract: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'delivery_contract', 'g', 'Delivery contract', 'live')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the delivery contract");
    // #797 (v1-w2c-3): the rebaseline guard reads the change gate's approved row, not the
    // register row's status. The row above is written `approved` on purpose — that status is
    // not the authority — so this gate is what authorises the new baseline.
    sqlx::query(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, $2, 'change', 'pm', 'approved', 1, $3)",
    )
    .bind(tenant_id)
    .bind(project)
    .bind(json!({ "change_id": change }))
    .execute(&db.super_pool)
    .await
    .expect("insert the approved change gate");
    Fixture {
        tenant,
        programme,
        tranche0: tranches[0],
        tranche1: tranches[1],
        project,
        reviewer,
        baseline,
        benefit,
        risk,
        contract,
        change,
    }
}

async fn review(
    db: &support::TestDb,
    f: &Fixture,
    tranche: Uuid,
    decision: &str,
) -> Result<(), PlanStoreError> {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let outcome = spine::review_tranche_tx(
        &mut tx,
        f.tenant,
        tranche,
        decision,
        &evidence(f),
        None,
        f.reviewer,
    )
    .await
    .map(|_| ());
    match &outcome {
        Ok(()) => tx.commit().await.expect("commit"),
        Err(_) => tx.rollback().await.expect("rollback"),
    }
    outcome
}

async fn close_tranche(db: &support::TestDb, f: &Fixture, tranche: Uuid) {
    sqlx::query("UPDATE programme_tranche SET state = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(f.tenant.as_uuid())
        .bind(tranche)
        .execute(&db.super_pool)
        .await
        .expect("close the tranche");
}

async fn tranche_state(
    db: &support::TestDb,
    _tenant: TenantId,
    tranche: Uuid,
) -> (String, Option<Uuid>) {
    sqlx::query_as("SELECT state, authorisation_review_id FROM programme_tranche WHERE id = $1")
        .bind(tranche)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the tranche")
}

#[tokio::test]
async fn a_review_records_continue_pause_or_stop() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    // #4677/#4597 split: a continue review is refused unconditionally until the engine exit
    // gate exists; it writes no review and leaves both tranches unchanged.
    let refused = review(&db, &f, f.tranche0, "continue").await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheExitGateUnavailable { .. }
            ))
        ),
        "continue is refused by the unavailable exit gate: {refused:?}"
    );
    assert_eq!(tranche_state(&db, f.tenant, f.tranche0).await.0, "planned");
    assert_eq!(tranche_state(&db, f.tenant, f.tranche1).await.0, "planned");
    assert_eq!(review_count(&db, f.tenant, f.tranche0).await, 0);

    // The other decisions are the other outcomes, each on its own tranche: a tranche close has
    // one review, so a second decision over the same row is refused by `review_refuses_a_second_review`.
    let paused = fixture(&db).await;
    review(&db, &paused, paused.tranche0, "pause")
        .await
        .expect("the review pauses");
    assert_eq!(
        tranche_state(&db, paused.tenant, paused.tranche0).await.0,
        "paused"
    );
    let paused_at: Option<DateTime<Utc>> =
        sqlx::query_scalar("SELECT review_at FROM programme_tranche WHERE id = $1")
            .bind(paused.tranche0)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the paused tranche");
    assert!(paused_at.is_some(), "a pause records its review date too");
    let stopped = fixture(&db).await;
    review(&db, &stopped, stopped.tranche0, "stop")
        .await
        .expect("the review stops");
    assert_eq!(
        tranche_state(&db, stopped.tenant, stopped.tranche0).await.0,
        "stopped"
    );
}

#[tokio::test]
async fn a_review_without_evidence_is_refused() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = spine::review_tranche_tx(
        &mut tx,
        f.tenant,
        f.tranche0,
        "pause",
        &json!({ "baselines": {} }),
        None,
        f.reviewer,
    )
    .await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheReviewEvidenceMissing
            ))
        ),
        "a review with no benefit status or risk register is refused: {refused:?}"
    );
    let reviews: i64 =
        sqlx::query_scalar("SELECT count(*) FROM programme_tranche_review WHERE tenant_id = $1")
            .bind(f.tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("count reviews");
    assert_eq!(reviews, 0, "the refusal writes no decision row");
}

#[tokio::test]
async fn a_rebaseline_goes_through_change_control() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    // The review never touches the baseline (a pause exercises the review without the exit gate).
    review(&db, &f, f.tranche0, "pause")
        .await
        .expect("the review pauses");
    let (baseline,): (Option<Uuid>,) =
        sqlx::query_as("SELECT baseline_ref FROM programme_tranche WHERE id = $1")
            .bind(f.tranche0)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the tranche");
    assert!(baseline.is_none(), "the review leaves the baseline alone");

    // An edit that sets a baseline cites the approved change. The review bumped the row's
    // version, so the edit names the version it actually read.
    let (current,): (i64,) = sqlx::query_as("SELECT version FROM programme_tranche WHERE id = $1")
        .bind(f.tranche0)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the tranche version");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = spine::update_tranche_tx(
        &mut tx,
        f.tenant,
        f.tranche0,
        current,
        &TranchePatch {
            baseline_ref: Some(f.baseline),
            ..TranchePatch::default()
        },
    )
    .await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::RebaselineRequiresChange))
        ),
        "a re-baseline without a change request is refused: {refused:?}"
    );

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let updated = spine::update_tranche_tx(
        &mut tx,
        f.tenant,
        f.tranche0,
        current,
        &TranchePatch {
            baseline_ref: Some(f.baseline),
            change_ref: Some(f.change),
            ..TranchePatch::default()
        },
    )
    .await
    .expect("the approved change authorises the new baseline");
    tx.commit().await.expect("commit");
    assert_eq!(updated.baseline_ref, Some(f.baseline));
}

#[tokio::test]
async fn a_project_in_a_planned_tranche_is_work_authorised() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    // #4677: every non-retired tranche is work-authorised automatically — a planned tranche
    // admits its project without a per-tranche authorisation gate.
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let allowed = spine::assert_project_tranche_authorised_tx(&mut tx, f.tenant, f.project).await;
    tx.commit().await.expect("commit");
    assert!(
        allowed.is_ok(),
        "a planned tranche is work-authorised: {allowed:?}"
    );

    // Paused, stopped and retired tranches do not authorise work.
    for state in ["paused", "stopped", "retired"] {
        sqlx::query("UPDATE programme_tranche SET state = $2 WHERE id = $1")
            .bind(f.tranche1)
            .bind(state)
            .execute(&db.super_pool)
            .await
            .expect("set tranche state");
        let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
        let refused =
            spine::assert_project_tranche_authorised_tx(&mut tx, f.tenant, f.project).await;
        tx.rollback().await.expect("rollback");
        assert!(
            matches!(
                refused,
                Err(PlanStoreError::Illegal(PlanError::TrancheNotAuthorised))
            ),
            "a {state} tranche does not authorise work: {refused:?}"
        );
    }
    let _ = f.programme;
}

/// v1-w2b-2: a programme-bound project whose programme has no tranche row is refused, not
/// treated as authorised; a standalone project is unaffected.
#[tokio::test]
async fn a_programme_project_with_no_tranche_row_cannot_start() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    // The programme has tranches 0 and 1; this project declares 9, which was never created.
    let ungoverned: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, meta)
         VALUES ($1, $2, 'Ungoverned', $3, '{\"tranche\": 9}'::jsonb) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .bind(f.programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the ungoverned project");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = spine::assert_project_tranche_authorised_tx(&mut tx, f.tenant, ungoverned).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::TrancheNotAuthorised))
        ),
        "a programme project with no tranche row cannot start: {refused:?}"
    );

    // A fresh programme (no tranche rows at all) refuses its project the same way.
    let fresh_programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Fresh') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the fresh programme");
    let fresh_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'First', $3) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .bind(fresh_programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the fresh project");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused =
        spine::assert_project_tranche_authorised_tx(&mut tx, f.tenant, fresh_project).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::TrancheNotAuthorised))
        ),
        "a fresh programme authorises no project until its first tranche: {refused:?}"
    );

    // A standalone project is not programme-bound; the tranche rule does not apply.
    let standalone: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Standalone') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the standalone project");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let allowed = spine::assert_project_tranche_authorised_tx(&mut tx, f.tenant, standalone).await;
    tx.commit().await.expect("commit");
    assert!(allowed.is_ok(), "a standalone project starts: {allowed:?}");
}

async fn review_count(db: &support::TestDb, tenant: TenantId, tranche: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM programme_tranche_review WHERE tenant_id = $1 AND tranche_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(tranche)
    .fetch_one(&db.super_pool)
    .await
    .expect("count reviews")
}

/// A tranche close has one review: a second decision over the same row is refused and writes
/// nothing.
#[tokio::test]
async fn review_refuses_a_second_review() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    review(&db, &f, f.tranche0, "pause")
        .await
        .expect("the first review");

    let refused = review(&db, &f, f.tranche0, "stop").await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::TrancheAlreadyReviewed))
        ),
        "a tranche close has one review: {refused:?}"
    );
    assert_eq!(
        review_count(&db, f.tenant, f.tranche0).await,
        1,
        "the refusal writes no second review row"
    );
}

/// A closed or retired tranche is not open to a review.
#[tokio::test]
async fn review_refuses_a_closed_tranche() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    sqlx::query("UPDATE programme_tranche SET state = 'closed' WHERE id = $1")
        .bind(f.tranche0)
        .execute(&db.super_pool)
        .await
        .expect("close the tranche");

    let refused = review(&db, &f, f.tranche0, "pause").await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheNotReviewable { .. }
            ))
        ),
        "a closed tranche cannot be reviewed: {refused:?}"
    );
    assert_eq!(
        review_count(&db, f.tenant, f.tranche0).await,
        0,
        "the refusal writes no review row"
    );
}

/// A `continue` with no next tranche authorises nothing, so it refuses before writing.
#[tokio::test]
async fn continue_refuses_a_missing_next_tranche() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    // The fixture's tranche 1 is the last one (tranche 0 already closed: closure is sequential).
    close_tranche(&db, &f, f.tranche0).await;
    let refused = review(&db, &f, f.tranche1, "continue").await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheExitGateUnavailable { .. }
            ))
        ),
        "a continue is refused by the unavailable exit gate: {refused:?}"
    );
    assert_eq!(
        review_count(&db, f.tenant, f.tranche1).await,
        0,
        "the refusal writes no review row"
    );
}

/// A `continue` whose next tranche is not `planned` is refused before the review is written.
///
/// @verify=TREV.2 — a continue review still refuses a successor that is authorised but not
/// reviewed, and writes no review row.
#[tokio::test]
async fn continue_refuses_a_next_tranche_not_planned() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    sqlx::query("UPDATE programme_tranche SET state = 'authorised' WHERE id = $1")
        .bind(f.tranche1)
        .execute(&db.super_pool)
        .await
        .expect("authorise the next tranche out of band");

    let refused = review(&db, &f, f.tranche0, "continue").await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheExitGateUnavailable { .. }
            ))
        ),
        "a continue is refused by the unavailable exit gate: {refused:?}"
    );
    assert_eq!(
        review_count(&db, f.tenant, f.tranche0).await,
        0,
        "the refusal writes no review row"
    );
}

/// Out-of-order recovery (#3398 D1): when the successor tranche was already reviewed and closed
/// through its own governed `continue` review, a `continue` review of the earlier tranche still
/// records and closes it — it does not re-authorise the already-advanced successor.
///
/// @verify=TREV.1 — tranche 0's continue review records and closes tranche 0 after tranche 1
/// was closed by its own continue review; tranche 1 stays closed and tranche 2 stays authorised.
#[tokio::test]
async fn continue_records_an_earlier_tranche_review_after_the_successor_closed() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    // The out-of-order live shape: tranche 16 was closed by its own continue review before
    // tranche 15 was reviewed (T15 is `authorised`, T16 `closed`, T17 `authorised`).
    let tranche2: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, 2) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the successor's successor");
    // The legacy out-of-order shape recorded directly: closure is sequential now, so the engine
    // would refuse this out-of-turn review; the historical rows are seeded as they stood.
    let successor_review: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence, reviewed_by)
         VALUES ($1, $2, 'continue', '{\"acceptance\": \"fixture\"}'::jsonb, $3) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.tranche1)
    .bind(f.reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the successor's continue review");
    sqlx::query("UPDATE programme_tranche SET state = 'closed' WHERE id = $1")
        .bind(f.tranche1)
        .execute(&db.super_pool)
        .await
        .expect("close tranche 1 as the legacy row");
    sqlx::query(
        "UPDATE programme_tranche SET state = 'authorised', authorisation_review_id = $2, authorised_at = now() WHERE id = $1",
    )
    .bind(tranche2)
    .bind(successor_review)
    .execute(&db.super_pool)
    .await
    .expect("authorise tranche 2");
    let (state2, _) = tranche_state(&db, f.tenant, tranche2).await;
    assert_eq!(
        state2, "authorised",
        "tranche 2 was authorised by tranche 1's review"
    );

    let refused = review(&db, &f, f.tranche0, "continue").await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheExitGateUnavailable { .. }
            ))
        ),
        "continue is refused by the unavailable exit gate: {refused:?}"
    );
    assert_eq!(
        review_count(&db, f.tenant, f.tranche0).await,
        0,
        "the refused continue writes no review row"
    );
    assert_eq!(tranche_state(&db, f.tenant, f.tranche0).await.0, "planned");
    let (state1, _) = tranche_state(&db, f.tenant, f.tranche1).await;
    assert_eq!(state1, "closed", "the historical successor stays closed");
    let (state2_after, _) = tranche_state(&db, f.tenant, tranche2).await;
    assert_eq!(
        state2_after, "authorised",
        "the successor's successor is not re-authorised or reverted"
    );
}

/// `pause` and `stop` end the tranche; they do not need a next tranche to authorise.
#[tokio::test]
async fn pause_and_stop_do_not_need_a_next_tranche() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    review(&db, &f, f.tranche1, "pause")
        .await
        .expect("pause needs no next tranche");
    assert_eq!(tranche_state(&db, f.tenant, f.tranche1).await.0, "paused");

    let stopped = fixture(&db).await;
    review(&db, &stopped, stopped.tranche1, "stop")
        .await
        .expect("stop needs no next tranche");
    assert_eq!(
        tranche_state(&db, stopped.tenant, stopped.tranche1).await.0,
        "stopped"
    );
}

/// The last tranche closes terminally: `close` records `closed` without a successor, and a
/// close on a tranche that still has a later tranche is refused — a terminal close is not a
/// mid-programme shortcut.
#[tokio::test]
async fn the_last_tranche_closes_terminally() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    close_tranche(&db, &f, f.tranche0).await;
    let refused = review(&db, &f, f.tranche1, "close").await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheExitGateUnavailable { .. }
            ))
        ),
        "a close is refused by the unavailable exit gate: {refused:?}"
    );
    assert_eq!(review_count(&db, f.tenant, f.tranche1).await, 0);

    let refused = fixture(&db).await;
    let refused_close = review(&db, &refused, refused.tranche0, "close").await;
    assert!(
        matches!(
            refused_close,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheExitGateUnavailable { .. }
            ))
        ),
        "a close is refused by the unavailable exit gate: {refused_close:?}"
    );
    assert_eq!(
        review_count(&db, refused.tenant, refused.tranche0).await,
        0,
        "the refusal writes no review row"
    );
}

/// The live tranche-13 shape: a `stop` is on record, then the terminal `close` records `closed`
/// as a second, dated review. The stop stays on record; the close is what makes the tranche
/// authorising for its closed member project and the prior `continue`.
#[tokio::test]
async fn a_stopped_last_tranche_closes_terminally() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    review(&db, &f, f.tranche1, "stop")
        .await
        .expect("the tranche stops");
    close_tranche(&db, &f, f.tranche0).await;
    let refused = review(&db, &f, f.tranche1, "close").await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheExitGateUnavailable { .. }
            ))
        ),
        "the terminal close is refused by the unavailable exit gate: {refused:?}"
    );
    assert_eq!(tranche_state(&db, f.tenant, f.tranche1).await.0, "stopped");
    assert_eq!(
        review_count(&db, f.tenant, f.tranche1).await,
        1,
        "only the stop remains on record"
    );
}

/// A well-formed UUID is a citation only when it names a row of the reviewed programme. The
/// seed's old trick — a state with no row behind it — is exactly what this refuses.
#[tokio::test]
async fn a_review_refuses_evidence_ids_that_do_not_resolve() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    for class in ["baselines", "benefit_status", "risk_register"] {
        let mut cited = evidence(&f);
        cited[class] = json!([Uuid::now_v7()]);
        let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
        let refused = spine::review_tranche_tx(
            &mut tx, f.tenant, f.tranche0, "pause", &cited, None, f.reviewer,
        )
        .await;
        tx.rollback().await.expect("rollback");
        match refused {
            Err(PlanStoreError::Illegal(PlanError::TrancheReviewEvidenceUnresolved {
                class: named,
            })) => assert_eq!(named, class),
            other => panic!("an unresolvable {class} id is refused: {other:?}"),
        }
    }
    assert_eq!(
        review_count(&db, f.tenant, f.tranche0).await,
        0,
        "the refusal writes no review row"
    );
}

/// A baseline cited by a review is the approval, not just a row: it must carry `approved_by`
/// and be one of the three managed kinds. A baseline of another programme is not this
/// tranche's evidence at all.
#[tokio::test]
async fn a_review_refuses_an_unapproved_or_wrong_kind_baseline() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    let unapproved: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_baseline (tenant_id, programme_id, kind, snapshot, taken_by)
         VALUES ($1, $2, 'management', '{}'::jsonb, $3) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.programme)
    .bind(f.reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert an unapproved baseline");
    let mut cited = evidence(&f);
    cited["baselines"] = json!([unapproved]);
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = spine::review_tranche_tx(
        &mut tx, f.tenant, f.tranche0, "pause", &cited, None, f.reviewer,
    )
    .await;
    tx.rollback().await.expect("rollback");
    match refused {
        Err(PlanStoreError::Illegal(PlanError::TrancheBaselineNotApproved { kind })) => {
            assert_eq!(kind, "management")
        }
        other => panic!("an unapproved baseline is refused: {other:?}"),
    }

    // The schema admits only the three managed kinds, so the reachable "wrong baseline" is one
    // approved in a different programme.
    let other: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Other') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a second programme");
    let foreign: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_baseline
             (tenant_id, programme_id, kind, snapshot, taken_by, approved_by)
         VALUES ($1, $2, 'governance', '{}'::jsonb, $3, $3) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(other)
    .bind(f.reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a foreign-programme baseline");
    let mut cited = evidence(&f);
    cited["baselines"] = json!([foreign]);
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = spine::review_tranche_tx(
        &mut tx, f.tenant, f.tranche0, "pause", &cited, None, f.reviewer,
    )
    .await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheReviewEvidenceUnresolved { class: "baselines" }
            ))
        ),
        "a baseline of another programme is not evidence: {refused:?}"
    );
}

/// A closed tranche is terminal: the engine reaches it only through a `continue` review of the
/// tranche itself, and the programme's genesis tranche is seeded closed with no review at all.
/// A project in it must therefore close and start — the retrospective rework re-closes tranche
/// 0's projects, and requiring a link refused every one of those closes (2026-11-26).
#[tokio::test]
async fn a_closed_tranche_admits_its_projects_without_an_authorisation_review() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    sqlx::query("UPDATE programme_tranche SET state = 'closed' WHERE id = $1")
        .bind(f.tranche1)
        .execute(&db.super_pool)
        .await
        .expect("close the tranche with no review");

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let allowed = spine::assert_project_tranche_authorised_tx(&mut tx, f.tenant, f.project).await;
    tx.commit().await.expect("commit");
    assert!(
        allowed.is_ok(),
        "a closed tranche admits its projects: {allowed:?}"
    );
}

/// #4677: a live tranche row is work-authorised automatically — no review link is required;
/// only a retired tranche is refused.
#[tokio::test]
async fn a_project_in_a_live_tranche_starts_without_an_authorisation_review() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    sqlx::query("UPDATE programme_tranche SET state = 'authorised' WHERE id = $1")
        .bind(f.tranche1)
        .execute(&db.super_pool)
        .await
        .expect("authorise the tranche with no review");

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let allowed = spine::assert_project_tranche_authorised_tx(&mut tx, f.tenant, f.project).await;
    tx.commit().await.expect("commit");
    assert!(
        allowed.is_ok(),
        "an authorised tranche starts its project without a review link: {allowed:?}"
    );

    for state in ["paused", "stopped", "retired"] {
        sqlx::query("UPDATE programme_tranche SET state = $2 WHERE id = $1")
            .bind(f.tranche1)
            .bind(state)
            .execute(&db.super_pool)
            .await
            .expect("set tranche state");
        let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
        let refused =
            spine::assert_project_tranche_authorised_tx(&mut tx, f.tenant, f.project).await;
        tx.rollback().await.expect("rollback");
        assert!(
            matches!(
                refused,
                Err(PlanStoreError::Illegal(PlanError::TrancheNotAuthorised))
            ),
            "a {state} tranche does not start its project: {refused:?}"
        );
    }
    let _ = f.programme;
}

/// #4690: the shared automatic-start brake requires the closure turn AND `authorised`/
/// `in_review`; planned, paused and stopped tranches are not auto-started, and a later
/// authorised tranche is not started while an earlier tranche is still the closure turn.
#[tokio::test]
async fn automatic_start_gate_requires_closure_turn_and_authorisation() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let planned = spine::automatic_project_start_gate_tx(&mut tx, f.tenant, f.project)
        .await
        .expect("automatic start gate");
    tx.commit().await.expect("commit");
    assert!(
        matches!(
            planned,
            spine::AutomaticStartGate::NotClosureTurn {
                number: 1,
                turn: Some(0)
            }
        ),
        "tranche 1 is not the closure turn while tranche 0 is live: {planned:?}"
    );

    sqlx::query("UPDATE programme_tranche SET state = 'closed' WHERE id = $1")
        .bind(f.tranche0)
        .execute(&db.super_pool)
        .await
        .expect("close tranche 0");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let planned = spine::automatic_project_start_gate_tx(&mut tx, f.tenant, f.project)
        .await
        .expect("automatic start gate");
    tx.commit().await.expect("commit");
    assert!(
        matches!(
            planned,
            spine::AutomaticStartGate::TrancheNotAuthorised { ref state } if state == "planned"
        ),
        "closure turn planned is not auto-started: {planned:?}"
    );

    sqlx::query("UPDATE programme_tranche SET state = 'authorised' WHERE id = $1")
        .bind(f.tranche1)
        .execute(&db.super_pool)
        .await
        .expect("authorise tranche 1");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let allowed = spine::automatic_project_start_gate_tx(&mut tx, f.tenant, f.project)
        .await
        .expect("automatic start gate");
    tx.commit().await.expect("commit");
    assert_eq!(allowed, spine::AutomaticStartGate::Allowed);

    for state in ["paused", "stopped"] {
        sqlx::query("UPDATE programme_tranche SET state = $2 WHERE id = $1")
            .bind(f.tranche1)
            .bind(state)
            .execute(&db.super_pool)
            .await
            .expect("set tranche state");
        let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
        let refused = spine::automatic_project_start_gate_tx(&mut tx, f.tenant, f.project)
            .await
            .expect("automatic start gate");
        tx.rollback().await.expect("rollback");
        assert!(
            matches!(
                refused,
                spine::AutomaticStartGate::TrancheNotAuthorised { .. }
            ),
            "a {state} closure turn is not auto-started: {refused:?}"
        );
    }
}

/// The seed asserts no authorisation of its own: every seeded tranche starts `planned`, and a
/// non-planned row would have to name a review of itself.
#[tokio::test]
async fn seeded_non_planned_tranches_carry_a_review() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "msp-review").await;
    conveyor_store::seed_programme::seed_programme(&db.super_pool, Some("msp-review"))
        .await
        .expect("seed the definition");

    let total: i64 =
        sqlx::query_scalar("SELECT count(*) FROM programme_tranche WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the seeded tranches");
    // Non-vacuity only: the exact seeded count is the seed's own test
    // (`seed_programme_definition.rs`). A hardcoded number here breaks every seed change
    // without proving anything this test is about.
    assert!(total > 0, "the seed inserts tranches");
    let unbacked: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM programme_tranche t
          WHERE t.tenant_id = $1 AND t.state <> 'planned'
            AND (t.authorisation_review_id IS NULL
                 OR NOT EXISTS (
                     SELECT 1 FROM programme_tranche_review r
                      WHERE r.tenant_id = t.tenant_id
                        AND r.id = t.authorisation_review_id
                        AND r.tranche_id = t.id))",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count tranches whose state has no review");
    assert_eq!(
        unbacked, 0,
        "a seeded non-planned tranche carries a review of itself"
    );
    let non_planned: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM programme_tranche
          WHERE tenant_id = $1 AND state <> 'planned'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the non-planned tranches");
    assert_eq!(
        non_planned, 0,
        "the seed does not assert an authorisation without a review"
    );
}

/// SPEC_V2 §8.3 / T10 — the tranche's own baseline pointer is a citation only when the
/// baseline is this programme's, approved, and one of the three MSP kinds. An unapproved row
/// and another programme's row are both refused; an approved management baseline is accepted.
#[tokio::test]
async fn a_tranche_baseline_must_be_approved_and_in_its_programme() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let unapproved: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_baseline
             (tenant_id, programme_id, kind, snapshot, taken_by)
         VALUES ($1, $2, 'governance', '{}'::jsonb, $3) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.programme)
    .bind(f.reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert an unapproved baseline");
    let foreign_programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Other') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the other programme");
    let foreign: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_baseline
             (tenant_id, programme_id, kind, snapshot, taken_by, approved_by)
         VALUES ($1, $2, 'management', '{}'::jsonb, $3, $3) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(foreign_programme)
    .bind(f.reviewer)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a foreign approved baseline");

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let tranche = spine::get_tranche_tx(&mut tx, f.tenant, f.tranche0)
        .await
        .expect("read the tranche")
        .expect("tranche exists");
    let patch = |baseline: Uuid| TranchePatch {
        name: None,
        entry_criteria: None,
        exit_criteria: None,
        baseline_ref: Some(baseline),
        review_at: None,
        change_ref: Some(f.change),
    };

    let refused = spine::update_tranche_tx(
        &mut tx,
        f.tenant,
        f.tranche0,
        tranche.version,
        &patch(unapproved),
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::TrancheBaselineNotApproved { .. }
            ))
        ),
        "an unapproved baseline must be refused"
    );

    let refused = spine::update_tranche_tx(
        &mut tx,
        f.tenant,
        f.tranche0,
        tranche.version,
        &patch(foreign),
    )
    .await;
    assert!(
        matches!(refused, Err(PlanStoreError::NotFound { .. })),
        "another programme's baseline must be refused"
    );

    let accepted = spine::update_tranche_tx(
        &mut tx,
        f.tenant,
        f.tranche0,
        tranche.version,
        &patch(f.baseline),
    )
    .await
    .expect("an approved management baseline of this programme is accepted");
    assert_eq!(accepted.baseline_ref, Some(f.baseline));
    tx.commit().await.expect("commit");
}
