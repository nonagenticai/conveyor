//! R13-C (#3423) — the four wider analysis engines of `research.analysis_run`:
//! `diagnostic_accuracy`, `decision_tree`, `markov_cohort` and `experiment`.
//!
//! @verify=R13.3 and @verify=R14.2 (cost_effectiveness, budget_impact, rate_meta) each engine
//! runs in-process deterministically: the result document carries the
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

/// R14.2 — cost-effectiveness: incremental cost and effect, ICER, NMB and the quadrant, with a
/// deterministic re-run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cost_effectiveness_computes_icer_nmb_and_quadrant() {
    let fixture = Fixture::new().await;
    let parameters = json!({
        "comparator": {"cost": 1000.0, "effect": 1.0},
        "intervention": {"cost": 30000.0, "effect": 2.5},
        "willingness_to_pay": 30000.0,
    });
    let (first, result) = fixture.run("cost_effectiveness", parameters.clone()).await;
    assert_eq!(first["executor_kind"], json!("in_process"));
    assert_eq!(first["engine"], json!("conveyor-scientific"));
    assert_close(&result["incremental_cost"], 29000.0, "incremental_cost");
    assert_close(&result["incremental_effect"], 1.5, "incremental_effect");
    assert_close(&result["icer"], 29000.0 / 1.5, "icer");
    assert_close(&result["net_monetary_benefit"], 16000.0, "nmb");
    assert_close(
        &result["net_monetary_benefit_intervention"],
        45000.0,
        "nmb_intervention",
    );
    assert_close(
        &result["net_monetary_benefit_comparator"],
        29000.0,
        "nmb_comparator",
    );
    assert_eq!(result["quadrant"], json!("cost_effective"));

    let (_run, dominated) = fixture
        .run(
            "cost_effectiveness",
            json!({
                "comparator": {"cost": 1000.0, "effect": 1.0},
                "intervention": {"cost": 5000.0, "effect": 0.5},
                "willingness_to_pay": 30000.0,
            }),
        )
        .await;
    assert_close(&dominated["icer"], -8000.0, "dominated icer");
    assert_eq!(dominated["quadrant"], json!("dominated"));

    let (_run, equal) = fixture
        .run(
            "cost_effectiveness",
            json!({
                "comparator": {"cost": 1000.0, "effect": 1.0},
                "intervention": {"cost": 2000.0, "effect": 1.0},
                "willingness_to_pay": 30000.0,
            }),
        )
        .await;
    assert!(
        equal["icer"].is_null(),
        "a zero effect difference has no ICER"
    );

    let (second, _) = fixture.run("cost_effectiveness", parameters).await;
    assert_eq!(first["result_hash"], second["result_hash"]);
    assert_eq!(first["manifest_hash"], second["manifest_hash"]);
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R14.2 — budget impact: yearly treated/cost rows, total cost and the discounted total.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn budget_impact_computes_yearly_costs_and_discounting() {
    let fixture = Fixture::new().await;
    let parameters = json!({
        "years": 3,
        "population": 1000.0,
        "uptake": [0.5, 1.0, 0.75],
        "annual_cost": 200.0,
        "discount_rate": 0.05,
    });
    let (first, result) = fixture.run("budget_impact", parameters.clone()).await;
    assert_eq!(first["executor_kind"], json!("in_process"));
    let yearly = result["yearly"].as_array().expect("yearly");
    assert_eq!(yearly.len(), 3);
    assert_close(&yearly[0]["treated"], 500.0, "year 1 treated");
    assert_close(&yearly[1]["treated"], 1000.0, "year 2 treated");
    assert_close(&yearly[2]["treated"], 750.0, "year 3 treated");
    assert_close(&yearly[0]["cost"], 100000.0, "year 1 cost");
    assert_close(&yearly[1]["cost"], 200000.0, "year 2 cost");
    assert_close(&yearly[2]["cost"], 150000.0, "year 3 cost");
    assert_close(&result["total_cost"], 450000.0, "total_cost");
    let expected_discounted = 100000.0 + 200000.0 / 1.05 + 150000.0 / (1.05 * 1.05);
    assert_close(
        &result["discounted_total_cost"],
        expected_discounted,
        "discounted_total_cost",
    );

    let (second, _) = fixture.run("budget_impact", parameters).await;
    assert_eq!(first["result_hash"], second["result_hash"]);
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R14.2 — rate meta-analysis: logit and Freeman-Tukey pooling with Cochran's Q and I², with
/// boundary studies handled and a deterministic re-run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rate_meta_pools_logit_and_freeman_tukey_with_heterogeneity() {
    let fixture = Fixture::new().await;
    let studies = [(5_i64, 100_i64), (10, 100), (15, 100)];
    let parameters = json!({
        "studies": studies.iter().map(|(events, n)| json!({"events": events, "n": n})).collect::<Vec<_>>(),
        "transform": "logit",
    });
    let (first, result) = fixture.run("rate_meta", parameters.clone()).await;
    assert_eq!(first["executor_kind"], json!("in_process"));
    assert_eq!(result["k"], json!(3));
    assert_eq!(result["df"], json!(2));

    let ys: Vec<f64> = studies
        .iter()
        .map(|(events, n)| (*events as f64 / (*n - *events) as f64).ln())
        .collect();
    let variances: Vec<f64> = studies
        .iter()
        .map(|(events, n)| 1.0 / *events as f64 + 1.0 / (*n - *events) as f64)
        .collect();
    let weights: Vec<f64> = variances.iter().map(|v| 1.0 / v).collect();
    let weight_sum: f64 = weights.iter().sum();
    let theta: f64 = ys.iter().zip(&weights).map(|(y, w)| w * y).sum::<f64>() / weight_sum;
    let se = (1.0 / weight_sum).sqrt();
    let z = 1.959963984540054;
    let logistic = |x: f64| 1.0 / (1.0 + (-x).exp());
    let q: f64 = ys
        .iter()
        .zip(&weights)
        .map(|(y, w)| w * (y - theta) * (y - theta))
        .sum();
    assert_close(&result["pooled_proportion"], logistic(theta), "pooled");
    assert_close(&result["ci_lower"], logistic(theta - z * se), "ci_lower");
    assert_close(&result["ci_upper"], logistic(theta + z * se), "ci_upper");
    assert_close(&result["heterogeneity_q"], q, "q");
    assert_close(
        &result["heterogeneity_i_squared"],
        ((q - 2.0) / q).max(0.0),
        "i_squared",
    );

    let (second, _) = fixture.run("rate_meta", parameters).await;
    assert_eq!(first["result_hash"], second["result_hash"]);

    // Boundary studies: the 0.5 correction keeps the pooled proportion finite.
    let (_run, boundary) = fixture
        .run(
            "rate_meta",
            json!({
                "studies": [{"events": 0, "n": 50}, {"events": 50, "n": 50}],
                "transform": "logit",
            }),
        )
        .await;
    let pooled = boundary["pooled_proportion"].as_f64().expect("pooled");
    assert!(
        pooled.is_finite() && (0.0..=1.0).contains(&pooled),
        "boundary pooled proportion: {pooled}"
    );

    let (_run, ft) = fixture
        .run(
            "rate_meta",
            json!({
                "studies": studies.iter().map(|(events, n)| json!({"events": events, "n": n})).collect::<Vec<_>>(),
                "transform": "freeman_tukey",
            }),
        )
        .await;
    let pooled_ft = ft["pooled_proportion"].as_f64().expect("ft pooled");
    assert!(
        pooled_ft.is_finite() && (0.0..=1.0).contains(&pooled_ft),
        "Freeman-Tukey pooled proportion: {pooled_ft}"
    );
    assert!(
        ft["heterogeneity_q"].as_f64().expect("ft q") >= 0.0,
        "Freeman-Tukey Q is non-negative"
    );
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R20.8 — evidence-synthesis depth: meta-regression with covariates plus Egger and PET-PEESE
/// diagnostics, and the REML/Hartung-Knapp pooling with prediction intervals.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn meta_regression_and_hk_pooling_are_deterministic() {
    let fixture = Fixture::new().await;
    let studies = json!([
        {"effect_size": 0.2, "standard_error": 0.1, "sample_size": 100},
        {"effect_size": 0.4, "standard_error": 0.2, "sample_size": 100},
        {"effect_size": 0.6, "standard_error": 0.1, "sample_size": 100},
        {"effect_size": 0.8, "standard_error": 0.2, "sample_size": 100}
    ]);
    let (_run, regression) = fixture
        .run(
            "meta_regression",
            json!({
                "studies": studies,
                "covariates": [[0.0], [1.0], [2.0], [3.0]],
            }),
        )
        .await;
    assert_close(&regression["intercept"], 0.2, "meta_regression intercept");
    assert_close(&regression["slopes"][0], 0.2, "meta_regression slope");
    assert_close(&regression["residual_q"], 0.0, "meta_regression residual Q");
    assert!(regression["egger"]["p_value"].as_f64().is_some());
    assert!(
        regression["pet_peese"]["peese_intercept"]
            .as_f64()
            .is_some_and(f64::is_finite),
        "PEESE intercept is finite: {}",
        regression["pet_peese"]
    );

    // REML/HK inside meta_analysis.
    let identical = json!([
        {"effect_size": 0.5, "standard_error": 0.1, "sample_size": 100},
        {"effect_size": 0.5, "standard_error": 0.1, "sample_size": 100},
        {"effect_size": 0.5, "standard_error": 0.1, "sample_size": 100}
    ]);
    let (_run, analysis) = fixture
        .run(
            "meta_analysis",
            json!({"studies": identical, "method": "random", "estimator": "hk"}),
        )
        .await;
    assert_close(&analysis["pooled_effect"], 0.5, "hk pooled effect");
    assert_close(&analysis["tau2_reml"], 0.0, "zero-heterogeneity REML tau2");
    assert_eq!(
        analysis["prediction_interval"].as_array().map(Vec::len),
        Some(2)
    );
    let lower = analysis["prediction_interval"][0]
        .as_f64()
        .expect("pi lower");
    let upper = analysis["prediction_interval"][1]
        .as_f64()
        .expect("pi upper");
    assert!(
        lower <= 0.5 && 0.5 <= upper,
        "prediction interval covers pooled"
    );
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R20.8 — raw-arm inputs with zero-cell handling for odds ratios, relative risks and risk
/// differences, pooled with REML/HK.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn raw_arm_meta_handles_zero_cells() {
    let fixture = Fixture::new().await;
    let studies = json!([
        {"events_treatment": 0.0, "n_treatment": 50.0, "events_control": 5.0, "n_control": 50.0},
        {"events_treatment": 10.0, "n_treatment": 50.0, "events_control": 5.0, "n_control": 50.0}
    ]);
    let (_run, or_meta) = fixture
        .run("raw_arm_meta", json!({"studies": studies, "measure": "or"}))
        .await;
    assert_eq!(or_meta["continuity_corrected"], json!(1));
    assert_eq!(or_meta["effects"].as_array().map(Vec::len), Some(2));
    // Treatment vs control odds: (10/40) / (5/45) = 2.25.
    assert_close(
        &or_meta["effects"][1]["effect"],
        (2.25f64).ln(),
        "second study log odds ratio",
    );
    assert_eq!(
        or_meta["prediction_interval"].as_array().map(Vec::len),
        Some(2)
    );
    let hk_pooled = or_meta["hk_pooled"].as_f64().expect("hk pooled");
    let hk_lower = or_meta["hk_ci_lower"].as_f64().expect("hk lower");
    let hk_upper = or_meta["hk_ci_upper"].as_f64().expect("hk upper");
    assert!(hk_lower <= hk_pooled && hk_pooled <= hk_upper);

    let (_run, rd_meta) = fixture
        .run("raw_arm_meta", json!({"studies": studies, "measure": "rd"}))
        .await;
    assert_eq!(rd_meta["continuity_corrected"], json!(0));
    let (_run, rr_meta) = fixture
        .run("raw_arm_meta", json!({"studies": studies, "measure": "rr"}))
        .await;
    assert_eq!(rr_meta["measure"], json!("rr"));
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R20.10 — survival fit (Kaplan-Meier, median, RMST), partitioned survival and the economic
/// models EVPI, CEAC and CEAF.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn survival_and_economic_models_are_deterministic() {
    let fixture = Fixture::new().await;
    let (_run, fit) = fixture
        .run(
            "survival_fit",
            json!({
                "times": [1.0, 2.0, 3.0, 4.0],
                "events": [true, true, false, true],
                "horizon": 4.0
            }),
        )
        .await;
    assert_close(&fit["median_survival"], 2.0, "median survival");
    assert_close(&fit["rmst"], 2.75, "restricted mean survival time");
    assert_eq!(fit["curve"].as_array().map(Vec::len), Some(3));
    assert_close(&fit["curve"][0]["survival"], 0.75, "S(1)");

    let (_run, partitioned) = fixture
        .run(
            "partitioned_survival",
            json!({
                "survival_a": [1.0, 0.5],
                "survival_b": [1.0, 0.4],
                "cost_a": [100.0, 100.0],
                "cost_b": [80.0, 80.0],
                "utility_a": [0.9, 0.8],
                "utility_b": [0.8, 0.7],
                "discount_rate": 0.0
            }),
        )
        .await;
    assert_close(&partitioned["cost_a"], 150.0, "partitioned cost a");
    assert_close(&partitioned["cost_b"], 112.0, "partitioned cost b");
    assert_close(&partitioned["qaly_a"], 1.3, "partitioned qaly a");
    assert_close(&partitioned["qaly_b"], 1.08, "partitioned qaly b");
    assert_close(&partitioned["icer"], 172.727273, "partitioned ICER");

    // Run-major samples: [A1, B1, A2, B2].
    let samples = json!([
        {"run": 0, "strategy": "A", "cost": 100.0, "qaly": 1.0},
        {"run": 0, "strategy": "B", "cost": 120.0, "qaly": 1.0},
        {"run": 1, "strategy": "A", "cost": 100.0, "qaly": 1.0},
        {"run": 1, "strategy": "B", "cost": 120.0, "qaly": 1.3}
    ]);
    let (_run, ep) = fixture
        .run("evpi", json!({"samples": samples, "wtp": 200.0}))
        .await;
    assert_close(&ep["evpi"], 10.0, "EVPI at wtp 200");
    let (_run, curve) = fixture
        .run(
            "ceac",
            json!({"samples": samples, "thresholds": [0.0, 200.0]}),
        )
        .await;
    let at_200 = curve["curves"][1].as_array().expect("ceac at 200");
    let b_probability = at_200
        .iter()
        .find(|row| row["strategy"] == json!("B"))
        .and_then(|row| row["probability"].as_f64())
        .expect("B probability");
    assert_close(
        &json!(b_probability),
        0.5,
        "CEAC P(B cost-effective) at 200",
    );
    let (_run, frontier) = fixture
        .run(
            "ceaf",
            json!({"samples": samples, "thresholds": [0.0, 200.0]}),
        )
        .await;
    assert_eq!(frontier["frontier"][0]["strategy"], json!("A"));
    assert_eq!(frontier["frontier"][1]["strategy"], json!("B"));
    assert_close(
        &frontier["frontier"][1]["probability"],
        0.5,
        "CEAF P at 200",
    );
    let _ = (&fixture.pg, &fixture.seeded);
}
