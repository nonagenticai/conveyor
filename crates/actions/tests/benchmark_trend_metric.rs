//! @verify=S18COV.6 — the trend's direction and regression read the run's declared metric, and
//! the point still exposes the graded view beside it.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const N: usize = 8;

fn instance(index: usize) -> store::benchmark::SeedInstance {
    let id = format!("repo__i-{index}");
    store::benchmark::SeedInstance {
        instance_id: id.clone(),
        repo: "django/django".to_owned(),
        base_commit: "0".repeat(40),
        image: format!("registry.example.com:5000/swebench/{id}@sha256:abc"),
        problem_statement: "fix it".to_owned(),
        oracle_files: vec!["django/core.py".to_owned()],
        gold_patch: "gold".to_owned(),
        test_patch: "test".to_owned(),
        fail_to_pass: vec![format!("tests/test_{index}.py::test_fix")],
        pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
        eval_script: "#!/bin/bash\necho 0\n".to_owned(),
        parser: "parse_log_django".to_owned(),
    }
}

fn document(slug: &str) -> store::benchmark::SeedDocument {
    store::benchmark::SeedDocument {
        schema: 1,
        slug: slug.to_owned(),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "trend-rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "trend-lock".to_owned(),
        seed_sha256: "c".repeat(64),
        instances: (0..N).map(instance).collect(),
    }
}

