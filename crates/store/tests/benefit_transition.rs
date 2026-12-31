//! T10 (#82) P4.5 and P5 — benefits realization is a procedure after delivery.
//!
//! A dependency slip names the benefits the map puts at risk; a measured baseline enables the
//! realization (post-measurement, delta, legacy retirement); a baseline that was never measured
//! cannot claim an improvement; and a programme closes only with a realization plan that names
//! who continues the measurement.
//!
//! `cargo test -p conveyor-store --test benefit_transition`.

use crate::support;

use chrono::{Duration, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::spine::PlanError;
use conveyor_store::begin_scoped;
use conveyor_store::portfolio;
use conveyor_store::spine::{
    self, BenefitPatch, NewBenefitMeasurement, PlanStoreError, TransitionPatch,
};
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    programme: Uuid,
    benefit: Uuid,
    dependency: Uuid,
    project: Uuid,
    user: Uuid,
}

async fn fixture(db: &support::TestDb) -> Fixture {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'Benefits') RETURNING id")
            .bind(format!("benefit-{}", Uuid::now_v7().simple()))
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
    let user: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, 'owner@dev.invalid', 'Owner') RETURNING id",
    )
    .bind(format!("owner-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the user");
    let mut projects = Vec::new();
    for key in ["A", "B"] {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(tenant_id)
        .bind(format!("{key}-{}", Uuid::now_v7().simple()))
        .bind(format!("Project {key}"))
        .bind(programme)
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the project");
        projects.push(id);
    }
    // The programme's decision record: a close reads the approved closure asset first.
    sqlx::query(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, project_id, status)
         VALUES ($1, 'closure', $2, 'Closure', $3, 'approved')",
    )
    .bind(tenant_id)
    .bind(format!("closure-{}", Uuid::now_v7().simple()))
    .bind(projects[0])
    .execute(&db.super_pool)
    .await
    .expect("insert the approved closure asset");
    let output: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status)
         VALUES ($1, $2, 0, 'deliverable', 'the new capability', 'open') RETURNING id",
    )
    .bind(tenant_id)
    .bind(projects[1])
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the output");
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert industry");
    let owner_job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'bcm', $2, 'Benefit owner') RETURNING id",
    )
    .bind(tenant_id)
    .bind(industry)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert job");
    let benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference, description, category,
                                      objectives, observable_outcome, kpis, baseline, target,
                                      measurement_method, cost, capabilities, preconditions,
                                      risks, owner_job_id, benefit_owner_job_id, operational_area,
                                      status)
         VALUES ($1, $2, $3, 'a measurable improvement', 'operations',
                 '[\"improve operations\"]'::jsonb, 'operations improve', '[\"cycle time\"]'::jsonb,
                 $4, '{\"value\": 5}'::jsonb, 'weekly timestamps',
                 '{\"realization\": \"existing team\"}'::jsonb, '[\"delivery\"]'::jsonb,
                 '[\"the review runs\"]'::jsonb, '[\"the measure stops\"]'::jsonb,
                 $5, $5, 'operations', 'active')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(format!("B-{}", Uuid::now_v7().simple()))
    .bind(json!({ "value": 10.0 }))
    .bind(owner_job)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the benefit profile");
    sqlx::query(
        "INSERT INTO benefit_link (tenant_id, programme_id, output_ref, capability_ref,
                                   operational_outcome, benefit_id, strategic_objective)
         VALUES ($1, $2, $3, 'the capability', 'faster delivery', $4, 'the objective')",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(output.to_string())
    .bind(benefit)
    .execute(&db.super_pool)
    .await
    .expect("insert the benefit-map edge");
    let dependency: Uuid = sqlx::query_scalar(
        "INSERT INTO project_dependency (tenant_id, programme_id, from_project, to_project, kind)
         VALUES ($1, $2, $3, $4, 'blocks') RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(projects[0])
    .bind(projects[1])
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the dependency");
    // The profile carries its approved benefit_profile gate, so an update/realize attempt
    // reaches the measurement guard rather than the approval gate.
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'benefit_profile', 'benefit', 'approved', 1,
                 jsonb_build_object('benefit_id', $2::text))",
    )
    .bind(tenant_id)
    .bind(benefit)
    .execute(&db.super_pool)
    .await
    .expect("insert the benefit_profile gate");
    Fixture {
        tenant,
        programme,
        benefit,
        dependency,
        project: projects[0],
        user,
    }
}

