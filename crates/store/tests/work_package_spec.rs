//! `work_package_spec`'s schema doors (SPEC_V2 §5.8, D69; conveyor#935).
//!
//! One spec per `(tenant, card)`: the write key, and the second door behind `cards.spec_put`.
//! The table is tenant-scoped and RLS-forced, and the parent card is resolved in the caller's
//! tenant before every write (CONTRACT §2), so a card id from another tenant is never accepted.
//! This test proves both doors on the real Postgres schema: the store refuses a foreign card as
//! its parent, RLS refuses a forged row for a foreign tenant, and `UNIQUE(tenant_id, card_id)`
//! refuses a second row directly.
//!
//! `cargo test -p conveyor-store --test work_package_spec`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::work_package_spec::{Scenario, validate};
use conveyor_store::begin_scoped;
use conveyor_store::work_package_spec::{
    NewWorkPackageSpec, WorkPackageSpecStoreError, evidence_on_card_tx, get_tx,
    succeeded_steps_for_card_tx, upsert_tx, verified_dod_tx,
};
use serde_json::json;
use uuid::Uuid;

fn spec(feature: &str) -> NewWorkPackageSpec {
    NewWorkPackageSpec {
        story_persona: "a delivery team".to_owned(),
        story_action: "the work package to carry its spec".to_owned(),
        story_benefit: "done is judged per scenario".to_owned(),
        feature: feature.to_owned(),
        dor: json!({}),
    }
}

/// One scenario whose key is the slug of its name and whose `@verify` id is `P2-one`.
const ONE_SCENARIO: &str = "Feature: the spec\n  @verify=P2-one\n  Scenario: one spec per card\n    Given a card\n    When the spec is written\n    Then one row exists\n";

fn scenarios() -> Vec<Scenario> {
    validate(&conveyor_domain::work_package_spec::WorkPackageSpecIn {
        story_persona: "a delivery team".to_owned(),
        story_action: "the spec".to_owned(),
        story_benefit: "done is judged".to_owned(),
        feature: ONE_SCENARIO.to_owned(),
        dor: json!({}),
    })
    .expect("the fixture parses")
}

/// Point the seeded run at the card's spec and give it `status`.
async fn pin_run(pool: &sqlx::PgPool, tenant: Uuid, run: Uuid, status: &str, version: i64) {
    sqlx::query(
        "UPDATE run SET status = $3, scenario_keys = ARRAY['one-spec-per-card'],
                        work_package_spec_version = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant)
    .bind(run)
    .bind(status)
    .bind(version)
    .execute(pool)
    .await
    .expect("pin the run");
}

/// DG.3: only a completed attempt verifies a scenario — a queued or failed run or step does not.
#[tokio::test]
async fn evidence_from_a_queued_or_failed_run_is_refused() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "wps-run").await;
    let tenant = TenantId::from_uuid(a.tenant).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    upsert_tx(&mut tx, tenant, a.card, &spec(ONE_SCENARIO))
        .await
        .expect("the spec");
    tx.commit().await.expect("commit");

    // A queued run has not completed an attempt, so it proves nothing.
    pin_run(&db.super_pool, a.tenant, a.run, "queued", 1).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let queued = evidence_on_card_tx(
        &mut tx,
        tenant,
        a.card,
        "one-spec-per-card",
        Some(a.run),
        None,
        None,
    )
    .await
    .expect("the read");
    assert!(!queued, "a queued run cannot verify a scenario");
    tx.commit().await.expect("commit");

    // A failed run is the same refusal.
    pin_run(&db.super_pool, a.tenant, a.run, "failed", 1).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let failed = evidence_on_card_tx(
        &mut tx,
        tenant,
        a.card,
        "one-spec-per-card",
        Some(a.run),
        None,
        None,
    )
    .await
    .expect("the read");
    assert!(!failed, "a failed run cannot verify a scenario");
    tx.commit().await.expect("commit");

    // A completed run verifies the scenario its plan carries.
    pin_run(&db.super_pool, a.tenant, a.run, "succeeded", 1).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let succeeded = evidence_on_card_tx(
        &mut tx,
        tenant,
        a.card,
        "one-spec-per-card",
        Some(a.run),
        None,
        None,
    )
    .await
    .expect("the read");
    assert!(succeeded, "a succeeded run verifies its planned scenario");
    tx.commit().await.expect("commit");

    // The step row is the attempt: a queued step proves nothing, a succeeded one does.
    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, scenario_keys)
         VALUES ($1, $2, 1, 1, 'test', 'queued', ARRAY['one-spec-per-card']) RETURNING id",
    )
    .bind(a.tenant)
    .bind(a.run)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the step");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let queued_step = evidence_on_card_tx(
        &mut tx,
        tenant,
        a.card,
        "one-spec-per-card",
        None,
        Some(step),
        None,
    )
    .await
    .expect("the read");
    assert!(!queued_step, "a queued step cannot verify a scenario");
    tx.commit().await.expect("commit");

    sqlx::query("UPDATE run_step SET status = 'succeeded' WHERE tenant_id = $1 AND id = $2")
        .bind(a.tenant)
        .bind(step)
        .execute(&db.super_pool)
        .await
        .expect("finish the step");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let succeeded_step = evidence_on_card_tx(
        &mut tx,
        tenant,
        a.card,
        "one-spec-per-card",
        None,
        Some(step),
        None,
    )
    .await
    .expect("the read");
    assert!(
        succeeded_step,
        "a succeeded step verifies the key it recorded"
    );
    tx.commit().await.expect("commit");
}

