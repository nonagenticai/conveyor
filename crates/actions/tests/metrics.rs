//! T11 — the metrics acceptance slice: the C0–C5 ladder (P3), the never-refused rule (P4) and
//! the MSP programme metrics (P5).
//!
//! @verify=SAFE-P7.1 `predictability_and_team_flow`: planned vs actual objective value over the
//! measured denominator, per team, with null (never zero) for a PI with no objectives.
//! @verify=SAFE-P7.2 `flow_filters_by_team_and_tranche`: `metrics.flow` narrows by programme,
//! tranche and team, and an empty pair is zero.
//!
//! The source rows are inserted directly: these tests are about the metrics derivation, not about
//! the actions that create a benefit, an approval or a dependency (those are T1/T3/T10's tests).
//
//! `rbuild -- test -p conveyor-actions --test metrics`.

use crate::support;

use std::collections::HashMap;

use chrono::{Duration as ChronoDuration, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn programme(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
        .bind(seeded.tenant_id)
        .bind(format!("Metrics {}", Uuid::now_v7().simple()))
        .fetch_one(&pg.super_pool)
        .await
        .expect("programme")
}

async fn project(pg: &support::Pg, seeded: &support::Seeded, programme: Uuid, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, programme_id)
         VALUES ($1, $2, $3, 'active', $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .bind(format!("Project {key}"))
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("project")
}

/// One decided approval. `rejected` picks the decision; `evidence` fills `meta.evidence_ref`.
async fn approval(
    pg: &support::Pg,
    seeded: &support::Seeded,
    gate: &str,
    rejected: bool,
    evidence: bool,
) {
    let status = if rejected { "rejected" } else { "approved" };
    let meta = if evidence {
        json!({"evidence_ref": "doc-1"})
    } else {
        json!({})
    };
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta, created_at, updated_at)
         VALUES ($1, $2, 'gate', $3, $4, now() - interval '1 hour', now())",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .bind(status)
    .bind(meta)
    .execute(&pg.super_pool)
    .await
    .expect("approval");
}

async fn benefit(
    pg: &support::Pg,
    seeded: &support::Seeded,
    programme: Uuid,
    reference: &str,
    baseline: Option<Value>,
    target: Option<Value>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO benefit_profile
            (tenant_id, programme_id, reference, description, baseline, target,
             measurement_method, status)
         VALUES ($1, $2, $3, $4, $5, $6, 'timestamps, weekly', 'draft') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(reference)
    .bind(format!("{reference} benefit"))
    .bind(baseline)
    .bind(target)
    .fetch_one(&pg.super_pool)
    .await
    .expect("benefit")
}