/// One finished conveyor run. `resolve` writes all eight cases resolved (the baseline); otherwise
/// all eight are `no_attempt` (the candidate that withheld the suite).
async fn conveyor_run(
    pg: &support::Pg,
    tenant: TenantId,
    suite: Uuid,
    agent: Uuid,
    options: &serde_json::Value,
    resolve: bool,
) -> Uuid {
    let ids: Vec<String> = (0..N).map(|index| format!("repo__i-{index}")).collect();
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the run");
    let run = store::benchmark::create_run_tx(
        &mut tx,
        tenant,
        &store::benchmark::NewRun {
            suite_id: suite,
            arm: "conveyor",
            subject_kind: "capability_agent",
            capability_agent_id: Some(agent),
            process_id: None,
            subject_version: Some(1),
            label: "conveyor-oracle-files",
            options,
            instance_ids: &ids,
        },
    )
    .await
    .expect("create run");
    tx.commit().await.expect("commit the run");

    let (produce, verdict) = if resolve {
        ("ok", "resolved")
    } else {
        ("no_attempt", "pending")
    };
    for id in &ids {
        sqlx::query(
            "UPDATE benchmark_case SET produce_status = $3, verdict = $4
              WHERE benchmark_run_id = $1 AND instance_id = $2",
        )
        .bind(run.id)
        .bind(id)
        .bind(produce)
        .bind(verdict)
        .execute(&pg.super_pool)
        .await
        .expect("set the case outcome");
    }
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the counts");
    store::benchmark::refresh_run_counts_tx(&mut tx, tenant, run.id)
        .await
        .expect("refresh the counts");
    store::benchmark::finish_run_tx(&mut tx, tenant, run.id, "succeeded", None, None)
        .await
        .expect("finish the run");
    tx.commit().await.expect("commit the counts");
    run.id
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_trend_reads_the_declared_metric_and_still_exposes_the_graded_view() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;

    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the suite");
    let (suite, _) = store::benchmark::seed_suite_tx(
        &mut tx,
        tenant,
        &document(&format!("trend-{}", Uuid::now_v7())),
    )
    .await
    .expect("seed the suite");
    tx.commit().await.expect("commit the suite");

    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label) VALUES ($1, 'trend', 'Trend')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = excluded.label
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent (tenant_id, capability_id, key, model_ref, role)
         VALUES ($1, $2, 'trend-agent', 'router/medium', 'tool_agent') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .fetch_one(&pg.super_pool)
    .await
    .expect("agent");

    let baseline = conveyor_run(&pg, tenant, suite.id, agent, &json!({}), true).await;
    let candidate = conveyor_run(
        &pg,
        tenant,
        suite.id,
        agent,
        &json!({"verdict_metric": "all_cases"}),
        false,
    )
    .await;
    sqlx::query(
        "UPDATE benchmark_suite SET baseline_run_id = $3::uuid
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(suite.id)
    .bind(baseline)
    .execute(&pg.super_pool)
    .await
    .expect("promote the baseline");

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "benchmark_runs.trend",
            TOKEN,
            json!({"suite_id": suite.id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let points = body["output"]["points"]
        .as_array()
        .expect("the trend points");
    let point = points
        .iter()
        .find(|point| point["run_id"] == json!(candidate))
        .unwrap_or_else(|| panic!("the candidate point is missing: {body}"));
    assert_eq!(point["verdict_metric"], "all_cases", "{point}");
    assert_eq!(
        point["regression"], true,
        "the all-cases p is significant and the baseline resolved more: {point}"
    );
    assert_eq!(point["direction"], "baseline_better", "{point}");
    assert_eq!(point["vs_baseline"]["all_cases"]["b_only"], 8, "{point}");
    assert_eq!(
        point["vs_baseline"]["all_cases"]["p_value"], 0.007_812_5,
        "{point}"
    );
    assert_eq!(
        point["vs_baseline"]["p_value"], 1.0,
        "the graded view is still exposed beside the all-cases view: {point}"
    );

    // ── RQ-10: the significance limit is the tenant's setting, read by trend and compare ──
    assert_eq!(body["output"]["significance_alpha"], 0.05, "{body}");
    let trend_point = async || {
        let (status, body) = running
            .invoke(
                "benchmark_runs.trend",
                TOKEN,
                json!({"suite_id": suite.id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        body["output"]["points"]
            .as_array()
            .expect("the trend points")
            .iter()
            .find(|point| point["run_id"] == json!(candidate))
            .cloned()
            .expect("the candidate point")
    };
    // p = 0.0078125 is significant at 0.05 and not at 0.005. Tightening needs no evidence.
    let (status, body) = support::put_tenant_setting(
        &running,
        TOKEN,
        "benchmark_limits",
        json!({"significance_alpha": 0.005}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let point = trend_point().await;
    assert_eq!(point["regression"], false, "the stricter limit: {point}");
    assert_eq!(point["direction"], "baseline_better", "{point}");
    let (status, body) = running
        .invoke(
            "benchmark_runs.compare",
            TOKEN,
            json!({"a_run_id": candidate, "b_run_id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["significance_alpha"], 0.005, "{body}");

    // Loosening is refused while no judged comparison exists, dropping the setting included.
    for value in [json!({"significance_alpha": 0.01}), json!(null)] {
        let (status, body) =
            support::put_tenant_setting(&running, TOKEN, "benchmark_limits", value).await;
        assert_eq!(status, 409, "{body}");
        assert_eq!(body["type"], "threshold_unmeasured", "{body}");
    }
    let point = trend_point().await;
    assert_eq!(point["regression"], false, "nothing was stored: {point}");

    // One judged pair of finished, graded, comparable runs is the evidence.
    let judged = conveyor_run(&pg, tenant, suite.id, agent, &json!({}), true).await;
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the verdict");
    let recorded = store::benchmark::set_improvement_tx(
        &mut tx,
        tenant,
        judged,
        "inconclusive",
        baseline,
        "graded p = 1.0000",
    )
    .await
    .expect("record the verdict");
    assert!(recorded, "the verdict is written once");
    tx.commit().await.expect("commit the verdict");
    let (status, body) =
        support::put_tenant_setting(&running, TOKEN, "benchmark_limits", json!(null)).await;
    assert_eq!(status, 200, "{body}");
    let point = trend_point().await;
    assert_eq!(point["regression"], true, "the default is back: {point}");
    running.shutdown().await;
}
