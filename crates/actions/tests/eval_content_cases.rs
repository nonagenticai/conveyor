//! #1804 P3 — **per-step content-case proof**: script, storyboard and voice.
//!
//! The eval instrument already supports production-source cases and the climb gate refuses a
//! content round without a pre-registered prediction, and a further content round after three
//! flat rounds. What was missing was a *per-step* content instrument and the test that proves it.
//!
//! Two acceptance tests, named exactly as the issue contract binds them:
//!
//! - [`one_content_instrument_per_production_step`] — three production fixtures (script,
//!   storyboard, voice) import into three versions; each version lists only its own cases, every
//!   case is `production` with its step key as the first tag, and **no response body contains the
//!   answer key** (recursive, the same isolation assertion `eval_cases.rs` makes).
//! - [`per_step_climb_requires_prediction_and_refuses_flat_streak`] — a content round with no
//!   prediction is refused; with one it is recorded and its run carries the hypothesis; three flat
//!   rounds make the next content round `content_round_refused`; `eval_climbs.compare` returns a
//!   paired delta between two runs.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::eval::RunStatus;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const SCRIPT: &str = include_str!("fixtures/eval_content/script.json");
const STORYBOARD: &str = include_str!("fixtures/eval_content/storyboard.json");
const VOICE: &str = include_str!("fixtures/eval_content/voice.json");

/// The climb's noise band and repetitions, matching the existing climb harness.
const DELTA: f64 = 0.2;
const REPS: i32 = 4;

/// Parse a fixture array of `CaseIn` documents.
fn fixture(raw: &str) -> Vec<Value> {
    let cases: Vec<Value> = serde_json::from_str(raw).expect("a fixture array");
    assert!(!cases.is_empty(), "a fixture is never empty");
    cases
}

