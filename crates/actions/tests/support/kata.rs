#![allow(dead_code)]
//! T5 (#77) fixtures: a real organisation spine and a locked eval instrument.
//!
//! The kata is an ordinary job on the V2 spine, so its fixture is the same one
//! `apps/server/tests/organisation_gate.rs` builds: an industry, its primary department, a job,
//! a published release and an ACTIVE binding. The instrument is an `eval`/`eval_version` with a
//! locked split, one `pass` quality metric, a complete baseline run and the scores its candidate run
//! will get once the hypothesis is recorded. Graded cases are opposite on the train and test sides —
//! so a measurement that reads the wrong side produces a different number, not a passing test.

use conveyor_domain::TenantId;
use conveyor_domain::eval::{CaseSplit, split_sha256};
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::begin_scoped;
use conveyor_store::eval::version_digest_tx;
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{Pg, Running, Seeded, seed};

/// The seeded tenant plus its active binding — what `kata.open` requires.
pub struct Anchor {
    pub seeded: Seeded,
    pub binding_id: Uuid,
    pub release_hash: String,
    pub job_id: Uuid,
    /// The tenant the kata coaches — a pinned reference, never a write scope (D-T5-6).
    pub target_tenant_id: Uuid,
    /// The bearer the kata actions run as: the anchor tenant's own principal.
    pub token: &'static str,
}

/// The organisation spine `kata.open` requires, on an already-seeded tenant.
pub struct Spine {
    pub binding_id: Uuid,
    pub release_hash: String,
    pub job_id: Uuid,
}

/// Seed `dev-a`, its organisation spine and one ACTIVE `internal_agent` binding.
///
/// This is the COACHED tenant (the T12 loop's fixture). A kata opened through that loop is
/// re-homed to the kata tenant by P4; a fixture that opens one through `kata.open` uses
/// [`kata_tenant`] instead.
pub async fn anchor(pg: &Pg) -> Anchor {
    let seeded = seed(pg, "dev-a", "alice", "Alice").await;
    let spine = spine(pg, &seeded).await;
    let target_tenant_id = seeded.tenant_id;
    Anchor {
        seeded,
        binding_id: spine.binding_id,
        release_hash: spine.release_hash,
        job_id: spine.job_id,
        target_tenant_id,
        token: "dev:alice",
    }
}

/// The kata tenant (`0113_kata_tenant.sql`) and a principal that holds a membership ONLY there —
/// the actor every `kata.open` after conveyor#975 must be.
///
/// The tenant row comes from the migration, never from this fixture: an absent migration fails
/// the test instead of passing on a fixture-made row. The coached tenant is a bare tenant row
/// the kata pins, so a test can prove the kata names it without writing in it.
pub async fn kata_tenant(pg: &Pg) -> Anchor {
    let kata: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'kata'")
        .fetch_one(&pg.owner)
        .await
        .expect("the kata tenant is seeded by 0113_kata_tenant.sql, not by this fixture");
    let seeded = principal(pg, kata, "kata-coach", "Kata coach").await;
    let spine = spine(pg, &seeded).await;
    let target_tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('coached-a', 'Coached tenant A')
         ON CONFLICT (slug) DO UPDATE SET name = excluded.name
         RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("the coached tenant");
    Anchor {
        seeded,
        binding_id: spine.binding_id,
        release_hash: spine.release_hash,
        job_id: spine.job_id,
        target_tenant_id,
        token: "dev:kata-coach",
    }
}

/// A dev principal whose ONLY membership is `tenant`, holding the active entitlement the
/// licence gate reads — the same rows `seed` writes, without owning the tenant row.
async fn principal(pg: &Pg, tenant_id: Uuid, login: &str, name: &str) -> Seeded {
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name) VALUES ($1, $2, $3)
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .bind(format!("dev:{login}"))
    .bind(format!("{login}@dev.invalid"))
    .bind(name)
    .fetch_one(&pg.owner)
    .await
    .expect("insert the kata principal");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .expect("insert the kata membership");
    sqlx::query(
        "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
         VALUES ($1, 'conveyor', 'active', now())
         ON CONFLICT (tenant_id, app_key) DO UPDATE
             SET status = 'active', checked_at = now()",
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await
    .expect("insert the kata licence");
    tx.commit().await.expect("commit the kata principal");
    conveyor_store::seed::prompts_for_tenant(&pg.owner, tenant_id)
        .await
        .expect("seed the kata tenant's prompt catalogue");
    Seeded {
        tenant,
        tenant_id,
        user_id,
    }
}

