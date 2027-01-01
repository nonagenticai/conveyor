//! The kata union's benchmark instrument (SPEC_V2 §6.3, D-T5-2; finding F-T5-1, #526).
//!
//! A kata may pre-register an eval version OR a benchmark suite. A benchmark instrument's
//! held-out guarantee is the suite's locked dataset (`seed_sha256` pinned at open). Since S18's
//! one-judge rule, its measurement consumes the improvement job's recorded exact-McNemar verdict
//! — the candidate started with `baseline_run_id`, the job compared, and `kata.measure` records
//! that same result. A candidate with no recorded verdict refuses; a recorded `inconclusive` is
//! flat and never reverts; a run from another suite refuses.

use crate::support;

use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

const IDS: [&str; 8] = [
    "repo__a-1",
    "repo__b-2",
    "repo__c-3",
    "repo__d-4",
    "repo__e-5",
    "repo__f-6",
    "repo__g-7",
    "repo__h-8",
];

fn instance(id: &str) -> store::benchmark::SeedInstance {
    store::benchmark::SeedInstance {
        instance_id: id.to_owned(),
        repo: "django/django".to_owned(),
        base_commit: "0".repeat(40),
        image: format!("registry.example.com:5000/swebench/{id}@sha256:abc"),
        problem_statement: "kata benchmark".to_owned(),
        oracle_files: vec!["django/core.py".to_owned()],
        gold_patch: "diff --git a/x b/x\n".to_owned(),
        test_patch: "diff --git a/t b/t\n".to_owned(),
        fail_to_pass: vec!["tests/test_core.py::test_fix".to_owned()],
        pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
        eval_script: "#!/bin/bash\necho kata\n".to_owned(),
        parser: "parse_log_django".to_owned(),
    }
}

fn seed_document(slug: &str, seed_sha: &str) -> store::benchmark::SeedDocument {
    store::benchmark::SeedDocument {
        schema: 1,
        slug: slug.to_owned(),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "kata-rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "kata-lock".to_owned(),
        seed_sha256: seed_sha.to_owned(),
        instances: IDS.iter().map(|id| instance(id)).collect(),
    }
}

/// One finished run of `suite` on `arm`, graded `resolved` for the first `resolved` cases.
async fn graded_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    suite: Uuid,
    arm: &str,
    resolved: usize,
    agent: Uuid,
) -> Uuid {
    graded_run_with(pg, seeded, suite, arm, resolved, agent, &json!({})).await
}

/// As [`graded_run`], but the run declares `options` (e.g. a verdict metric).
async fn graded_run_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    suite: Uuid,
    arm: &str,
    resolved: usize,
    agent: Uuid,
    options: &Value,
) -> Uuid {
    let ids: Vec<String> = IDS.iter().map(|id| (*id).to_owned()).collect();
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the run");
    let run = store::benchmark::create_run_tx(
        &mut tx,
        seeded.tenant,
        &store::benchmark::NewRun {
            suite_id: suite,
            arm,
            subject_kind: "capability_agent",
            capability_agent_id: Some(agent),
            process_id: None,
            subject_version: None,
            label: "kata benchmark arm",
            options,
            instance_ids: &ids,
        },
    )
    .await
    .expect("create the run");
    for (index, id) in ids.iter().enumerate() {
        let verdict = if index < resolved {
            "resolved"
        } else {
            "unresolved"
        };
        store::benchmark::finalise_case_tx(
            &mut tx,
            seeded.tenant,
            run.id,
            id,
            &store::benchmark::CaseOutcome {
                produce_status: "ok",
                patch: Some("diff --git a/x b/x\n"),
                patch_sha256: Some(&"0".repeat(64)),
                verdict,
                attempts: 1,
                seconds: None,
                sandbox_ref: None,
                log_document_id: None,
                detail: &json!({}),
            },
        )
        .await
        .expect("grade the case");
    }
    store::benchmark::refresh_run_counts_tx(&mut tx, seeded.tenant, run.id)
        .await
        .expect("counts");
    store::benchmark::finish_run_tx(&mut tx, seeded.tenant, run.id, "succeeded", None, None)
        .await
        .expect("finish the run");
    tx.commit().await.expect("commit the run");
    run.id
}

