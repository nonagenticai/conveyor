//! S18 step 3 — the improvement job performs the same calls a person does.
//!
//! Two properties, each a way the loop could become a second runtime:
//!
//! 1. **The candidate is observed through `benchmark_runs.get`.** The job records a verdict on a
//!    terminal run and leaves an `action_invocation` row for the read and the comparison.
//! 2. **The verdict is the action's.** A candidate that resolves six paired cases the baseline
//!    missed is `keep` at the exact McNemar p, with the baseline id recorded on the candidate.
//!
//! The job has one start shape: the candidate is a run a person started through
//! `benchmark_runs.start` with `baseline_run_id`, which is also what enqueues this job. The
//! unreachable suite-start branch was removed (S18 §5, §9.1).
//!
//! `rbuild -- test -p conveyor-server --test benchmark_improvement`.

use crate::common;

use conveyor_domain::TenantId;
use conveyor_server::benchmark_improvement::run;
use conveyor_store::begin_scoped;
use conveyor_store::benchmark::{self, CaseOutcome, NewRun, SeedDocument, SeedInstance};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// One paired pattern: the candidate resolves every case the baseline misses.
const N: usize = 6;
const APP_KEY: &str = "conveyor";
const LABEL: &str = "conveyor-oracle-files";

fn instance(index: usize) -> SeedInstance {
    let id = format!("repo__i-{index}");
    SeedInstance {
        instance_id: id.clone(),
        repo: "django/django".to_owned(),
        base_commit: "0".repeat(40),
        image: format!("registry.example.com:5000/swebench/{id}@sha256:abc"),
        problem_statement: "fix it".to_owned(),
        oracle_files: vec!["django/core.py".to_owned()],
        gold_patch: format!("gold-{index}"),
        test_patch: format!("test-{index}"),
        fail_to_pass: vec!["tests/test_core.py::test_fix".to_owned()],
        pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
        eval_script: format!("#!/bin/bash\necho {index}\n"),
        parser: "parse_log_django".to_owned(),
    }
}

fn document(slug: &str) -> SeedDocument {
    SeedDocument {
        schema: 1,
        slug: slug.to_owned(),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "improvement-lock".to_owned(),
        seed_sha256: format!("{slug}-seed"),
        instances: (0..N).map(instance).collect(),
    }
}

fn instance_ids() -> Vec<String> {
    (0..N).map(|index| format!("repo__i-{index}")).collect()
}

fn outcome<'a>(verdict: &'a str, detail: &'a Value) -> CaseOutcome<'a> {
    CaseOutcome {
        produce_status: "ok",
        patch: Some("diff --git a/x b/x\n"),
        patch_sha256: None,
        verdict,
        attempts: 1,
        seconds: None,
        sandbox_ref: None,
        log_document_id: None,
        detail,
    }
}

struct Fixture {
    tenant: TenantId,
    suite: Uuid,
    agent: Uuid,
    baseline: Uuid,
}

/// One finished run. `resolved` lists the instance indexes the grader resolved.
async fn finished_run(
    tx: &mut PgConnection,
    tenant: TenantId,
    suite: Uuid,
    agent: Uuid,
    resolved: &[usize],
) -> Uuid {
    let run = benchmark::create_run_tx(
        &mut *tx,
        tenant,
        &NewRun {
            suite_id: suite,
            arm: "conveyor",
            subject_kind: "capability_agent",
            capability_agent_id: Some(agent),
            process_id: None,
            subject_version: Some(1),
            label: LABEL,
            options: &json!({"concurrency": 2}),
            instance_ids: &instance_ids(),
        },
    )
    .await
    .expect("create run");
    let detail = json!({"improvement": true});
    for index in 0..N {
        let verdict = if resolved.contains(&index) {
            "resolved"
        } else {
            "unresolved"
        };
        benchmark::finalise_case_tx(
            &mut *tx,
            tenant,
            run.id,
            &format!("repo__i-{index}"),
            &outcome(verdict, &detail),
        )
        .await
        .expect("finalise the case");
    }
    benchmark::refresh_run_counts_tx(&mut *tx, tenant, run.id)
        .await
        .expect("refresh the counts");
    benchmark::finish_run_tx(&mut *tx, tenant, run.id, "succeeded", None, Some(true))
        .await
        .expect("finish the run");
    run.id
}

/// The all-cases suite: every instance is in the denominator, so a case the baseline withheld
/// from the graded view still pairs in the all-cases table.
const N8: usize = 8;

