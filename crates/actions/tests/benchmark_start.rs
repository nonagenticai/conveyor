//! @verify=S18DEF.5 — a run declares its tool-call budget, and only a conveyor run may.
//!
//! Measured 2026-12-11 (run `01a26383`): at 32 turns the agent hit the producer's fixed 24-call
//! ceiling before the turn cap, so raising turns alone could not move coverage. The run now
//! declares `max_tool_calls` (1–50); the producer passes it to the step input.

mod support;

use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn seed_document(slug: &str) -> store::benchmark::SeedDocument {
    store::benchmark::SeedDocument {
        schema: 1,
        slug: slug.to_owned(),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "tool-budget-rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "tool-budget-lock".to_owned(),
        seed_sha256: "a".repeat(64),
        instances: vec![store::benchmark::SeedInstance {
            instance_id: "repo__a-1".to_owned(),
            repo: "django/django".to_owned(),
            base_commit: "0".repeat(40),
            image: "registry.example.com:5000/swebench/repo__a-1@sha256:abc".to_owned(),
            problem_statement: "fix it".to_owned(),
            oracle_files: vec!["django/core.py".to_owned()],
            gold_patch: "gold".to_owned(),
            test_patch: "test".to_owned(),
            fail_to_pass: vec!["tests/test_core.py::test_fix".to_owned()],
            pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
            eval_script: "#!/bin/bash\necho 0\n".to_owned(),
            parser: "parse_log_django".to_owned(),
        }],
    }
}

async fn fixture(pg: &support::Pg) -> (support::kata::Anchor, Uuid, Uuid) {
    let anchor = support::kata::kata_tenant(pg).await;
    let tenant = anchor.seeded.tenant;
    let agent: Uuid = sqlx::query_scalar(
        "SELECT id FROM capability_agent WHERE tenant_id = $1 ORDER BY created_at LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("the fixture's capability agent");
    // `benchmark_runs.start` measures only an active agent (S18 §5); the kata fixture's row is
    // draft, so the start-level proof activates it first.
    sqlx::query("UPDATE capability_agent SET status = 'active' WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(agent)
        .execute(&pg.super_pool)
        .await
        .expect("activate the fixture's capability agent");
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the suite");
    let (suite, _) =
        store::benchmark::seed_suite_tx(&mut tx, tenant, &seed_document("tool-budget"))
            .await
            .expect("seed the suite");
    tx.commit().await.expect("commit the suite");
    (anchor, suite.id, agent)
}

#[tokio::test]
async fn a_declared_tool_budget_is_accepted_and_bounded() {
    let pg = support::Pg::fresh().await;
    let (anchor, suite, agent) = fixture(&pg).await;
    // `benchmark_runs.start` fails closed without a sandbox namespace (CONTRACT §19); the run is
    // never executed here, so the namespace is the whole environment it needs.
    unsafe {
        std::env::set_var("SANDBOX_NAMESPACE", "swe-bench");
    }
    let running = support::Running::start(&pg).await;

    let (status, started) = running
        .invoke(
            "benchmark_runs.start",
            anchor.token,
            json!({
                "suite_id": suite,
                "arm": "conveyor",
                "subject_kind": "capability_agent",
                "capability_agent_id": agent,
                "label": "tool-budget",
                "max_tool_calls": 40,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{started}");
    assert_eq!(
        output(&started)["options"]["max_tool_calls"],
        json!(40),
        "the declared budget is pinned on the run: {started}"
    );

    // Above the workflow's wire bound.
    let (status, refused) = running
        .invoke(
            "benchmark_runs.start",
            anchor.token,
            json!({
                "suite_id": suite,
                "arm": "conveyor",
                "subject_kind": "capability_agent",
                "capability_agent_id": agent,
                "label": "tool-budget-over",
                "max_tool_calls": 51,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");

    // Only the conveyor arm spends tool calls.
    let (status, refused) = running
        .invoke(
            "benchmark_runs.start",
            anchor.token,
            json!({
                "suite_id": suite,
                "arm": "baseline",
                "label": "tool-budget-baseline",
                "model": "local-llm",
                "max_tool_calls": 24,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    running.shutdown().await;
}