async fn patch(
    db: &support::TestDb,
    f: &Fixture,
    patch: TransitionPatch,
) -> Result<(), PlanStoreError> {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let outcome = spine::upsert_transition_tx(&mut tx, f.tenant, f.benefit, None, &patch)
        .await
        .map(|_| ());
    match &outcome {
        Ok(()) => tx.commit().await.expect("commit"),
        Err(_) => tx.rollback().await.expect("rollback"),
    }
    outcome
}

#[tokio::test]
async fn a_dependency_slip_names_the_benefits_at_risk() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let slip = spine::record_dependency_slip_tx(&mut tx, f.tenant, f.dependency)
        .await
        .expect("record the slip");
    tx.commit().await.expect("commit");
    assert_eq!(
        slip.benefits,
        vec![f.benefit],
        "the map's edge names the benefit at risk"
    );
    let status: String = sqlx::query_scalar("SELECT status FROM project_dependency WHERE id = $1")
        .bind(f.dependency)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the dependency");
    assert_eq!(status, "slipped");
}

/// A post-transition timestamp is an assertion, not a reading: the transition refuses it until
/// a `post` measurement after the enactment exists, and writes nothing.
#[tokio::test]
async fn a_post_timestamp_without_a_reading_is_refused() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let now = Utc::now();
    let refused = patch(
        &db,
        &f,
        TransitionPatch {
            baseline_measured_at: Some(now),
            readiness: Some(json!({ "ready": true })),
            enacted_at: Some(now),
            post_measured_at: Some(now),
            retired_at: Some(now),
            evidence: Some(json!({ "baseline_value": 10.0, "post_value": 14.0 })),
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(
                PlanError::BenefitPostMeasurementMissing
            ))
        ),
        "a post timestamp no reading backs is refused: {refused:?}"
    );
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM benefit_transition WHERE tenant_id = $1")
            .bind(f.tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("count transitions");
    assert_eq!(rows, 0, "no realization row is written");
}

/// A measured baseline enables realization once the post reading exists: the transition
/// records the readings, and the realization carries the delta and the retirement.
#[tokio::test]
async fn a_measured_baseline_enables_realization() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let enacted_at = Utc::now();
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    spine::insert_benefit_measurement_tx(
        &mut tx,
        f.tenant,
        &NewBenefitMeasurement {
            benefit_id: f.benefit,
            tranche_id: None,
            kind: "post".to_owned(),
            target_value: Some(8.0),
            actual_value: Some(14.0),
            unit: "hours".to_owned(),
            method: "the weekly run timestamps".to_owned(),
            measured_at: enacted_at + Duration::seconds(1),
            evidence: json!({ "ref": "post-reading" }),
        },
    )
    .await
    .expect("the post reading");
    tx.commit().await.expect("commit");

    let now = enacted_at;
    patch(
        &db,
        &f,
        TransitionPatch {
            baseline_measured_at: Some(now),
            readiness: Some(json!({ "ready": true })),
            enacted_at: Some(now),
            post_measured_at: Some(now + Duration::seconds(1)),
            retired_at: Some(now + Duration::seconds(2)),
            evidence: Some(json!({ "baseline_value": 10.0, "post_value": 14.0 })),
        },
    )
    .await
    .expect("the measured baseline enables the realization");

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let realization = spine::benefit_realization_tx(&mut tx, f.tenant, f.benefit)
        .await
        .expect("read the realization");
    tx.commit().await.expect("commit");
    assert_eq!(realization.operational_area, "operations");
    assert_eq!(realization.delta, Some(4.0), "post - baseline");
    assert!(
        realization.retired_at.is_some(),
        "the legacy practice retires"
    );
}