fn instance_ids8() -> Vec<String> {
    (0..N8).map(|index| format!("repo__i-{index}")).collect()
}

fn document8(slug: &str) -> SeedDocument {
    SeedDocument {
        instances: (0..N8).map(instance).collect(),
        ..document(slug)
    }
}

/// One finished run whose case outcomes are given per instance index.
async fn custom_run(
    tx: &mut PgConnection,
    tenant: TenantId,
    suite: Uuid,
    agent: Uuid,
    options: &Value,
    case: impl Fn(usize) -> (&'static str, &'static str),
) -> Uuid {
    let ids = instance_ids8();
    let run = benchmark::create_run_tx(
        &mut *tx,
        tenant,
        &NewRun {
            suite_id: suite,
            arm: "conveyor",
            subject_kind: "capability_agent",
            capability_agent_id: Some(agent),
            process_id: None,
            subject_version: Some(1),
            label: LABEL,
            options,
            instance_ids: &ids,
        },
    )
    .await
    .expect("create the run");
    let detail = json!({"improvement": true});
    for index in 0..N8 {
        let (produce_status, verdict) = case(index);
        let patch = if produce_status == "no_attempt" {
            None
        } else {
            Some("diff --git a/x b/x\n")
        };
        benchmark::finalise_case_tx(
            &mut *tx,
            tenant,
            run.id,
            &format!("repo__i-{index}"),
            &CaseOutcome {
                produce_status,
                patch,
                patch_sha256: None,
                verdict,
                attempts: 1,
                seconds: None,
                sandbox_ref: None,
                log_document_id: None,
                detail: &detail,
            },
        )
        .await
        .expect("finalise the case");
    }
    benchmark::refresh_run_counts_tx(&mut *tx, tenant, run.id)
        .await
        .expect("refresh the counts");
    benchmark::finish_run_tx(&mut *tx, tenant, run.id, "succeeded", None, Some(true))
        .await
        .expect("finish the run");
    run.id
}

/// Read one run back through the store.
async fn read_run(db: &common::TestDb, tenant: TenantId, run: Uuid) -> benchmark::Run {
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("a scoped transaction");
    benchmark::get_run_tx(&mut tx, tenant, run)
        .await
        .expect("the run")
}

async fn fixture(db: &common::TestDb) -> Fixture {
    let slug = format!("improvement-{}", Uuid::now_v7());
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
            .bind(&slug)
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");

    let actor: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (display_name) VALUES ('improvement actor') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("actor");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(tenant_id)
        .bind(actor)
        .execute(&db.super_pool)
        .await
        .expect("the tenant's actor");

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("a scoped transaction");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'improvement', 'Improvement', 'active') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("a capability");
    // SPEC_V2 §7.7 (#697): an active executor must name a resolvable prompt.
    let (improvement_prompt,): (Uuid,) = sqlx::query_as(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'improvement_prompt', 1, 'active', 'Improvement prompt') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the improvement prompt");
    sqlx::query(
        "INSERT INTO prompt_section
             (tenant_id, prompt_id, position, source_kind, required, template)
         VALUES ($1, $2, 1, 'system', true, 'Improve the benchmark arm.')",
    )
    .bind(tenant_id)
    .bind(improvement_prompt)
    .execute(&mut *tx)
    .await
    .expect("the improvement prompt section");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'improvement-agent', 'tool_agent', 'active', 'test-model',
                 'improvement_prompt@1', 8, 300)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(capability)
    .fetch_one(&mut *tx)
    .await
    .expect("a capability agent");
    let (suite, _) = benchmark::seed_suite_tx(
        &mut tx,
        tenant,
        &document(&format!("improvement-{tenant_id}")),
    )
    .await
    .expect("the suite");
    let baseline = finished_run(&mut tx, tenant, suite.id, agent, &[]).await;
    tx.commit().await.expect("commit the fixture");

    Fixture {
        tenant,
        suite: suite.id,
        agent,
        baseline,
    }
}

