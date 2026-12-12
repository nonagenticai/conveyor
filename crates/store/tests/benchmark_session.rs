#![forbid(unsafe_code)]
//! S18 P1 — the session reads the test material and never the gold (conveyor#1735).
//!
//! `@verify=EXECTOOLS-P1.1`: the session projection returns `test_patch`, `fail_to_pass` and the
//! test command extracted from the eval script, and carries no `gold_patch` and no
//! `pass_to_pass` (owner decision, 2026-12-06; CONTRACT §19).

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::benchmark::{
    SessionInstance, list_cases_tx, record_produced_tx, session_instance_tx,
};
use uuid::Uuid;

/// A string only the gold patch carries; it must never appear in the projection.
const GOLD_SENTINEL: &str = "GOLD-PATCH-ONLY-6f1c2e";
/// A test id only PASS_TO_PASS carries; it must never appear in the projection.
const PASS_SENTINEL: &str = "tests/test_x.py::test_pass_only_6f1c2e";

const TEST_PATCH: &str = "diff --git a/tests/test_x.py b/tests/test_x.py\n\
                          --- a/tests/test_x.py\n\
                          +++ b/tests/test_x.py\n\
                          @@ -1 +1 @@\n\
                          -def test_failing(): assert False\n\
                          +def test_failing(): assert True\n";

const GOLD_PATCH: &str = "diff --git a/src/core.py b/src/core.py\n\
                          --- a/src/core.py\n\
                          +++ b/src/core.py\n\
                          @@ -1 +1 @@\n\
                          -value = 1\n\
                          +value = 2  # GOLD-PATCH-ONLY-6f1c2e\n";

/// The stored (generated) form, with the recorder line the seed transform inserts before the
/// end marker: the extraction must drop it rather than append it to the command.
const EVAL_SCRIPT: &str = "#!/bin/bash\nset -uxo pipefail\ncd /testbed\n\
                           : '>>>>> Start Test Output'\n\
                           pytest -rA tests/test_x.py\n\
                           SWEBENCH_TEST_EXIT_CODE=$?\n\
                           : '>>>>> End Test Output'\n\
                           echo \">>>>> Test Exit Code: $SWEBENCH_TEST_EXIT_CODE\"\n\
                           git checkout deadbeef tests/test_x.py\n";

const INSTANCE: &str = "django__django-16493";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_session_projection_omits_the_gold_patch_and_pass_to_pass() {
    let db = support::TestDb::fresh().await;

    let tenant_row: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('bench-session', 'Bench Session') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant");
    let tenant = TenantId::from_uuid(tenant_row).expect("non-nil tenant");

    let suite: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_suite
             (tenant_id, slug, dataset, dataset_revision, seed_sha256, image_lock_sha256,
              swebench_version, parser_version)
         VALUES ($1, 'verified50', 'SWE-bench/SWE-bench_Verified', 'pinned', 'seed', 'lock',
                 '5.0.2', '1')
         RETURNING id",
    )
    .bind(tenant_row)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed suite");

    sqlx::query(
        "INSERT INTO benchmark_instance
             (tenant_id, suite_id, instance_id, repo, base_commit, image, problem_statement,
              oracle_files, gold_patch, test_patch, fail_to_pass, pass_to_pass, eval_script,
              parser)
         VALUES ($1, $2, $3, 'django/django', 'deadbeef', 'image@sha256:deadbeef',
                 'task text', $4, $5, $6, $7, $8, $9, 'django')",
    )
    .bind(tenant_row)
    .bind(suite)
    .bind(INSTANCE)
    .bind(vec!["src/core.py".to_owned()])
    .bind(GOLD_PATCH)
    .bind(TEST_PATCH)
    .bind(vec!["tests/test_x.py::test_failing".to_owned()])
    .bind(vec![PASS_SENTINEL.to_owned()])
    .bind(EVAL_SCRIPT)
    .execute(&db.super_pool)
    .await
    .expect("seed instance");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let got = session_instance_tx(&mut tx, tenant, suite, INSTANCE)
        .await
        .expect("session projection");
    tx.commit().await.expect("commit");

    assert_eq!(got.instance_id, INSTANCE);
    assert_eq!(got.test_patch, TEST_PATCH);
    assert_eq!(
        got.fail_to_pass,
        vec!["tests/test_x.py::test_failing".to_owned()]
    );
    assert_eq!(got.test_command, "pytest -rA tests/test_x.py");
    assert!(!got.test_command.is_empty());

    // The projection carries no gold patch and no PASS_TO_PASS. Destructuring every field makes
    // a future addition a compile error here; the sentinels prove no value carries either.
    let SessionInstance {
        instance_id,
        repo,
        base_commit,
        image,
        problem_statement,
        oracle_files,
        test_patch,
        fail_to_pass,
        test_command,
    } = &got;
    let rendered = format!(
        "{instance_id}|{repo}|{base_commit}|{image}|{problem_statement}|{oracle_files:?}|\
         {test_patch}|{fail_to_pass:?}|{test_command}"
    );
    assert!(
        !rendered.contains(GOLD_SENTINEL),
        "the projection leaked the gold patch"
    );
    assert!(
        !rendered.contains(PASS_SENTINEL),
        "the projection leaked PASS_TO_PASS"
    );
}

