//! S19 P1–P2 — **one ledger-derived accounting model.**
//!
//! `eval_runs.report` prices the run's `inference_call` rows (subject, judge and billed failed
//! attempts); `eval_climbs.get` sums each of the climb's rounds from the same ledger through the
//! same `cost::price_call` arithmetic. On a run whose ledger and rows describe the same calls the
//! two surfaces must agree **to the cent** — a cent of drift means a second accounting model
//! exists, which is exactly what W12 forbids.
//!
//! The climb used to price the rows' copied `usage`, which silently dropped the judge and every
//! billed failure; the agreement test now seeds all three kinds of call. The regrade test copies
//! the shape `eval_runner::regrade_case` writes — round 0, empty subject usage, only the judge's
//! calls on the ledger — and proves the subject's spend is charged once (D26: "never a second
//! count of the subject's tokens").
//!
//! The fixture seeds both sides by hand: the result rows through the store (the driver's own
//! proof is `apps/server/tests/eval_runner.rs`) and the ledger through
//! `store::inference::insert_call_tx` with `caller_kind='eval'` and the run's id.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::eval::RunStatus;
use conveyor_domain::inference::Usage;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use conveyor_store::inference::NewInferenceCall;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const CASES: usize = 8;
/// Above `1/sqrt(4 held-out cases)`; the climb refuses a band inside the noise.
const DELTA: f64 = 0.6;
/// Every subject call in the agreement fixture: 1000 prompt + 500 completion tokens.
const PROMPT_TOKENS: i32 = 1000;
const COMPLETION_TOKENS: i32 = 500;

/// The usage a subject result row and its ledger row both describe in the agreement fixture.
fn subject_usage() -> Value {
    json!({
        "prompt_tokens": PROMPT_TOKENS,
        "completion_tokens": COMPLETION_TOKENS,
        "total_tokens": PROMPT_TOKENS + COMPLETION_TOKENS,
    })
}

