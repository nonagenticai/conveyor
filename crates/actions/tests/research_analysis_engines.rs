//! R13-C (#3423) — the four wider analysis engines of `research.analysis_run`:
//! `diagnostic_accuracy`, `decision_tree`, `markov_cohort` and `experiment`.
//!
//! @verify=R13.3 each engine runs in-process deterministically: the result document carries the
//! expected figures and a re-run of the same spec produces the same result hash and manifest
//! hash.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    project_id: Uuid,
    document_id: Uuid,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let programme: Uuid = sqlx::query_scalar(
            "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Research programme') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed programme");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, 'research-engines', 'Research project', $2) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(programme)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed project");
        let document_id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, title, content_hash)
             VALUES ($1, 'Analysis input', $2) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind("e".repeat(64))
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed document");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            project_id,
            document_id,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }

    /// Create a spec for the method and execute it; returns (run output, result body).
    async fn run(&self, method: &str, parameters: Value) -> (Value, Value) {
        let (status, body) = self
            .invoke(
                "research.analysis_spec",
                json!({
                    "project_id": self.project_id,
                    "method": method,
                    "parameters": parameters,
                    "inputs": [{"kind": "document", "id": self.document_id}],
                }),
            )
            .await;
        assert_eq!(status, 200, "spec {method}: {body}");
        let spec_id = output(&body)["spec_id"].clone();
        let (status, body) = self
            .invoke("research.analysis_run", json!({"spec_id": spec_id}))
            .await;
        assert_eq!(status, 200, "run {method}: {body}");
        let run = output(&body).clone();
        let document_id = run["result_document_id"]
            .as_str()
            .expect("result document id")
            .to_owned();
        let text: String = sqlx::query_scalar("SELECT body FROM document WHERE id = $1")
            .bind(Uuid::parse_str(&document_id).expect("uuid"))
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("result document body");
        let result: Value = serde_json::from_str(&text).expect("result json");
        (run, result)
    }
}

fn assert_close(actual: &Value, expected: f64, label: &str) {
    let value = actual
        .as_f64()
        .unwrap_or_else(|| panic!("{label}: {actual:?}"));
    assert!(
        (value - expected).abs() < 1e-6,
        "{label}: got {value}, expected {expected}"
    );
}