/// The gate judges a citation over these rows: each names its own run, and none crosses tenants.
// @verify=RUNEXEC.4
#[tokio::test]
async fn a_cards_succeeded_steps_name_their_run_and_stay_in_the_tenant() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "wps-exec-a").await;
    let b = support::seed_tenant(&db.super_pool, "wps-exec-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil");
    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant_a).await.expect("scope");
    upsert_tx(&mut tx, tenant_a, a.card, &spec(ONE_SCENARIO))
        .await
        .expect("the spec");
    tx.commit().await.expect("commit");
    pin_run(&db.super_pool, a.tenant, a.run, "succeeded", 1).await;
    sqlx::query(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, scenario_keys,
                               started_at, finished_at)
         VALUES ($1, $2, 1, 1, 'media.run_gherkin', 'succeeded', ARRAY['one-spec-per-card'],
                 now(), now())",
    )
    .bind(a.tenant)
    .bind(a.run)
    .execute(&db.super_pool)
    .await
    .expect("the executed step");

    let mut tx = begin_scoped(&db.runtime, tenant_a).await.expect("scope A");
    let own = succeeded_steps_for_card_tx(&mut tx, tenant_a, a.card)
        .await
        .expect("the read");
    tx.commit().await.expect("commit");
    assert_eq!(own.len(), 1, "{own:?}");
    assert_eq!(own[0].run_id, a.run);
    assert_eq!(own[0].version, 1, "an unedited step is at version 1");

    let mut tx = begin_scoped(&db.runtime, tenant_b).await.expect("scope B");
    let foreign = succeeded_steps_for_card_tx(&mut tx, tenant_b, a.card)
        .await
        .expect("the read");
    tx.commit().await.expect("commit");
    assert!(foreign.is_empty(), "no step crosses tenants: {foreign:?}");
}

#[tokio::test]
async fn evidence_from_a_stale_spec_version_is_refused() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "wps-pin").await;
    let tenant = TenantId::from_uuid(a.tenant).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    upsert_tx(&mut tx, tenant, a.card, &spec(ONE_SCENARIO))
        .await
        .expect("the spec at version 1");
    tx.commit().await.expect("commit");
    pin_run(&db.super_pool, a.tenant, a.run, "succeeded", 1).await;

    // The run pinned version 1 and the current spec is version 1: the evidence counts.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert!(
        evidence_on_card_tx(
            &mut tx,
            tenant,
            a.card,
            "one-spec-per-card",
            Some(a.run),
            None,
            None
        )
        .await
        .expect("the read"),
        "evidence from the current pinned version verifies"
    );
    tx.commit().await.expect("commit");

    // A spec edit bumps the row's version in place; the old run's evidence is now stale and
    // must not certify the edited DoD.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    upsert_tx(&mut tx, tenant, a.card, &spec(ONE_SCENARIO))
        .await
        .expect("the edit bumps the version");
    tx.commit().await.expect("commit");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert!(
        !evidence_on_card_tx(
            &mut tx,
            tenant,
            a.card,
            "one-spec-per-card",
            Some(a.run),
            None,
            None
        )
        .await
        .expect("the read"),
        "a run pinned to a superseded spec version cannot verify the edited DoD"
    );
    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn evidence_cited_by_verify_id_is_accepted() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "wps-verify").await;
    let tenant = TenantId::from_uuid(a.tenant).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    upsert_tx(&mut tx, tenant, a.card, &spec(ONE_SCENARIO))
        .await
        .expect("the spec");
    tx.commit().await.expect("commit");
    pin_run(&db.super_pool, a.tenant, a.run, "succeeded", 1).await;

    let parsed = scenarios();
    assert_eq!(parsed[0].key, "one-spec-per-card");
    assert_eq!(parsed[0].verify, "P2-one");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rows = verified_dod_tx(
        &mut tx,
        tenant,
        a.card,
        &parsed,
        &[json!({"scenario": "P2-one", "run_id": a.run.to_string()})],
    )
    .await
    .expect("the projection");
    tx.commit().await.expect("commit");
    assert!(
        rows[0].verified,
        "evidence citing @verify=P2-one verifies the scenario: {rows:?}"
    );
}