/// @verify=S18U1.10 — the job accepts only the run_id + baseline_run_id start shape.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_loop_reads_and_compares_through_the_public_actions() {
    let db = common::TestDb::fresh().await;
    let f = fixture(&db).await;

    let mut tx = begin_scoped(&db.runtime, f.tenant)
        .await
        .expect("a scoped transaction");
    let candidate = finished_run(
        &mut tx,
        f.tenant,
        f.suite,
        f.agent,
        &(0..N).collect::<Vec<_>>(),
    )
    .await;
    tx.commit().await.expect("commit the candidate");

    run(
        &db.runtime,
        f.tenant,
        APP_KEY,
        &json!({"run_id": candidate, "baseline_run_id": f.baseline}),
    )
    .await
    .expect("the improvement job");

    let mut tx = begin_scoped(&db.runtime, f.tenant)
        .await
        .expect("a scoped transaction");
    let after = benchmark::get_run_tx(&mut tx, f.tenant, candidate)
        .await
        .expect("the candidate");
    assert_eq!(
        after.improvement_verdict.as_deref(),
        Some("keep"),
        "six discordant resolutions are below alpha: {after:?}"
    );
    assert_eq!(after.improvement_of_run_id, Some(f.baseline));
    assert!(
        after
            .improvement_note
            .as_deref()
            .is_some_and(|note| note.contains("p = 0.0312")),
        "the exact McNemar p is recorded: {:?}",
        after.improvement_note
    );

    let reads: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation
          WHERE tenant_id = $1 AND action = 'benchmark_runs.get'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("the read invocation");
    let compares: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation
          WHERE tenant_id = $1 AND action = 'benchmark_runs.compare'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("the compare invocation");
    assert!(reads >= 1, "the loop observed through benchmark_runs.get");
    assert!(
        compares >= 1,
        "the loop judged through benchmark_runs.compare"
    );
}

/// @verify=S18DEF.3 (#2257): the re-check chain is bounded.
///
/// A candidate stuck `queued`/`running` used to be re-checked every 60 s for ever (measured
/// 2026-12-11: 281 improvement rows on one live candidate). At the cap the loop records the
/// inconclusive verdict with the reason and enqueues nothing further.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stuck_candidate_is_closed_inconclusive_at_the_tick_cap() {
    use conveyor_server::benchmark_improvement::MAX_TICKS;

    let db = common::TestDb::fresh().await;
    let f = fixture(&db).await;

    // A candidate that never finishes: the run and its pending cases, never finalised.
    let mut tx = begin_scoped(&db.runtime, f.tenant)
        .await
        .expect("a scoped transaction");
    let candidate = benchmark::create_run_tx(
        &mut tx,
        f.tenant,
        &NewRun {
            suite_id: f.suite,
            arm: "conveyor",
            subject_kind: "capability_agent",
            capability_agent_id: Some(f.agent),
            process_id: None,
            subject_version: Some(1),
            label: LABEL,
            options: &json!({"concurrency": 2}),
            instance_ids: &instance_ids(),
        },
    )
    .await
    .expect("create the stuck candidate");
    tx.commit().await.expect("commit the candidate");

    run(
        &db.runtime,
        f.tenant,
        APP_KEY,
        &json!({
            "run_id": candidate.id,
            "baseline_run_id": f.baseline,
            "tick": MAX_TICKS,
        }),
    )
    .await
    .expect("the improvement job");

    let mut tx = begin_scoped(&db.runtime, f.tenant)
        .await
        .expect("a scoped transaction");
    let after = benchmark::get_run_tx(&mut tx, f.tenant, candidate.id)
        .await
        .expect("the candidate");
    tx.commit().await.expect("commit the read");
    assert_eq!(
        after.improvement_verdict.as_deref(),
        Some("inconclusive"),
        "a candidate over the cap is closed, not re-queued: {after:?}"
    );
    assert!(
        after
            .improvement_note
            .as_deref()
            .is_some_and(|note| note.contains("checks") && note.contains("without a comparison")),
        "the note names the cap and the missing comparison: {:?}",
        after.improvement_note
    );

    let queued: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'benchmark.improvement.run'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count the improvement jobs");
    assert_eq!(queued, 0, "the chain scheduled no further check");
}

