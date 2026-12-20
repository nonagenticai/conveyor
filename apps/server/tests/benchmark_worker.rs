//! #1495 RUNCNT.3.1 — the driver cannot finish a run while a case is genuinely ungraded.
//!
//! @verify=RUNCNT.3.1
//!
//! The measured defect (run `01a23348-2362-7934-98c8-2f6effe96480`): the finish predicate asked
//! only whether `pending_cases_tx` and `running_cases_tx` were empty, and a `no_attempt` case —
//! withheld at the producer's budget, its verdict still `pending` — appeared in neither list. The
//! run wrote `succeeded` with 18 cases ungraded. The rule now reads the refreshed classification:
//! a withheld case is terminal and named in `counts`; any genuinely pending case keeps
//! `counts.pending` non-zero and the run live.
//!
//! `rbuild -- test -p conveyor-server --test benchmark_worker`.

#[path = "common/mod.rs"]
mod common;

use std::time::Duration;

use conveyor_domain::TenantId;
use conveyor_server::benchmark_worker;
use conveyor_server::sandbox::{DEFAULT_PULL_SECRET, Sandbox, SandboxConfig};
use conveyor_store as store;
use conveyor_store::benchmark::{CaseOutcome, NewRun, SeedDocument, SeedInstance};
use serde_json::json;
use uuid::Uuid;

/// A real OCI digest: the sandbox refuses any image not pinned this way.
const DIGEST: &str = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";

fn instance(id: &str) -> SeedInstance {
    SeedInstance {
        instance_id: id.to_owned(),
        repo: "django/django".to_owned(),
        base_commit: "0".repeat(40),
        image: format!("registry.example.com:5000/swebench/{id}@sha256:{DIGEST}"),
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

fn seed_doc(instances: &[&str]) -> SeedDocument {
    SeedDocument {
        schema: 1,
        slug: format!("worker-{}", Uuid::now_v7()),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "lock".to_owned(),
        seed_sha256: "seed".to_owned(),
        instances: instances.iter().map(|id| instance(id)).collect(),
    }
}

/// One tenant, one suite, one `baseline`-arm run (a produced arm). Returns the run id and its instance ids.
async fn fixture(db: &common::TestDb, instances: &[&str]) -> (TenantId, Uuid, Vec<String>) {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
            .bind(format!("bench-worker-{}", Uuid::now_v7().simple()))
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let ids: Vec<String> = instances.iter().map(|id| (*id).to_owned()).collect();
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped transaction");
    let (suite, created) = store::benchmark::seed_suite_tx(&mut tx, tenant, &seed_doc(instances))
        .await
        .expect("seed the suite");
    assert!(created);
    let run = store::benchmark::create_run_tx(
        &mut tx,
        tenant,
        &NewRun {
            suite_id: suite.id,
            arm: "baseline",
            subject_kind: "suite",
            capability_agent_id: None,
            process_id: None,
            subject_version: None,
            label: "baseline-worker",
            options: &json!({"concurrency": 5}),
            instance_ids: &ids,
        },
    )
    .await
    .expect("create the run");
    tx.commit().await.expect("commit");
    (tenant, run.id, ids)
}

fn sandbox() -> Sandbox {
    Sandbox::new(SandboxConfig {
        namespace: "swe-bench".to_owned(),
        // Never called: every case in these tests is withheld or waiting for its producer.
        api_url: "http://127.0.0.1:9".to_owned(),
        token: "test".to_owned(),
        ca_pem: None,
        node_selector: None,
        toleration: None,
        pull_secret: DEFAULT_PULL_SECRET.to_owned(),
        timeout: Duration::from_millis(200),
    })
    .expect("sandbox client")
}

fn objects() -> conveyor_actions::integrations::objects::Objects {
    // SAFETY: this test binary is the only reader of the variable, and it is set before the
    // first object store is built. `set_var` is unsafe in the 2024 edition.
    unsafe {
        std::env::set_var("CONVEYOR_S3_BACKEND", "memory");
    }
    conveyor_actions::integrations::objects::Objects::from_env().expect("memory object store")
}

async fn withhold(db: &common::TestDb, tenant: TenantId, run_id: Uuid, instance_id: &str) {
    let detail = json!({"reason": "the producer spent its attempts"});
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped transaction");
    store::benchmark::finalise_case_tx(
        &mut tx,
        tenant,
        run_id,
        instance_id,
        &CaseOutcome {
            produce_status: "no_attempt",
            patch: None,
            patch_sha256: None,
            verdict: "pending",
            attempts: 3,
            seconds: None,
            sandbox_ref: None,
            log_document_id: None,
            detail: &detail,
        },
    )
    .await
    .expect("withhold the case");
    tx.commit().await.expect("commit");
}

async fn run_of(db: &common::TestDb, tenant: TenantId, run_id: Uuid) -> store::benchmark::Run {
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped transaction");
    let run = store::benchmark::get_run_tx(&mut tx, tenant, run_id)
        .await
        .expect("read the run");
    tx.commit().await.expect("commit");
    run
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_genuinely_pending_case_keeps_the_run_live() {
    let db = common::TestDb::fresh().await;
    let (tenant, run_id, ids) = fixture(&db, &["django__django-1", "django__django-2"]).await;
    // One case was withheld at the producer's budget; the other is still pending.
    withhold(&db, tenant, run_id, &ids[0]).await;

    benchmark_worker::poll_with(
        &db.runtime,
        tenant,
        &json!({"run_id": run_id}),
        &sandbox(),
        &objects(),
    )
    .await
    .expect("the tick");

    let run = run_of(&db, tenant, run_id).await;
    assert_ne!(
        run.status, "succeeded",
        "18 ungraded cases cannot publish a success"
    );
    assert_eq!(run.counts["pending"], json!(1), "counts: {}", run.counts);
    assert_eq!(run.counts["withheld"], json!(1), "counts: {}", run.counts);
    assert_eq!(run.n_graded, 0, "nothing was graded");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_withheld_only_run_finishes_with_the_withheld_named() {
    let db = common::TestDb::fresh().await;
    let (tenant, run_id, ids) = fixture(&db, &["django__django-1", "django__django-2"]).await;
    for id in &ids {
        withhold(&db, tenant, run_id, id).await;
    }

    benchmark_worker::poll_with(
        &db.runtime,
        tenant,
        &json!({"run_id": run_id}),
        &sandbox(),
        &objects(),
    )
    .await
    .expect("the tick");

    let run = run_of(&db, tenant, run_id).await;
    assert_eq!(run.status, "succeeded", "every case is terminal");
    assert_eq!(run.counts["withheld"], json!(2), "counts: {}", run.counts);
    assert!(
        run.counts.get("pending").is_none(),
        "a terminal run has no pending case: {}",
        run.counts
    );
    assert_eq!(run.n, 2, "the withheld cases are still counted");
    assert_eq!(run.n_graded, 0, "and excluded from the denominator");
}