/// An eval, a version, eight cases, the `pass` metric, both sign-offs and a drawn split.
async fn ready_instrument(running: &support::Running) -> (String, String) {
    let (status, body) = running
        .invoke(
            "evals.create",
            TOKEN,
            json!({
                "name": "accounting fixture",
                "purpose": "the report and the climb price the same calls",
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
                "key": "pass",
                "role": "quality",
                "kind": "binary",
                "better": "higher",
                "label": "pass",
                "grader_kind": "programmatic",
                "grader": { "kind": "exact", "field": "label" },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    sign_off_instrument(running, &eval_id).await;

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

/// Request and decide both gating sign-offs at the instrument's **current** digest.
///
/// The version's `prices` are part of the instrument digest (`version_digest_tx`), and readiness
/// requires each sign-off's `artifact_sha256` to match the recomputed digest. A test that writes
/// prices after `ready_instrument` must sign off again afterwards; otherwise the earlier sign-off
/// covers the unpriced instrument and `eval_climbs.start` refuses with
/// `eval_inputs, eval_grading`.
async fn sign_off_instrument(running: &support::Running, eval_id: &str) {
    for gate in ["eval_inputs", "eval_grading"] {
        let (status, body) = running
            .invoke(
                "eval_signoffs.request",
                support::REVIEWER,
                json!({ "eval_id": eval_id, "gate": gate, "ask": "review the instrument" }),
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
}

/// Approve the climb's plan gate; no round exists before it.
async fn approve_plan(running: &support::Running) {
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
    let approval_id = body["output"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["gate"] == "eval_climb_plan" && item["kind"] == "eval_climb")
        .unwrap_or_else(|| panic!("no pending plan gate in {body}"))["id"]
        .as_str()
        .expect("approval id")
        .to_owned();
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
}

/// Insert a run in the caller's tenant and return its id.
async fn run_row(
    pg: &support::Pg,
    tenant: TenantId,
    eval_id: &str,
    version_id: &str,
    variant: &str,
    round: i32,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let run = store::eval::insert_run_tx(
        &mut tx,
        tenant,
        &store::eval::NewRun {
            eval_id: Uuid::parse_str(eval_id).expect("eval uuid"),
            version_id: Uuid::parse_str(version_id).expect("version uuid"),
            variant,
            round,
            mode: "full",
            reps: 1,
            case_count: CASES as i32,
            environment: &json!({}),
            cost_ceiling_cents: None,
        },
    )
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit");
    run.id
}

/// One scorable result per case, each carrying `row_usage`, then drive the run to `complete`.
async fn fill_run(
    pg: &support::Pg,
    tenant: TenantId,
    version_id: &str,
    run_id: Uuid,
    row_usage: &Value,
) {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let cases: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM eval_case WHERE tenant_id = $1 AND version_id = $2 ORDER BY ordinal",
    )
    .bind(tenant.as_uuid())
    .bind(Uuid::parse_str(version_id).expect("version uuid"))
    .fetch_all(&mut *tx)
    .await
    .expect("read the cases");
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
                grade: &json!({ "pass": 1.0 }),
                explanation: &json!({}),
                model: "stub-model",
                usage: row_usage,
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
    tx.commit().await.expect("commit");
}

/// The ledger row the runner writes for one call of `run_id`: `caller_kind='eval'`, the run's
/// id, and the call role that places it in its slot.
async fn ledger_call(
    pg: &support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    call_role: &str,
    prompt_tokens: i32,
    completion_tokens: i32,
    outcome: &str,
) {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    store::inference::insert_call_tx(
        &mut tx,
        tenant,
        &NewInferenceCall {
            action_invocation_id: None,
            trace_id: None,
            correlation_id: None,
            caller_kind: "eval",
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: Some(run_id),
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            call_role: Some(call_role),
            model: "stub-model",
            served_model: None,
            usage: Some(Usage {
                prompt_tokens,
                completion_tokens,
                total_tokens: prompt_tokens + completion_tokens,
                ..Usage::default()
            }),
            cache_status: "miss",
            usage_unit: None,
            usage_units: None,
            latency_ms: 3,
            outcome,
        },
    )
    .await
    .expect("insert a ledger row");
    tx.commit().await.expect("commit");
}

async fn set_prices(pg: &support::Pg, tenant: TenantId, version_id: &str, prices: Value) {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    sqlx::query("UPDATE eval_version SET prices = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(Uuid::parse_str(version_id).expect("version uuid"))
        .bind(prices)
        .execute(&mut *tx)
        .await
        .expect("write the prices");
    tx.commit().await.expect("commit");
}

/// The ledger row the runner writes for one cache-class call: the class counts ride the usage
/// object, and the stored class is derived from them exactly as `domain::inference` writes it.
async fn ledger_cache_call(
    pg: &support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    prompt_tokens: i32,
    completion_tokens: i32,
    cache_creation_tokens: i32,
    cache_read_tokens: i32,
) {
    let cache_status = if cache_read_tokens > 0 {
        "hit"
    } else if cache_creation_tokens > 0 {
        "write"
    } else {
        "miss"
    };
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    store::inference::insert_call_tx(
        &mut tx,
        tenant,
        &NewInferenceCall {
            action_invocation_id: None,
            trace_id: None,
            correlation_id: None,
            caller_kind: "eval",
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: Some(run_id),
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            call_role: Some("subject"),
            model: "stub-model",
            served_model: None,
            usage: Some(Usage {
                prompt_tokens,
                completion_tokens,
                total_tokens: prompt_tokens
                    + completion_tokens
                    + cache_creation_tokens
                    + cache_read_tokens,
                cache_creation_input_tokens: cache_creation_tokens,
                cache_read_input_tokens: cache_read_tokens,
            }),
            cache_status,
            usage_unit: None,
            usage_units: None,
            latency_ms: 3,
            outcome: "ok",
        },
    )
    .await
    .expect("insert a ledger row");
    tx.commit().await.expect("commit");
}

/// Start a climb against `eval_id`, optionally under `cost_ceiling_cents`.
async fn start_climb(
    running: &support::Running,
    eval_id: &str,
    cost_ceiling_cents: Option<i32>,
) -> (u16, Value) {
    let mut body = json!({
        "eval_id": eval_id,
        "goal": { "target": "pass", "direction": "higher" },
        "stopping": "plateau",
        "plateau_k": 5,
        "delta": DELTA,
        "reps": 1,
        "approve_each_round": false,
    });
    if let Some(ceiling) = cost_ceiling_cents {
        body["cost_ceiling_cents"] = json!(ceiling);
    }
    running
        .invoke("eval_climbs.start", TOKEN, body, None, None, None)
        .await
}

/// One content round with its pre-registered prediction.
async fn content_round(running: &support::Running, climb_id: &str) -> (u16, Value) {
    running
        .invoke(
            "eval_climbs.round",
            TOKEN,
            json!({
                "id": climb_id,
                "change_md": "the instrument unchanged; the ceiling is what stops the climb",
                "prediction": {
                    "metric": "pass",
                    "direction": "higher",
                    "interval": [DELTA, 0.9],
                    "falsifier": "the measured mean stays inside the noise band",
                },
            }),
            None,
            None,
            None,
        )
        .await
}

async fn run_of(pg: &support::Pg, tenant: TenantId, eval_id: &str, variant: &str) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "SELECT id FROM eval_run WHERE tenant_id = $1 AND eval_id = $2 AND variant = $3",
    )
    .bind(tenant.as_uuid())
    .bind(Uuid::parse_str(eval_id).expect("eval uuid"))
    .bind(variant)
    .fetch_one(&mut *tx)
    .await
    .unwrap_or_else(|error| panic!("no {variant} run: {error}"));
    tx.commit().await.expect("commit");
    id
}

fn close(actual: &Value) -> f64 {
    actual.as_f64().expect("a number")
}

#[tokio::test]
async fn the_report_and_the_climb_agree_to_the_cent_on_the_same_model() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = ready_instrument(&running).await;
    set_prices(
        &pg,
        seeded.tenant,
        &version_id,
        json!({ "input": 3.0, "output": 15.0 }),
    )
    .await;
    // The price write is an edit to the instrument: the earlier sign-offs no longer cover it.
    sign_off_instrument(&running, &eval_id).await;

    // ── the climb: quality goal, plan signed, a baseline to measure against ──
    let (status, body) = running
        .invoke(
            "eval_climbs.start",
            TOKEN,
            json!({
                "eval_id": eval_id,
                "goal": { "target": "pass", "direction": "higher" },
                "stopping": "plateau",
                "plateau_k": 5,
                "delta": DELTA,
                "reps": 1,
                "approve_each_round": false,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let climb_id = body["output"]["id"].as_str().expect("climb id").to_owned();
    approve_plan(&running).await;

    let baseline = run_row(&pg, seeded.tenant, &eval_id, &version_id, "baseline", 0).await;
    fill_run(&pg, seeded.tenant, &version_id, baseline, &subject_usage()).await;

    // ── round 1 creates the `v1` run; fill it and write its ledger ──
    let (status, body) = running
        .invoke(
            "eval_climbs.round",
            TOKEN,
            json!({
                "id": climb_id,
                "change_md": "round 1: the same instrument, priced by both surfaces",
                "prediction": {
                    "metric": "pass",
                    "direction": "higher",
                    "interval": [DELTA, 0.9],
                    "falsifier": "the measured mean stays inside the noise band",
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let v1 = run_of(&pg, seeded.tenant, &eval_id, "v1").await;
    fill_run(&pg, seeded.tenant, &version_id, v1, &subject_usage()).await;
    for _ in 0..CASES {
        ledger_call(
            &pg,
            seeded.tenant,
            v1,
            "subject",
            PROMPT_TOKENS,
            COMPLETION_TOKENS,
            "ok",
        )
        .await;
    }
    // ── P2.1: the other two kinds of billed call the row sum used to drop ──
    // Two judge calls at (2000·3 + 1000·15) / 10 000 = 2.1 cents each …
    for _ in 0..2 {
        ledger_call(&pg, seeded.tenant, v1, "judge", 2000, 1000, "ok").await;
    }
    // … and one billed failure at (400·3 + 200·15) / 10 000 = 0.42 cents.
    ledger_call(&pg, seeded.tenant, v1, "subject", 400, 200, "error").await;

    // ── the climb's spend, from the same ledger ──
    let (status, body) = running
        .invoke(
            "eval_climbs.get",
            TOKEN,
            json!({ "id": climb_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let spend = close(&body["output"]["spend_cents"]);
    assert_eq!(body["output"]["spend_unit"], "cents", "{body}");

    // ── the report's cost, from the ledger ──
    let (status, body) = running
        .invoke(
            "eval_runs.report",
            TOKEN,
            json!({ "run_id": v1 }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cost = &body["output"]["cost"];
    assert_eq!(cost["unit"], "cents", "{cost}");
    let total = close(&cost["total"]);

    // The report attributes each call to its slot …
    assert!(
        (close(&cost["subject"]) - 8.4).abs() < 1e-9,
        "eight subject calls at 1.05 cents each: {cost}"
    );
    assert!(
        (close(&cost["judge"]) - 4.2).abs() < 1e-9,
        "two judge calls at 2.1 cents each: {cost}"
    );
    assert!(
        (close(&cost["failed"]) - 0.42).abs() < 1e-9,
        "a billed failure is spend too: {cost}"
    );
    assert!(
        (total - 13.02).abs() < 1e-9,
        "subject + judge + failed, and nothing else: {cost}"
    );
    // … and the climb's sum is the same total from the same rows. A climb priced from the
    // result rows would say 8.4 and silently lose the judge and the failed attempt.
    assert!(
        (spend - total).abs() < 1e-9,
        "the report and the climb must agree to the cent: spend {spend} vs report {total}"
    );
    assert_eq!(cost["unpriced"], 0, "{cost}");
}

/// An eval audit's tier-3 reviewer is a billed eval call with `call_role = 'audit'` and no
/// synthetic prompt ref (`apps/server/src/eval_audit.rs`). It is reviewer spend: the report
/// prices it in the judge slot, not in the subject's slot.
#[tokio::test]
async fn an_eval_audit_call_prices_in_the_judge_slot() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = ready_instrument(&running).await;
    set_prices(
        &pg,
        seeded.tenant,
        &version_id,
        json!({ "input": 1.0, "output": 0.0 }),
    )
    .await;
    let run_id = run_row(&pg, seeded.tenant, &eval_id, &version_id, "baseline", 0).await;
    fill_run(&pg, seeded.tenant, &version_id, run_id, &subject_usage()).await;

    // 1000 subject tokens at $1/M = 0.1 cents; 2000 audit tokens = 0.2 cents.
    ledger_call(&pg, seeded.tenant, run_id, "subject", 1000, 0, "ok").await;
    ledger_call(&pg, seeded.tenant, run_id, "audit", 2000, 0, "ok").await;

    let (status, body) = running
        .invoke(
            "eval_runs.report",
            TOKEN,
            json!({ "run_id": run_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cost = &body["output"]["cost"];
    assert!(
        (close(&cost["subject"]) - 0.1).abs() < 1e-9,
        "the subject call alone: {cost}"
    );
    assert!(
        (close(&cost["judge"]) - 0.2).abs() < 1e-9,
        "an audit-role call prices in the judge slot: {cost}"
    );
    assert!(
        (close(&cost["total"]) - 0.3).abs() < 1e-9,
        "subject plus reviewer spend: {cost}"
    );
    assert_eq!(cost["unpriced"], 0, "{cost}");
}

// ── the cost decision reads the ledger, not the result rows ─────────────────────────────

/// Start a cost climb with a quality floor, then approve its plan.
async fn start_cost_climb(running: &support::Running, eval_id: &str, delta: f64) -> String {
    let (status, body) = running
        .invoke(
            "eval_climbs.start",
            TOKEN,
            json!({
                "eval_id": eval_id,
                "goal": {
                    "target": "cost_usd",
                    "direction": "lower",
                    "hold": [{"metric": "pass", "min": 0.8}],
                },
                "stopping": "plateau",
                "plateau_k": 5,
                "delta": delta,
                "reps": 1,
                "approve_each_round": false,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = body["output"]["id"].as_str().expect("climb id").to_owned();
    approve_plan(running).await;
    id
}

/// Start one cost round at `lever`; the climb's staircase advances on kept rounds.
async fn cost_round(
    running: &support::Running,
    climb_id: &str,
    lever: &str,
    n: usize,
) -> (u16, Value) {
    running
        .invoke(
            "eval_climbs.round",
            TOKEN,
            json!({
                "id": climb_id,
                "change_md": format!("round {n} at {lever}"),
                "lever": lever,
                "prediction": {
                    "metric": "cost_usd",
                    "direction": "lower",
                    "interval": [0.2, 0.9],
                    "falsifier": "cost per case does not fall by the band",
                },
            }),
            None,
            None,
            None,
        )
        .await
}

/// Every subject call a filled run wrote to the ledger (one per case).
async fn subject_ledger(
    pg: &support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    prompt_tokens: i32,
    completion_tokens: i32,
) {
    for _ in 0..CASES {
        ledger_call(
            pg,
            tenant,
            run_id,
            "subject",
            prompt_tokens,
            completion_tokens,
            "ok",
        )
        .await;
    }
}

/// Judge calls the result rows never carry.
async fn judge_ledger(pg: &support::Pg, tenant: TenantId, run_id: Uuid, calls: usize) {
    for _ in 0..calls {
        ledger_call(pg, tenant, run_id, "judge", 2000, 1000, "ok").await;
    }
}

/// One billed failed attempt the result rows never carry.
async fn failed_ledger(pg: &support::Pg, tenant: TenantId, run_id: Uuid) {
    ledger_call(pg, tenant, run_id, "subject", 400, 200, "error").await;
}

async fn run_summary(pg: &support::Pg, tenant: TenantId, run_id: Uuid) -> Value {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let summary: Value =
        sqlx::query_scalar("SELECT summary FROM eval_run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run_id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the summary");
    tx.commit().await.expect("commit");
    summary
}

/// measure-truth.4 — the keep/revert uses ledger spend; the result rows are not the cost signal.
///
/// The fixture's round looks **cheaper on its result rows** (0.78 vs 1.05 cents a case) while
/// its ledger — four judge calls and a billed failure the rows do not carry — is dearer
/// (15.06 vs 13.02 cents). A decision priced from the rows would keep it; the ledger reverts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cost_climb_decides_on_the_ledger_not_the_result_rows() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = ready_instrument(&running).await;
    set_prices(
        &pg,
        seeded.tenant,
        &version_id,
        json!({ "input": 3.0, "output": 15.0 }),
    )
    .await;
    sign_off_instrument(&running, &eval_id).await;

    let climb_id = start_cost_climb(&running, &eval_id, DELTA).await;

    // The baseline: 8 subject calls at 1.05c (8.4) + two judge (4.2) + one failure (0.42).
    let baseline = run_row(&pg, seeded.tenant, &eval_id, &version_id, "baseline", 0).await;
    fill_run(&pg, seeded.tenant, &version_id, baseline, &subject_usage()).await;
    subject_ledger(
        &pg,
        seeded.tenant,
        baseline,
        PROMPT_TOKENS,
        COMPLETION_TOKENS,
    )
    .await;
    judge_ledger(&pg, seeded.tenant, baseline, 2).await;
    failed_ledger(&pg, seeded.tenant, baseline).await;

    // Round 1: the rows are cheaper (0.78c each, 6.24 total) but the ledger is dearer
    // (6.24 + four judge 8.4 + a failure 0.42 = 15.06).
    let (status, body) = cost_round(&running, &climb_id, "caching_health", 1).await;
    assert_eq!(status, 201, "{body}");
    let v1 = run_of(&pg, seeded.tenant, &eval_id, "v1").await;
    fill_run(
        &pg,
        seeded.tenant,
        &version_id,
        v1,
        &json!({"prompt_tokens": 600, "completion_tokens": 400, "total_tokens": 1000}),
    )
    .await;
    subject_ledger(&pg, seeded.tenant, v1, 600, 400).await;
    judge_ledger(&pg, seeded.tenant, v1, 4).await;
    failed_ledger(&pg, seeded.tenant, v1).await;

    let (status, body) = running
        .invoke(
            "eval_climbs.stop",
            TOKEN,
            json!({ "id": climb_id, "reason": "the ledger erased the visible gain" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let summary = run_summary(&pg, seeded.tenant, v1).await;
    assert_eq!(
        summary["decision"], "revert",
        "the omitted judge and failed spend erased the gain: {summary}"
    );
    assert_eq!(
        summary["reason"], "cost_not_cleared",
        "the revert names the cost signal: {summary}"
    );
    let narrative = body["output"]["narrative_md"]
        .as_str()
        .expect("the stopped climb carries its narrative");
    assert!(
        narrative.contains("15.06"),
        "the narrative states the round's ledger spend: {narrative}"
    );
}

/// measure-truth.5 — the cheapest kept round is ordered by ledger spend, not by the equal
/// result-row cost.
///
/// Both kept rounds carry the same row usage (1.05c a case); their ledgers differ only in the
/// judge and failed spend the rows omit (10.92 vs 8.82). The cheapest round is round 2.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_cheapest_round_orders_by_ledger_spend() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = ready_instrument(&running).await;
    set_prices(
        &pg,
        seeded.tenant,
        &version_id,
        json!({ "input": 3.0, "output": 15.0 }),
    )
    .await;
    sign_off_instrument(&running, &eval_id).await;

    let climb_id = start_cost_climb(&running, &eval_id, DELTA).await;

    // Baseline: 8.4 subject + 6.72 extras (three judge, one failure) = 15.12.
    let baseline = run_row(&pg, seeded.tenant, &eval_id, &version_id, "baseline", 0).await;
    fill_run(&pg, seeded.tenant, &version_id, baseline, &subject_usage()).await;
    subject_ledger(
        &pg,
        seeded.tenant,
        baseline,
        PROMPT_TOKENS,
        COMPLETION_TOKENS,
    )
    .await;
    judge_ledger(&pg, seeded.tenant, baseline, 3).await;
    failed_ledger(&pg, seeded.tenant, baseline).await;

    // Round 1: same rows, 8.4 + 2.52 extras = 10.92 → kept.
    let (status, body) = cost_round(&running, &climb_id, "caching_health", 1).await;
    assert_eq!(status, 201, "{body}");
    let v1 = run_of(&pg, seeded.tenant, &eval_id, "v1").await;
    fill_run(&pg, seeded.tenant, &version_id, v1, &subject_usage()).await;
    subject_ledger(&pg, seeded.tenant, v1, PROMPT_TOKENS, COMPLETION_TOKENS).await;
    judge_ledger(&pg, seeded.tenant, v1, 1).await;
    failed_ledger(&pg, seeded.tenant, v1).await;

    // Round 2: same rows, 8.4 + 0.42 = 8.82 → kept and cheaper than round 1.
    let (status, body) = cost_round(&running, &climb_id, "prompt_audit", 2).await;
    assert_eq!(status, 201, "{body}");
    let v2 = run_of(&pg, seeded.tenant, &eval_id, "v2").await;
    fill_run(&pg, seeded.tenant, &version_id, v2, &subject_usage()).await;
    subject_ledger(&pg, seeded.tenant, v2, PROMPT_TOKENS, COMPLETION_TOKENS).await;
    failed_ledger(&pg, seeded.tenant, v2).await;

    let (status, body) = running
        .invoke(
            "eval_climbs.stop",
            TOKEN,
            json!({ "id": climb_id, "reason": "the walk is done" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        run_summary(&pg, seeded.tenant, v1).await["decision"],
        "keep",
        "round 1 cleared the band"
    );
    assert_eq!(
        run_summary(&pg, seeded.tenant, v2).await["decision"],
        "keep",
        "round 2 cleared the band"
    );
    let narrative = body["output"]["narrative_md"]
        .as_str()
        .expect("the stopped climb carries its narrative");
    assert!(
        narrative.contains("Cheapest kept round: round 2"),
        "the ledger spend orders the winner, not the equal row cost: {narrative}"
    );
}

/// P2.2 — a regrade reads the captured output; it never re-bills the subject.
///
/// The fixture reproduces what `eval_runner::regrade_case` writes: a run with round 0 (so it is
/// not a climb round), result rows carrying empty `usage` (the subject's tokens were billed on
/// the source run), and only the judge's calls on the ledger. The subject's 8.4 cents must
/// appear on the source run and nowhere else.
#[tokio::test]
async fn a_regrade_charges_the_subject_once() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = ready_instrument(&running).await;
    set_prices(
        &pg,
        seeded.tenant,
        &version_id,
        json!({ "input": 3.0, "output": 15.0 }),
    )
    .await;
    // The price write is an edit to the instrument: the earlier sign-offs no longer cover it.
    sign_off_instrument(&running, &eval_id).await;

    let (status, body) = running
        .invoke(
            "eval_climbs.start",
            TOKEN,
            json!({
                "eval_id": eval_id,
                "goal": { "target": "pass", "direction": "higher" },
                "stopping": "plateau",
                "plateau_k": 5,
                "delta": DELTA,
                "reps": 1,
                "approve_each_round": false,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let climb_id = body["output"]["id"].as_str().expect("climb id").to_owned();
    approve_plan(&running).await;

    let baseline = run_row(&pg, seeded.tenant, &eval_id, &version_id, "baseline", 0).await;
    fill_run(&pg, seeded.tenant, &version_id, baseline, &subject_usage()).await;

    // ── the source round: eight captured subject calls, billed on this run ──
    let (status, body) = running
        .invoke(
            "eval_climbs.round",
            TOKEN,
            json!({
                "id": climb_id,
                "change_md": "round 1: the run whose outputs a grader fix will regrade",
                "prediction": {
                    "metric": "pass",
                    "direction": "higher",
                    "interval": [DELTA, 0.9],
                    "falsifier": "the measured mean stays inside the noise band",
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let source = run_of(&pg, seeded.tenant, &eval_id, "v1").await;
    fill_run(&pg, seeded.tenant, &version_id, source, &subject_usage()).await;
    for _ in 0..CASES {
        ledger_call(
            &pg,
            seeded.tenant,
            source,
            "subject",
            PROMPT_TOKENS,
            COMPLETION_TOKENS,
            "ok",
        )
        .await;
    }

    // ── the regrade, exactly as the worker writes it: round 0, empty subject usage, the
    //    source's provenance, and two judge calls that are this run's only cost ──
    let regrade = run_row(&pg, seeded.tenant, &eval_id, &version_id, "v2", 0).await;
    fill_run(&pg, seeded.tenant, &version_id, regrade, &json!({})).await;
    for _ in 0..2 {
        ledger_call(&pg, seeded.tenant, regrade, "judge", 2000, 1000, "ok").await;
    }

    // ── the two reports: the subject is priced on the source, the judge on the regrade ──
    let (status, body) = running
        .invoke(
            "eval_runs.report",
            TOKEN,
            json!({ "run_id": source }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let source_cost = &body["output"]["cost"];
    assert!(
        (close(&source_cost["subject"]) - 8.4).abs() < 1e-9,
        "the source's subject calls: {source_cost}"
    );
    assert!(
        close(&source_cost["judge"]).abs() < 1e-9,
        "the source ran no judge: {source_cost}"
    );

    let (status, body) = running
        .invoke(
            "eval_runs.report",
            TOKEN,
            json!({ "run_id": regrade }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let regrade_cost = &body["output"]["cost"];
    assert!(
        close(&regrade_cost["subject"]).abs() < 1e-9,
        "⛔ the subject answered once, on the source run; the regrade re-priced no call: \
         {regrade_cost}"
    );
    assert!(
        (close(&regrade_cost["judge"]) - 4.2).abs() < 1e-9,
        "the regrade's own spend is its two judge calls: {regrade_cost}"
    );
    assert!(
        (close(&regrade_cost["total"]) - 4.2).abs() < 1e-9,
        "{regrade_cost}"
    );

    // ── the climb: the regrade is round 0, so it widens the ledger without re-charging the
    //    subject; the climb's spend is the source round's 8.4, never 16.8 ──
    let (status, body) = running
        .invoke(
            "eval_climbs.get",
            TOKEN,
            json!({ "id": climb_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let spend = close(&body["output"]["spend_cents"]);
    assert!(
        (spend - 8.4).abs() < 1e-9,
        "one subject charge across the source and the regrade: {spend}"
    );
    assert_eq!(body["output"]["spend_unit"], "cents", "{body}");
}

/// P3.1 — a cache row is priced by its class, or counted unpriced when the class has no rate.
///
/// The ledger row is one subject call: 1000 full-rate prompt + 500 completion tokens, 2000
/// cache-write tokens and 4000 cache-read tokens. At `{input: 3, output: 15}` the row's spend
/// cannot be expressed in cents — it must be counted in `unpriced`, never silently priced as if
/// every token were full-rate input. Adding the cache classes (`cache_write: 3.75`,
/// `cache_read: 0.3`, dollars per million) makes the same row 1.92 cents:
/// (1000·3 + 500·15 + 2000·3.75 + 4000·0.3) / 10 000.
#[tokio::test]
async fn a_cache_row_prices_by_class_or_is_counted_unpriced() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = ready_instrument(&running).await;
    set_prices(
        &pg,
        seeded.tenant,
        &version_id,
        json!({ "input": 3.0, "output": 15.0 }),
    )
    .await;

    let run = run_row(&pg, seeded.tenant, &eval_id, &version_id, "baseline", 0).await;
    fill_run(&pg, seeded.tenant, &version_id, run, &subject_usage()).await;
    ledger_cache_call(&pg, seeded.tenant, run, 1000, 500, 2000, 4000).await;

    // ── no cache-class rate: the row is explicitly unpriced ──
    let (status, body) = running
        .invoke(
            "eval_runs.report",
            TOKEN,
            json!({ "run_id": run }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cost = &body["output"]["cost"];
    assert_eq!(cost["unit"], "cents", "{cost}");
    assert!(
        close(&cost["subject"]).abs() < 1e-9,
        "a cache row is not full-rate input and not free: {cost}"
    );
    assert_eq!(
        cost["unpriced"], 1,
        "the row is counted, never silently treated as free: {cost}"
    );

    // ── the cache classes priced: the same row is 1.92 cents ──
    set_prices(
        &pg,
        seeded.tenant,
        &version_id,
        json!({ "input": 3.0, "output": 15.0, "cache_write": 3.75, "cache_read": 0.3 }),
    )
    .await;
    let (status, body) = running
        .invoke(
            "eval_runs.report",
            TOKEN,
            json!({ "run_id": run }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let cost = &body["output"]["cost"];
    assert!(
        (close(&cost["subject"]) - 1.92).abs() < 1e-9,
        "full-rate + write + read, each at its own class rate: {cost}"
    );
    assert!((close(&cost["total"]) - 1.92).abs() < 1e-9, "{cost}");
    assert_eq!(cost["unpriced"], 0, "{cost}");
}

/// P4.1 / P4.2 — the hard execution ceiling and the round-admission threshold are two
/// boundaries with distinct refusal codes.
///
/// A climb starts under a 10-cent ceiling on a version that prices tokens (an unpriceable
/// ceiling is refused at the action, never silently unenforced). Round 1's run spends 12.6 cents;
/// resuming that run is refused by the **hard execution ceiling** (`cost_ceiling_reached`). Once
/// the round finishes, a new round is refused by the **round-admission threshold**
/// (`round_admission_ceiling`), and its message names that threshold.
#[tokio::test]
async fn the_two_ceilings_refuse_at_distinct_boundaries() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (eval_id, version_id) = ready_instrument(&running).await;

    // ── an unpriced version cannot carry a cents ceiling ──
    let (status, body) = start_climb(&running, &eval_id, Some(10)).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["type"], "ceiling_unpriceable",
        "a ceiling that cannot be compared is refused, not accepted: {body}"
    );

    set_prices(
        &pg,
        seeded.tenant,
        &version_id,
        json!({ "input": 3.0, "output": 15.0 }),
    )
    .await;
    // The price write is an edit to the instrument: the earlier sign-offs no longer cover it.
    sign_off_instrument(&running, &eval_id).await;
    let (status, body) = start_climb(&running, &eval_id, Some(10)).await;
    assert_eq!(status, 201, "{body}");
    let climb_id = body["output"]["id"].as_str().expect("climb id").to_owned();
    assert_eq!(body["output"]["cost_ceiling_cents"], 10, "{body}");
    approve_plan(&running).await;

    let baseline = run_row(&pg, seeded.tenant, &eval_id, &version_id, "baseline", 0).await;
    fill_run(&pg, seeded.tenant, &version_id, baseline, &subject_usage()).await;

    // ── round 1 runs; its ledger spends 12.6 cents against the 10-cent ceiling ──
    let (status, body) = content_round(&running, &climb_id).await;
    assert_eq!(status, 201, "{body}");
    let v1 = run_of(&pg, seeded.tenant, &eval_id, "v1").await;
    for _ in 0..CASES {
        ledger_call(
            &pg,
            seeded.tenant,
            v1,
            "subject",
            PROMPT_TOKENS,
            COMPLETION_TOKENS,
            "ok",
        )
        .await;
    }
    for _ in 0..2 {
        ledger_call(&pg, seeded.tenant, v1, "judge", 2000, 1000, "ok").await;
    }

    // ── P4.1: the hard execution ceiling — the run refuses to execute more work ──
    let (status, body) = running
        .invoke(
            "eval_climbs.round",
            TOKEN,
            json!({ "id": climb_id, "round": 1 }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"], "cost_ceiling_reached",
        "the run's own ceiling is a distinct refusal: {body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("hard execution ceiling"),
        "the refusal must name the boundary it is: {body}"
    );

    // ── finish round 1 so the climb considers another round ──
    fill_run(&pg, seeded.tenant, &version_id, v1, &subject_usage()).await;

    // ── P4.2: the round-admission threshold — a distinct code, a distinct name ──
    let (status, body) = content_round(&running, &climb_id).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"], "round_admission_ceiling",
        "the climb's threshold is labelled distinctly from the run's: {body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("round-admission threshold"),
        "the refusal must name the boundary it is: {body}"
    );
}