/// `@verify=PRODNOTE.1` (conveyor#1942 P3): the producer's note is persisted on the case in the
/// same write as the status and returned by the case read path, not only written to the log.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn produce_note_is_persisted() {
    let db = support::TestDb::fresh().await;

    let tenant_row: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('bench-note', 'Bench Note') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant");
    let tenant = TenantId::from_uuid(tenant_row).expect("non-nil tenant");

    let suite: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_suite
             (tenant_id, slug, dataset, dataset_revision, seed_sha256, image_lock_sha256,
              swebench_version, parser_version)
         VALUES ($1, 'verified50', 'SWE-bench/SWE-bench_Verified', 'pinned', 'seed', 'lock',
                 '5.0.2', '1')
         RETURNING id",
    )
    .bind(tenant_row)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed suite");

    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_run (tenant_id, suite_id, arm, label)
         VALUES ($1, $2, 'baseline', 'produce-note') RETURNING id",
    )
    .bind(tenant_row)
    .bind(suite)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed run");

    let case: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_case (tenant_id, benchmark_run_id, instance_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant_row)
    .bind(run)
    .bind(INSTANCE)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed case");

    const NOTE: &str = "the producer attempt budget is spent";

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let wrote = record_produced_tx(&mut tx, tenant, case, "no_attempt", None, None, NOTE)
        .await
        .expect("record the produced case");
    tx.commit().await.expect("commit");
    assert!(wrote, "a still-pending case is written once");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let cases = list_cases_tx(&mut tx, tenant, run, None, None, 10)
        .await
        .expect("read the cases back");
    tx.commit().await.expect("commit");

    assert_eq!(cases.len(), 1);
    assert_eq!(cases[0].id, case);
    assert_eq!(cases[0].produce_status, "no_attempt");
    assert_eq!(cases[0].produce_note.as_deref(), Some(NOTE));
}

/// `@verify=S18DEF.1` (#2257): a withheld case is terminal and never holds an in-flight slot.
///
/// Measured 2026-12-11, run `01a26383`: a process killed between the terminal record and
/// `cleanup_session` left four `no_attempt` cases bound to their session Jobs; the driver counted
/// each as running, so a six-slot run ran at two.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_withheld_case_never_holds_an_in_flight_slot() {
    use conveyor_store::benchmark::running_cases_tx;

    let db = support::TestDb::fresh().await;
    let tenant_row: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('bench-slot', 'Bench Slot') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant");
    let tenant = TenantId::from_uuid(tenant_row).expect("non-nil tenant");
    let suite: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_suite
             (tenant_id, slug, dataset, dataset_revision, seed_sha256, image_lock_sha256,
              swebench_version, parser_version)
         VALUES ($1, 'verified50', 'SWE-bench/SWE-bench_Verified', 'pinned', 'seed', 'lock',
                 '5.0.2', '1')
         RETURNING id",
    )
    .bind(tenant_row)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed suite");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_run (tenant_id, suite_id, arm, label)
         VALUES ($1, $2, 'baseline', 'slot') RETURNING id",
    )
    .bind(tenant_row)
    .bind(suite)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed run");
    // One terminal-withheld case with a leaked session binding, and one genuinely producing case.
    sqlx::query(
        "INSERT INTO benchmark_case
             (tenant_id, benchmark_run_id, instance_id, produce_status, session_ref)
         VALUES ($1, $2, 'repo__withheld', 'no_attempt', 'swbs-leaked'),
                ($1, $2, 'repo__live', 'pending', 'swbs-live')",
    )
    .bind(tenant_row)
    .bind(run)
    .execute(&db.super_pool)
    .await
    .expect("seed cases");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let running = running_cases_tx(&mut tx, tenant, run)
        .await
        .expect("read the running cases");
    tx.commit().await.expect("commit");

    assert_eq!(running.len(), 1, "{running:?}");
    assert_eq!(running[0].instance_id, "repo__live");
}

/// `@verify=S18DEF.2` (#2257): the terminal produce write clears the session binding in the same
/// row, so no kill between the record and the cleanup can leave a phantom in-flight slot.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recording_a_terminal_outcome_clears_the_session_binding() {
    let db = support::TestDb::fresh().await;
    let tenant_row: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('bench-clear', 'Bench Clear') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant");
    let tenant = TenantId::from_uuid(tenant_row).expect("non-nil tenant");
    let suite: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_suite
             (tenant_id, slug, dataset, dataset_revision, seed_sha256, image_lock_sha256,
              swebench_version, parser_version)
         VALUES ($1, 'verified50', 'SWE-bench/SWE-bench_Verified', 'pinned', 'seed', 'lock',
                 '5.0.2', '1')
         RETURNING id",
    )
    .bind(tenant_row)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed suite");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_run (tenant_id, suite_id, arm, label)
         VALUES ($1, $2, 'baseline', 'clear') RETURNING id",
    )
    .bind(tenant_row)
    .bind(suite)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed run");
    let case: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_case
             (tenant_id, benchmark_run_id, instance_id, session_ref)
         VALUES ($1, $2, 'repo__case', 'swbs-bound') RETURNING id",
    )
    .bind(tenant_row)
    .bind(run)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed case");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let wrote = record_produced_tx(&mut tx, tenant, case, "no_attempt", None, None, "budget")
        .await
        .expect("record the produced case");
    tx.commit().await.expect("commit");
    assert!(wrote);

    let session: Option<String> = sqlx::query_scalar(
        "SELECT session_ref FROM benchmark_case WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_row)
    .bind(case)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the case");
    assert_eq!(session, None, "the terminal write must clear the binding");
}