/// R13.3 — diagnostic accuracy: the 2x2 counts become sensitivity, specificity, PPV, NPV,
/// likelihood ratios, accuracy and prevalence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn diagnostic_accuracy_computes_the_2x2_measures() {
    let fixture = Fixture::new().await;
    let (run, result) = fixture
        .run(
            "diagnostic_accuracy",
            json!({"tp": 40, "fp": 10, "fn": 5, "tn": 45}),
        )
        .await;
    assert_eq!(run["executor_kind"], json!("in_process"));
    assert_eq!(run["engine"], json!("conveyor-scientific"));
    assert_close(&result["sensitivity"], 40.0 / 45.0, "sensitivity");
    assert_close(&result["specificity"], 45.0 / 55.0, "specificity");
    assert_close(&result["ppv"], 40.0 / 50.0, "ppv");
    assert_close(&result["npv"], 45.0 / 50.0, "npv");
    assert_close(
        &result["positive_likelihood_ratio"],
        (40.0 / 45.0) / (1.0 - 45.0 / 55.0),
        "lr+",
    );
    assert_close(&result["accuracy"], 85.0 / 100.0, "accuracy");
    assert_close(&result["prevalence"], 45.0 / 100.0, "prevalence");
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R13.3 — experiment: a two-arm comparison produces the difference, its SE, z, p and CI, and a
/// re-run is identical.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn experiment_computes_the_two_arm_comparison_deterministically() {
    let fixture = Fixture::new().await;
    let parameters = json!({
        "control": {"n": 30, "mean": 10.0, "sd": 2.0},
        "treatment": {"n": 30, "mean": 12.0, "sd": 2.5},
    });
    let (first, result) = fixture.run("experiment", parameters.clone()).await;
    assert_eq!(first["executor_kind"], json!("in_process"));
    assert_close(&result["difference_in_means"], 2.0, "difference");
    let se = (2.5_f64.powi(2) / 30.0 + 2.0_f64.powi(2) / 30.0).sqrt();
    assert_close(&result["standard_error"], se, "standard_error");
    assert_close(&result["statistic"], 2.0 / se, "statistic");
    let p = result["p_value"].as_f64().expect("p_value");
    assert!(
        p > 0.0 && p < 0.001,
        "the 3.4-sigma difference is significant: {p}"
    );
    assert_close(
        &result["ci_lower"],
        2.0 - 1.959963984540054 * se,
        "ci_lower",
    );
    assert_close(
        &result["ci_upper"],
        2.0 + 1.959963984540054 * se,
        "ci_upper",
    );

    let (second, _) = fixture.run("experiment", parameters).await;
    assert_eq!(
        first["result_hash"], second["result_hash"],
        "the same spec produces the same result hash"
    );
    assert_eq!(
        first["manifest_hash"], second["manifest_hash"],
        "the same spec produces the same manifest hash"
    );
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R13.3 — decision tree: expected cost, expected QALY and the ICER against the first strategy.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decision_tree_computes_expected_cost_qaly_and_icer() {
    let fixture = Fixture::new().await;
    let (_run, result) = fixture
        .run(
            "decision_tree",
            json!({
                "strategies": [
                    {"name": "standard care", "branches": [
                        {"probability": 1.0, "cost": 0.0, "qaly": 0.0}
                    ]},
                    {"name": "new treatment", "branches": [
                        {"probability": 0.9, "cost": 100.0, "qaly": 0.9},
                        {"probability": 0.1, "cost": 1000.0, "qaly": 0.2}
                    ]}
                ]
            }),
        )
        .await;
    assert_eq!(result["comparator"], json!("standard care"));
    let strategies = result["strategies"].as_array().expect("strategies");
    assert_eq!(strategies.len(), 2);
    let treatment = &strategies[1];
    assert_close(&treatment["expected_cost"], 190.0, "expected_cost");
    assert_close(&treatment["expected_qaly"], 0.83, "expected_qaly");
    assert_close(&treatment["incremental_cost"], 190.0, "incremental_cost");
    assert_close(&treatment["incremental_qaly"], 0.83, "incremental_qaly");
    assert_close(&treatment["icer"], 190.0 / 0.83, "icer");
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R13.3 — Markov cohort: discounted total cost and QALYs, and the incremental figures and ICER
/// against a comparator model.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn markov_cohort_computes_totals_and_icer() {
    let fixture = Fixture::new().await;
    let (_run, result) = fixture
        .run(
            "markov_cohort",
            json!({
                "states": ["well", "dead"],
                "cycles": 2,
                "initial": {"well": 1.0, "dead": 0.0},
                "transition": [[0.9, 0.1], [0.0, 1.0]],
                "costs": {"well": 100.0, "dead": 0.0},
                "utilities": {"well": 1.0, "dead": 0.0},
                "discount_rate": 0.0,
                "cycle_length": 1.0,
                "comparator": {
                    "transition": [[0.0, 1.0], [0.0, 1.0]],
                    "costs": {"well": 100.0, "dead": 0.0},
                    "utilities": {"well": 1.0, "dead": 0.0}
                }
            }),
        )
        .await;
    assert_close(&result["total_cost"], 190.0, "total_cost");
    assert_close(&result["total_qaly"], 1.9, "total_qaly");
    assert_close(&result["comparator_total_cost"], 100.0, "comparator_cost");
    assert_close(&result["comparator_total_qaly"], 1.0, "comparator_qaly");
    assert_close(&result["incremental_cost"], 90.0, "incremental_cost");
    assert_close(&result["incremental_qaly"], 0.9, "incremental_qaly");
    assert_close(&result["icer"], 100.0, "icer");
    let _ = (&fixture.pg, &fixture.seeded);
}