/// @verify=S18COV.4 (#2274) — a candidate declared `all_cases` is judged on the full-suite pairing.
///
/// The baseline resolves one of eight instances and makes no attempt on seven, so the graded
/// intersection is one both-resolved case (p = 1.0) while the all-cases pairing is seven
/// candidate-only against that one both-resolved case (p = 0.015625). The same candidate judged
/// graded is inconclusive: only the declared metric turns the withheld seven into a keep.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_all_cases_candidate_keeps_on_the_full_suite_pairing() {
    let db = common::TestDb::fresh().await;
    let f = fixture(&db).await;

    let mut tx = begin_scoped(&db.runtime, f.tenant)
        .await
        .expect("a scoped transaction");
    let (suite, _) = benchmark::seed_suite_tx(
        &mut tx,
        f.tenant,
        &document8(&format!("all-cases-{}", Uuid::now_v7())),
    )
    .await
    .expect("the eight-instance suite");
    let baseline = custom_run(&mut tx, f.tenant, suite.id, f.agent, &json!({}), |index| {
        if index == 0 {
            ("ok", "resolved")
        } else {
            ("no_attempt", "pending")
        }
    })
    .await;
    let candidate = custom_run(
        &mut tx,
        f.tenant,
        suite.id,
        f.agent,
        &json!({"verdict_metric": "all_cases"}),
        |_| ("ok", "resolved"),
    )
    .await;
    tx.commit().await.expect("commit the suite and runs");

    run(
        &db.runtime,
        f.tenant,
        APP_KEY,
        &json!({"run_id": candidate, "baseline_run_id": baseline}),
    )
    .await
    .expect("the improvement job");

    let after = read_run(&db, f.tenant, candidate).await;
    assert_eq!(
        after.improvement_verdict.as_deref(),
        Some("keep"),
        "the all-cases delta of seven is below alpha: {after:?}"
    );
    let note = after.improvement_note.as_deref().unwrap_or_default();
    assert!(
        note.contains("all_cases"),
        "the note names the metric: {note}"
    );
    assert!(
        note.contains("0.0156"),
        "the note carries the all-cases p: {note}"
    );
    assert!(
        note.contains("1.0000"),
        "the note carries the graded p: {note}"
    );

    // An undeclared candidate keeps the graded behaviour: the graded intersection is one case at
    // p = 1.0, so the same run is inconclusive when it does not declare the metric.
    let mut tx = begin_scoped(&db.runtime, f.tenant)
        .await
        .expect("a scoped transaction");
    let graded = custom_run(&mut tx, f.tenant, suite.id, f.agent, &json!({}), |_| {
        ("ok", "resolved")
    })
    .await;
    tx.commit().await.expect("commit the graded candidate");
    run(
        &db.runtime,
        f.tenant,
        APP_KEY,
        &json!({"run_id": graded, "baseline_run_id": baseline}),
    )
    .await
    .expect("the graded improvement job");
    let graded_after = read_run(&db, f.tenant, graded).await;
    assert_eq!(
        graded_after.improvement_verdict.as_deref(),
        Some("inconclusive"),
        "the graded p of 1.0 is not below alpha: {graded_after:?}"
    );
    assert!(
        graded_after
            .improvement_note
            .as_deref()
            .is_some_and(|note| note.contains("graded p = 1.0000")),
        "the graded note: {:?}",
        graded_after.improvement_note
    );
}

/// RQ-10 — the improvement verdict is judged at the tenant's significance limit.
///
/// The same six discordant resolutions (p = 0.03125) are `keep` at the default 0.05
/// (`the_loop_reads_and_compares_through_the_public_actions`) and `inconclusive` at 0.01.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tenants_stricter_significance_limit_changes_the_verdict() {
    let db = common::TestDb::fresh().await;
    let f = fixture(&db).await;
    sqlx::query(
        "UPDATE tenant
            SET settings = '{\"benchmark_limits\": {\"significance_alpha\": 0.01}}'::jsonb
          WHERE id = $1",
    )
    .bind(f.tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("set the tenant's significance limit");

    let mut tx = begin_scoped(&db.runtime, f.tenant)
        .await
        .expect("a scoped transaction");
    let candidate = finished_run(
        &mut tx,
        f.tenant,
        f.suite,
        f.agent,
        &(0..N).collect::<Vec<_>>(),
    )
    .await;
    tx.commit().await.expect("commit the candidate");

    run(
        &db.runtime,
        f.tenant,
        APP_KEY,
        &json!({"run_id": candidate, "baseline_run_id": f.baseline}),
    )
    .await
    .expect("the improvement job");

    let after = read_run(&db, f.tenant, candidate).await;
    assert_eq!(
        after.improvement_verdict.as_deref(),
        Some("inconclusive"),
        "{after:?}"
    );
    let note = after.improvement_note.unwrap_or_default();
    assert!(note.contains("is not below 0.01"), "{note}");
    assert!(note.contains("tenant's alpha 0.01"), "{note}");
}
