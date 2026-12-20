//! #1495 RUNCNT.1.1/RUNCNT.2.1 — a finished run classifies every case it could not grade.
//!
//! @verify=RUNCNT.1.1 (the withheld case is classified, not pending)
//! @verify=RUNCNT.2.1 (the denominator and the rate name every class)
//!
//! The measured defect (run `01a23348-2362-7934-98c8-2f6effe96480`, 2026-12-01): 21
//! `apply_failed` and 18 `no_attempt` cases published as `10 / 11`, because `n_graded` counted
//! only `resolved + unresolved` and the withheld cases stayed in `counts.pending`. The same shape
//! is rebuilt here and read back through the action surface, so the denominator a caller sees is
//! the one the store derives. The one-time backfill (`migrations/0131_…`) is proved on the same
//! shape: a terminal run that finished before the fix is reclassified by the migration alone.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use conveyor_store::benchmark::{self, CaseOutcome, NewRun, SeedDocument, SeedInstance};
use serde_json::{Value, json};
use uuid::Uuid;

const RESOLVED: usize = 10;
const UNRESOLVED: usize = 1;
const APPLY_FAILED: usize = 21;
const NO_ATTEMPT: usize = 18;
const N: usize = RESOLVED + UNRESOLVED + APPLY_FAILED + NO_ATTEMPT;
const GRADED: usize = RESOLVED + UNRESOLVED + APPLY_FAILED;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn instance(index: usize) -> SeedInstance {
    let id = format!("repo__i-{index}");
    SeedInstance {
        instance_id: id.clone(),
        repo: "django/django".to_owned(),
        base_commit: "0".repeat(40),
        image: format!("registry.example.com:5000/swebench/{id}@sha256:abc"),
        problem_statement: "fix it".to_owned(),
        oracle_files: vec!["django/core.py".to_owned()],
        gold_patch: "diff --git a/x b/x\n".to_owned(),
        test_patch: "diff --git a/t b/t\n".to_owned(),
        fail_to_pass: vec!["tests/test_core.py::test_fix".to_owned()],
        pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
        eval_script: "#!/bin/bash\necho eval\n".to_owned(),
        parser: "parse_log_django".to_owned(),
    }
}

fn seed_doc() -> SeedDocument {
    SeedDocument {
        schema: 1,
        slug: "measured-50-v1".to_owned(),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "lock".to_owned(),
        seed_sha256: "seed".to_owned(),
        instances: (0..N).map(instance).collect(),
    }
}

fn instance_ids() -> Vec<String> {
    (0..N).map(|index| format!("repo__i-{index}")).collect()
}

/// A terminal run carrying the measured 50-case shape. Returns `(suite id, run id)`.
async fn measured_run(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("a scoped transaction");
    let (suite, created) = benchmark::seed_suite_tx(&mut tx, seeded.tenant, &seed_doc())
        .await
        .expect("seed the suite");
    assert!(created, "the first seed creates the suite");
    let ids = instance_ids();
    let run = benchmark::create_run_tx(
        &mut tx,
        seeded.tenant,
        &NewRun {
            suite_id: suite.id,
            arm: "gold",
            subject_kind: "suite",
            capability_agent_id: None,
            process_id: None,
            subject_version: None,
            label: "control-gold",
            options: &json!({"concurrency": 5}),
            instance_ids: &ids,
        },
    )
    .await
    .expect("create the run");

    let detail = json!({"shape": "measured-2026-12-01"});
    for (index, id) in ids.iter().enumerate() {
        let (produce_status, verdict) = if index < RESOLVED {
            ("ok", "resolved")
        } else if index < RESOLVED + UNRESOLVED {
            ("ok", "unresolved")
        } else if index < GRADED {
            ("ok", "apply_failed")
        } else {
            ("no_attempt", "pending")
        };
        benchmark::finalise_case_tx(
            &mut tx,
            seeded.tenant,
            run.id,
            id,
            &CaseOutcome {
                produce_status,
                patch: (produce_status == "ok").then_some("diff --git a/x b/x\n"),
                patch_sha256: None,
                verdict,
                attempts: if produce_status == "no_attempt" { 3 } else { 1 },
                seconds: None,
                sandbox_ref: None,
                log_document_id: None,
                detail: &detail,
            },
        )
        .await
        .expect("finalise the case");
    }
    benchmark::refresh_run_counts_tx(&mut tx, seeded.tenant, run.id)
        .await
        .expect("refresh the counts");
    benchmark::finish_run_tx(&mut tx, seeded.tenant, run.id, "succeeded", None, None)
        .await
        .expect("finish the run");
    tx.commit().await.expect("commit");
    (suite.id, run.id)
}