/// The second human the P3 adoption gate needs, acting in the kata tenant.
pub const KATA_REVIEWER: &str = "dev:kata-reviewer";

/// A second human in the kata tenant: the distinct approver P3's adoption gate requires.
///
/// P3 refuses an approving decision made by the kata's own actor (`created_by`) or by a
/// non-human principal, and the store's `record_decision_tx` refuses the requester deciding
/// their own gate — so proving the rule needs a person other than the kata's opener. Admin of
/// the kata tenant (the role that holds `evals:approve`), with the active entitlement the
/// licence gate reads: exactly the rows [`kata_tenant`]'s principal carries.
pub async fn reviewer(pg: &Pg) -> Seeded {
    let kata: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'kata'")
        .fetch_one(&pg.owner)
        .await
        .expect("the kata tenant is seeded by 0113_kata_tenant.sql, not by this fixture");
    principal(pg, kata, "kata-reviewer", "Kata reviewer").await
}

/// One ACTIVE `internal_agent` binding on an industry → department → job → release chain.
///
/// A card carries the binding a kata opens under (SPEC_V2 §4.4), so a fixture that needs a
/// measurable kata on a card of its own seeds the spine here instead of taking `anchor`'s
/// tenant.
pub async fn spine(pg: &Pg, seeded: &Seeded) -> Spine {
    let tenant: TenantId = seeded.tenant;
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");

    let industry = industry_create_tx(
        &mut tx,
        tenant,
        &NewIndustry {
            key: "software".to_owned(),
            name: "Software".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let delivery = department_create(
        &mut tx,
        tenant,
        &NewDepartment {
            name: "delivery",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("department");
    let job = job_create_tx(
        &mut tx,
        tenant,
        &NewJob {
            job_key: "kata_facilitator".to_owned(),
            industry_id: industry.id,
            family: "improvement".to_owned(),
            title: "Kata facilitator".to_owned(),
            status: "active".to_owned(),
            definition: json!({"charter": "Improve the system by measuring it."}),
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: delivery.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");
    let release = job_release_publish_tx(&mut tx, tenant, job.id)
        .await
        .expect("release");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label) VALUES ($1, 'kata', 'Kata')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = excluded.label
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent (tenant_id, capability_id, key, model_ref, role)
         VALUES ($1, $2, 'facilitation', 'router/medium', 'tool_agent') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .fetch_one(&mut *tx)
    .await
    .expect("agent");
    let binding = job_binding_create_tx(
        &mut tx,
        tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: None,
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &Registry::builtin(),
    )
    .await
    .expect("binding");
    tx.commit().await.expect("commit the spine fixture");

    Spine {
        binding_id: binding.id,
        release_hash: binding.release_hash,
        job_id: job.id,
    }
}

/// A locked eval instrument with a complete baseline run, and the candidate run to come.
#[derive(Clone)]
pub struct Instrument {
    pub eval_id: Uuid,
    pub version_id: Uuid,
    pub metric_key: String,
    /// The id and the label [`run_candidate`] gives the candidate run.
    pub candidate_run_id: Uuid,
    pub candidate_variant: String,
    pub candidate_scores: Vec<(Uuid, f64)>,
    pub baseline_run_id: Uuid,
    /// Distinct held-out cases on each side.
    pub held_out_cases: usize,
    /// The hash the version's split is locked with.
    pub split_sha256: String,
}

impl Instrument {
    /// The `kata.hypothesise` input that pins this instrument's experiment.
    pub fn hypothesis(&self, kata_id: &str, prediction: &str) -> Value {
        json!({
            "kata_id": kata_id,
            "prediction": prediction,
            "instrument_version_id": self.version_id,
            "baseline_run_id": self.baseline_run_id,
            "candidate_variant": self.candidate_variant,
            "metric_key": self.metric_key,
        })
    }
}

/// Run the candidate to its end. A hypothesis refuses a label that has a run, so this comes after
/// it.
pub async fn run_candidate(pool: &PgPool, seeded: &Seeded, instrument: &Instrument) {
    let mut tx = begin_scoped(pool, seeded.tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO eval_run
             (id, tenant_id, eval_id, version_id, variant, reps, case_count, status)
         VALUES ($1, $2, $3, $4, $5, 1, $6, 'complete')",
    )
    .bind(instrument.candidate_run_id)
    .bind(seeded.tenant_id)
    .bind(instrument.eval_id)
    .bind(instrument.version_id)
    .bind(&instrument.candidate_variant)
    .bind(instrument.candidate_scores.len() as i32)
    .execute(&mut *tx)
    .await
    .expect("candidate run");
    grade_cases(
        &mut tx,
        seeded,
        instrument.version_id,
        instrument.candidate_run_id,
        &instrument.candidate_scores,
    )
    .await;
    tx.commit().await.expect("commit the candidate run");
}

async fn grade_cases(
    conn: &mut PgConnection,
    seeded: &Seeded,
    version_id: Uuid,
    run_id: Uuid,
    scores: &[(Uuid, f64)],
) {
    let digest = version_digest_tx(&mut *conn, seeded.tenant, version_id)
        .await
        .expect("the content the run is graded with");
    for (case_id, score) in scores {
        sqlx::query(
            "INSERT INTO eval_case_result
                 (tenant_id, eval_run_id, case_id, rep, status, grade, model, instrument_digest)
             VALUES ($1, $2, $3, 0, 'ok', $4, 'fixture', $5)",
        )
        .bind(seeded.tenant_id)
        .bind(run_id)
        .bind(case_id)
        .bind(json!({ "pass": score }))
        .bind(&digest)
        .execute(&mut *conn)
        .await
        .expect("case result");
    }
}

/// Seed a locked instrument whose candidate and baseline grade the train/test sides
/// differently. The caller supplies the per-case scores, so "read only the test side" is a
/// number the test can predict exactly.
pub async fn instrument(
    pg: &Pg,
    seeded: &Seeded,
    candidate_test: &[f64],
    candidate_train: &[f64],
    baseline_test: &[f64],
    baseline_train: &[f64],
) -> Instrument {
    assert!(
        !candidate_test.is_empty() && candidate_test.len() == baseline_test.len(),
        "both runs need the same, non-empty held-out side"
    );
    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    let eval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
         VALUES ($1, 'Kata instrument', 'process', 'eval_runs.start') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("eval");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_version
             (tenant_id, eval_id, version, digest, split_sha256, split_locked_at)
         VALUES ($1, $2, 1, 'kata-fixture', $3, now()) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(eval_id)
    .bind("a".repeat(64))
    .fetch_one(&mut *tx)
    .await
    .expect("eval version");
    sqlx::query(
        "INSERT INTO eval_metric
             (tenant_id, version_id, key, role, kind, better, label, grader_kind, ordinal)
         VALUES ($1, $2, 'pass', 'quality', 'binary', 'higher', 'pass', 'programmatic', 0)",
    )
    .bind(seeded.tenant_id)
    .bind(version_id)
    .execute(&mut *tx)
    .await
    .expect("metric");

    let mut ordinal = 0;
    // The cases are one set; the two runs grade the same case ids.
    let mut test_ids = Vec::new();
    let mut train_ids = Vec::new();
    for (split, scores) in [("test", candidate_test), ("train", candidate_train)] {
        for score in scores {
            let case_id: Uuid = sqlx::query_scalar(
                "INSERT INTO eval_case (tenant_id, version_id, ordinal, input, split)
                 VALUES ($1, $2, $3, $4, $5) RETURNING id",
            )
            .bind(seeded.tenant_id)
            .bind(version_id)
            .bind(ordinal)
            .bind(format!("kata case {ordinal}: grade {score}"))
            .bind(split)
            .fetch_one(&mut *tx)
            .await
            .expect("case");
            ordinal += 1;
            if split == "test" {
                test_ids.push(case_id);
            } else {
                train_ids.push(case_id);
            }
        }
    }
    let case_count = (test_ids.len() + train_ids.len()) as i32;
    let sides: Vec<(Uuid, CaseSplit)> = test_ids
        .iter()
        .map(|id| (*id, CaseSplit::Test))
        .chain(train_ids.iter().map(|id| (*id, CaseSplit::Train)))
        .collect();
    let split_sha256 = split_sha256(&sides);
    sqlx::query("UPDATE eval_version SET split_sha256 = $2 WHERE id = $1")
        .bind(version_id)
        .bind(&split_sha256)
        .execute(&mut *tx)
        .await
        .expect("lock the split the cases have");

    let baseline_run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_run
             (tenant_id, eval_id, version_id, variant, reps, case_count, status)
         VALUES ($1, $2, $3, 'baseline', 1, $4, 'complete') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(eval_id)
    .bind(version_id)
    .bind(case_count)
    .fetch_one(&mut *tx)
    .await
    .expect("baseline run");

    let scored = |test_scores: &[f64], train_scores: &[f64]| -> Vec<(Uuid, f64)> {
        let test = test_ids.iter().zip(test_scores);
        let train = train_ids.iter().zip(train_scores);
        test.chain(train).map(|(id, score)| (*id, *score)).collect()
    };
    let baseline_scores = scored(baseline_test, baseline_train);
    grade_cases(
        &mut tx,
        seeded,
        version_id,
        baseline_run_id,
        &baseline_scores,
    )
    .await;
    let candidate_scores = scored(candidate_test, candidate_train);
    tx.commit().await.expect("commit the instrument");
    Instrument {
        eval_id,
        version_id,
        metric_key: "pass".to_owned(),
        candidate_run_id: Uuid::now_v7(),
        candidate_variant: "v1".to_owned(),
        candidate_scores,
        baseline_run_id,
        held_out_cases: test_ids.len(),
        split_sha256,
    }
}

/// A procedure key with two versions: v1 (retired, the pre-kata state) and v2 (published, the
/// candidate). Returned as `(baseline, candidate)`.
pub async fn published_pair(pg: &Pg, seeded: &Seeded, key: &str) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    let baseline: Uuid = sqlx::query_scalar(
        "INSERT INTO procedure (tenant_id, key, title, status, version)
         VALUES ($1, $2, 'Kata procedure v1', 'published', 1) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .fetch_one(&mut *tx)
    .await
    .expect("the pre-kata procedure version");
    let candidate: Uuid = sqlx::query_scalar(
        "INSERT INTO procedure (tenant_id, key, title, status, version)
         VALUES ($1, $2, 'Kata procedure v2', 'draft', 2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .fetch_one(&mut *tx)
    .await
    .expect("the candidate procedure version");
    // Publish the candidate the way `procedure::publish_tx` does: retire the previous published
    // row, then flip this one. The partial unique index permits exactly that order.
    sqlx::query(
        "UPDATE procedure SET status = 'retired'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(baseline)
    .execute(&mut *tx)
    .await
    .expect("retire the pre-kata version");
    sqlx::query(
        "UPDATE procedure SET status = 'published'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(candidate)
    .execute(&mut *tx)
    .await
    .expect("publish the candidate");
    tx.commit().await.expect("commit the procedure pair");
    (baseline, candidate)
}

/// Open a measurable kata (P4's instrument + threshold) and return its id.
pub async fn open(
    running: &Running,
    anchor: &Anchor,
    instrument_version: Uuid,
    signature: &str,
    target_ref: &str,
    threshold: f64,
) -> String {
    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": signature,
                "title": "Kata fixture",
                "target_surface": "procedure",
                "target_ref": target_ref,
                "instrument_version_id": instrument_version,
                "threshold": threshold,
                "noise_band": 0.0,
                "target_tenant_id": anchor.target_tenant_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    body["output"]["id"]
        .as_str()
        .expect("the kata id")
        .to_owned()
}

/// Record the first four Gets, in the procedure's order, and run the candidate the third one
/// pinned.
pub async fn to_proposed(
    running: &Running,
    anchor: &Anchor,
    kata_id: &str,
    instrument: &Instrument,
    candidate_ref: &str,
) {
    let hypothesis = instrument.hypothesis(kata_id, "the candidate raises the held-out mean");
    record_gets(running, anchor, kata_id, hypothesis, candidate_ref).await;
    run_candidate(&running.state.pool, &anchor.seeded, instrument).await;
}

/// Record the first four Gets with the given `kata.hypothesise` input.
pub async fn record_gets(
    running: &Running,
    anchor: &Anchor,
    kata_id: &str,
    hypothesis: Value,
    candidate_ref: &str,
) {
    for (action, input) in [
        (
            "kata.observe",
            json!({"kata_id": kata_id, "observation": "the work and its evidence"}),
        ),
        (
            "kata.analyse",
            json!({"kata_id": kata_id, "problem_statement": "the problem, with data"}),
        ),
        ("kata.hypothesise", hypothesis),
        (
            "kata.propose",
            json!({"kata_id": kata_id, "candidate_ref": candidate_ref}),
        ),
    ] {
        let (status, body) = running
            .invoke(action, anchor.token, input, None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
    }
}

/// Open a kata and drive it to `proposed`, ready to measure.
pub async fn proposed(
    running: &Running,
    anchor: &Anchor,
    instrument: &Instrument,
    signature: &str,
    target_ref: &str,
    candidate_ref: &str,
    threshold: f64,
) -> String {
    let kata_id = open(
        running,
        anchor,
        instrument.version_id,
        signature,
        target_ref,
        threshold,
    )
    .await;
    to_proposed(running, anchor, &kata_id, instrument, candidate_ref).await;
    kata_id
}