async fn threshold(running: &support::Running, level: &str, metrics: Value) -> Value {
    let (status, body) = running
        .invoke(
            "metrics.threshold_update",
            TOKEN,
            json!({"level": level, "metrics": metrics}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body).clone()
}

async fn maturity(running: &support::Running) -> Value {
    let (status, body) = running
        .invoke("metrics.maturity", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body).clone()
}

async fn programme_metrics(running: &support::Running, programme: Uuid) -> Value {
    let (status, body) = running
        .invoke(
            "metrics.programme",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body).clone()
}

// @verify=T11-RQ10.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold() {
    let (pg, running, seeded) = fixture().await;
    threshold(&running, "C0", json!({"runs.total": 0})).await;
    // AS-20 svc-20.2: a threshold change needs measured evidence, so the approvals the ladder
    // is calibrated against exist before the C1 threshold is configured.
    for _ in 0..5 {
        approval(&pg, &seeded, "quality_gate", false, true).await;
    }
    let c1 = threshold(&running, "C1", json!({"approvals.approval_rate": 0.8})).await;
    assert_eq!(c1["version"], 1, "the first C1 version");
    let first = maturity(&running).await;
    assert_eq!(first["level"], "C1", "{first}");
    assert_eq!(first["threshold_version"], 1);
    assert_eq!(first["evidence"]["approvals.approval_rate"], 1.0);

    // P3.1 — one rejection drops the rate to 0.833; the 0.8 threshold is still met.
    approval(&pg, &seeded, "quality_gate", true, true).await;
    let unchanged = maturity(&running).await;
    assert_eq!(unchanged["level"], "C1", "{unchanged}");

    // P3.3 — the SAME evidence against a raised threshold (a new version, no code change).
    let raised = threshold(&running, "C1", json!({"approvals.approval_rate": 0.9})).await;
    assert_eq!(raised["version"], 2);
    let below = maturity(&running).await;
    assert_eq!(below["level"], "C0", "{below}");
    assert_eq!(below["levels"][1]["met"], false);
    assert_eq!(below["levels"][1]["version"], 2);

    // P3.2 — lowering it again moves the level and names the version that authorised it.
    let lowered = threshold(&running, "C1", json!({"approvals.approval_rate": 0.8})).await;
    assert_eq!(lowered["version"], 3);
    let above = maturity(&running).await;
    assert_eq!(above["level"], "C1", "{above}");
    assert_eq!(above["threshold_version"], 3);

    // Reading a metric writes no metric row: only the three threshold versions exist.
    let thresholds: i64 =
        sqlx::query_scalar("SELECT count(*) FROM metric_threshold WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count thresholds");
    assert_eq!(thresholds, 4, "C0 v1 + C1 v1/v2/v3");
    let reconciliations: i64 =
        sqlx::query_scalar("SELECT count(*) FROM metric_reconciliation WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count reconciliations");
    assert_eq!(reconciliations, 0, "a read writes no reconciliation");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_with_no_refusal_is_flagged_and_one_refusal_clears_it() {
    let (pg, running, seeded) = fixture().await;
    let programme = programme(&pg, &seeded).await;
    for _ in 0..3 {
        approval(&pg, &seeded, "tranche_review", false, true).await;
    }
    for _ in 0..2 {
        approval(&pg, &seeded, "benefit_review", false, false).await;
    }

    let first = programme_metrics(&running, programme).await;
    let never = first["never_refused"]
        .as_array()
        .expect("never_refused")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>();
    assert!(never.contains(&"tranche_review"), "{first}");
    assert!(never.contains(&"benefit_review"), "{first}");
    let tranche = first["gates"]
        .as_array()
        .expect("gates")
        .iter()
        .find(|gate| gate["gate"] == "tranche_review")
        .expect("the tranche gate");
    assert_eq!(tranche["approved"], 3);
    assert_eq!(tranche["rejected"], 0);
    assert_eq!(tranche["never_refused"], true);
    assert_eq!(tranche["with_evidence"], 3);
    assert_eq!(tranche["latency_seconds"], 3600.0);

    // v1-w4b-5 — a recorded refusal clears the flag too, with no rejection at all.
    sqlx::query(
        "INSERT INTO gate_refusal (tenant_id, gate, action, reason)
         VALUES ($1, 'benefit_review', 'pm.route_gate', 'gate_evidence_missing')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("a refusal row");
    let second = programme_metrics(&running, programme).await;
    let never = second["never_refused"]
        .as_array()
        .expect("never_refused")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>();
    assert!(!never.contains(&"benefit_review"), "{second}");
    assert!(never.contains(&"tranche_review"), "{second}");

    // P4.2 — one rejection clears the flag; the gate cleared by its refusal stays clear.
    approval(&pg, &seeded, "tranche_review", true, true).await;
    let third = programme_metrics(&running, programme).await;
    let never = third["never_refused"]
        .as_array()
        .expect("never_refused")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>();
    assert!(!never.contains(&"tranche_review"), "{third}");
    assert!(!never.contains(&"benefit_review"), "{third}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn realised_versus_planned_recomputes_and_an_unmeasured_baseline_is_not_zero() {
    let (pg, running, seeded) = fixture().await;
    let programme = programme(&pg, &seeded).await;
    let measured = benefit(
        &pg,
        &seeded,
        programme,
        "B1",
        Some(json!({"value": 14})),
        Some(json!({"value": 8})),
    )
    .await;
    benefit(
        &pg,
        &seeded,
        programme,
        "B2",
        None,
        Some(json!({"value": 95})),
    )
    .await;
    sqlx::query(
        "INSERT INTO benefit_transition
            (tenant_id, benefit_id, baseline_measured_at, post_measured_at, evidence)
         VALUES ($1, $2, now(), now(), '[]')",
    )
    .bind(seeded.tenant_id)
    .bind(measured)
    .execute(&pg.super_pool)
    .await
    .expect("transition");

    let metrics = programme_metrics(&running, programme).await;
    assert_eq!(metrics["realised"], 1, "{metrics}");
    assert_eq!(metrics["planned"], 2, "{metrics}");
    assert_eq!(metrics["benefit_ratio"], 0.5, "{metrics}");
    let benefits = metrics["benefits"].as_array().expect("benefits");
    let b1 = benefits
        .iter()
        .find(|row| row["reference"] == "B1")
        .expect("B1");
    let b2 = benefits
        .iter()
        .find(|row| row["reference"] == "B2")
        .expect("B2");
    assert_eq!(b1["baseline_state"], "measured");
    assert_eq!(b1["realised"], true);
    // P5.4 — a null baseline is reported unmeasured, never counted as a realised zero.
    assert_eq!(b2["baseline_state"], "unmeasured");
    assert_eq!(b2["realised"], false);
    assert!(b2["baseline"].is_null());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_dependency_slip_names_the_benefits_it_puts_at_risk() {
    let (pg, running, seeded) = fixture().await;
    let programme = programme(&pg, &seeded).await;
    let from = project(&pg, &seeded, programme, "PDEP-A").await;
    let to = project(&pg, &seeded, programme, "PDEP-B").await;
    let at_risk = benefit(
        &pg,
        &seeded,
        programme,
        "B3",
        Some(json!({"value": 4})),
        Some(json!({"value": 12})),
    )
    .await;
    sqlx::query(
        "INSERT INTO benefit_link
            (tenant_id, programme_id, output_ref, capability_ref, operational_outcome,
             benefit_id, strategic_objective)
         VALUES ($1, $2, 'PDEP-B', 'the capability', 'the outcome', $3, 'the objective')",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(at_risk)
    .execute(&pg.super_pool)
    .await
    .expect("link");
    let dependency: Uuid = sqlx::query_scalar(
        "INSERT INTO project_dependency
            (tenant_id, programme_id, from_project, to_project, kind, status)
         VALUES ($1, $2, $3, $4, 'needs', 'slipped') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(from)
    .bind(to)
    .fetch_one(&pg.super_pool)
    .await
    .expect("dependency");

    let metrics = programme_metrics(&running, programme).await;
    let risk = metrics["benefit_at_risk"].as_array().expect("risk");
    assert_eq!(risk.len(), 1, "{metrics}");
    assert_eq!(risk[0]["reference"], "B3");
    assert_eq!(risk[0]["via_project"], "PDEP-B");

    // The edge follows the dependency's state: a met dependency names nothing.
    sqlx::query("UPDATE project_dependency SET status = 'met' WHERE id = $1")
        .bind(dependency)
        .execute(&pg.super_pool)
        .await
        .expect("meet the dependency");
    let met = programme_metrics(&running, programme).await;
    assert_eq!(met["benefit_at_risk"].as_array().expect("risk").len(), 0);
}

// ── P2: the billing reconciliation ───────────────────────────────────────────────────────

async fn price(pg: &support::Pg, model: &str) {
    sqlx::query(
        "INSERT INTO commercial_price
            (model, equivalent, input_usd_per_1m, output_usd_per_1m, source)
         VALUES ($1, 'metrics-test equivalent', 1.0, 2.0, 'test')
         ON CONFLICT (model) DO NOTHING",
    )
    .bind(model)
    .execute(&pg.super_pool)
    .await
    .expect("price");
}

#[allow(clippy::too_many_arguments)]
async fn inference_call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    model: &str,
    run_id: Option<Uuid>,
    step_id: Option<Uuid>,
    prompt: i32,
    completion: i32,
    caller_kind: &str,
    created_at: chrono::DateTime<Utc>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO inference_call
            (tenant_id, caller_kind, model, prompt_tokens, completion_tokens,
             run_id, run_step_id, created_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(caller_kind)
    .bind(model)
    .bind(prompt)
    .bind(completion)
    .bind(run_id)
    .bind(step_id)
    .bind(created_at)
    .fetch_one(&pg.super_pool)
    .await
    .expect("inference call")
}

async fn usage(running: &support::Running, level: &str) -> Vec<Value> {
    let (status, body) = running
        .invoke(
            "metrics.usage",
            TOKEN,
            json!({"level": level}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body)["rows"].as_array().expect("rows").clone()
}

fn calls_total(rows: &[Value]) -> i64 {
    rows.iter()
        .map(|row| row["calls"].as_i64().unwrap_or(0))
        .sum()
}

fn tokens_total(rows: &[Value]) -> i64 {
    rows.iter()
        .map(|row| row["tokens"].as_i64().unwrap_or(0))
        .sum()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_metering_level_sums_to_its_children() {
    let (pg, running, seeded) = fixture().await;
    let programme = programme(&pg, &seeded).await;
    let project = project(&pg, &seeded, programme, "METER").await;
    price(&pg, "metrics-test").await;
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("run");
    let now = Utc::now();
    inference_call(
        &pg,
        &seeded,
        "metrics-test",
        Some(run),
        None,
        1000,
        500,
        "agent_run",
        now,
    )
    .await;
    inference_call(
        &pg,
        &seeded,
        "metrics-test",
        Some(run),
        None,
        1000,
        500,
        "agent_run",
        now,
    )
    .await;
    // An unattributed call: caller_kind 'other' with no run. It must appear in its own bucket.
    inference_call(
        &pg,
        &seeded,
        "metrics-test",
        None,
        None,
        100,
        50,
        "other",
        now,
    )
    .await;

    let tenant = usage(&running, "tenant").await;
    assert_eq!(calls_total(&tenant), 3, "{tenant:?}");
    assert_eq!(tokens_total(&tenant), 3150, "{tenant:?}");

    let call_level = usage(&running, "call").await;
    assert_eq!(calls_total(&call_level), 3, "the calls are the leaf rows");
    let project_rows = usage(&running, "project").await;
    assert_eq!(calls_total(&project_rows), 3);
    let programme_rows = usage(&running, "programme").await;
    assert_eq!(calls_total(&programme_rows), 3);
    let run_rows = usage(&running, "run").await;
    assert_eq!(calls_total(&run_rows), 3);
    assert!(run_rows.iter().any(|row| row["key"] == "unattributed"));
    let department_rows = usage(&running, "department").await;
    assert_eq!(calls_total(&department_rows), 3);
    let job_rows = usage(&running, "job").await;
    assert_eq!(calls_total(&job_rows), 3);
    // Every level sums to the tenant: no call is dropped.
    for level in ["project", "programme", "run", "department", "job", "call"] {
        assert_eq!(
            tokens_total(&usage(&running, level).await),
            3150,
            "level {level}"
        );
    }

    // P1.1 — a new ledger row changes the figure; the read itself wrote no metric row.
    inference_call(
        &pg,
        &seeded,
        "metrics-test",
        Some(run),
        None,
        10,
        5,
        "agent_run",
        now,
    )
    .await;
    let after = usage(&running, "tenant").await;
    assert_eq!(calls_total(&after), 4, "the new call is counted");
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM metric_threshold WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("thresholds");
    assert_eq!(rows, 0, "a metrics read never writes a threshold");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_run_drilldown_sums_to_the_call_rows() {
    let (pg, running, seeded) = fixture().await;
    let programme = programme(&pg, &seeded).await;
    let project = project(&pg, &seeded, programme, "DRILL").await;
    price(&pg, "metrics-test").await;
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("run");
    let first: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action) VALUES ($1, $2, 1, 'agent.run') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .fetch_one(&pg.super_pool)
    .await
    .expect("step 1");
    let second: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action) VALUES ($1, $2, 2, 'agent.run') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .fetch_one(&pg.super_pool)
    .await
    .expect("step 2");
    let now = Utc::now();
    inference_call(
        &pg,
        &seeded,
        "metrics-test",
        Some(run),
        Some(first),
        1000,
        500,
        "agent_run",
        now,
    )
    .await;
    inference_call(
        &pg,
        &seeded,
        "metrics-test",
        Some(run),
        Some(second),
        2000,
        1000,
        "agent_run",
        now,
    )
    .await;

    let (status, body) = running
        .invoke(
            "metrics.job",
            TOKEN,
            json!({"run_id": run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    let out = out.get("run").expect("the run block");
    assert_eq!(out["tokens"], 4500, "{out}");
    let steps = out["steps"].as_array().expect("steps");
    assert_eq!(
        steps
            .iter()
            .map(|s| s["tokens"].as_i64().unwrap())
            .sum::<i64>(),
        4500,
        "the steps sum to the run"
    );
    let calls = out["calls"].as_array().expect("calls");
    assert_eq!(
        calls
            .iter()
            .map(|c| c["tokens"].as_i64().unwrap())
            .sum::<i64>(),
        4500,
        "the calls sum to the run"
    );
    let step_cost: f64 = steps.iter().map(|s| s["cost_usd"].as_f64().unwrap()).sum();
    assert!((step_cost - out["cost_usd"].as_f64().unwrap()).abs() < 1e-9);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn flow_recomputes_and_knowledge_rates_are_null_without_rows() {
    let (pg, running, seeded) = fixture().await;
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "Flow project", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let project = output(&body)["id"].as_str().expect("project id").to_owned();
    let project_id: Uuid = project.parse().expect("uuid");
    let board: Uuid = sqlx::query_scalar("SELECT id FROM board WHERE project_id = $1")
        .bind(project_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("board");
    let mut lists: HashMap<String, Uuid> = HashMap::new();
    for (kind, id) in
        sqlx::query_as::<_, (String, Uuid)>("SELECT kind, id FROM list WHERE board_id = $1")
            .bind(board)
            .fetch_all(&pg.super_pool)
            .await
            .expect("lists")
    {
        lists.insert(kind, id);
    }
    for (kind, name, pos) in [
        ("intake", "Intake", 0.0),
        ("active", "Active", 1.0),
        ("waiting", "Waiting", 2.0),
        ("done", "Done", 3.0),
    ] {
        if !lists.contains_key(kind) {
            let id: Uuid = sqlx::query_scalar(
                "INSERT INTO list (tenant_id, board_id, name, position, kind)
                 VALUES ($1, $2, $3, $4, $5) RETURNING id",
            )
            .bind(seeded.tenant_id)
            .bind(board)
            .bind(name)
            .bind(pos)
            .bind(kind)
            .fetch_one(&pg.super_pool)
            .await
            .expect("list");
            lists.insert(kind.to_owned(), id);
        }
    }
    let card_type: Uuid =
        sqlx::query_scalar("SELECT id FROM card_type WHERE tenant_id = $1 LIMIT 1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("card type");
    let now = Utc::now();
    let created = now - ChronoDuration::minutes(120);
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, created_at)
         VALUES ($1, $2, $3, $4, 'flow card', 0, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(lists["intake"])
    .bind(card_type)
    .bind(created)
    .fetch_one(&pg.super_pool)
    .await
    .expect("card");
    for (from, to, minutes) in [
        ("intake", "active", 90),
        ("active", "waiting", 75),
        ("waiting", "active", 66),
        ("active", "done", 60),
    ] {
        sqlx::query(
            "INSERT INTO event
                (tenant_id, topic, type, aggregate_type, aggregate_id, payload, created_at)
             VALUES ($1, $2, 'card.moved', 'card', $3, $4, $5)",
        )
        .bind(seeded.tenant_id)
        .bind(format!("board:{board}"))
        .bind(card)
        .bind(json!({
            "to_list_id": lists[to].to_string(),
            "from_list_id": lists[from].to_string(),
        }))
        .bind(now - ChronoDuration::minutes(minutes))
        .execute(&pg.super_pool)
        .await
        .expect("move event");
    }
    let (status, body) = running
        .invoke("metrics.flow", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let flow = output(&body);
    assert_eq!(flow["throughput"], 1, "{flow}");
    assert_eq!(flow["wip"], 0, "{flow}");
    let lead = flow["lead_time_seconds"].as_f64().expect("lead");
    assert!((lead - 3600.0).abs() < 90.0, "lead {lead}");
    let cycle = flow["cycle_time_seconds"].as_f64().expect("cycle");
    assert!((cycle - 1800.0).abs() < 90.0, "cycle {cycle}");
    let queue = flow["queue_time_seconds"].as_f64().expect("queue");
    assert!((queue - 1800.0).abs() < 90.0, "queue {queue}");
    let block = flow["block_time_seconds"].as_f64().expect("block");
    assert!((block - 540.0).abs() < 60.0, "block {block}");
    let efficiency = flow["flow_efficiency"].as_f64().expect("efficiency");
    assert!((efficiency - 0.35).abs() < 0.05, "efficiency {efficiency}");
    // P1.4/v1-w1c-6 — both knowledge ledgers exist: without rows the rates are null (never
    // zero), and nothing is "unavailable" any more.
    assert!(flow["knowledge_pack_hit_rate"].is_null(), "{flow}");
    assert!(flow["knowledge_lesson_promotion_rate"].is_null(), "{flow}");
    assert!(
        flow["unavailable"]
            .as_array()
            .expect("unavailable")
            .is_empty(),
        "{flow}"
    );
    assert!(
        flow["wip"].as_i64().is_some(),
        "the other figures are not affected"
    );

    // Two of three retrievals hit; the one decided lesson was rejected (a real 0.0, not null).
    for hits in [2i64, 0, 3] {
        sqlx::query(
            "INSERT INTO knowledge_retrieval (tenant_id, capability_id, packs, hits, degraded)
             VALUES ($1, $2, 1, $3, false)",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::new_v4())
        .bind(hits)
        .execute(&pg.super_pool)
        .await
        .expect("a retrieval row");
    }
    let (status, programme) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": "Flow knowledge programme"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{programme}");
    let programme_id: Uuid = output(&programme)["id"]
        .as_str()
        .expect("programme id")
        .parse()
        .expect("uuid");
    // A rejection names its reviewer (0069's durable-decision rule); a promotion would need its
    // governed-asset draft, which is T8's own test surface.
    sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, statement, state, reviewed_by, reviewed_at)
         VALUES ($1, $2, 'a rejected lesson', 'rejected', $3, now())",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("a rejected lesson row");
    let (status, measured) = running
        .invoke("metrics.flow", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{measured}");
    let measured = output(&measured);
    let pack = measured["knowledge_pack_hit_rate"]
        .as_f64()
        .expect("a pack-hit rate");
    assert!((pack - 2.0 / 3.0).abs() < 1e-9, "{measured}");
    let lessons = measured["knowledge_lesson_promotion_rate"]
        .as_f64()
        .expect("a lesson-promotion rate");
    assert!((lessons - 0.0).abs() < 1e-9, "{measured}");
}

/// One run row: `attempt` is the card's attempt sequence the store derives, never a stored flag.
async fn run_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    attempt: i32,
    status: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, attempt, status)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(attempt)
    .bind(status)
    .fetch_one(&pg.super_pool)
    .await
    .expect("run")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rework_rate_is_a_read_time_ratio_over_runs_and_approvals() {
    let (pg, running, seeded) = fixture().await;
    let programme = programme(&pg, &seeded).await;
    let rework_project = project(&pg, &seeded, programme, "REWORK").await;
    // Five runs, two of them rework: a first attempt that failed and was never retried is a
    // failure, not rework; a second attempt is; a rejected approval returns the card; an
    // approval that passed does not.
    run_row(&pg, &seeded, rework_project, 1, "succeeded").await;
    run_row(&pg, &seeded, rework_project, 1, "failed").await;
    run_row(&pg, &seeded, rework_project, 2, "succeeded").await;
    let returned = run_row(&pg, &seeded, rework_project, 1, "failed").await;
    let approved = run_row(&pg, &seeded, rework_project, 1, "succeeded").await;
    sqlx::query(
        "INSERT INTO approval (tenant_id, run_id, gate, kind, status)
         VALUES ($1, $2, 'quality_gate', 'gate', 'rejected'),
                ($1, $3, 'quality_gate', 'gate', 'approved')",
    )
    .bind(seeded.tenant_id)
    .bind(returned)
    .bind(approved)
    .execute(&pg.super_pool)
    .await
    .expect("approvals");

    let (status, body) = running
        .invoke(
            "metrics.flow",
            TOKEN,
            json!({"project_id": rework_project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let flow = output(&body);
    assert_eq!(flow["total_count"], 5, "{flow}");
    assert_eq!(flow["rework_count"], 2, "{flow}");
    let rate = flow["rework_rate"].as_f64().expect("the ratio");
    assert!((rate - 0.4).abs() < 1e-12, "rate {rate}");

    // A second read recomputes from the rows: the ratio is never a stored counter.
    run_row(&pg, &seeded, rework_project, 2, "succeeded").await;
    let (status, body) = running
        .invoke(
            "metrics.flow",
            TOKEN,
            json!({"project_id": rework_project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let flow = output(&body);
    assert_eq!(flow["total_count"], 6, "{flow}");
    assert_eq!(flow["rework_count"], 3, "{flow}");
    let rate = flow["rework_rate"].as_f64().expect("the ratio");
    assert!((rate - 0.5).abs() < 1e-12, "rate {rate}");

    // The tenant-wide read applies no rework_project filter: the same rows, unscoped.
    let (status, body) = running
        .invoke("metrics.flow", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let flow = output(&body);
    assert_eq!(flow["total_count"], 6, "{flow}");
    assert_eq!(flow["rework_count"], 3, "{flow}");

    // Zero denominator: a rework_project with no runs reports null, never NaN or zero.
    let empty = project(&pg, &seeded, programme, "EMPTY").await;
    let (status, body) = running
        .invoke(
            "metrics.flow",
            TOKEN,
            json!({"project_id": empty}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let flow = output(&body);
    assert_eq!(flow["total_count"], 0, "{flow}");
    assert_eq!(flow["rework_count"], 0, "{flow}");
    assert!(flow["rework_rate"].is_null(), "{flow}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unpriced_period_refuses_an_exact_reconciliation() {
    let (pg, running, seeded) = fixture().await;
    // No `price` row for this model: the call's contribution would be a silent zero.
    inference_call(
        &pg,
        &seeded,
        "metrics-unpriced",
        None,
        None,
        1000,
        500,
        "other",
        Utc::now(),
    )
    .await;
    let today = Utc::now().date_naive();
    let (status, refused) = running
        .invoke(
            "metrics.reconcile",
            TOKEN,
            json!({"period_start": today, "period_end": today, "billing_rollup": {"rows": []}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(output(&refused)["type"], "unpriced_calls", "{refused}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_malformed_billing_rollup_is_refused_not_read_as_zero() {
    let (pg, running, seeded) = fixture().await;
    let today = Utc::now().date_naive();
    // Each is a document `billing.rollup` must never return: its total cannot be derived, and a
    // silent zero would manufacture a match (P1.4/P5.4).
    for malformed in [
        json!({}),
        json!({"rows": {}}),
        json!({"rows": [{"amount_usd": 0.002}]}),
        json!({"rows": [{"cost_usd": "0.002"}]}),
    ] {
        let (status, refused) = running
            .invoke(
                "metrics.reconcile",
                TOKEN,
                json!({"period_start": today, "period_end": today, "billing_rollup": malformed}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{refused}");
        assert_eq!(
            output(&refused)["type"],
            "billing_rollup_invalid",
            "{refused}"
        );
    }
    // A refused document records nothing: the verdict needs a real figure.
    let records: i64 =
        sqlx::query_scalar("SELECT count(*) FROM metric_reconciliation WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("records");
    assert_eq!(
        records, 0,
        "a malformed roll-up writes no reconciliation row"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn reconciliation_is_exact_or_opens_an_incident() {
    let (pg, running, seeded) = fixture().await;
    // The light catalogue seed carries only the project types; the full export carries
    // `incident`, and importing it here also proves the seed file really has it.
    let export = conveyor_store::seed::catalogue_export().expect("the catalogue export");
    let incident: Vec<_> = export
        .card_types
        .into_iter()
        .filter(|card_type| card_type.code == "incident")
        .collect();
    assert_eq!(
        incident.len(),
        1,
        "the catalogue seed carries the incident type"
    );
    let mut card_type_tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::catalogue::import_card_types_tx(&mut card_type_tx, seeded.tenant, &incident)
        .await
        .expect("import the incident type");
    card_type_tx
        .commit()
        .await
        .expect("commit the incident type");
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "Reconcile project", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let project: Uuid = output(&body)["id"]
        .as_str()
        .expect("project id")
        .parse()
        .expect("uuid");
    let board: Uuid = sqlx::query_scalar("SELECT id FROM board WHERE project_id = $1")
        .bind(project)
        .fetch_one(&pg.super_pool)
        .await
        .expect("board");
    let list: Uuid =
        sqlx::query_scalar("SELECT id FROM list WHERE board_id = $1 ORDER BY position LIMIT 1")
            .bind(board)
            .fetch_one(&pg.super_pool)
            .await
            .expect("list");
    price(&pg, "metrics-test").await;
    inference_call(
        &pg,
        &seeded,
        "metrics-test",
        None,
        None,
        1000,
        500,
        "other",
        Utc::now(),
    )
    .await;
    let today = Utc::now().date_naive();
    let (status, matched) = running
        .invoke(
            "metrics.reconcile",
            TOKEN,
            json!({"period_start": today, "period_end": today, "board_id": board, "list_id": list, "billing_rollup": {"rows": [{"cost_usd": 0.001}, {"cost_usd": 0.001}]}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{matched}");
    let matched = output(&matched);
    assert_eq!(matched["state"], "matched", "{matched}");
    assert_eq!(matched["delta_usd"], 0.0);
    assert!(matched["incident_card_id"].is_null());

    let (status, different) = running
        .invoke(
            "metrics.reconcile",
            TOKEN,
            json!({"period_start": today, "period_end": today, "board_id": board, "list_id": list, "billing_rollup": {"rows": [{"cost_usd": 0.003}]}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{different}");
    let different = output(&different);
    assert_eq!(different["state"], "difference", "{different}");
    let incident_id = different["incident_card_id"]
        .as_str()
        .expect("incident card");
    let (code, meta): (String, Value) = sqlx::query_as(
        "SELECT ct.code, c.meta FROM card c JOIN card_type ct ON ct.id = c.card_type_id
          WHERE c.id = $1",
    )
    .bind(Uuid::parse_str(incident_id).expect("uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("incident card");
    assert_eq!(code, "incident");
    assert_eq!(meta["conveyor_usd"], 0.002);
    assert_eq!(meta["billing_usd"], 0.003);

    let yesterday = today - ChronoDuration::days(1);
    let (status, unavailable) = running
        .invoke(
            "metrics.reconcile",
            TOKEN,
            json!({"period_start": yesterday, "period_end": yesterday, "billing_error": "billing_service answered 503"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{unavailable}");
    let unavailable = output(&unavailable);
    assert_eq!(unavailable["state"], "unavailable", "{unavailable}");
    assert!(
        unavailable["upstream_error"]
            .as_str()
            .is_some_and(|value| !value.is_empty()),
        "{unavailable}"
    );
    assert!(unavailable["conveyor_usd"].is_null(), "never a zero");
    let records: i64 =
        sqlx::query_scalar("SELECT count(*) FROM metric_reconciliation WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("records");
    assert_eq!(
        records, 2,
        "today (re-run, now difference) + yesterday (unavailable)"
    );

    // The record has its reader: the latest state per period, the recomputed verdict, the
    // incident link and the trend (v1-w4b-6).
    let (status, history) = running
        .invoke("metrics.reconciliation", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{history}");
    let periods = output(&history)["periods"]
        .as_array()
        .expect("the periods array");
    assert_eq!(periods.len(), 2, "{history}");
    let today_label = today.to_string();
    assert_eq!(periods[0]["period_start"], json!(today_label), "{history}");
    assert_eq!(periods[0]["state"], "difference", "{history}");
    assert_eq!(periods[0]["verdict"], "difference", "{history}");
    assert!(
        periods[0]["incident_card_id"].is_string(),
        "the incident link is projected: {history}"
    );
    assert_eq!(periods[1]["state"], "unavailable", "{history}");
    assert_eq!(periods[1]["verdict"], "unavailable", "{history}");
}

/// A billing service: it records each request body and answers one figure, or 503 when it has none.
#[derive(Clone, Default)]
struct BillingStub {
    figure: std::sync::Arc<std::sync::Mutex<Option<f64>>>,
    requests: std::sync::Arc<std::sync::Mutex<Vec<Value>>>,
}

impl BillingStub {
    async fn rollup(
        axum::extract::State(stub): axum::extract::State<Self>,
        axum::Json(request): axum::Json<Value>,
    ) -> Result<axum::Json<Value>, axum::http::StatusCode> {
        stub.requests.lock().expect("requests").push(request);
        let figure = *stub.figure.lock().expect("figure");
        figure
            .map(|cost| axum::Json(json!({"rows": [{"cost_usd": cost}]})))
            .ok_or(axum::http::StatusCode::SERVICE_UNAVAILABLE)
    }

    /// Serve the declared `billing.rollup` route on a loopback port and point the engine at it.
    async fn start() -> Self {
        let stub = Self::default();
        let app = axum::Router::new()
            .route("/api/usage/rollup", axum::routing::post(Self::rollup))
            .with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the billing stub");
        let address = listener.local_addr().expect("stub address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        support::set_env(
            "CONVEYOR_EXTERNAL_BILLING_SHIM_URL",
            &format!("http://{address}"),
        );
        stub
    }

    fn answer(&self, figure: Option<f64>) {
        *self.figure.lock().expect("figure") = figure;
    }

    fn requests(&self) -> Vec<Value> {
        self.requests.lock().expect("requests").clone()
    }
}

async fn billing_rollup(running: &support::Running, period: &Value) -> (u16, Value) {
    running
        .invoke("billing.rollup", TOKEN, period.clone(), None, None, None)
        .await
}

/// What lets a statement in this database read another one: the two extensions that open a
/// connection from SQL, and any configured foreign server.
async fn links_to_other_databases(pg: &support::Pg) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT extname::text FROM pg_extension WHERE extname IN ('dblink', 'postgres_fdw')
          UNION ALL SELECT srvname::text FROM pg_foreign_server",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the database's links")
}

/// CON-07 — the billing figure comes from the billing service's own endpoint. The verdict follows
/// what that service answers, a service that is down gives no figure at all, and conveyor's
/// database holds no link through which a query could read billing's database instead.
// @verify=T11-CON07.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reconciliation_reads_billing_through_its_service_and_holds_no_database_link() {
    let (pg, running, seeded) = fixture().await;
    let billing = BillingStub::start().await;
    price(&pg, "metrics-test").await;
    inference_call(
        &pg,
        &seeded,
        "metrics-test",
        None,
        None,
        1000,
        500,
        "other",
        Utc::now(),
    )
    .await;
    let today = Utc::now().date_naive();
    let period = json!({"since": today, "until": today});

    // The service agrees with conveyor's own ledger: 1000 x $1 + 500 x $2 per million = $0.002.
    billing.answer(Some(0.002));
    let (status, read) = billing_rollup(&running, &period).await;
    assert_eq!(status, 200, "{read}");
    let (status, matched) = running
        .invoke(
            "metrics.reconcile",
            TOKEN,
            json!({"period_start": today, "period_end": today, "billing_rollup": output(&read)}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{matched}");
    let matched = output(&matched);
    assert_eq!(matched["state"], "matched", "{matched}");
    assert_eq!(matched["billing_usd"], 0.002, "{matched}");

    // The service changes its answer and nothing else changes: the verdict changes with it.
    billing.answer(Some(0.003));
    let (status, read) = billing_rollup(&running, &period).await;
    assert_eq!(status, 200, "{read}");
    let (status, differs) = running
        .invoke(
            "metrics.reconcile",
            TOKEN,
            json!({"period_start": today, "period_end": today, "billing_rollup": output(&read)}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{differs}");
    assert!(
        differs
            .to_string()
            .contains("the totals differ (conveyor 0.002, billing 0.003)"),
        "{differs}"
    );

    // The service is down: there is no other source to fall back on, and no zero.
    billing.answer(None);
    let (status, down) = billing_rollup(&running, &period).await;
    // The address is process-wide: a test after this one in the same process must not see it.
    support::unset_env("CONVEYOR_EXTERNAL_BILLING_SHIM_URL");
    assert_eq!(status, 502, "{down}");
    let (status, unavailable) = running
        .invoke(
            "metrics.reconcile",
            TOKEN,
            json!({"period_start": today, "period_end": today, "billing_error": down.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{unavailable}");
    let unavailable = output(&unavailable);
    assert_eq!(unavailable["state"], "unavailable", "{unavailable}");
    assert!(unavailable["billing_usd"].is_null(), "{unavailable}");

    // One request per roll-up, each for the period asked; reconciling sent none of its own.
    assert_eq!(billing.requests(), vec![period; 3]);

    let links = links_to_other_databases(&pg).await;
    assert!(links.is_empty(), "{links:?}");
    // The control: the same query sees a link once there is one.
    sqlx::raw_sql(
        "CREATE EXTENSION postgres_fdw;
         CREATE SERVER planted_billing FOREIGN DATA WRAPPER postgres_fdw",
    )
    .execute(&pg.super_pool)
    .await
    .expect("plant a link to another database");
    assert_eq!(
        links_to_other_databases(&pg).await,
        ["postgres_fdw", "planted_billing"]
    );
}

// ── P7 — velocity and predictability (SAFe 6.0 conformance, issue #1595) ────────────────

/// A tranche (the ART) under its programme.
async fn tranche(
    pg: &support::Pg,
    seeded: &support::Seeded,
    programme: Uuid,
    number: i32,
    name: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(number)
    .bind(name)
    .fetch_one(&pg.super_pool)
    .await
    .expect("tranche")
}

/// A persistent team.
async fn team(pg: &support::Pg, seeded: &support::Seeded, key: &str, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id")
        .bind(seeded.tenant_id)
        .bind(key)
        .bind(name)
        .fetch_one(&pg.super_pool)
        .await
        .expect("team")
}

/// The tranche ↔ team membership.
async fn join_team(pg: &support::Pg, seeded: &support::Seeded, tranche: Uuid, team: Uuid) {
    sqlx::query("INSERT INTO tranche_team (tenant_id, tranche_id, team_id) VALUES ($1, $2, $3)")
        .bind(seeded.tenant_id)
        .bind(tranche)
        .bind(team)
        .execute(&pg.super_pool)
        .await
        .expect("tranche team");
}

/// A feature in the tranche, owned by the team.
async fn feature(
    pg: &support::Pg,
    seeded: &support::Seeded,
    tranche: Uuid,
    team: Uuid,
    key: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO feature (tenant_id, tranche_id, team_id, key, name)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(team)
    .bind(key)
    .bind(format!("Feature {key}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("feature")
}

/// A project with its board and the four kind lists, created through the action so the board
/// seed applies; returns the project, the board and the lists by kind.
async fn project_board(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    title: &str,
) -> (Uuid, Uuid, HashMap<String, Uuid>) {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": title, "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let project_id: Uuid = output(&body)["id"]
        .as_str()
        .expect("project id")
        .parse()
        .expect("uuid");
    let board: Uuid = sqlx::query_scalar("SELECT id FROM board WHERE project_id = $1")
        .bind(project_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("board");
    let mut lists: HashMap<String, Uuid> = HashMap::new();
    for (kind, id) in
        sqlx::query_as::<_, (String, Uuid)>("SELECT kind, id FROM list WHERE board_id = $1")
            .bind(board)
            .fetch_all(&pg.super_pool)
            .await
            .expect("lists")
    {
        lists.insert(kind, id);
    }
    for (kind, name, pos) in [
        ("intake", "Intake", 0.0),
        ("active", "Active", 1.0),
        ("waiting", "Waiting", 2.0),
        ("done", "Done", 3.0),
    ] {
        if !lists.contains_key(kind) {
            let id: Uuid = sqlx::query_scalar(
                "INSERT INTO list (tenant_id, board_id, name, position, kind)
                 VALUES ($1, $2, $3, $4, $5) RETURNING id",
            )
            .bind(seeded.tenant_id)
            .bind(board)
            .bind(name)
            .bind(pos)
            .bind(kind)
            .fetch_one(&pg.super_pool)
            .await
            .expect("list");
            lists.insert(kind.to_owned(), id);
        }
    }
    (project_id, board, lists)
}

/// A card on the board's list, optionally linked to a feature.
async fn card(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: Uuid,
    list: Uuid,
    name: &str,
    feature: Option<Uuid>,
    created_at: chrono::DateTime<Utc>,
) -> Uuid {
    let card_type: Uuid =
        sqlx::query_scalar("SELECT id FROM card_type WHERE tenant_id = $1 LIMIT 1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("card type");
    sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position,
                           feature_id, created_at)
         VALUES ($1, $2, $3, $4, $5, 0, $6, $7) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(name)
    .bind(feature)
    .bind(created_at)
    .fetch_one(&pg.super_pool)
    .await
    .expect("card")
}

/// One `card.moved` event on the card.
async fn card_moved(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: Uuid,
    card: Uuid,
    from: Uuid,
    to: Uuid,
    at: chrono::DateTime<Utc>,
) {
    sqlx::query(
        "INSERT INTO event
            (tenant_id, topic, type, aggregate_type, aggregate_id, payload, created_at)
         VALUES ($1, $2, 'card.moved', 'card', $3, $4, $5)",
    )
    .bind(seeded.tenant_id)
    .bind(format!("board:{board}"))
    .bind(card)
    .bind(json!({"to_list_id": to.to_string(), "from_list_id": from.to_string()}))
    .bind(at)
    .execute(&pg.super_pool)
    .await
    .expect("event");
}

/// The flow figures for one filter.
async fn flow(running: &support::Running, filter: Value) -> Value {
    let (status, body) = running
        .invoke("metrics.flow", TOKEN, filter, None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body).clone()
}

#[tokio::test]
async fn predictability_and_team_flow() {
    let (pg, running, seeded) = fixture().await;
    let programme_id = programme(&pg, &seeded).await;
    let art = tranche(&pg, &seeded, programme_id, 1, "ART One").await;
    let stream_a = team(&pg, &seeded, "stream-a", "Stream A").await;
    let stream_b = team(&pg, &seeded, "stream-b", "Stream B").await;
    let stream_c = team(&pg, &seeded, "stream-c", "Stream C").await;
    join_team(&pg, &seeded, art, stream_a).await;
    join_team(&pg, &seeded, art, stream_b).await;
    join_team(&pg, &seeded, art, stream_c).await;

    let pi_one: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence
            (tenant_id, programme_id, kind, period, tranche_id, starts_on, ends_on)
         VALUES ($1, $2, 'pi', 'PI 1', $3, '2026-01-05', '2026-01-16') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .bind(art)
    .fetch_one(&pg.super_pool)
    .await
    .expect("PI 1");
    let pi_two: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence
            (tenant_id, programme_id, kind, period, tranche_id, starts_on, ends_on)
         VALUES ($1, $2, 'pi', 'PI 2', $3, '2026-01-19', '2026-01-30') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .bind(art)
    .fetch_one(&pg.super_pool)
    .await
    .expect("PI 2");
    // PI 1 carries two measured objectives and one committed but unmeasured one: the
    // attainment denominator is the MEASURED planned value only (150), never all 250.
    for (team_id, key, planned, actual) in [
        (stream_a, "obj-a", 100, Some(80)),
        (stream_b, "obj-b", 50, Some(40)),
        (stream_c, "obj-c", 100, None),
    ] {
        sqlx::query(
            "INSERT INTO pi_objective
                (tenant_id, cadence_id, team_id, key, name, planned_value, actual_value, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7, 'done')",
        )
        .bind(seeded.tenant_id)
        .bind(pi_one)
        .bind(team_id)
        .bind(key)
        .bind(format!("Objective {key}"))
        .bind(planned)
        .bind(actual)
        .execute(&pg.super_pool)
        .await
        .expect("objective");
    }

    let (status, body) = running
        .invoke(
            "metrics.predictability",
            TOKEN,
            json!({"tranche_id": art}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    let pis = out["pis"].as_array().expect("pis");
    assert_eq!(pis.len(), 2, "both PIs in the tranche: {out}");
    let first = &pis[0];
    assert_eq!(first["cadence_id"], json!(pi_one.to_string()), "{out}");
    assert_eq!(first["objective_count"], 3, "{out}");
    assert_eq!(first["measured_objective_count"], 2, "{out}");
    assert_eq!(first["planned_value"], 250, "{out}");
    assert_eq!(first["actual_value"], 120, "{out}");
    let attainment = first["attainment"].as_f64().expect("attainment");
    assert!(
        (attainment - 120.0 / 150.0).abs() < 1e-9,
        "actual over the MEASURED planned value (150, not the committed 250): {out}"
    );
    let teams = first["teams"].as_array().expect("teams");
    assert_eq!(teams.len(), 3, "the three committed teams: {out}");
    assert_eq!(teams[0]["team_key"], "stream-a", "{out}");
    assert_eq!(teams[0]["planned_value"], 100, "{out}");
    assert_eq!(teams[0]["actual_value"], 80, "{out}");
    assert_eq!(teams[1]["team_key"], "stream-b", "{out}");
    let team_attainment = teams[1]["attainment"].as_f64().expect("team attainment");
    assert!(
        (team_attainment - 0.8).abs() < 1e-9,
        "team actual over planned: {out}"
    );
    assert_eq!(teams[2]["team_key"], "stream-c", "{out}");
    assert_eq!(teams[2]["planned_value"], 100, "{out}");
    assert!(
        teams[2]["actual_value"].is_null(),
        "an unmeasured team has no actual value, never zero: {out}"
    );
    assert!(
        teams[2]["attainment"].is_null(),
        "an unmeasured team has no denominator, never zero: {out}"
    );
    let second = &pis[1];
    assert_eq!(second["cadence_id"], json!(pi_two.to_string()), "{out}");
    assert_eq!(second["objective_count"], 0, "{out}");
    assert!(
        second["planned_value"].is_null(),
        "a PI with no objective has no planned total, never zero: {out}"
    );
    assert!(
        second["actual_value"].is_null(),
        "a PI with no objective has no actual total, never zero: {out}"
    );
    assert!(
        second["attainment"].is_null(),
        "a PI with no denominator has null attainment, never zero: {out}"
    );

    // The same read narrowed to the empty PI reports the same nulls, not an empty answer.
    let (status, body) = running
        .invoke(
            "metrics.predictability",
            TOKEN,
            json!({"cadence_id": pi_two}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["pis"].as_array().map(Vec::len), Some(1), "{out}");
    assert!(out["pis"][0]["attainment"].is_null(), "{out}");
}

#[tokio::test]
async fn flow_filters_by_team_and_tranche() {
    let (pg, running, seeded) = fixture().await;
    let programme_id = programme(&pg, &seeded).await;
    let art_a = tranche(&pg, &seeded, programme_id, 1, "ART A").await;
    let art_b = tranche(&pg, &seeded, programme_id, 2, "ART B").await;
    let stream_a = team(&pg, &seeded, "stream-a", "Stream A").await;
    let stream_b = team(&pg, &seeded, "stream-b", "Stream B").await;
    join_team(&pg, &seeded, art_a, stream_a).await;
    join_team(&pg, &seeded, art_b, stream_b).await;
    let feature_a = feature(&pg, &seeded, art_a, stream_a, "feat-a").await;
    let feature_b = feature(&pg, &seeded, art_b, stream_b, "feat-b").await;

    let (project_a, board_a, lists_a) = project_board(&pg, &running, &seeded, "Flow ART A").await;
    let (project_b, board_b, lists_b) = project_board(&pg, &running, &seeded, "Flow ART B").await;
    for (project, art) in [(project_a, art_a), (project_b, art_b)] {
        sqlx::query("UPDATE project SET tranche_id = $1 WHERE id = $2")
            .bind(art)
            .bind(project)
            .execute(&pg.super_pool)
            .await
            .expect("project tranche");
    }

    let now = Utc::now();
    let created = now - ChronoDuration::minutes(120);
    let active = now - ChronoDuration::minutes(90);
    let done = now - ChronoDuration::minutes(60);
    let done_a = card(
        &pg,
        &seeded,
        board_a,
        lists_a["intake"],
        "done in ART A",
        Some(feature_a),
        created,
    )
    .await;
    card_moved(
        &pg,
        &seeded,
        board_a,
        done_a,
        lists_a["intake"],
        lists_a["active"],
        active,
    )
    .await;
    card_moved(
        &pg,
        &seeded,
        board_a,
        done_a,
        lists_a["active"],
        lists_a["done"],
        done,
    )
    .await;
    let _wip_a = card(
        &pg,
        &seeded,
        board_a,
        lists_a["active"],
        "wip in ART A",
        Some(feature_a),
        created,
    )
    .await;
    let done_b = card(
        &pg,
        &seeded,
        board_b,
        lists_b["intake"],
        "done in ART B",
        Some(feature_b),
        created,
    )
    .await;
    card_moved(
        &pg,
        &seeded,
        board_b,
        done_b,
        lists_b["intake"],
        lists_b["active"],
        active,
    )
    .await;
    card_moved(
        &pg,
        &seeded,
        board_b,
        done_b,
        lists_b["active"],
        lists_b["done"],
        done,
    )
    .await;

    let all = flow(&running, json!({})).await;
    assert_eq!(all["throughput"], 2, "both cards reached done: {all}");
    assert_eq!(all["wip"], 1, "one card sits in an active list: {all}");

    let by_art_a = flow(&running, json!({"tranche_id": art_a})).await;
    assert_eq!(by_art_a["throughput"], 1, "{by_art_a}");
    assert_eq!(by_art_a["wip"], 1, "{by_art_a}");
    let by_art_b = flow(&running, json!({"tranche_id": art_b})).await;
    assert_eq!(by_art_b["throughput"], 1, "{by_art_b}");
    assert_eq!(by_art_b["wip"], 0, "{by_art_b}");

    let by_team_a = flow(&running, json!({"team_id": stream_a})).await;
    assert_eq!(by_team_a["throughput"], 1, "{by_team_a}");
    assert_eq!(by_team_a["wip"], 1, "{by_team_a}");
    let by_team_b = flow(&running, json!({"team_id": stream_b})).await;
    assert_eq!(by_team_b["throughput"], 1, "{by_team_b}");
    assert_eq!(by_team_b["wip"], 0, "{by_team_b}");

    let crossed = flow(&running, json!({"tranche_id": art_a, "team_id": stream_b})).await;
    assert_eq!(
        crossed["throughput"], 0,
        "no card crosses the pair: {crossed}"
    );
    assert_eq!(crossed["wip"], 0, "{crossed}");

    let by_programme = flow(&running, json!({"programme_id": programme_id})).await;
    assert_eq!(by_programme["throughput"], 2, "{by_programme}");
    assert_eq!(by_programme["wip"], 1, "{by_programme}");
}

/// @verify=PBF-20.2 — AS-20 svc-20.2: a threshold change without measured evidence is refused
/// and the stored threshold is unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_threshold_update_without_measured_evidence_is_refused() {
    let (pg, running, seeded) = fixture().await;
    // A stored C1 threshold exists, but the tenant has no decided approvals or measured
    // evidence in the window.
    sqlx::query(
        "INSERT INTO metric_threshold (tenant_id, level, version, metrics, note)
         VALUES ($1, 'C1', 1, '{\"approvals.approval_rate\": 0.8}'::jsonb, 'baseline')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed the C1 threshold");

    let (status, body) = running
        .invoke(
            "metrics.threshold_update",
            TOKEN,
            json!({"level": "C1", "metrics": {"approvals.approval_rate": 0.9}}),
            None,
            None,
            None,
        )
        .await;
    assert!(
        status >= 400,
        "a threshold change without measured evidence is refused: {status} {body}"
    );
    assert_eq!(body["type"], "threshold_unmeasured", "{body}");

    let stored: (i64, Value) = sqlx::query_as(
        "SELECT version, metrics FROM metric_threshold
          WHERE tenant_id = $1 AND level = 'C1'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the stored threshold");
    assert_eq!(stored.0, 1, "no new threshold version was inserted");
    assert_eq!(
        stored.1,
        json!({"approvals.approval_rate": 0.8}),
        "the stored threshold is unchanged"
    );
}

/// `metrics.threshold_update` refused for want of measured evidence of `metric`.
async fn unmeasured(running: &support::Running, level: &str, metrics: Value, metric: &str) {
    let (status, body) = running
        .invoke(
            "metrics.threshold_update",
            TOKEN,
            json!({"level": level, "metrics": metrics}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{metrics}: {body}");
    assert_eq!(body["type"], "threshold_unmeasured", "{body}");
    assert!(body.to_string().contains(metric), "names {metric}: {body}");
}

/// Store a level's first version directly: a level configured while its evidence existed.
async fn recorded_threshold(
    pg: &support::Pg,
    seeded: &support::Seeded,
    level: &str,
    metrics: &Value,
) {
    sqlx::query(
        "INSERT INTO metric_threshold (tenant_id, level, version, metrics) VALUES ($1, $2, 1, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(level)
    .bind(metrics)
    .execute(&pg.super_pool)
    .await
    .expect("record the first threshold version");
}

/// Wait until a backend in this test database is blocked on a lock.
async fn wait_for_lock_waiter(pg: &support::Pg) {
    for _ in 0..500 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*)::bigint
               FROM pg_stat_activity
              WHERE datname = current_database()
                AND pid <> pg_backend_pid()
                AND wait_event_type = 'Lock'",
        )
        .fetch_one(&pg.super_pool)
        .await
        .expect("read pg_stat_activity");
        if waiting > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the threshold update never blocked on the other writer");
}

/// The stored versions of one level, oldest first.
async fn stored_thresholds(
    pg: &support::Pg,
    seeded: &support::Seeded,
    level: &str,
) -> Vec<(i64, Value)> {
    sqlx::query_as(
        "SELECT version, metrics FROM metric_threshold
          WHERE tenant_id = $1 AND level = $2 ORDER BY version",
    )
    .bind(seeded.tenant_id)
    .bind(level)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the stored thresholds")
}

/// Measured evidence is enough to change a minimum, whichever side of the figure it lands on.
/// A change made in two steps therefore reaches nothing that the direct change does not.
// @verify=T11-SVC20.2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_measured_threshold_may_move_to_either_side_of_its_figure() {
    let (pg, running, seeded) = fixture().await;
    for _ in 0..5 {
        approval(&pg, &seeded, "quality_gate", false, true).await;
    }
    threshold(&running, "C1", json!({"approvals.approval_rate": 0.8})).await;
    threshold(&running, "C2", json!({"approvals.approval_rate": 0.8})).await;

    // Every approval passed (1.0): the raise to 0.9 stays below the figure.
    let direct = threshold(&running, "C1", json!({"approvals.approval_rate": 0.9})).await;
    assert_eq!(direct["version"], 2, "{direct}");
    threshold(&running, "C2", json!({"approvals.approval_rate": 1.5})).await;
    let detour = threshold(&running, "C2", json!({"approvals.approval_rate": 0.9})).await;
    assert_eq!(detour["metrics"], direct["metrics"], "{detour}");

    // One rejection measures 0.833: a minimum above the figure is a target, not an error.
    approval(&pg, &seeded, "quality_gate", true, true).await;
    let above = threshold(&running, "C1", json!({"approvals.approval_rate": 0.95})).await;
    assert_eq!(above["version"], 3, "{above}");
}

/// Dropping a metric changes the level, so it needs the same evidence as moving its minimum.
// @verify=T11-SVC20.2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_metric_leaves_a_level_only_while_it_is_measured() {
    let (pg, running, seeded) = fixture().await;
    let recorded = json!({"approvals.approval_rate": 0.8});
    recorded_threshold(&pg, &seeded, "C1", &recorded).await;

    // Nothing was decided: neither the removal nor a raise that would prepare it is accepted.
    for change in [
        json!({"runs.total": 0}),
        json!({"approvals.approval_rate": 1.5}),
    ] {
        unmeasured(&running, "C1", change, "approvals.approval_rate").await;
    }
    assert_eq!(
        stored_thresholds(&pg, &seeded, "C1").await,
        vec![(1, recorded)]
    );

    approval(&pg, &seeded, "quality_gate", false, true).await;
    let removed = threshold(&running, "C1", json!({"runs.total": 0})).await;
    assert_eq!(removed["version"], 2, "{removed}");
    assert_eq!(removed["metrics"], json!({"runs.total": 0.0}), "{removed}");
}

/// A minimum that stays as recorded needs no evidence, so the level's other metrics stay
/// editable.
// @verify=T11-SVC20.2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unchanged_unmeasured_minimum_does_not_block_the_other_metrics() {
    let (pg, running, seeded) = fixture().await;
    recorded_threshold(
        &pg,
        &seeded,
        "C1",
        &json!({"approvals.approval_rate": 0.8, "runs.total": 0}),
    )
    .await;

    let edited = threshold(
        &running,
        "C1",
        json!({"approvals.approval_rate": 0.8, "runs.total": 2}),
    )
    .await;
    assert_eq!(edited["version"], 2, "{edited}");
    // An added metric has no recorded minimum to keep, so it needs evidence.
    unmeasured(
        &running,
        "C1",
        json!({"approvals.approval_rate": 0.8, "runs.total": 2, "approvals.decided": 1}),
        "approvals.decided",
    )
    .await;
    assert_eq!(stored_thresholds(&pg, &seeded, "C1").await.len(), 2);
}

/// Retiring every benefit profile takes the benefits evidence away without freezing the level.
// @verify=T11-SVC20.2.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_level_with_retired_benefits_keeps_them_until_a_profile_is_live_again() {
    let (pg, running, seeded) = fixture().await;
    let owner = programme(&pg, &seeded).await;
    let target = Some(json!({"value": 1}));
    benefit(&pg, &seeded, owner, "B1", None, target.clone()).await;
    threshold(
        &running,
        "C3",
        json!({"benefits.planned": 1, "runs.total": 0}),
    )
    .await;
    sqlx::query("UPDATE benefit_profile SET status = 'retired' WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("retire the benefit profile");

    let kept = threshold(
        &running,
        "C3",
        json!({"benefits.planned": 1, "runs.total": 2}),
    )
    .await;
    assert_eq!(kept["version"], 2, "{kept}");
    for change in [
        json!({"runs.total": 2}),
        json!({"benefits.planned": 2, "runs.total": 2}),
    ] {
        unmeasured(&running, "C3", change, "benefits.planned").await;
    }

    benefit(&pg, &seeded, owner, "B2", None, target).await;
    let removed = threshold(&running, "C3", json!({"runs.total": 2})).await;
    assert_eq!(removed["version"], 3, "{removed}");
}

/// Another tenant's approvals and benefits are no evidence for this tenant's thresholds.
// @verify=T11-SVC20.2.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_tenants_evidence_does_not_carry_a_threshold_change() {
    let (pg, running, seeded) = fixture().await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    approval(&pg, &other, "quality_gate", false, true).await;
    let foreign = programme(&pg, &other).await;
    benefit(&pg, &other, foreign, "B1", None, Some(json!({"value": 1}))).await;
    let recorded = json!({"approvals.approval_rate": 0.8, "benefits.planned": 1});
    recorded_threshold(&pg, &seeded, "C1", &recorded).await;

    for (change, metric) in [
        (
            json!({"approvals.approval_rate": 0.9, "benefits.planned": 1}),
            "approvals.approval_rate",
        ),
        (
            json!({"approvals.approval_rate": 0.8, "benefits.planned": 2}),
            "benefits.planned",
        ),
    ] {
        unmeasured(&running, "C1", change, metric).await;
    }
    // A first version has no recorded minimum either: every proposed metric needs evidence.
    unmeasured(
        &running,
        "C2",
        json!({"approvals.decided": 1}),
        "approvals.decided",
    )
    .await;
    assert_eq!(
        stored_thresholds(&pg, &seeded, "C1").await,
        vec![(1, recorded)]
    );
    assert!(stored_thresholds(&pg, &seeded, "C2").await.is_empty());
}

/// Two writers judged against the same version: the second is refused, whether it meets the
/// other's row while that is still uncommitted or only after it has committed.
// @verify=T11-SVC20.2.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_threshold_update_that_lost_to_another_writer_is_refused() {
    let (pg, running, seeded) = fixture().await;
    for (level, hold) in [
        // The update waits on the other writer's unique (tenant, level, version) row.
        ("C1", "SELECT 1"),
        // The update waits before its insert starts, so it would number itself after the other.
        (
            "C2",
            "LOCK TABLE metric_threshold IN SHARE ROW EXCLUSIVE MODE",
        ),
    ] {
        recorded_threshold(&pg, &seeded, level, &json!({"runs.total": 0})).await;
        let mut other = pg.super_pool.begin().await.expect("the other writer");
        sqlx::query(hold).execute(&mut *other).await.expect("hold");
        sqlx::query(
            "INSERT INTO metric_threshold (tenant_id, level, version, metrics)
             VALUES ($1, $2, 2, '{\"runs.total\": 5}'::jsonb)",
        )
        .bind(seeded.tenant_id)
        .bind(level)
        .execute(&mut *other)
        .await
        .expect("the other writer's version");

        let ((status, body), ()) = tokio::join!(
            running.invoke(
                "metrics.threshold_update",
                TOKEN,
                json!({"level": level, "metrics": {"runs.total": 7}}),
                None,
                None,
                None,
            ),
            async {
                wait_for_lock_waiter(&pg).await;
                other.commit().await.expect("commit the other writer");
            }
        );
        assert_eq!(status, 409, "{level}: {body}");
        assert_eq!(
            body["type"], "threshold_version_conflict",
            "{level}: {body}"
        );
        assert_eq!(
            stored_thresholds(&pg, &seeded, level).await,
            vec![(1, json!({"runs.total": 0})), (2, json!({"runs.total": 5}))],
            "{level}: only the other writer's version was added"
        );
    }
}

/// With nothing decided there is no approval rate: the evidence leaves it out instead of
/// reporting 0.0, and a level that names it is not met, even at a minimum of zero.
// @verify=T11-SVC20.2.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rate_over_no_decisions_is_missing_from_the_evidence() {
    let (pg, running, seeded) = fixture().await;
    recorded_threshold(&pg, &seeded, "C0", &json!({"approvals.approval_rate": 0})).await;

    let undecided = maturity(&running).await;
    let evidence = &undecided["evidence"];
    assert_eq!(evidence["approvals.decided"], 0.0, "{undecided}");
    for rate in ["approvals.approval_rate", "approvals.evidence_completeness"] {
        assert!(evidence.get(rate).is_none(), "{rate}: {undecided}");
    }
    assert!(undecided["level"].is_null(), "{undecided}");
    assert_eq!(
        undecided["levels"][0]["unmet"],
        json!(["approvals.approval_rate"]),
        "{undecided}"
    );

    // One rejection measures a real 0.0.
    approval(&pg, &seeded, "quality_gate", true, true).await;
    let decided = maturity(&running).await;
    assert_eq!(
        decided["evidence"]["approvals.approval_rate"], 0.0,
        "{decided}"
    );
    assert_eq!(decided["level"], "C0", "{decided}");
}

/// Record `minimums` while they are measured, take the evidence away, and send them back twice:
/// as first written, and as the action returned them.
async fn unmeasured_minimums_are_kept(minimums: &[(&str, f64)]) {
    let (pg, running, seeded) = fixture().await;
    approval(&pg, &seeded, "quality_gate", false, true).await;
    let with_runs = |metrics: &Value, runs: i64| {
        let mut metrics = metrics.clone();
        metrics["runs.total"] = json!(runs);
        metrics
    };
    let written: Value = minimums
        .iter()
        .map(|(name, minimum)| ((*name).to_owned(), json!(minimum)))
        .collect::<serde_json::Map<_, _>>()
        .into();
    threshold(&running, "C1", with_runs(&written, 0)).await;
    sqlx::query("DELETE FROM approval WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("take the evidence away");

    let resent = threshold(&running, "C1", with_runs(&written, 1)).await;
    assert_eq!(resent["version"], 2, "{resent}");
    let returned = threshold(&running, "C1", with_runs(&resent["metrics"], 2)).await;
    assert_eq!(returned["version"], 3, "{returned}");
    // The minimums are still unmeasured: a real change is refused.
    let (name, minimum) = minimums[0];
    let mut changed = with_runs(&written, 3);
    changed[name] = json!(minimum * 1.000_001);
    unmeasured(&running, "C1", changed, name).await;
}

/// A minimum with many decimals is unchanged after it was stored and read back.
// @verify=T11-SVC20.2.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_minimum_with_many_decimals_is_unchanged_after_storage() {
    unmeasured_minimums_are_kept(&[
        ("approvals.approval_rate", 0.1 + 0.2),
        ("approvals.evidence_completeness", 0.12345678901234568),
        ("approvals.decided", 31.245270191439438),
        ("approvals.approved", 121.48791951161945),
        ("approvals.rejected", 100.78399658203125),
    ])
    .await;
}

/// The JSON reader may be one unit in the last place off below 1e-6; that is no change either.
// @verify=T11-SVC20.2.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_very_small_minimum_is_unchanged_after_storage() {
    unmeasured_minimums_are_kept(&[
        ("approvals.approval_rate", 7.610019612995304e-10),
        ("approvals.evidence_completeness", 1.6058273087420243e-7),
        ("approvals.decided", 4.5744574500497316e-8),
        ("approvals.approved", 3.92710649531008e-11),
        ("approvals.rejected", 6.7313474405249264e-9),
    ])
    .await;
}

/// No threshold row means no configured level: the ladder has no value in code to fall back on,
/// and another tenant's rows are not a default. The first row the tenant writes takes effect.
// @verify=T11-RQ10.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tenant_without_threshold_rows_has_no_level_until_it_writes_one() {
    let (pg, running, seeded) = fixture().await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    sqlx::query(
        "INSERT INTO metric_threshold (tenant_id, level, version, metrics)
         VALUES ($1, 'C0', 1, '{\"runs.total\": 0}'::jsonb)",
    )
    .bind(other.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the other tenant's threshold");

    let (status, configured) = running
        .invoke("metrics.threshold_get", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{configured}");
    assert_eq!(output(&configured)["levels"], json!([]), "{configured}");

    let unconfigured = maturity(&running).await;
    assert!(unconfigured["level"].is_null(), "{unconfigured}");
    assert!(
        unconfigured["threshold_version"].is_null(),
        "{unconfigured}"
    );
    assert_eq!(unconfigured["levels"], json!([]), "{unconfigured}");
    assert_eq!(
        unconfigured["evidence"]["runs.total"], 0.0,
        "{unconfigured}"
    );
    assert!(
        stored_thresholds(&pg, &seeded, "C0").await.is_empty(),
        "a read configures nothing"
    );

    threshold(&running, "C0", json!({"runs.total": 0})).await;
    let configured = maturity(&running).await;
    assert_eq!(configured["level"], "C0", "{configured}");
    assert_eq!(configured["threshold_version"], 1, "{configured}");
}

/// Default thresholds for these tests. The values are invented here; the platform document
/// ships none until they are calibrated.
fn test_defaults() -> Vec<conveyor_store::seed_thresholds::DefaultThreshold> {
    conveyor_store::seed_thresholds::parse_thresholds(
        &json!({"version": 1, "levels": [
            {"level": "C0", "metrics": {"runs.total": 0}, "source": "test calibration"},
            {"level": "C1", "metrics": {"runs.total": 2, "approvals.approval_rate": 0.5},
             "source": "test calibration"},
        ]})
        .to_string(),
    )
    .expect("usable defaults")
}

/// Install [`test_defaults`] for one tenant and return the number of rows created.
async fn install_defaults(pg: &support::Pg, seeded: &support::Seeded) -> usize {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope");
    let created = conveyor_store::seed_thresholds::seed_thresholds_tx(
        &mut tx,
        seeded.tenant,
        &test_defaults(),
    )
    .await
    .expect("install the defaults");
    tx.commit().await.expect("commit");
    created
}

/// A tenant that receives its catalogue starts with the platform default as its own stored
/// version 1: both reads name it, no other tenant gets it, and a second install adds nothing.
// @verify=T11-RQ10.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_tenant_starts_with_the_platform_default_thresholds() {
    let (pg, running, seeded) = fixture().await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    for round in ["first", "second"] {
        conveyor_store::seed::install_tenant_catalogue_with(
            &pg.owner,
            seeded.tenant,
            &test_defaults(),
        )
        .await
        .unwrap_or_else(|error| panic!("{round} install: {error}"));
        assert_eq!(
            stored_thresholds(&pg, &seeded, "C0").await,
            vec![(1, json!({"runs.total": 0.0}))],
            "{round} install"
        );
        assert_eq!(
            stored_thresholds(&pg, &seeded, "C1").await,
            vec![(
                1,
                json!({"runs.total": 2.0, "approvals.approval_rate": 0.5})
            )],
            "{round} install"
        );
    }
    assert!(stored_thresholds(&pg, &other, "C0").await.is_empty());

    let (status, configured) = running
        .invoke("metrics.threshold_get", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{configured}");
    let levels = output(&configured)["levels"].as_array().expect("levels");
    assert_eq!(levels.len(), 2, "{configured}");
    for level in levels {
        assert_eq!(level["version"], 1, "{configured}");
        assert_eq!(
            level["note"], "platform default: test calibration",
            "a default names itself and its source: {configured}"
        );
    }
    let computed = maturity(&running).await;
    assert_eq!(computed["level"], "C0", "{computed}");
    assert_eq!(computed["threshold_version"], 1, "{computed}");
}

/// The evidence rule holds from the first change after a default: a minimum without a
/// measurement can be kept, but not added, changed or removed, and installing again does not
/// bring an older value back.
// @verify=T11-RQ10.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_platform_default_is_no_way_around_the_evidence_rule() {
    let (pg, running, seeded) = fixture().await;
    assert_eq!(install_defaults(&pg, &seeded).await, 2);

    let rate = "approvals.approval_rate";
    for changed in [
        json!({"runs.total": 2, rate: 0.4}),
        json!({"runs.total": 2, rate: 0.6}),
        json!({"runs.total": 2}),
    ] {
        unmeasured(&running, "C1", changed, rate).await;
    }
    unmeasured(
        &running,
        "C1",
        json!({"runs.total": 2, rate: 0.5, "approvals.decided": 1}),
        "approvals.decided",
    )
    .await;
    assert_eq!(stored_thresholds(&pg, &seeded, "C1").await.len(), 1);

    let kept = threshold(&running, "C1", json!({"runs.total": 3, rate: 0.5})).await;
    assert_eq!(kept["version"], 2, "{kept}");
    assert_eq!(install_defaults(&pg, &seeded).await, 0);
    let stored = stored_thresholds(&pg, &seeded, "C1").await;
    assert_eq!(stored.len(), 2, "{stored:?}");
    assert_eq!(stored[1].1, json!({"runs.total": 3.0, rate: 0.5}));
}

/// A tenant with thresholds of its own keeps exactly those: no default replaces a value, and
/// none fills a level the tenant left out.
// @verify=T11-RQ10.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_platform_default_leaves_a_tenants_own_thresholds_alone() {
    let (pg, running, seeded) = fixture().await;
    threshold(&running, "C0", json!({"runs.total": 7})).await;
    assert_eq!(install_defaults(&pg, &seeded).await, 0);
    assert_eq!(
        stored_thresholds(&pg, &seeded, "C0").await,
        vec![(1, json!({"runs.total": 7.0}))]
    );
    assert!(stored_thresholds(&pg, &seeded, "C1").await.is_empty());
}

/// A default without a source, or one the ladder cannot use, never reaches a tenant.
// @verify=T11-RQ10.6
#[test]
fn an_unusable_platform_default_is_refused() {
    use conveyor_store::seed_thresholds::{parse_thresholds, platform_thresholds};
    platform_thresholds().expect("the shipped document is usable");

    let level = |level: &str, metrics: Value, source: &str| json!({"level": level, "metrics": metrics, "source": source});
    let runs = json!({"runs.total": 1});
    for (case, version, levels) in [
        ("no source", 1, json!([level("C0", runs.clone(), " ")])),
        ("no metric", 1, json!([level("C0", json!({}), "test")])),
        (
            "unknown metric",
            1,
            json!([level("C0", json!({"runs.invented": 1}), "test")]),
        ),
        (
            "negative minimum",
            1,
            json!([level("C0", json!({"runs.total": -1}), "test")]),
        ),
        (
            "unknown level",
            1,
            json!([level("C9", runs.clone(), "test")]),
        ),
        (
            "a level twice",
            1,
            json!([
                level("C0", runs.clone(), "test"),
                level("C0", runs.clone(), "test")
            ]),
        ),
        (
            "a level skipped",
            1,
            json!([
                level("C0", runs.clone(), "test"),
                level("C2", runs.clone(), "test")
            ]),
        ),
        (
            "unknown format",
            2,
            json!([level("C0", runs.clone(), "test")]),
        ),
    ] {
        let document = json!({"version": version, "levels": levels}).to_string();
        assert!(parse_thresholds(&document).is_err(), "{case}: {document}");
    }
}

/// The `metrics.*` and `billing.*` names a design text puts in backticks.
fn named_actions(text: &str) -> std::collections::BTreeSet<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|name| {
            (name.starts_with("metrics.") || name.starts_with("billing."))
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_' || c == '.')
        })
        .map(str::to_owned)
        .collect()
}

/// The designed action family and tables are the built ones, in both directions. AS-20 designs
/// the service's actions, the C2 design adds `metrics.data_maturity`, and the T11 model names
/// the tables.
// @verify=T11-SCOPE.1
#[tokio::test]
async fn the_metrics_design_names_the_actions_and_tables_the_code_has() {
    let service =
        include_str!("../../../docs/plans/architecture/services/AS-20-metrics-and-metering.md");
    let family: String = service
        .lines()
        .filter(|line| line.starts_with("| `metrics.") || line.starts_with("| `billing."))
        .collect::<Vec<_>>()
        .join("\n");
    let mut designed = named_actions(&family);
    assert!(!designed.is_empty(), "AS-20 has its action table");
    let data_design = include_str!("../../../docs/plans/inception/C2/02-architecture-design.md");
    designed.extend(named_actions(data_design));
    let built: std::collections::BTreeSet<String> = conveyor_actions::registry()
        .names()
        .into_iter()
        .filter(|name| name.starts_with("metrics.") || name.starts_with("billing."))
        .map(str::to_owned)
        .collect();
    assert_eq!(designed, built, "designed actions, built actions");

    let model: Value = serde_json::from_str(include_str!(
        "../../../docs/architecture/t11/models/a_psa.archimate.json"
    ))
    .expect("the T11 model");
    let mut designed_tables: Vec<&str> = model["elements"]
        .as_array()
        .expect("elements")
        .iter()
        .filter_map(|element| element["name"].as_str()?.split_whitespace().next())
        .filter(|name| name.starts_with("metric_"))
        .collect();
    designed_tables.sort_unstable();
    designed_tables.dedup();
    let pg = support::Pg::fresh().await;
    let built_tables: Vec<String> = sqlx::query_scalar(
        "SELECT tablename::text FROM pg_tables
          WHERE schemaname = 'public' AND tablename LIKE 'metric\\_%' ORDER BY tablename",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the tables");
    assert_eq!(designed_tables, built_tables, "designed, built tables");
}

/// Wait until a session of this test's own database waits for a lock, or `done` says that
/// nothing will.
async fn until_waiting(pg: &support::Pg, done: impl Fn() -> bool) {
    for _ in 0..200 {
        let waiting: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
              WHERE datname = current_database() AND wait_event_type = 'Lock')",
        )
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the waiting sessions");
        if waiting || done() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("neither waiting nor done after ten seconds");
}

/// The tenant writes its first threshold while the default install runs. The install yields as a
/// whole: the tenant keeps its own ladder, whether or not the defaults name the same level.
// @verify=T11-RQ10.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_simultaneous_first_threshold_keeps_every_default_out() {
    for level in ["C1", "C5"] {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let mut first = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scope");
        conveyor_store::metrics::insert_threshold_tx(
            &mut first,
            seeded.tenant,
            level,
            &json!({"runs.total": 7.0}),
            "the tenant's own",
            None,
        )
        .await
        .expect("the tenant's first threshold");

        let (pool, tenant) = (pg.owner.clone(), seeded.tenant);
        let install = tokio::spawn(async move {
            let mut tx = conveyor_store::begin_scoped(&pool, tenant)
                .await
                .expect("scope");
            let created = conveyor_store::seed_thresholds::seed_thresholds_tx(
                &mut tx,
                tenant,
                &test_defaults(),
            )
            .await
            .expect("install the defaults");
            tx.commit().await.expect("commit");
            created
        });
        until_waiting(&pg, || install.is_finished()).await;
        first.commit().await.expect("commit the tenant's threshold");
        assert_eq!(install.await.expect("the install"), 0, "{level}");

        let stored: Vec<(String, i64)> = sqlx::query_as(
            "SELECT level, version FROM metric_threshold WHERE tenant_id = $1 ORDER BY level",
        )
        .bind(seeded.tenant_id)
        .fetch_all(&pg.super_pool)
        .await
        .expect("read the stored thresholds");
        assert_eq!(stored, vec![(level.to_owned(), 1)], "only the tenant's own");
    }
}

/// The other order: the install is first. The tenant's write was judged against a ladder that no
/// longer exists, so it is refused as a conflict and the whole default stands; on the next try
/// the evidence rule applies to the default.
// @verify=T11-RQ10.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_first_threshold_during_the_install_does_not_change_the_defaults() {
    let (pg, running, seeded) = fixture().await;
    let mut install = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope");
    let created = conveyor_store::seed_thresholds::seed_thresholds_tx(
        &mut install,
        seeded.tenant,
        &test_defaults(),
    )
    .await
    .expect("install the defaults");
    assert_eq!(created, 2);

    let own = json!({"level": "C1", "metrics": {"runs.total": 2}});
    let ((status, refused), ()) = tokio::join!(
        running.invoke("metrics.threshold_update", TOKEN, own, None, None, None),
        async {
            until_waiting(&pg, || false).await;
            install.commit().await.expect("commit the defaults");
        }
    );
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "threshold_version_conflict", "{refused}");
    assert_eq!(stored_thresholds(&pg, &seeded, "C0").await.len(), 1);
    assert_eq!(
        stored_thresholds(&pg, &seeded, "C1").await,
        vec![(
            1,
            json!({"runs.total": 2.0, "approvals.approval_rate": 0.5})
        )]
    );
    unmeasured(
        &running,
        "C1",
        json!({"runs.total": 2}),
        "approvals.approval_rate",
    )
    .await;
}