#[tokio::test]
async fn a_missing_baseline_cannot_claim_realization() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let now = Utc::now();
    let refused = patch(
        &db,
        &f,
        TransitionPatch {
            post_measured_at: Some(now),
            evidence: Some(json!({ "post_value": 14.0 })),
            ..TransitionPatch::default()
        },
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::BenefitBaselineMissing))
        ),
        "a benefit with no measured baseline cannot report a realized improvement: {refused:?}"
    );
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM benefit_transition WHERE tenant_id = $1")
            .bind(f.tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("count transitions");
    assert_eq!(rows, 0, "no realization row is written");
}

/// @verify=LIFE.1 — `benefits.update(status='realized')` routes through the same guard the
/// transition path uses: a profile with no measured baseline is refused with
/// `BenefitBaselineMissing` and no realized row is written.
#[tokio::test]
async fn benefits_update_cannot_set_realized() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let current = spine::get_benefit_tx(&mut tx, f.tenant, f.benefit)
        .await
        .expect("read the profile")
        .expect("the profile exists");
    let refused = spine::update_benefit_tx(
        &mut tx,
        f.tenant,
        f.benefit,
        current.version,
        &BenefitPatch {
            status: Some("realized".to_owned()),
            ..BenefitPatch::default()
        },
        None,
    )
    .await;
    tx.rollback().await.expect("rollback");

    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::BenefitBaselineMissing))
        ),
        "benefits.update must not bypass the transition guard: {refused:?}"
    );

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let after = spine::get_benefit_tx(&mut tx, f.tenant, f.benefit)
        .await
        .expect("read the profile")
        .expect("the profile exists");
    tx.commit().await.expect("commit");
    assert_eq!(after.status, "active", "no realized row is written");
    assert_eq!(after.version, current.version, "the refusal wrote a row");
}

/// Close the programme through the writer `programmes.update` uses. The status arrives as a person
/// may type it and is stored as `closed`.
async fn close_programme(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    programme: Uuid,
) -> Result<(), PlanStoreError> {
    let current = portfolio::get_programme_tx(&mut *conn, tenant, programme)
        .await
        .expect("read the programme")
        .expect("the programme exists");
    let patch = portfolio::ProgrammePatch {
        status: Some(" Closed ".to_owned()),
        ..Default::default()
    };
    match portfolio::update_programme_tx(conn, tenant, programme, current.version, &patch).await {
        Ok(closed) => {
            assert_eq!(closed.status, "closed");
            Ok(())
        }
        Err(portfolio::PortfolioStoreError::Closure(refused)) => Err(refused),
        Err(other) => panic!("only the closure conditions refuse here: {other}"),
    }
}

