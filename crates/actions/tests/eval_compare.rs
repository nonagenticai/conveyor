//! S20 step 5 — **`eval_climbs.compare`**: the paired delta, reproduced by hand.
//!
//! Two runs over one version, four cases each, filled with numbers chosen so every field of the
//! answer has an arithmetic derivation a reader can redo on paper:
//!
//! | ordinal | a | b | b − a |
//! |---|---|---|---|
//! | 0 | 1 | 1 | 0 |
//! | 1 | 1 | 0 | −1 |
//! | 2 | 0 | 1 | 1 |
//! | 3 | 0 | 1 | 1 |
//!
//! At a 0.5 resolution threshold that is `both = 1`, `a_only = 1`, `b_only = 2`,
//! `discordant = 3`. The exact two-sided McNemar on `(1, 2)` is `2·(C(3,0)+C(3,1))/2³ = 1.0`;
//! the mean paired difference is `0.25`; the sample SD is `√(2.75/3) = 0.957427…`, so the
//! 1.96-SE interval is `0.25 ∓ 0.938278…`.
//!
//! The second test is the refusal the owner ruling depends on: **a regrade is compared against
//! another regrade, never against the run it replaced** — two versions are two scales.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::eval::RunStatus;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const CASES: usize = 4;

/// An eval with one version, four cases and one programmatic metric.
async fn draft(running: &support::Running) -> (String, String) {
    let (status, body) = running
        .invoke(
            "evals.create",
            TOKEN,
            json!({
                "name": "compare contract",
                "purpose": "the paired delta reproduces by hand",
                "subject_kind": "completions",
                "entry_action": "completions.create",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let eval_id = body["output"]["id"].as_str().expect("eval id").to_owned();
    let (status, body) = running
        .invoke(
            "eval_versions.create",
            TOKEN,
            json!({ "eval_id": eval_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let version_id = body["output"]["id"]
        .as_str()
        .expect("version id")
        .to_owned();
    for n in 0..CASES {
        let (status, body) = running
            .invoke(
                "eval_cases.create",
                TOKEN,
                json!({
                    "version_id": version_id,
                    "input": format!("classify: case {n}"),
                    "tags": ["triage"],
                    "expected": { "label": "billing" },
                    "gold_provenance": "human_written",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
    }
    let (status, body) = running
        .invoke(
            "eval_metrics.create",
            TOKEN,
            json!({
                "version_id": version_id,
                "key": "label_accuracy",
                "role": "quality",
                "kind": "binary",
                "label": "label acc",
                "grader_kind": "programmatic",
                "grader": { "kind": "exact", "field": "label" },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    (eval_id, version_id)
}

/// A finished run whose cases score exactly `scores[ordinal]`.
async fn run_with_scores(
    pg: &support::Pg,
    tenant: TenantId,
    eval_id: &str,
    version_id: &str,
    variant: &str,
    scores: &[f64],
) -> Uuid {
    let eval_uuid = Uuid::parse_str(eval_id).expect("uuid");
    let version_uuid = Uuid::parse_str(version_id).expect("uuid");
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let cases: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM eval_case WHERE tenant_id = $1 AND version_id = $2 ORDER BY ordinal",
    )
    .bind(tenant.as_uuid())
    .bind(version_uuid)
    .fetch_all(&mut *tx)
    .await
    .expect("read the cases");
    assert_eq!(cases.len(), scores.len(), "one score per case");
    let environment = json!({});
    let run = store::eval::insert_run_tx(
        &mut tx,
        tenant,
        &store::eval::NewRun {
            eval_id: eval_uuid,
            version_id: version_uuid,
            variant,
            round: 0,
            mode: "full",
            reps: 1,
            case_count: cases.len() as i32,
            environment: &environment,
            cost_ceiling_cents: None,
        },
    )
    .await
    .expect("insert the run");
    let explanation = json!({});
    let usage = json!({"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2});
    for (case_id, score) in cases.iter().zip(scores) {
        let grade = json!({ "label_accuracy": score });
        store::eval::insert_case_result_tx(
            &mut tx,
            tenant,
            &store::eval::NewCaseResult {
                eval_run_id: run.id,
                case_id: *case_id,
                rep: 0,
                status: "ok",
                stop_reason: None,
                grade: &grade,
                explanation: &explanation,
                model: "stub-model",
                usage: &usage,
                latency_ms: 5,
                tool_calls: 0,
                action_invocation_id: None,
                subject_run_id: None,
                judge_model: None,
                judge_usage: None,
                human_score: None,
                instrument_digest: None,
            },
        )
        .await
        .expect("insert a result");
    }
    store::eval::transition_run_tx(&mut tx, tenant, run.id, RunStatus::Running)
        .await
        .expect("to running");
    store::eval::transition_run_tx(&mut tx, tenant, run.id, RunStatus::Complete)
        .await
        .expect("to complete");
    tx.commit().await.expect("commit");
    run.id
}

#[tokio::test]
async fn a_paired_delta_recomputes_by_hand() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = draft(&running).await;
    let a = run_with_scores(
        &pg,
        seeded.tenant,
        &eval_id,
        &version_id,
        "baseline",
        &[1.0, 1.0, 0.0, 0.0],
    )
    .await;
    let b = run_with_scores(
        &pg,
        seeded.tenant,
        &eval_id,
        &version_id,
        "v1",
        &[1.0, 0.0, 1.0, 1.0],
    )
    .await;

    let (status, body) = running
        .invoke(
            "eval_climbs.compare",
            TOKEN,
            json!({ "a_run_id": a, "b_run_id": b, "pass_threshold": 0.5 }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = &body["output"];
    assert_eq!(out["comparable"], true, "{body}");
    assert_eq!(out["metric"], "label_accuracy", "{body}");
    assert_eq!(out["both"], 1, "{body}");
    assert_eq!(out["neither"], 0, "{body}");
    assert_eq!(out["a_only"], 1, "{body}");
    assert_eq!(out["b_only"], 2, "{body}");
    assert_eq!(out["discordant"], 3, "{body}");
    assert_eq!(out["missing_in_one"], 0, "{body}");
    assert!(
        (out["p_value"].as_f64().expect("p") - 1.0).abs() < 1e-9,
        "exact two-sided McNemar on (1, 2) is 2·(1+3)/8 = 1.0: {body}"
    );
    assert!(
        (out["delta"].as_f64().expect("delta") - 0.25).abs() < 1e-9,
        "mean of [0, −1, 1, 1] is 0.25: {body}"
    );
    // Sample SD √(2.75/3) = 0.957427…; SE = SD/√4; 1.96·SE = 0.938278…
    assert!(
        (out["ci_low"].as_f64().expect("low") - (-0.688278)).abs() < 1e-5,
        "0.25 − 0.938278: {body}"
    );
    assert!(
        (out["ci_high"].as_f64().expect("high") - 1.188278).abs() < 1e-5,
        "0.25 + 0.938278: {body}"
    );
    assert_eq!(
        out["significant"], false,
        "p = 1.0 clears nothing, and three discordant cases cannot: {body}"
    );
}

#[tokio::test]
async fn compare_refuses_two_versions_or_graders_or_splits() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = draft(&running).await;
    let a = run_with_scores(
        &pg,
        seeded.tenant,
        &eval_id,
        &version_id,
        "baseline",
        &[1.0, 1.0, 0.0, 0.0],
    )
    .await;

    // A second version is a second instrument: same cases, different digest, and therefore a
    // different scale. This is the arm that makes "re-grade every variant, then compare" the only
    // legal way to compare across a grader fix.
    let (status, body) = running
        .invoke(
            "eval_versions.create",
            TOKEN,
            json!({ "eval_id": eval_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let second = body["output"]["id"]
        .as_str()
        .expect("version id")
        .to_owned();
    let c = run_with_scores(
        &pg,
        seeded.tenant,
        &eval_id,
        &second,
        "v2",
        &[0.0, 0.0, 1.0, 1.0],
    )
    .await;

    let (status, body) = running
        .invoke(
            "eval_climbs.compare",
            TOKEN,
            json!({ "a_run_id": a, "b_run_id": c }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "not_comparable", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("version"),
        "the refusal names WHICH identity differs: {body}"
    );
}

// ── benchmark all-cases pair (S18, #2274) ────────────────────────────────────────────────────

fn all_cases_instance(id: &str) -> store::benchmark::SeedInstance {
    store::benchmark::SeedInstance {
        instance_id: id.to_owned(),
        repo: "django/django".to_owned(),
        base_commit: "0".repeat(40),
        image: format!("registry.example.com:5000/swebench/{id}@sha256:abc"),
        problem_statement: "fix it".to_owned(),
        oracle_files: vec!["django/core.py".to_owned()],
        gold_patch: "gold".to_owned(),
        test_patch: "test".to_owned(),
        fail_to_pass: vec![format!("tests/test_{id}.py::test_fix")],
        pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
        eval_script: "#!/bin/bash\necho 0\n".to_owned(),
        parser: "parse_log_django".to_owned(),
    }
}

fn all_cases_seed() -> store::benchmark::SeedDocument {
    store::benchmark::SeedDocument {
        schema: 1,
        slug: "all-cases-metric".to_owned(),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "all-cases-rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "all-cases-lock".to_owned(),
        seed_sha256: "b".repeat(64),
        instances: vec![
            all_cases_instance("repo__a-1"),
            all_cases_instance("repo__a-2"),
            all_cases_instance("repo__a-3"),
        ],
    }
}

async fn insert_benchmark_run(
    pg: &support::Pg,
    tenant: TenantId,
    suite_id: Uuid,
    label: &str,
    instance_ids: &[String],
) -> Uuid {
    insert_benchmark_run_with_options(pg, tenant, suite_id, label, instance_ids, &json!({})).await
}

async fn insert_benchmark_run_with_options(
    pg: &support::Pg,
    tenant: TenantId,
    suite_id: Uuid,
    label: &str,
    instance_ids: &[String],
    options: &serde_json::Value,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the run");
    let run = store::benchmark::create_run_tx(
        &mut tx,
        tenant,
        &store::benchmark::NewRun {
            suite_id,
            // A control arm is the one suite-subject arm the DB allows (`conveyor` requires an
            // agent or process); the label alone decides the compared arm, so both are equal.
            arm: "gold",
            subject_kind: "suite",
            capability_agent_id: None,
            process_id: None,
            subject_version: None,
            label,
            options,
            instance_ids,
        },
    )
    .await
    .expect("create the run");
    tx.commit().await.expect("commit the run");
    run.id
}

async fn set_case_outcome(
    pg: &support::Pg,
    run: Uuid,
    instance_id: &str,
    produce_status: &str,
    verdict: &str,
) {
    sqlx::query(
        "UPDATE benchmark_case SET produce_status = $3, verdict = $4
          WHERE benchmark_run_id = $1 AND instance_id = $2",
    )
    .bind(run)
    .bind(instance_id)
    .bind(produce_status)
    .bind(verdict)
    .execute(&pg.super_pool)
    .await
    .expect("set the case outcome");
}

#[tokio::test]
async fn benchmark_compare_returns_the_graded_and_all_cases_tables() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;
    let instance_ids: Vec<String> = ["repo__a-1", "repo__a-2", "repo__a-3"]
        .iter()
        .map(|id| (*id).to_owned())
        .collect();

    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the suite");
    let (suite, _) = store::benchmark::seed_suite_tx(&mut tx, tenant, &all_cases_seed())
        .await
        .expect("seed the suite");
    tx.commit().await.expect("commit the suite");

    let a = insert_benchmark_run(&pg, tenant, suite.id, "all-cases-a", &instance_ids).await;
    let b = insert_benchmark_run(&pg, tenant, suite.id, "all-cases-b", &instance_ids).await;

    // Both resolved the first instance.
    set_case_outcome(&pg, a, "repo__a-1", "ok", "resolved").await;
    set_case_outcome(&pg, b, "repo__a-1", "ok", "resolved").await;
    // The second: `b`'s producer never produced — unresolved in all-cases, withheld from graded.
    set_case_outcome(&pg, a, "repo__a-2", "ok", "resolved").await;
    set_case_outcome(&pg, b, "repo__a-2", "no_attempt", "pending").await;
    // The third: `b`'s grader faulted — excluded from the all-cases table.
    set_case_outcome(&pg, a, "repo__a-3", "ok", "resolved").await;
    set_case_outcome(&pg, b, "repo__a-3", "ok", "infra_error").await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "benchmark_runs.compare",
            TOKEN,
            json!({ "a_run_id": a, "b_run_id": b }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = &body["output"];
    assert_eq!(out["comparable"], true, "{body}");

    // The graded table is unchanged: only the pair both graded (instance 1) is compared.
    assert_eq!(out["both"], 1, "{body}");
    assert_eq!(out["neither"], 0, "{body}");
    assert_eq!(out["a_only"], 0, "{body}");
    assert_eq!(out["b_only"], 0, "{body}");
    assert_eq!(out["discordant"], 0, "{body}");
    assert_eq!(out["missing_in_one"], 2, "{body}");

    // The all-cases table counts every suite instance; `a_resolved`/`b_resolved` are over the
    // compared pairs, so the excluded infra pair is not in either numerator.
    let all = &out["all_cases"];
    assert_eq!(all["a_resolved"], 2, "{body}");
    assert_eq!(all["b_resolved"], 1, "{body}");
    assert_eq!(all["both"], 1, "{body}");
    assert_eq!(all["neither"], 0, "{body}");
    assert_eq!(all["a_only"], 1, "a no_attempt counts unresolved: {body}");
    assert_eq!(all["b_only"], 0, "{body}");
    assert_eq!(all["discordant"], 1, "{body}");
    assert_eq!(all["cases"], 2, "the infra_error pair is excluded: {body}");
    assert_eq!(all["excluded"], 1, "{body}");
    assert!(
        out.get("all_cases_reason").is_none(),
        "a complete suite carries no reason: {body}"
    );
    running.shutdown().await;
}

/// The compare-time guard refuses the all-cases view when either run was
/// started with `only`, even when both runs carry the same case count and a complete row set for
/// the subset they measured: the denominator would silently be a partial suite. Removing the
/// `subset` guard greens every other test in this file and reddens only this one.
#[tokio::test]
async fn all_cases_refuses_a_subset_run_even_at_equal_size() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;
    let only_ids: Vec<String> = vec!["repo__a-1".to_owned()];

    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the suite");
    let (suite, _) = store::benchmark::seed_suite_tx(&mut tx, tenant, &all_cases_seed())
        .await
        .expect("seed the suite");
    tx.commit().await.expect("commit the suite");

    let only = json!({ "only": ["repo__a-1"] });
    let a = insert_benchmark_run_with_options(&pg, tenant, suite.id, "subset-a", &only_ids, &only)
        .await;
    let b = insert_benchmark_run_with_options(&pg, tenant, suite.id, "subset-b", &only_ids, &only)
        .await;
    set_case_outcome(&pg, a, "repo__a-1", "ok", "resolved").await;
    set_case_outcome(&pg, b, "repo__a-1", "ok", "resolved").await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "benchmark_runs.compare",
            TOKEN,
            json!({ "a_run_id": a, "b_run_id": b }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = &body["output"];
    assert_eq!(
        out["comparable"], true,
        "the graded table still compares: {body}"
    );
    assert!(
        out["all_cases"].is_null(),
        "a subset run has no all-cases view: {body}"
    );
    let reason = out["all_cases_reason"].as_str().unwrap_or_default();
    assert!(
        reason.contains("complete suite"),
        "the refusal names the complete-suite requirement: {body}"
    );
    running.shutdown().await;
}
