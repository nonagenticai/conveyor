//! conveyor#2276 — the MSP benefit track is readable as actions: `benefits.strategy`,
//! `benefits.realization_plan` and `benefits.report` over the profile, benefits-map, transition
//! and measurement rows (SPEC_V2 §8.3; ADR 0030 §3).
//!
//! `cargo test -p conveyor-actions --test benefit_track`.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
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

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_project(running: &support::Running, title: &str, programme: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": title, "project_type_code": "delivery", "programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_deliverable(running: &support::Running, project: &str) -> String {
    let (status, body) = running
        .invoke(
            "wbs.create",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "deliverable",
                "title": "The output",
                "business_value": 3,
                "time_criticality": 1,
                "risk_reduction": 1,
                "job_size": 1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// The BCM owner is a real `job_catalogue` row; §8.3 refuses a profile without one.
async fn owner_job(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'bcm', $2, 'Benefit owner') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("job")
}

async fn create_benefit(
    running: &support::Running,
    programme: &str,
    reference: &str,
    owner: Uuid,
) -> String {
    let (status_code, body) = running
        .invoke(
            "benefits.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "reference": reference,
                "description": format!("{reference} benefit"),
                "category": "delivery",
                "objectives": ["deliver the measured improvement"],
                "observable_outcome": "the measured outcome improves",
                "kpis": ["cycle time"],
                "baseline": {"value": 14},
                "target": {"value": 8},
                "measurement_method": "card and run timestamps, weekly",
                "cost": {"realization": "the existing delivery loop"},
                "capabilities": ["delivery"],
                "preconditions": ["the delivery loop keeps running"],
                "risks": ["the measurement stops"],
                "owner_job_id": owner,
                "benefit_owner_job_id": owner,
                "operational_area": "delivery",
                "status": "draft",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status_code, 201, "{body}");
    text(output(&body), "id")
}

async fn baseline(running: &support::Running, benefit: &str, actual: f64) -> u16 {
    let (status, body) = running
        .invoke(
            "benefits.baseline",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "target_value": 8.0,
                "actual_value": actual,
                "unit": "hours",
                "method": "timestamps, weekly",
                "measured_at": "2026-12-01T00:00:00Z",
                "evidence": ["docs/evidence/benefit-baseline.md", "docs/evidence/benefit-method.md"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    status
}

/// @verify=BEN.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_strategy_reads_the_programmes_benefit_map() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Benefit strategy").await;
    let project = create_project(&running, "Strategy delivery", &programme).await;
    let output_node = create_deliverable(&running, &project).await;
    let owner = owner_job(&pg, &seeded).await;
    let benefit = create_benefit(&running, &programme, "B-1", owner).await;

    let (status, body) = running
        .invoke(
            "benefits.link",
            TOKEN,
            json!({
                "programme_id": programme,
                "benefit_id": benefit,
                "output_ref": output_node,
                "capability_ref": "cap.delivery",
                "operational_outcome": "releases reach operations faster",
                "strategic_objective": "SO-1 reliable delivery",
                "kind": "benefit",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "benefits.strategy",
            TOKEN,
            json!({"benefit_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let strategy = output(&body);
    assert_eq!(strategy["benefit_id"], json!(benefit), "{body}");
    let links = strategy["links"]
        .as_array()
        .expect("the benefits-map edges");
    assert_eq!(links.len(), 1, "{body}");
    assert_eq!(
        links[0]["strategic_objective"], "SO-1 reliable delivery",
        "{body}"
    );
    assert_eq!(links[0]["output_ref"], json!(output_node), "{body}");

    running.shutdown().await;
}

/// @verify=BEN.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_realization_plan_names_baseline_and_post_per_transition() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Realization plan").await;
    let owner = owner_job(&pg, &seeded).await;
    let measured = create_benefit(&running, &programme, "B-2", owner).await;
    baseline(&running, &measured, 14.0).await;
    let (status, body) = running
        .invoke(
            "benefits.transition",
            TOKEN,
            json!({"benefit_id": measured, "baseline_measured_at": "2026-12-01T00:00:00Z"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "benefits.realization_plan",
            TOKEN,
            json!({"benefit_id": measured}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let plan = output(&body);
    let transitions = plan["transitions"].as_array().expect("the transitions");
    assert_eq!(transitions.len(), 1, "{body}");
    assert_eq!(transitions[0]["baseline_state"], "measured", "{body}");
    assert_eq!(
        transitions[0]["baseline_value"].as_f64(),
        Some(14.0),
        "{body}"
    );
    assert_eq!(plan["target"]["value"].as_f64(), Some(8.0), "{body}");

    // A transition whose baseline was never measured names the missing baseline, never a zero.
    let unmeasured = create_benefit(&running, &programme, "B-3", owner).await;
    let (status, body) = running
        .invoke(
            "benefits.transition",
            TOKEN,
            json!({"benefit_id": unmeasured}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "benefits.realization_plan",
            TOKEN,
            json!({"benefit_id": unmeasured}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let transitions = output(&body)["transitions"]
        .as_array()
        .expect("the transitions");
    assert_eq!(transitions[0]["baseline_state"], "missing", "{body}");
    assert!(transitions[0]["baseline_value"].is_null(), "{body}");

    running.shutdown().await;
}

/// @verify=BEN.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_report_never_reports_an_unmeasured_benefit_as_realized() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Benefit report").await;
    let owner = owner_job(&pg, &seeded).await;
    let unmeasured = create_benefit(&running, &programme, "B-4", owner).await;
    let realized = create_benefit(&running, &programme, "B-5", owner).await;

    baseline(&running, &realized, 14.0).await;
    let (status, body) = running
        .invoke(
            "benefits.transition",
            TOKEN,
            json!({"benefit_id": realized, "enacted_at": "2026-12-01T00:00:00Z"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "benefits.measure",
            TOKEN,
            json!({
                "benefit_id": realized,
                "kind": "post",
                "target_value": 8.0,
                "actual_value": 6.0,
                "unit": "hours",
                "method": "timestamps, weekly",
                "measured_at": "2026-12-02T00:00:00Z",
                "evidence": ["docs/evidence/benefit-post.md", "docs/evidence/benefit-method.md"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "benefits.report",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["benefits"]
        .as_array()
        .expect("the report rows");
    let row = |id: &str| {
        rows.iter()
            .find(|row| row["benefit_id"] == json!(id))
            .unwrap_or_else(|| panic!("{id} is in the report: {body}"))
            .clone()
    };
    let unmeasured_row = row(&unmeasured);
    assert_eq!(unmeasured_row["is_realized"], json!(false), "{body}");
    assert!(unmeasured_row["realized"].is_null(), "{body}");
    assert!(unmeasured_row["planned"].is_null(), "{body}");
    assert_eq!(unmeasured_row["evaluation"], "unmeasured", "{body}");
    let realized_row = row(&realized);
    assert_eq!(realized_row["is_realized"], json!(true), "{body}");
    assert_eq!(realized_row["realized"].as_f64(), Some(6.0), "{body}");
    assert_eq!(realized_row["planned"].as_f64(), Some(8.0), "{body}");

    running.shutdown().await;
}