/// An eval and its first version; `(eval_id, version_id)`.
async fn eval_with_version(running: &support::Running, name: &str) -> (String, String) {
    let (status, body) = running
        .invoke(
            "evals.create",
            TOKEN,
            json!({
                "name": name,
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
    (eval_id, version_id)
}

/// Import one step's fixture and return the response body.
async fn import_fixture(running: &support::Running, version_id: &str, cases: &[Value]) -> Value {
    let (status, body) = running
        .invoke(
            "eval_cases.import",
            TOKEN,
            json!({ "version_id": version_id, "cases": cases }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let imported = body["output"]["imported"].as_array().expect("imported[]");
    assert_eq!(imported.len(), cases.len(), "{body}");
    body
}

async fn list_cases(running: &support::Running, version_id: &str) -> Value {
    let (status, body) = running
        .invoke(
            "eval_cases.list",
            TOKEN,
            json!({ "version_id": version_id, "limit": 100 }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body
}

/// Recursively refuse a member named `expected` anywhere in a document.
fn assert_no_expected_key(value: &Value, where_: &str) {
    match value {
        Value::Object(map) => {
            assert!(
                !map.contains_key("expected"),
                "{where_}: the answer key leaked into a response: {value}"
            );
            for (key, child) in map {
                assert_no_expected_key(child, &format!("{where_}.{key}"));
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                assert_no_expected_key(child, &format!("{where_}[{index}]"));
            }
        }
        _ => {}
    }
}

// @verify=t15-content-case-per-step
#[tokio::test]
async fn one_content_instrument_per_production_step() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // ── one instrument per production step ──
    let steps: [(&str, &str); 3] = [
        ("script", SCRIPT),
        ("storyboard", STORYBOARD),
        ("voice", VOICE),
    ];
    let mut instruments: Vec<(&str, String, Vec<Value>)> = Vec::new();
    for (step, raw) in steps {
        let cases = fixture(raw);
        let (_eval_id, version_id) = eval_with_version(&running, step).await;
        let imported = import_fixture(&running, &version_id, &cases).await;
        assert_no_expected_key(&imported, &format!("import:{step}"));
        instruments.push((step, version_id, cases));
    }

    // Three distinct versions — the instruments are separate, not one shared version.
    let mut version_ids: Vec<&str> = instruments.iter().map(|(_, v, _)| v.as_str()).collect();
    version_ids.sort_unstable();
    version_ids.dedup();
    assert_eq!(version_ids.len(), 3, "each step has its own version");

    // ── each version lists only its own cases, and no answer key comes back ──
    for (step, version_id, cases) in &instruments {
        let body = list_cases(&running, version_id).await;
        assert_no_expected_key(&body, &format!("list:{step}"));
        // A secret byte from any answer key must not survive to the wire either.
        assert!(
            !body.to_string().contains("\"verdict\""),
            "{step}: a list row carried answer-key bytes: {body}"
        );

        let items = body["output"]["items"].as_array().expect("items[]");
        assert_eq!(
            items.len(),
            cases.len(),
            "{step}: every case is listed: {body}"
        );

        let mut fixture_inputs: Vec<String> = cases
            .iter()
            .map(|case| case["input"].as_str().expect("fixture input").to_owned())
            .collect();
        fixture_inputs.sort();
        let mut listed_inputs: Vec<String> = Vec::with_capacity(items.len());
        for item in items {
            assert_eq!(
                item["version_id"].as_str(),
                Some(version_id.as_str()),
                "{step}: a row belongs to this version"
            );
            assert_eq!(
                item["source"].as_str(),
                Some("production"),
                "{step}: every case is a production case"
            );
            assert_eq!(
                item["tags"][0].as_str(),
                Some(*step),
                "{step}: the first tag is the step's stratum"
            );
            assert!(
                item.get("expected").is_none(),
                "{step}: a list row has no answer-key member: {item}"
            );
            listed_inputs.push(item["input"].as_str().expect("input").to_owned());
        }
        listed_inputs.sort();
        // Only this fixture's inputs — never another step's case, never a subset.
        assert_eq!(
            listed_inputs, fixture_inputs,
            "{step}: the version lists exactly its own fixture"
        );
    }

    // The three instruments list independently: no input appears under two steps.
    for (i, (step_a, _, cases_a)) in instruments.iter().enumerate() {
        for (step_b, _, cases_b) in instruments.iter().skip(i + 1) {
            for case in cases_a {
                let input = case["input"].as_str().expect("input");
                assert!(
                    !cases_b.iter().any(|other| other["input"] == input),
                    "{step_a} and {step_b} share a case input"
                );
            }
        }
    }

    // ── every production step carries its own climb profile ──
    // A climb starts against each step's content instrument (the same gate the script step
    // exercises end to end in the next test), so the per-step instrument is not only a case
    // store: it is a climb subject.
    for (step, raw) in steps {
        let cases = fixture(raw);
        let (eval_id, _version_id) =
            ready_content_instrument(&running, &format!("{step} climb"), &cases).await;
        let (status, body) = start_climb(&running, &eval_id).await;
        assert_eq!(
            status, 201,
            "{step}: a climb starts on its instrument: {body}"
        );
        assert_eq!(
            body["output"]["status"], "planned",
            "{step}: the climb is planned: {body}"
        );
    }

    running.shutdown().await;
}

// ── the climb half ────────────────────────────────────────────────────────────────────────

/// A ready content instrument: the script fixture imported, one binary metric, both sign-offs
/// at the current digest, and a drawn split.
async fn ready_content_instrument(
    running: &support::Running,
    name: &str,
    cases: &[Value],
) -> (String, String) {
    let (eval_id, version_id) = eval_with_version(running, name).await;
    import_fixture(running, &version_id, cases).await;

    let (status, body) = running
        .invoke(
            "eval_metrics.create",
            TOKEN,
            json!({
                "version_id": version_id,
                "key": "verdict_accuracy",
                "role": "quality",
                "kind": "binary",
                "label": "verdict acc",
                "grader_kind": "programmatic",
                "grader": { "kind": "exact", "field": "verdict" },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    for gate in ["eval_inputs", "eval_grading"] {
        let (status, body) = running
            .invoke(
                "eval_signoffs.request",
                support::REVIEWER,
                json!({ "eval_id": eval_id, "gate": gate, "ask": "review the content instrument" }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        let approval_id = body["output"]["id"].as_str().expect("approval").to_owned();
        let (status, body) = running
            .invoke(
                "eval_signoffs.decide",
                TOKEN,
                json!({ "approval_id": approval_id, "decision": "approve" }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }

    let (status, body) = running
        .invoke(
            "evals.draw_split",
            TOKEN,
            json!({ "eval_id": eval_id, "train_ratio": 0.5 }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    (eval_id, version_id)
}

async fn start_climb(running: &support::Running, eval_id: &str) -> (u16, Value) {
    running
        .invoke(
            "eval_climbs.start",
            TOKEN,
            json!({
                "eval_id": eval_id,
                "goal": { "target": "verdict_accuracy", "direction": "higher" },
                "stopping": "plateau",
                // Later than the triage wall this test is about: the default 3 would make the
                // plateau predicate fire before the refusal under test.
                "plateau_k": 5,
                "delta": DELTA,
                "reps": REPS,
                "approve_each_round": false,
            }),
            None,
            None,
            None,
        )
        .await
}

/// Approve the climb's plan through the ordinary approval surface.
async fn approve_plan(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "approvals.list",
            TOKEN,
            json!({ "status": "pending", "limit": 50 }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = body["output"]["items"].as_array().expect("items");
    let gate = items
        .iter()
        .find(|item| item["gate"] == "eval_climb_plan" && item["kind"] == "eval_climb")
        .unwrap_or_else(|| panic!("no pending plan gate in {body}"));
    let approval_id = gate["id"].as_str().expect("approval id").to_owned();
    let (status, body) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({ "approval_id": approval_id, "decision": "approve" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    approval_id
}

/// One content round with its pre-registered prediction.
async fn content_round(running: &support::Running, climb_id: &str, n: usize) -> (u16, Value) {
    running
        .invoke(
            "eval_climbs.round",
            TOKEN,
            json!({
                "id": climb_id,
                "change_md": format!("round {n}: tighten the script prompt"),
                "change_patch": format!("--- a/script\n+++ b/script\n@@ round {n}"),
                "prediction": {
                    "metric": "verdict_accuracy",
                    "direction": "higher",
                    "interval": [DELTA, 0.5],
                    "falsifier": "the held-out verdict accuracy does not move by the band",
                },
            }),
            None,
            None,
            None,
        )
        .await
}

/// A categorisation round, required once two consecutive rounds have gone flat.
async fn buckets_round(running: &support::Running, climb_id: &str) -> (u16, Value) {
    running
        .invoke(
            "eval_climbs.round",
            TOKEN,
            json!({
                "id": climb_id,
                "buckets": [
                    {"bucket": "grader_disagreement", "count": 2,
                     "line": "the exact grader marks two production cases wrong"},
                    {"bucket": "variance", "count": 2,
                     "line": "both script cases flip between reps"}
                ],
            }),
            None,
            None,
            None,
        )
        .await
}

/// Insert a terminal run over every case of the version at `score`.
async fn seed_run(
    pg: &support::Pg,
    tenant: TenantId,
    eval_id: &str,
    version_id: &str,
    variant: &str,
    score: f64,
) -> Uuid {
    let version_id = Uuid::parse_str(version_id).expect("version uuid");
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    let cases: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM eval_case WHERE tenant_id = $1 AND version_id = $2 ORDER BY ordinal",
    )
    .bind(tenant.as_uuid())
    .bind(version_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the cases");
    let run = store::eval::insert_run_tx(
        &mut tx,
        tenant,
        &store::eval::NewRun {
            eval_id: Uuid::parse_str(eval_id).expect("eval uuid"),
            version_id,
            variant,
            round: 0,
            mode: "full",
            reps: REPS,
            case_count: cases.len() as i32,
            environment: &json!({}),
            cost_ceiling_cents: None,
        },
    )
    .await
    .expect("insert the run");
    let grade = json!({ "verdict_accuracy": score });
    let explanation = json!({});
    let usage = json!({"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15});
    for case_id in &cases {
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
                latency_ms: 3,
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
    tx.commit().await.expect("commit the run");
    run.id
}

/// One result per case at `score`, then a terminal run, for a run this test did not seed itself.
async fn fill_run(pg: &support::Pg, tenant: TenantId, version_id: &str, run_id: Uuid, score: f64) {
    let version_id = Uuid::parse_str(version_id).expect("version uuid");
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    let cases: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM eval_case WHERE tenant_id = $1 AND version_id = $2 ORDER BY ordinal",
    )
    .bind(tenant.as_uuid())
    .bind(version_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the cases");
    let grade = json!({ "verdict_accuracy": score });
    let explanation = json!({});
    let usage = json!({"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15});
    for case_id in &cases {
        store::eval::insert_case_result_tx(
            &mut tx,
            tenant,
            &store::eval::NewCaseResult {
                eval_run_id: run_id,
                case_id: *case_id,
                rep: 0,
                status: "ok",
                stop_reason: None,
                grade: &grade,
                explanation: &explanation,
                model: "stub-model",
                usage: &usage,
                latency_ms: 3,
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
    store::eval::transition_run_tx(&mut tx, tenant, run_id, RunStatus::Running)
        .await
        .expect("to running");
    store::eval::transition_run_tx(&mut tx, tenant, run_id, RunStatus::Complete)
        .await
        .expect("to complete");
    tx.commit().await.expect("commit the fill");
}

// @verify=t15-climb-prediction-flat
#[tokio::test]
async fn per_step_climb_requires_prediction_and_refuses_flat_streak() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let cases = fixture(SCRIPT);
    let (eval_id, version_id) = ready_content_instrument(&running, "script climb", &cases).await;

    let (status, body) = start_climb(&running, &eval_id).await;
    assert_eq!(status, 201, "{body}");
    let climb_id = body["output"]["id"].as_str().expect("climb id").to_owned();
    assert_eq!(body["output"]["status"], "planned");
    approve_plan(&running).await;

    // A baseline (all resolved) and a contrast run (none resolved) so compare has a real delta.
    // `eval_run_variant_check` admits only `baseline` or `v<N>`, and `next_variant_tx` names a
    // new round `MAX(vN)+1` over every run of the eval — so the contrast run is seeded as `v0`
    // and the climb's own round 1 is still assigned `v1`, which the assertion below reads.
    let baseline = seed_run(&pg, seeded.tenant, &eval_id, &version_id, "baseline", 1.0).await;
    let contrast = seed_run(&pg, seeded.tenant, &eval_id, &version_id, "v0", 0.0).await;

    // ── (a) a content round with NO prediction is refused ──
    let (status, body) = running
        .invoke(
            "eval_climbs.round",
            TOKEN,
            json!({
                "id": climb_id,
                "change_md": "tighten the script prompt without stating a hypothesis",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["field"], "prediction",
        "the refusal names the missing pre-registration: {body}"
    );
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");

    // ── (b) with a prediction the round is recorded and its run carries the hypothesis ──
    let (status, body) = content_round(&running, &climb_id, 1).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["round"], 1);
    assert_eq!(body["output"]["variant"], "v1");
    assert_eq!(
        body["output"]["queued_jobs"].as_u64(),
        Some(cases.len() as u64 * REPS as u64),
        "one job per (case, rep): {body}"
    );
    let round_one_run =
        Uuid::parse_str(body["output"]["run_id"].as_str().expect("run id")).expect("run uuid");

    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    let (round, summary): (i32, Value) =
        sqlx::query_as("SELECT round, summary FROM eval_run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant.as_uuid())
            .bind(round_one_run)
            .fetch_one(&mut *tx)
            .await
            .expect("read the round's run");
    tx.commit().await.expect("commit");
    assert_eq!(round, 1);
    assert_eq!(
        summary["prediction"]["metric"], "verdict_accuracy",
        "the hypothesis is on the run before anything executes: {summary}"
    );
    assert_eq!(
        summary["prediction"]["falsifier"],
        "the held-out verdict accuracy does not move by the band"
    );

    // Round 1 settles flat against the baseline.
    fill_run(&pg, seeded.tenant, &version_id, round_one_run, 1.0).await;

    // ── a second flat content round is accepted; a third must categorise ──
    let (status, body) = content_round(&running, &climb_id, 2).await;
    assert_eq!(status, 201, "{body}");
    let round_two_run =
        Uuid::parse_str(body["output"]["run_id"].as_str().expect("run id")).expect("run uuid");
    fill_run(&pg, seeded.tenant, &version_id, round_two_run, 1.0).await;

    let (status, body) = content_round(&running, &climb_id, 3).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "buckets_required", "{body}");

    // The categorisation round is the third flat round.
    let (status, body) = buckets_round(&running, &climb_id).await;
    assert_eq!(status, 201, "{body}");
    let round_three_run =
        Uuid::parse_str(body["output"]["run_id"].as_str().expect("run id")).expect("run uuid");
    fill_run(&pg, seeded.tenant, &version_id, round_three_run, 1.0).await;

    // ── three flat rounds: the next content round is refused, not demanded ──
    let (status, body) = content_round(&running, &climb_id, 4).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"], "content_round_refused",
        "three flat rounds mean the failure is not content: {body}"
    );

    // ── compare: a paired delta between two runs on the same instrument ──
    let (status, body) = running
        .invoke(
            "eval_climbs.compare",
            TOKEN,
            json!({
                "a_run_id": contrast.to_string(),
                "b_run_id": baseline.to_string(),
                "metric": "verdict_accuracy",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["comparable"], true, "{body}");
    assert_eq!(body["output"]["metric"], "verdict_accuracy");
    assert_eq!(
        body["output"]["b_only"].as_u64(),
        Some(cases.len() as u64),
        "every case resolved in b and none in a: {body}"
    );
    assert_eq!(
        body["output"]["discordant"].as_u64(),
        Some(cases.len() as u64),
        "{body}"
    );
    let delta = body["output"]["delta"].as_f64().expect("a paired delta");
    assert!(
        (delta - 1.0).abs() < 1e-9,
        "compare returns the mean paired difference b - a: {body}"
    );
    assert_eq!(body["output"]["significant"], true, "{body}");

    running.shutdown().await;
}