#[tokio::test]
async fn one_row_per_tenant_and_card_and_nothing_crosses_tenants() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "wps-a").await;
    let b = support::seed_tenant(&db.super_pool, "wps-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil");
    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil");

    // ── The upsert is the one row per (tenant, card), and it bumps `version` ────────────────
    let mut tx = begin_scoped(&db.runtime, tenant_a).await.expect("scope A");
    let first = upsert_tx(
        &mut tx,
        tenant_a,
        a.card,
        &spec(
            "Feature: first\n  @verify=V1\n  Scenario: one\n    Given a\n    When b\n    Then c\n",
        ),
    )
    .await
    .expect("the first write");
    assert_eq!(first.version, 1, "a first write starts at version 1");
    let second = upsert_tx(
        &mut tx,
        tenant_a,
        a.card,
        &spec(
            "Feature: second\n  @verify=V1\n  Scenario: one\n    Given a\n    When b\n    Then c\n",
        ),
    )
    .await
    .expect("the second write");
    assert_eq!(second.version, 2, "a second write bumps the version");
    tx.commit().await.expect("commit A");

    let mut tx = begin_scoped(&db.runtime, tenant_a).await.expect("scope A");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(a.tenant)
    .bind(a.card)
    .fetch_one(&mut *tx)
    .await
    .expect("the row count");
    assert_eq!(count, 1, "two upserts leave one row");
    tx.commit().await.expect("commit the count");

    // ── Tenant B cannot read A's spec, even naming A's card ────────────────────────────────
    let mut tx = begin_scoped(&db.runtime, tenant_b).await.expect("scope B");
    let leaked = get_tx(&mut tx, tenant_b, a.card)
        .await
        .expect("the read runs");
    assert!(leaked.is_none(), "B must not read A's spec");
    tx.commit().await.expect("commit B's read");

    // ── Tenant B cannot write A's card: the parent is resolved in B's scope ────────────────
    let mut tx = begin_scoped(&db.runtime, tenant_b).await.expect("scope B");
    let refused = upsert_tx(&mut tx, tenant_b, a.card, &spec("Feature: forged"))
        .await
        .expect_err("B must not write a spec onto A's card");
    assert!(
        matches!(refused, WorkPackageSpecStoreError::Parent(_)),
        "the foreign card is the parent refusal, not a database error: {refused}"
    );

    // ── RLS refuses a forged row that names A's tenant inside B's scope ────────────────────
    let forged = sqlx::query(
        "INSERT INTO work_package_spec
             (tenant_id, card_id, story_persona, story_action, story_benefit, feature, dor)
         VALUES ($1, $2, 'p', 'a', 'b', 'Feature: forged', '{}'::jsonb)",
    )
    .bind(a.tenant)
    .bind(a.card)
    .execute(&mut *tx)
    .await;
    assert!(
        forged.is_err(),
        "RLS must refuse a row written for another tenant"
    );
    tx.rollback().await.expect("roll back B's forged attempt");

    // ── UNIQUE(tenant_id, card_id) refuses a second row directly ───────────────────────────
    let duplicate = sqlx::query(
        "INSERT INTO work_package_spec
             (tenant_id, card_id, story_persona, story_action, story_benefit, feature, dor)
         VALUES ($1, $2, 'p', 'a', 'b', 'Feature: duplicate', '{}'::jsonb)",
    )
    .bind(a.tenant)
    .bind(a.card)
    .execute(&db.super_pool)
    .await;
    let error = duplicate.expect_err("the write key is unique per card");
    assert_eq!(
        error
            .as_database_error()
            .and_then(|error| error.code())
            .as_deref(),
        Some("23505"),
        "the duplicate is a unique violation: {error}"
    );
}