#[tokio::test]
async fn a_close_without_a_post_closure_owner_is_refused() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    // No plan at all: a different refusal from a plan with no owner.
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = close_programme(&mut tx, f.tenant, f.programme).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::RealizationPlanMissing))
        ),
        "a programme with no realization plan cannot close: {refused:?}"
    );

    // A plan that is not approved is no closure plan at all.
    sqlx::query(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, project_id, status, meta)
         VALUES ($1, 'benefits_realization_plan', $2, 'Realization plan', $3, 'draft',
                 '{\"post_closure_owner\": \"\"}'::jsonb)",
    )
    .bind(f.tenant.as_uuid())
    .bind(format!("RP-{}", Uuid::now_v7().simple()))
    .bind(f.project)
    .execute(&db.super_pool)
    .await
    .expect("insert the unapproved plan");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = close_programme(&mut tx, f.tenant, f.programme).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::RealizationPlanMissing))
        ),
        "an unapproved plan is not a closure plan: {refused:?}"
    );

    // Approved, with an empty owner: the plan exists, its owner does not.
    sqlx::query(
        "UPDATE governed_asset SET status = 'approved'
          WHERE tenant_id = $1 AND kind = 'benefits_realization_plan'",
    )
    .bind(f.tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("approve the plan");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = close_programme(&mut tx, f.tenant, f.programme).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::PostClosureOwnerMissing))
        ),
        "a plan without a post-closure owner is refused: {refused:?}"
    );

    // Free text is not an owner: the owner must be a job id.
    sqlx::query(
        "UPDATE governed_asset SET meta = jsonb_build_object('post_closure_owner', $2)
          WHERE tenant_id = $1 AND kind = 'benefits_realization_plan'",
    )
    .bind(f.tenant.as_uuid())
    .bind(format!("ops lead ({})", f.user))
    .execute(&db.super_pool)
    .await
    .expect("write a free-text owner");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = close_programme(&mut tx, f.tenant, f.programme).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::PostClosureOwnerMissing))
        ),
        "free text is not a job id: {refused:?}"
    );

    // A UUID that names no job row is not a job id either.
    sqlx::query(
        "UPDATE governed_asset SET meta = jsonb_build_object('post_closure_owner', $2)
          WHERE tenant_id = $1 AND kind = 'benefits_realization_plan'",
    )
    .bind(f.tenant.as_uuid())
    .bind(Uuid::now_v7().to_string())
    .execute(&db.super_pool)
    .await
    .expect("write a non-job owner");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = close_programme(&mut tx, f.tenant, f.programme).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::PostClosureOwnerMissing))
        ),
        "an id that names no job cannot own the measurement: {refused:?}"
    );

    // A job row named by its id is the measured owner.
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key)
         VALUES ($1, 'closure', $2) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(format!("owner-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the post-closure job");
    sqlx::query(
        "UPDATE governed_asset SET meta = jsonb_build_object('post_closure_owner', $2)
          WHERE tenant_id = $1 AND kind = 'benefits_realization_plan'",
    )
    .bind(f.tenant.as_uuid())
    .bind(job.to_string())
    .execute(&db.super_pool)
    .await
    .expect("name the job owner");
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    close_programme(&mut tx, f.tenant, f.programme)
        .await
        .expect("the job owner closes the programme");
    tx.commit().await.expect("commit");
    let (status,): (String,) = sqlx::query_as("SELECT status FROM programme WHERE id = $1")
        .bind(f.programme)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the programme");
    assert_eq!(status, "closed");
}

#[tokio::test]
async fn a_close_without_an_approved_closure_asset_is_refused() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    sqlx::query("DELETE FROM governed_asset WHERE tenant_id = $1 AND kind = 'closure'")
        .bind(f.tenant.as_uuid())
        .execute(&db.super_pool)
        .await
        .expect("remove the closure asset");
    // A valid plan and job owner: the asset is the only missing condition.
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key)
         VALUES ($1, 'closure', $2) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(format!("owner-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the post-closure job");
    sqlx::query(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, project_id, status, meta)
         VALUES ($1, 'benefits_realization_plan', $2, 'Realization plan', $3, 'approved',
                 jsonb_build_object('post_closure_owner', $4))",
    )
    .bind(f.tenant.as_uuid())
    .bind(format!("RP-{}", Uuid::now_v7().simple()))
    .bind(f.project)
    .bind(job.to_string())
    .execute(&db.super_pool)
    .await
    .expect("insert the approved plan");

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused = close_programme(&mut tx, f.tenant, f.programme).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(PlanStoreError::Illegal(PlanError::ClosureAssetMissing))
        ),
        "a programme with no approved closure asset cannot close: {refused:?}"
    );
    let (status,): (String,) = sqlx::query_as("SELECT status FROM programme WHERE id = $1")
        .bind(f.programme)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the programme");
    assert_eq!(status, "active", "the refusal wrote nothing");
}