async fn run_of(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    run_id: Uuid,
) -> benchmark::Run {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("a scoped transaction");
    let run = benchmark::get_run_tx(&mut tx, tenant, run_id)
        .await
        .expect("read the run");
    tx.commit().await.expect("commit");
    run
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_measured_shape_publishes_its_real_denominator() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (suite_id, run_id) = measured_run(&pg, &seeded).await;
    let run = run_of(&pg, seeded.tenant, run_id).await;

    // P1.1: the withheld case is named, is not pending, and is out of the denominator.
    assert_eq!(run.n, N as i32, "every case is still counted");
    assert_eq!(
        run.n_graded, GRADED as i32,
        "apply_failed is a graded failure, not silently dropped"
    );
    assert_eq!(run.n_resolved, RESOLVED as i32);
    assert_eq!(run.n_no_attempt, NO_ATTEMPT as i32);
    assert_eq!(run.counts["apply_failed"], json!(APPLY_FAILED));
    assert_eq!(run.counts["withheld"], json!(NO_ATTEMPT));
    assert!(
        run.counts.get("pending").is_none(),
        "a withheld case leaves no pending entry: {}",
        run.counts
    );
    // P2.1: n = n_graded + n_withheld (the run is terminal, so nothing is pending).
    let n_withheld = run.counts["withheld"].as_i64().expect("withheld");
    assert_eq!(i64::from(run.n), i64::from(run.n_graded) + n_withheld);

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "benchmark_runs.get",
            "dev:alice",
            json!({"id": run.id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let view = output(&body);
    assert_eq!(view["n_graded"], 32, "{view}");
    assert_eq!(view["n_withheld"], 18, "{view}");
    assert_eq!(view["counts"]["withheld"], 18, "{view}");

    let (status, body) = running
        .invoke(
            "benchmark_runs.trend",
            "dev:alice",
            json!({"suite_id": suite_id, "limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let points = output(&body)["points"]
        .as_array()
        .expect("the trend points")
        .clone();
    let point = points
        .iter()
        .find(|point| point["run_id"] == json!(run.id))
        .expect("the finished run is a point");
    assert_eq!(point["n"], 50, "{point}");
    assert_eq!(point["n_graded"], 32, "{point}");
    assert_eq!(point["n_withheld"], 18, "{point}");
    // 10 / 32, never 10 / 11.
    assert_eq!(point["rate"], json!(0.3125), "{point}");
}

/// The one-time backfill: a terminal run that finished under the old counters is reclassified by
/// `migrations/0131_benchmark_run_counts_backfill.sql` alone — no driver tick can reach it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_backfill_reclassifies_a_terminal_run() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (_suite_id, run_id) = measured_run(&pg, &seeded).await;

    // Restore the pre-fix counters: `n_graded` counts resolved + unresolved only, and the
    // withheld cases sit in `pending`.
    sqlx::query(
        "UPDATE benchmark_run
            SET n_graded = 11,
                counts = jsonb_build_object('resolved', 10, 'unresolved', 1,
                                            'apply_failed', 21, 'pending', 18)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .execute(&pg.super_pool)
    .await
    .expect("restore the pre-fix counters");

    sqlx::raw_sql(include_str!(
        "../../../migrations/0131_benchmark_run_counts_backfill.sql"
    ))
    .execute(&pg.super_pool)
    .await
    .expect("apply the backfill");

    let run = run_of(&pg, seeded.tenant, run_id).await;
    assert_eq!(
        run.n_graded, 32,
        "apply_failed is graded after the backfill"
    );
    assert_eq!(run.counts["withheld"], json!(18), "{}", run.counts);
    assert_eq!(run.counts["apply_failed"], json!(21), "{}", run.counts);
    assert!(
        run.counts.get("pending").is_none(),
        "no withheld case stays pending: {}",
        run.counts
    );

    // Idempotent: a second apply writes the same counters.
    sqlx::raw_sql(include_str!(
        "../../../migrations/0131_benchmark_run_counts_backfill.sql"
    ))
    .execute(&pg.super_pool)
    .await
    .expect("re-apply the backfill");
    let again = run_of(&pg, seeded.tenant, run_id).await;
    assert_eq!(again.counts, run.counts, "the backfill is idempotent");
    assert_eq!(again.n_graded, run.n_graded);
}

/// @verify=RESA.2
#[test]
fn the_turn_budget_decision_is_recorded() {
    let decisions = include_str!("../../../docs/evidence/closure-residue-decisions.md");
    for needle in ["34 `no_attempt` cases", "20-turn", "accept"] {
        assert!(
            decisions.contains(needle),
            "the S18 turn-budget decision is missing {needle:?}"
        );
    }
}
