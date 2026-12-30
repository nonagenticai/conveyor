//! @verify=S18DEF.5 — a run declares its tool-call budget, and only a conveyor run may.
//!
//! Measured 2026-12-11 (run `01a26383`): at 32 turns the agent hit the producer's fixed 24-call
//! ceiling before the turn cap, so raising turns alone could not move coverage. The run now
//! declares `max_tool_calls` (1–50); the producer passes it to the step input.

use crate::support;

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
    // The run measures one case, so its spend ceiling is one case's budget. Without it the spend
    // gate would refuse the producer's first model call.
    assert_eq!(
        output(&started)["options"]["limits"]["cost_budget_usd"].as_f64(),
        Some(conveyor_actions::benchmark::runs::CASE_BUDGET_USD),
        "the spend ceiling is recorded on the run: {started}"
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

/// RQ-10 — a tenant moves its benchmark limits without a release, and a tenant that sets nothing
/// keeps the platform's values.
#[tokio::test]
async fn a_tenant_changes_its_benchmark_limits_without_a_release() {
    let pg = support::Pg::fresh().await;
    let (anchor, suite, agent) = fixture(&pg).await;
    unsafe {
        std::env::set_var("SANDBOX_NAMESPACE", "swe-bench");
    }
    let running = support::Running::start(&pg).await;
    let start = async |label: &str, extra: Value| {
        let mut body = json!({
            "suite_id": suite,
            "arm": "conveyor",
            "subject_kind": "capability_agent",
            "capability_agent_id": agent,
            "label": label,
        });
        for (key, value) in extra.as_object().expect("the extra fields") {
            body[key] = value.clone();
        }
        running
            .invoke("benchmark_runs.start", anchor.token, body, None, None, None)
            .await
    };

    let (status, started) = start("limits-platform", json!({})).await;
    assert_eq!(status, 201, "{started}");
    assert_eq!(output(&started)["options"]["concurrency"], 5, "{started}");
    assert!(
        output(&started)["options"].get("max_tool_calls").is_none(),
        "an undeclared budget stays the producer's default: {started}"
    );
    let before = output(&started)["id"].clone();

    let (status, body) = support::put_tenant_setting(
        &running,
        anchor.token,
        "benchmark_limits",
        json!({
            "default_concurrency": 2,
            "max_concurrency": 3,
            "default_max_tool_calls": 12,
            "max_tool_calls": 30,
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    let (status, started) = start("limits-tenant", json!({})).await;
    assert_eq!(status, 201, "{started}");
    assert_eq!(output(&started)["options"]["concurrency"], 2, "{started}");
    assert_eq!(
        output(&started)["options"]["max_tool_calls"],
        12,
        "{started}"
    );

    // The platform would accept both; this tenant does not.
    for (field, value) in [("concurrency", 4), ("max_tool_calls", 31)] {
        let (status, refused) = start("limits-over", json!({ field: value })).await;
        assert_eq!(status, 422, "{refused}");
        assert_eq!(refused["errors"][0]["field"], field, "{refused}");
    }

    // The run that had already started keeps the values pinned on it.
    let (status, body) = running
        .invoke(
            "benchmark_runs.get",
            anchor.token,
            json!({ "id": before }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["options"]["concurrency"], 5, "{body}");
    running.shutdown().await;
}

/// @verify=S18COV.3 — a candidate declares `verdict_metric` (`graded | all_cases`) against a
/// baseline; it is pinned on the run's options, and the illegal combinations refuse.
#[tokio::test]
async fn a_declared_verdict_metric_needs_a_baseline_and_a_complete_suite() {
    let pg = support::Pg::fresh().await;
    let (anchor, suite, agent) = fixture(&pg).await;
    unsafe {
        std::env::set_var("SANDBOX_NAMESPACE", "swe-bench");
    }
    let running = support::Running::start(&pg).await;

    let candidate = |label: &str, extra: Value| {
        let mut body = json!({
            "suite_id": suite,
            "arm": "conveyor",
            "subject_kind": "capability_agent",
            "capability_agent_id": agent,
            "label": label,
        });
        if let Value::Object(extra) = extra {
            for (key, value) in extra {
                body[key] = value;
            }
        }
        body
    };

    // A declared metric without a baseline is not a comparison.
    let (status, refused) = running
        .invoke(
            "benchmark_runs.start",
            anchor.token,
            candidate(
                "verdict-metric-no-baseline",
                json!({"verdict_metric": "graded"}),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");

    // `all_cases` measures the complete suite; `only` would shrink its denominator.
    let (status, refused) = running
        .invoke(
            "benchmark_runs.start",
            anchor.token,
            candidate(
                "verdict-metric-with-only",
                json!({
                    "baseline_run_id": Uuid::nil(),
                    "verdict_metric": "all_cases",
                    "only": ["repo__a-1"],
                }),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");

    // Only two metrics exist.
    let (status, refused) = running
        .invoke(
            "benchmark_runs.start",
            anchor.token,
            candidate(
                "verdict-metric-unknown",
                json!({
                    "baseline_run_id": Uuid::nil(),
                    "verdict_metric": "both",
                }),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");

    // A candidate against a real baseline records the metric on its options.
    let (status, started) = running
        .invoke(
            "benchmark_runs.start",
            anchor.token,
            candidate("verdict-metric-base", json!({})),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{started}");
    let baseline = output(&started)["id"].clone();
    assert!(baseline.is_string(), "the baseline run id: {started}");

    let (status, started) = running
        .invoke(
            "benchmark_runs.start",
            anchor.token,
            candidate(
                "verdict-metric-all",
                json!({
                    "baseline_run_id": baseline,
                    "verdict_metric": "all_cases",
                }),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{started}");
    assert_eq!(
        output(&started)["options"]["verdict_metric"],
        json!("all_cases"),
        "the declared metric is pinned on the run: {started}"
    );
    running.shutdown().await;
}

/// @verify=S18COV.8 — the contract, the S18 plan and the acceptance manifest name the same
/// declared metric; the served-spec lock is the separate `--check-lock` gate.
#[test]
fn the_contract_plan_and_acceptance_name_the_declared_metric() {
    let contract = include_str!("../../../docs/plans/01-CONTRACT.md");
    let plan = include_str!("../../../docs/plans/slices/S18-kata-improvement.md");
    let spec = include_str!("../../../docs/SPEC_V2.md");
    let acceptance = include_str!("../../../acceptance/programme/S18.toml");
    for (name, text) in [
        ("CONTRACT §19", contract),
        ("the S18 plan", plan),
        ("SPEC_V2 §6.3", spec),
        ("the S18 acceptance", acceptance),
    ] {
        assert!(
            text.contains("all_cases"),
            "{name} does not name the declared verdict metric"
        );
    }
    assert!(
        acceptance.contains("metric declared on the run before it starts"),
        "the gate sentence must name the pre-declared metric"
    );
}