/// Record the improvement job's verdict on the candidate, as the job's own writer does.
async fn record_verdict(
    pg: &support::Pg,
    seeded: &support::Seeded,
    candidate: Uuid,
    baseline: Uuid,
    verdict: &str,
    note: &str,
) {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the verdict");
    store::benchmark::set_improvement_tx(
        &mut tx,
        seeded.tenant,
        candidate,
        verdict,
        baseline,
        note,
    )
    .await
    .expect("record the verdict");
    tx.commit().await.expect("commit the verdict");
}

/// Open a benchmark kata on `suite` and walk it to `proposed`; returns the kata id.
async fn proposed_kata(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    suite: Uuid,
    seed_sha: &str,
    signature: &str,
) -> String {
    let prediction = json!({"threshold": 0.05});
    proposed_kata_with(running, anchor, suite, seed_sha, signature, prediction).await
}

/// Open a benchmark kata on `suite` and walk it to `analysed`; returns the kata id.
async fn analysed_kata_with(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    suite: Uuid,
    seed_sha: &str,
    signature: &str,
    prediction: Value,
) -> String {
    let (status, opened) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": signature,
                "title": "Benchmark instrument",
                "target_surface": "prompt",
                "target_ref": "prompt:parity",
                "target_tenant_id": anchor.target_tenant_id,
                "instrument_kind": "benchmark",
                "instrument_id": suite,
                "instrument_version": "kata-rev",
                "split": "test",
                "split_sha256": seed_sha,
                "prediction": prediction,
                "threshold": 0.05,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{opened}");
    let kata = text(output(&opened), "id");

    for (action, input) in [
        (
            "kata.observe",
            json!({"kata_id": kata, "observation": "the resolved rate is low"}),
        ),
        (
            "kata.analyse",
            json!({"kata_id": kata, "problem_statement": "the prompt omits the repro step"}),
        ),
    ] {
        let (status, body) = running
            .invoke(action, anchor.token, input, None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
    }
    kata
}

/// As [`proposed_kata`], with the prediction payload the kata records.
async fn proposed_kata_with(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    suite: Uuid,
    seed_sha: &str,
    signature: &str,
    prediction: Value,
) -> String {
    let kata = analysed_kata_with(running, anchor, suite, seed_sha, signature, prediction).await;
    for (action, input) in [
        (
            "kata.hypothesise",
            json!({"kata_id": kata, "prediction": "the rewritten prompt doubles the resolved rate"}),
        ),
        (
            "kata.propose",
            json!({"kata_id": kata, "candidate_ref": "prompt:parity:v2"}),
        ),
    ] {
        let (status, body) = running
            .invoke(action, anchor.token, input, None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
    }
    kata
}

/// The tenant's fixture capability agent, and a suite on which runs can be graded.
async fn suite_and_agent(
    pg: &support::Pg,
    anchor: &support::kata::Anchor,
    slug: &str,
    seed_sha: &str,
) -> (Uuid, Uuid) {
    let agent: Uuid = sqlx::query_scalar(
        "SELECT id FROM capability_agent WHERE tenant_id = $1 ORDER BY created_at LIMIT 1",
    )
    .bind(anchor.seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the fixture's capability agent");
    let mut tx = store::begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope the suite");
    let (suite, _) = store::benchmark::seed_suite_tx(
        &mut tx,
        anchor.seeded.tenant,
        &seed_document(slug, seed_sha),
    )
    .await
    .expect("seed the suite");
    tx.commit().await.expect("commit the suite");
    (suite.id, agent)
}

/// @verify=S18U1.7 — a recorded keep becomes the kata's improved outcome via the exact comparison.
#[tokio::test]
async fn a_benchmark_instrument_measures_the_recorded_verdict_and_closes() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let seed_sha = "a".repeat(64);
    let (suite, agent) = suite_and_agent(&pg, &anchor, "kata-bench", &seed_sha).await;
    let candidate = graded_run(&pg, &anchor.seeded, suite, "conveyor", 8, agent).await;
    let baseline = graded_run(&pg, &anchor.seeded, suite, "baseline", 0, agent).await;
    // The improvement job compared 8-0 against the baseline: the exact two-sided p is 0.0078,
    // so the recorded verdict is a keep.
    record_verdict(
        &pg,
        &anchor.seeded,
        candidate,
        baseline,
        "keep",
        "p = 0.0078 with a positive delta (8 candidate-only vs 0)",
    )
    .await;

    let running = support::Running::start(&pg).await;
    // The suite measures this kata, so its hypothesis names no eval run.
    let prediction = json!({"threshold": 0.05});
    let unpinned = analysed_kata_with(
        &running,
        &anchor,
        suite,
        &seed_sha,
        "benchmark-unpinned",
        prediction,
    )
    .await;
    let (status, refused) = running
        .invoke(
            "kata.hypothesise",
            anchor.token,
            json!({"kata_id": unpinned, "prediction": "it doubles", "baseline_run_id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"], "baseline_run_id",
        "{refused}"
    );
    let kata = proposed_kata(&running, &anchor, suite, &seed_sha, "benchmark-instrument").await;

    let (status, measured) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({"kata_id": kata, "candidate_run_id": candidate, "baseline_run_id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{measured}");
    let measurement = &output(&measured)["measurement"];
    assert_eq!(measurement["instrument_kind"], "benchmark", "{measured}");
    assert_eq!(measurement["metric_key"], "resolved_rate", "{measured}");
    assert_eq!(measurement["split"], "test", "{measured}");
    assert_eq!(measurement["threshold"], 0.05, "{measured}");
    // The verdict is the job's recorded one, and the measurement carries its exact comparison.
    assert_eq!(measurement["verdict"], "improved", "{measured}");
    assert_eq!(measurement["improvement_verdict"], "keep", "{measured}");
    assert_eq!(
        measurement["comparison"]["comparable"],
        json!(true),
        "{measured}"
    );
    assert!(
        measurement["delta"].as_f64().unwrap_or_default() > 0.9,
        "{measured}"
    );
    assert_eq!(output(&measured)["status"], "measured", "{measured}");

    let (status, closed) = running
        .invoke(
            "kata.close",
            anchor.token,
            json!({"kata_id": kata, "outcome": "kept", "reason": "the measurement held"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{closed}");
    running.shutdown().await;
}

#[tokio::test]
async fn a_benchmark_run_from_another_suite_is_refused() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let seed_sha = "a".repeat(64);
    let (suite, agent) = suite_and_agent(&pg, &anchor, "kata-bench", &seed_sha).await;
    let mut tx = store::begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope the other suite");
    let (other, _) = store::benchmark::seed_suite_tx(
        &mut tx,
        anchor.seeded.tenant,
        &seed_document("kata-other", &"b".repeat(64)),
    )
    .await
    .expect("other suite");
    tx.commit().await.expect("commit");
    let candidate = graded_run(&pg, &anchor.seeded, suite, "conveyor", 8, agent).await;
    let foreign = graded_run(&pg, &anchor.seeded, other.id, "baseline", 0, agent).await;

    let running = support::Running::start(&pg).await;
    let kata = proposed_kata(&running, &anchor, suite, &seed_sha, "benchmark-foreign-run").await;
    let (status, refused) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({
                "kata_id": kata,
                "candidate_run_id": candidate,
                "baseline_run_id": foreign
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "benchmark_run_not_measurable",
        "{refused}"
    );
    assert!(
        refused["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("another suite"),
        "the refusal names the mismatch: {refused}"
    );
    running.shutdown().await;
}

/// @verify=S18U1.8 — a candidate with no recorded verdict is refused 409 benchmark_not_compared.
#[tokio::test]
async fn an_unjudged_candidate_is_refused() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let seed_sha = "a".repeat(64);
    let (suite, agent) = suite_and_agent(&pg, &anchor, "kata-bench", &seed_sha).await;
    let candidate = graded_run(&pg, &anchor.seeded, suite, "conveyor", 8, agent).await;
    let baseline = graded_run(&pg, &anchor.seeded, suite, "baseline", 0, agent).await;
    // No verdict recorded: the job never compared this candidate.

    let running = support::Running::start(&pg).await;
    let kata = proposed_kata(&running, &anchor, suite, &seed_sha, "benchmark-unjudged").await;
    let (status, refused) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({"kata_id": kata, "candidate_run_id": candidate, "baseline_run_id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "benchmark_not_compared", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("baseline_run_id"),
        "the refusal names the way to judge it: {refused}"
    );
    running.shutdown().await;
}

/// @verify=S18U1.9 — a recorded inconclusive is flat and never reverts the candidate.
#[tokio::test]
async fn an_inconclusive_verdict_is_flat_and_never_reverts() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let seed_sha = "a".repeat(64);
    let (suite, agent) = suite_and_agent(&pg, &anchor, "kata-bench", &seed_sha).await;
    let candidate = graded_run(&pg, &anchor.seeded, suite, "conveyor", 7, agent).await;
    let baseline = graded_run(&pg, &anchor.seeded, suite, "baseline", 7, agent).await;
    record_verdict(
        &pg,
        &anchor.seeded,
        candidate,
        baseline,
        "inconclusive",
        "p = 1.0000 is not below 0.05: the candidate has not moved the result",
    )
    .await;

    let running = support::Running::start(&pg).await;
    let kata = proposed_kata(
        &running,
        &anchor,
        suite,
        &seed_sha,
        "benchmark-inconclusive",
    )
    .await;
    let (status, measured) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({"kata_id": kata, "candidate_run_id": candidate, "baseline_run_id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{measured}");
    assert_eq!(output(&measured)["status"], "measured");
    assert_eq!(
        output(&measured)["measurement"]["verdict"],
        "flat",
        "{measured}"
    );
    assert_eq!(
        output(&measured)["revert"],
        json!(null),
        "an inconclusive result is not a regression: nothing is reverted"
    );
    running.shutdown().await;
}

#[tokio::test]
async fn a_promoted_conveyor_baseline_is_accepted() {
    // @verify=KATAARM.1 — a conveyor-arm (promoted) baseline is accepted and recorded.
    // The suite's promoted baseline is a conveyor run (the trend and screen read it); the store
    // must accept it as the measurement's baseline side, not only a `baseline`-arm run.
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let seed_sha = "a".repeat(64);
    let (suite, agent) = suite_and_agent(&pg, &anchor, "kata-bench", &seed_sha).await;
    let baseline = graded_run(&pg, &anchor.seeded, suite, "conveyor", 0, agent).await;
    // S18DEF.4: the conveyor baseline must be the suite's promoted run.
    let mut tx = store::begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope the promotion");
    store::benchmark::promote_baseline_tx(&mut tx, anchor.seeded.tenant, suite, baseline)
        .await
        .expect("promote the baseline");
    tx.commit().await.expect("commit the promotion");
    let candidate = graded_run(&pg, &anchor.seeded, suite, "conveyor", 8, agent).await;
    record_verdict(
        &pg,
        &anchor.seeded,
        candidate,
        baseline,
        "keep",
        "p = 0.0078 with a positive delta (8 candidate-only vs 0)",
    )
    .await;

    let running = support::Running::start(&pg).await;
    let kata = proposed_kata(
        &running,
        &anchor,
        suite,
        &seed_sha,
        "benchmark-promoted-baseline",
    )
    .await;
    let (status, measured) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({"kata_id": kata, "candidate_run_id": candidate, "baseline_run_id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{measured}");
    assert_eq!(
        output(&measured)["measurement"]["verdict"],
        "improved",
        "{measured}"
    );
    running.shutdown().await;
}

#[tokio::test]
async fn a_control_baseline_is_refused() {
    // @verify=KATAARM.2 — a control (gold) arm offered as the baseline is refused, naming the arm.
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let seed_sha = "a".repeat(64);
    let (suite, agent) = suite_and_agent(&pg, &anchor, "kata-bench", &seed_sha).await;
    let gold = graded_run(&pg, &anchor.seeded, suite, "gold", 0, agent).await;
    let candidate = graded_run(&pg, &anchor.seeded, suite, "conveyor", 8, agent).await;

    let running = support::Running::start(&pg).await;
    let kata = proposed_kata(
        &running,
        &anchor,
        suite,
        &seed_sha,
        "benchmark-control-baseline",
    )
    .await;
    let (status, refused) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({"kata_id": kata, "candidate_run_id": candidate, "baseline_run_id": gold}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("neither the promoted conveyor run"),
        "the refusal names the arm: {refused}"
    );
    running.shutdown().await;
}

#[tokio::test]
async fn a_conveyor_baseline_that_is_not_promoted_is_refused() {
    // @verify=S18DEF.4 — a conveyor run that is not the suite's promoted baseline is refused.
    // Before #2257 any conveyor run was accepted as the baseline side, so a measurement could
    // name a pair nobody promoted while the trend and screen read the promoted one.
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let seed_sha = "a".repeat(64);
    let (suite, agent) = suite_and_agent(&pg, &anchor, "kata-bench", &seed_sha).await;
    let promoted = graded_run(&pg, &anchor.seeded, suite, "conveyor", 0, agent).await;
    let mut tx = store::begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope the promotion");
    store::benchmark::promote_baseline_tx(&mut tx, anchor.seeded.tenant, suite, promoted)
        .await
        .expect("promote the baseline");
    tx.commit().await.expect("commit the promotion");
    // A second conveyor run that nobody promoted is offered as the baseline.
    let unpromoted = graded_run(&pg, &anchor.seeded, suite, "conveyor", 1, agent).await;
    let candidate = graded_run(&pg, &anchor.seeded, suite, "conveyor", 8, agent).await;
    record_verdict(
        &pg,
        &anchor.seeded,
        candidate,
        unpromoted,
        "keep",
        "p = 0.0078 with a positive delta (7 candidate-only vs 0)",
    )
    .await;

    let running = support::Running::start(&pg).await;
    let kata = proposed_kata(
        &running,
        &anchor,
        suite,
        &seed_sha,
        "benchmark-unpromoted-baseline",
    )
    .await;
    let (status, refused) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({"kata_id": kata, "candidate_run_id": candidate, "baseline_run_id": unpromoted}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    // `kata.measure`'s typed refusals answer with a flat `detail` (not the 422 `errors` array).
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("not the suite's promoted run"),
        "the refusal names the rule: {refused}"
    );
    assert!(
        detail.contains(&promoted.to_string()),
        "the refusal names the promoted run: {refused}"
    );
    running.shutdown().await;
}

/// @verify=S18COV.5 (#2274) — a candidate declared `all_cases` measures the full-suite pairing.
///
/// The candidate resolves all eight and the baseline none. The measurement's metric is the
/// all-cases score (a_resolved/cases), its delta, and the all-cases p; `comparison` carries both
/// the graded and the all-cases views.
#[tokio::test]
async fn an_all_cases_candidate_measures_the_all_cases_pairing() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let seed_sha = "a".repeat(64);
    let (suite, agent) = suite_and_agent(&pg, &anchor, "kata-bench", &seed_sha).await;
    let candidate = graded_run_with(
        &pg,
        &anchor.seeded,
        suite,
        "conveyor",
        8,
        agent,
        &json!({"verdict_metric": "all_cases"}),
    )
    .await;
    let baseline = graded_run(&pg, &anchor.seeded, suite, "baseline", 0, agent).await;
    record_verdict(
        &pg,
        &anchor.seeded,
        candidate,
        baseline,
        "keep",
        "all_cases p = 0.0078 with a positive delta (8 candidate-only vs 0; graded p = 0.0078)",
    )
    .await;

    let running = support::Running::start(&pg).await;
    let kata = proposed_kata(&running, &anchor, suite, &seed_sha, "benchmark-all-cases").await;
    let (status, measured) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({"kata_id": kata, "candidate_run_id": candidate, "baseline_run_id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{measured}");
    let measurement = &output(&measured)["measurement"];
    assert_eq!(
        measurement["metric_key"], "resolved_rate_all_cases",
        "{measured}"
    );
    assert_eq!(measurement["verdict"], "improved", "{measured}");
    // The all-cases score is a_resolved/cases = 8/8, delta +1.0, on the all-cases p. The view
    // flattens the row and the result, so the counts/scores are the row's own fields.
    assert_eq!(measurement["candidate_cases"], json!(8), "{measured}");
    assert_eq!(measurement["candidate_score"], json!(1.0), "{measured}");
    assert_eq!(measurement["baseline_cases"], json!(8), "{measured}");
    assert_eq!(measurement["baseline_score"], json!(0.0), "{measured}");
    assert_eq!(measurement["delta"], json!(1.0), "{measured}");
    // Both views are present: the all-cases pairing and the graded one.
    assert_eq!(
        measurement["comparison"]["all_cases"]["cases"],
        json!(8),
        "{measured}"
    );
    assert_eq!(
        measurement["comparison"]["all_cases"]["a_only"],
        json!(8),
        "{measured}"
    );
    assert_eq!(
        measurement["comparison"]["all_cases"]["p_value"],
        json!(0.0078125),
        "{measured}"
    );
    assert_eq!(
        measurement["comparison"]["p_value"],
        json!(0.0078125),
        "{measured}"
    );
    running.shutdown().await;
}

/// The exact comparison is the only judge of a benchmark kata: a recorded keep is adopted, also
/// when the kata carries a noise band larger than the movement.
// @verify=T11-RQ09.6
#[tokio::test]
async fn a_noise_band_is_no_second_judge_of_a_benchmark_kata() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    support::kata::reviewer(&pg).await;
    let seed_sha = "a".repeat(64);
    let (suite, agent) = suite_and_agent(&pg, &anchor, "kata-bench", &seed_sha).await;
    let candidate = graded_run(&pg, &anchor.seeded, suite, "conveyor", 7, agent).await;
    let baseline = graded_run(&pg, &anchor.seeded, suite, "baseline", 0, agent).await;
    record_verdict(
        &pg,
        &anchor.seeded,
        candidate,
        baseline,
        "keep",
        "p = 0.0156 with a positive delta (7 candidate-only vs 0)",
    )
    .await;
    let running = support::Running::start(&pg).await;
    let kata = proposed_kata_with(
        &running,
        &anchor,
        suite,
        &seed_sha,
        "benchmark-band",
        json!({"threshold": 0.05, "noise_band": 0.95}),
    )
    .await;
    let (status, measured) = running
        .invoke(
            "kata.measure",
            anchor.token,
            json!({"kata_id": kata, "candidate_run_id": candidate, "baseline_run_id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{measured}");
    assert_eq!(
        output(&measured)["measurement"]["delta"],
        0.875,
        "{measured}"
    );

    let (status, gate) = running
        .invoke(
            "approvals.request",
            anchor.token,
            json!({
                "gate": "kata.adopt",
                "kind": "action",
                "action": "kata.adopt",
                "input": {"kata_id": kata},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{gate}");
    let gate = Uuid::parse_str(&text(output(&gate), "id")).expect("the gate id");
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            support::kata::KATA_REVIEWER,
            json!({"approval_id": gate, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    let (status, adopted) = running
        .invoke_approved(
            "kata.adopt",
            support::kata::KATA_REVIEWER,
            json!({"kata_id": kata}),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 201, "{adopted}");
    assert_eq!(output(&adopted)["status"], "adopted", "{adopted}");
    running.shutdown().await;
}
