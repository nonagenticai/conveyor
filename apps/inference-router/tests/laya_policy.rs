//! The Laya policy, quality loop and breaker enablers (conveyor#3099).

use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::config::{Config, ConfigError, LicenceToken};
use conveyor_inference_router::laya::{
    LayaAnswer, LayaClient, LayaError, TrafficClass, parse_answer,
};
use conveyor_inference_router::laya_policy::{
    CircuitBreaker, EvidenceSample, GateInput, LayaPolicy, PolicyEvidence, PolicyMode,
    QualitySummary, decide_gate, derive_policy, load_policy, store_policy,
};
use conveyor_inference_router::metrics;
use conveyor_inference_router::quality::{self, QualityArm, QualitySample};
use serde_json::json;
use tower::ServiceExt;
use uuid::Uuid;

const TENANT: &str = "018f3d5e-0000-7000-8000-000000000001";

fn tenant() -> Uuid {
    Uuid::parse_str(TENANT).expect("tenant uuid")
}

async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    db
}

fn answer(small_choice: &str, small_prob: f64, corr_choice: &str, corr_prob: f64) -> LayaAnswer {
    let small_other = 1.0 - small_prob;
    let corr_other = 1.0 - corr_prob;
    let (small_key, small_other_key) = if small_choice == "small" {
        ("small", "not_small")
    } else {
        ("not_small", "small")
    };
    let (corr_key, corr_other_key) = if corr_choice == "no_external_or_tools" {
        ("no_external_or_tools", "needs_external_or_tools")
    } else {
        ("needs_external_or_tools", "no_external_or_tools")
    };
    parse_answer(&json!({
        "model": "laya-test",
        "answers": {
            "small_safe": {
                "type": "choice",
                "choice": small_choice,
                "probabilities": {small_key: small_prob, small_other_key: small_other}
            },
            "task_fit": {
                "type": "choice",
                "choice": corr_choice,
                "probabilities": {corr_key: corr_prob, corr_other_key: corr_other}
            }
        }
    }))
    .expect("a valid binary answer")
}

fn enabled_policy() -> LayaPolicy {
    let mut policy = LayaPolicy::shadow_default(tenant(), TrafficClass::ToolFreeShort);
    policy.mode = PolicyMode::Enforce;
    policy.enabled = true;
    policy.small_safe_min_probability = 0.7;
    policy.corroborating_min_probability = 0.7;
    policy.min_margin = 0.1;
    policy.version = 7;
    policy
}

/// @verify=LAYAF-3.1
#[tokio::test]
async fn the_policy_updater_writes_audited_versions_and_backs_off_on_quality_floor_breach() {
    let db = migrated().await;
    let previous = enabled_policy();
    let evidence = PolicyEvidence {
        samples: vec![
            EvidenceSample {
                small_safe_probability: 0.9,
                corroborating_probability: 0.9,
                margin: 0.8,
                agrees: true,
                truncated: false,
                expected_saving_ms: 100.0,
                laya_latency_ms: 10.0,
            },
            EvidenceSample {
                small_safe_probability: 0.85,
                corroborating_probability: 0.85,
                margin: 0.7,
                agrees: true,
                truncated: false,
                expected_saving_ms: 50.0,
                laya_latency_ms: 10.0,
            },
            EvidenceSample {
                small_safe_probability: 0.3,
                corroborating_probability: 0.3,
                margin: 0.2,
                agrees: false,
                truncated: false,
                expected_saving_ms: 100.0,
                laya_latency_ms: 10.0,
            },
        ],
        previous: Some(previous.clone()),
        holdout_percent: 2.0,
        quality_floor: 0.8,
        max_routed_share_percent: 100.0,
        min_net_saving_ms: 0.0,
        quality: Some(QualitySummary {
            candidate_samples: 20,
            control_samples: 20,
            candidate_avg: Some(0.9),
            control_avg: Some(0.85),
        }),
    };
    assert_eq!(
        evidence.quality.as_ref().expect("summary").outcome(0.8),
        "floor_ok"
    );
    let next = derive_policy(tenant(), TrafficClass::ToolFreeShort, &evidence);
    assert_eq!(
        next, previous,
        "floor_ok judged evidence must not rewrite calibrated thresholds automatically"
    );
    store_policy(&db.pool, &previous)
        .await
        .expect("store first policy version");
    let loaded = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(loaded.version, previous.version);
    assert_eq!(
        loaded.small_safe_min_probability,
        previous.small_safe_min_probability
    );

    let backoff_evidence = PolicyEvidence {
        samples: vec![EvidenceSample {
            small_safe_probability: 0.95,
            corroborating_probability: 0.95,
            margin: 0.9,
            agrees: true,
            truncated: false,
            expected_saving_ms: 100.0,
            laya_latency_ms: 10.0,
        }],
        previous: Some(loaded.clone()),
        holdout_percent: 2.0,
        quality_floor: 0.8,
        max_routed_share_percent: 100.0,
        min_net_saving_ms: 0.0,
        quality: Some(QualitySummary {
            candidate_samples: 20,
            control_samples: 20,
            candidate_avg: Some(0.2),
            control_avg: Some(0.9),
        }),
    };
    let backed_off = derive_policy(tenant(), TrafficClass::ToolFreeShort, &backoff_evidence);
    assert_eq!(backed_off.version, loaded.version + 1);
    assert_eq!(backed_off.mode, PolicyMode::Shadow);
    assert!(!backed_off.enabled);
    assert!(backed_off.evidence["backoff"].as_bool().unwrap());
    assert_eq!(backed_off.evidence["reason"], "quality_floor_breach");
    assert_eq!(backed_off.evidence["candidate_samples"], 20);
    assert_eq!(backed_off.evidence["control_samples"], 20);
    assert_eq!(backed_off.evidence["quality_floor"], 0.8);
    assert_eq!(backed_off.evidence["epsilon"], 0.05);
    assert_eq!(backed_off.evidence["outcome"], "quality_floor_breach");
    assert_eq!(backed_off.evidence["absolute_floor_breach"], json!(true));
    assert_eq!(backed_off.evidence["relative_control_breach"], json!(true));
    assert_eq!(backed_off.evidence["breached_by"], "relative_control");
    store_policy(&db.pool, &backed_off)
        .await
        .expect("store backoff");
    let history: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_policy_history")
        .fetch_one(&db.pool)
        .await
        .expect("history count");
    assert_eq!(history, 2, "each version is audited");
    let latest = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
        .await
        .expect("load")
        .expect("exists");
    assert_eq!(latest.mode, PolicyMode::Shadow);
    assert!(!latest.enabled);
}

/// @verify=LAYAF-3.2
#[tokio::test]
async fn the_holdout_is_deterministic_and_quality_samples_store_judge_fields() {
    let selected = (0..1000)
        .map(|index| format!("{index:064x}"))
        .find(|sha| quality::holdout_bucket(sha) < 2)
        .expect("a bucket below 2 exists");
    assert!(quality::holdout_selected(&selected, 2.0));
    assert!(quality::holdout_selected(&selected, 2.0));
    assert!(!quality::holdout_selected(&selected, 0.0));
    assert!(quality::holdout_selected(&selected, 100.0));
    let unselected = format!("{:064x}", 0i64);
    if quality::holdout_bucket(&unselected) >= 2 {
        assert!(!quality::holdout_selected(&unselected, 2.0));
    }

    let db = migrated().await;
    let mut sample = QualitySample::new(
        tenant(),
        TrafficClass::ToolBearing,
        selected,
        QualityArm::Control,
    );
    sample.policy_version = Some(3);
    sample.provider = Some("stub".to_owned());
    sample.model = Some("stub-model".to_owned());
    sample.response_text = Some("the sampled response".to_owned());
    sample.prompt_tokens = Some(120);
    sample.completion_tokens = Some(40);
    sample.ttft_ms = Some(85);
    sample.latency_ms = Some(420);
    let id = quality::insert_quality_sample(&db.pool, &sample)
        .await
        .expect("insert sample");
    let (score, judge_model, judge_rubric): (Option<f64>, Option<String>, Option<String>) =
        sqlx::query_as(
            "SELECT judge_score, judge_model, judge_rubric_version
               FROM inference_quality_sample WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&db.pool)
        .await
        .expect("read sample");
    assert_eq!(score, None, "the request path never waits for the judge");
    assert_eq!(judge_model, None);
    assert_eq!(judge_rubric, None);

    let pending = quality::pending_judge_samples(&db.pool, 10)
        .await
        .expect("pending samples");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].0, id);
    quality::record_judge_result(&db.pool, id, "judge-model", "judge-v1", Ok(0.9))
        .await
        .expect("record judge");
    let (score, judge_model, judge_rubric): (Option<f64>, Option<String>, Option<String>) =
        sqlx::query_as(
            "SELECT judge_score, judge_model, judge_rubric_version
               FROM inference_quality_sample WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&db.pool)
        .await
        .expect("read judged sample");
    assert_eq!(score, Some(0.9));
    assert_eq!(judge_model.as_deref(), Some("judge-model"));
    assert_eq!(judge_rubric.as_deref(), Some("judge-v1"));
    let (prompt, completion, ttft, latency): (Option<i32>, Option<i32>, Option<i32>, Option<i32>) =
        sqlx::query_as(
            "SELECT prompt_tokens, completion_tokens, ttft_ms, latency_ms
               FROM inference_quality_sample WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&db.pool)
        .await
        .expect("read sampled token fields");
    assert_eq!(
        (prompt, completion, ttft, latency),
        (Some(120), Some(40), Some(85), Some(420))
    );
    let pending = quality::pending_judge_samples(&db.pool, 10)
        .await
        .expect("pending after judge");
    assert!(pending.is_empty());
}

/// @verify=LAYAF-3.3
#[test]
fn the_gate_decision_requires_both_answers_thresholds_truncation_and_positive_net_benefit() {
    let policy = enabled_policy();
    let good = answer("small", 0.9, "no_external_or_tools", 0.9);
    let input = GateInput {
        policy: &policy,
        answer: Some(&good),
        truncated: false,
        expected_saving_ms: 100.0,
        laya_latency_ms: 10.0,
        breaker_open: false,
        holdout: false,
        pinned: false,
        policy_refused: false,
    };
    let decision = decide_gate(&input);
    assert!(decision.route_small);
    assert_eq!(decision.policy_version, 7);

    let not_small = answer("not_small", 0.9, "no_external_or_tools", 0.9);
    let decision = decide_gate(&GateInput {
        answer: Some(&not_small),
        ..input
    });
    assert_eq!(decision.reason, "small_safe_not_small");

    let needs_tools = answer("small", 0.9, "needs_external_or_tools", 0.9);
    let decision = decide_gate(&GateInput {
        answer: Some(&needs_tools),
        ..input
    });
    assert_eq!(decision.reason, "corroborating_not_safe");

    let mut high = policy.clone();
    high.small_safe_min_probability = 0.95;
    let decision = decide_gate(&GateInput {
        policy: &high,
        ..input
    });
    assert_eq!(decision.reason, "small_safe_below_threshold");

    let mut margin = policy.clone();
    margin.min_margin = 0.95;
    let decision = decide_gate(&GateInput {
        policy: &margin,
        ..input
    });
    assert_eq!(decision.reason, "margin_below_threshold");

    let decision = decide_gate(&GateInput {
        truncated: true,
        ..input
    });
    assert_eq!(decision.reason, "truncated_not_allowed");

    let decision = decide_gate(&GateInput {
        expected_saving_ms: 5.0,
        laya_latency_ms: 10.0,
        ..input
    });
    assert_eq!(decision.reason, "negative_net_benefit");

    for (name, mutated) in [
        ("mode_not_enforce", {
            let mut p = policy.clone();
            p.mode = PolicyMode::Shadow;
            p
        }),
        ("pinned", {
            let mut p = policy.clone();
            p.version = 7;
            p
        }),
        ("policy_refused", policy.clone()),
        ("breaker_open", policy.clone()),
        ("holdout", policy.clone()),
    ] {
        let decision = match name {
            "pinned" => decide_gate(&GateInput {
                policy: &mutated,
                pinned: true,
                ..input
            }),
            "policy_refused" => decide_gate(&GateInput {
                policy: &mutated,
                policy_refused: true,
                ..input
            }),
            "breaker_open" => decide_gate(&GateInput {
                policy: &mutated,
                breaker_open: true,
                ..input
            }),
            "holdout" => decide_gate(&GateInput {
                policy: &mutated,
                holdout: true,
                ..input
            }),
            _ => decide_gate(&GateInput {
                policy: &mutated,
                ..input
            }),
        };
        assert!(!decision.route_small, "{name} must not route");
        assert_eq!(decision.reason, name);
    }
}

/// @verify=LAYAF-3.4
#[tokio::test]
async fn an_open_breaker_skips_laya_and_falls_back_to_pgx() {
    let breaker = CircuitBreaker::new(2, Duration::from_millis(50));
    assert!(breaker.allow());
    breaker.record_failure();
    breaker.record_failure();
    assert!(breaker.is_open());
    assert!(!breaker.allow());
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert!(!breaker.is_open());
    assert!(breaker.allow(), "a cooldown probe is allowed");
    breaker.record_success();
    assert!(breaker.allow());

    // The client itself refuses to dial while the breaker is open.
    async fn down_handler(State(hits): State<Arc<AtomicUsize>>) -> Response {
        hits.fetch_add(1, Ordering::SeqCst);
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"detail": "down"})),
        )
            .into_response()
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route("/v1/systemone", post(down_handler))
        .with_state(Arc::clone(&hits));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind sticker");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("serves") });
    let client = LayaClient::new(
        format!("http://{address}"),
        "jev-latest".to_owned(),
        1000,
        1,
        4000,
        Some(LicenceToken::new("test-token".to_owned())),
    )
    .with_breaker(1, Duration::from_secs(60));
    assert_eq!(client.classify("hello").await, Err(LayaError::Http(500)));
    assert!(client.breaker_open());
    assert_eq!(client.classify("hello").await, Err(LayaError::BreakerOpen));
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the open breaker skips the dial"
    );

    let policy = enabled_policy();
    let good = answer("small", 0.9, "no_external_or_tools", 0.9);
    let decision = decide_gate(&GateInput {
        policy: &policy,
        answer: Some(&good),
        truncated: false,
        expected_saving_ms: 100.0,
        laya_latency_ms: 10.0,
        breaker_open: client.breaker_open(),
        holdout: false,
        pinned: false,
        policy_refused: false,
    });
    assert!(!decision.route_small);
    assert_eq!(decision.reason, "breaker_open");
}

async fn metrics_text() -> String {
    let response = metrics::router()
        .oneshot(
            axum::http::Request::builder()
                .uri("/metrics")
                .body(axum::body::Body::empty())
                .expect("metrics request"),
        )
        .await
        .expect("metrics answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .expect("metrics body");
    String::from_utf8(bytes.to_vec()).expect("metrics body is UTF-8")
}

/// The optimistic `judge_attempts = $6` guard refuses a stale writer: only the worker holding the
/// attempt count it read can update the row, and the stale update changes neither the row nor the
/// judge metric.
#[tokio::test]
async fn record_judge_result_attempt_rejects_stale_expected_attempts() {
    let db = migrated().await;
    let mut sample = QualitySample::new(
        tenant(),
        TrafficClass::ToolFreeShort,
        "f".repeat(64),
        QualityArm::Candidate,
    );
    sample.response_text = Some("an answer judged after a transient failure".to_owned());
    let id = quality::insert_quality_sample(&db.pool, &sample)
        .await
        .expect("insert sample");

    let first = quality::record_judge_result_attempt(
        &db.pool,
        id,
        0,
        "judge-model",
        "laya_response_v2",
        Err("http_500".to_owned()),
    )
    .await
    .expect("first attempt");
    assert!(first, "the writer holding attempt 0 wins the update");

    // A duplicate worker that read the same attempt count 0 is stale and must lose.
    let stale = quality::record_judge_result_attempt(
        &db.pool,
        id,
        0,
        "judge-model",
        "laya_response_v2",
        Ok(0.9),
    )
    .await
    .expect("stale attempt");
    assert!(!stale, "the stale attempt=0 update must not hit the row");
    let row: (i32, Option<f64>, Option<String>) = sqlx::query_as(
        "SELECT judge_attempts, judge_score, judge_error
           FROM inference_quality_sample WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&db.pool)
    .await
    .expect("read sample after stale update");
    assert_eq!(row.0, 1);
    assert_eq!(row.1, None);
    assert_eq!(row.2.as_deref(), Some("http_500"));

    // The worker that read attempt 1 is current and updates the row once.
    let current = quality::record_judge_result_attempt(
        &db.pool,
        id,
        1,
        "judge-model",
        "laya_response_v2",
        Ok(0.75),
    )
    .await
    .expect("current attempt");
    assert!(current, "the current attempt=1 update must hit the row");
    let row: (i32, Option<f64>, Option<String>) = sqlx::query_as(
        "SELECT judge_attempts, judge_score, judge_error
           FROM inference_quality_sample WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&db.pool)
    .await
    .expect("read sample after current update");
    assert_eq!(row.0, 2);
    assert_eq!(row.1, Some(0.75));
    assert_eq!(row.2, None);
}

/// @verify=LAYAF-3.5
#[tokio::test]
async fn gate_breaker_policy_truncation_and_judge_metrics_are_exposed() {
    let _ = metrics::router();
    metrics::preseed(&[]);
    let seeded = metrics_text().await;
    for family in metrics::LAYA_FAMILIES {
        assert!(
            seeded.contains(family),
            "pre-seeded Laya family {family} missing:\n{seeded}"
        );
    }
    // Every alert-keyed Laya family has a closed-label zero series even before any traffic.
    assert!(
        seeded.contains(
            "inference_router_laya_gate_latency_seconds_count{traffic_class=\"tool_free_short\"}"
        ) && seeded.contains("inference_router_laya_gate_latency_seconds_bucket{"),
        "the gate-latency histogram must be registered at zero: {seeded}"
    );
    for outcome in ["ok", "error", "lease_busy"] {
        assert!(
            seeded.lines().any(|line| {
                line.starts_with("inference_router_laya_updater_runs_total{")
                    && line.contains(&format!("outcome=\"{outcome}\""))
                    && line.ends_with(" 0")
            }),
            "updater runs outcome={outcome} missing at zero:\n{seeded}"
        );
    }
    for outcome in ["ok", "error"] {
        assert!(
            seeded.lines().any(|line| {
                line.starts_with("inference_router_laya_judge_total{")
                    && line.contains(&format!("outcome=\"{outcome}\""))
                    && line.ends_with(" 0")
            }),
            "judge outcome={outcome} missing at zero:\n{seeded}"
        );
    }
    for (decision, reason, class) in [
        (
            "route_small",
            "both_agree_above_threshold",
            "tool_free_short",
        ),
        ("stay_normal", "holdout", "tool_free_long"),
        ("fallback", "timeout", "tool_bearing"),
    ] {
        assert!(
            seeded.lines().any(|line| {
                line.starts_with("inference_router_laya_gate_decisions_total{")
                    && line.contains(&format!("decision=\"{decision}\""))
                    && line.contains(&format!("reason=\"{reason}\""))
                    && line.contains(&format!("traffic_class=\"{class}\""))
                    && line.ends_with(" 0")
            }),
            "gate decision {decision}/{reason}/{class} missing at zero:\n{seeded}"
        );
    }
    assert!(
        seeded.contains("inference_router_laya_judge_backlog")
            && seeded.contains("inference_router_laya_judge_oldest_pending_seconds")
            && seeded.contains("inference_router_laya_updater_last_success_timestamp_seconds"),
        "Laya gauges missing from pre-seed:\n{seeded}"
    );
    metrics::record_laya_gate_decision(
        "route_small",
        "both_agree_above_threshold",
        "tool_free_short",
    );
    metrics::record_laya_breaker("open");
    metrics::set_laya_breaker_open(true);
    metrics::publish_laya_policy_snapshot("tool_free_short", 3, 2, true, 0.7, 0.8);
    metrics::record_laya_state_truncated("tool_bearing", true);
    metrics::record_laya_judge("error");
    metrics::record_laya_quality_sample("control");
    metrics::record_laya_quality_floor_breach("tool_free_short");
    let exposition = metrics_text().await;
    for family in metrics::LAYA_FAMILIES {
        assert!(
            exposition.contains(family),
            "metric {family} missing:\n{exposition}"
        );
    }
    assert!(
        exposition.lines().any(|line| {
            line.starts_with("inference_router_laya_gate_decisions_total{")
                && line.contains("decision=\"route_small\"")
                && line.contains("reason=\"both_agree_above_threshold\"")
                && line.contains("traffic_class=\"tool_free_short\"")
                && !line.ends_with(" 0")
        }),
        "the recorded gate decision must be visible with its exact labels:\n{exposition}"
    );
    assert!(
        exposition.lines().any(|line| {
            line.starts_with("inference_router_laya_judge_total{")
                && line.contains("outcome=\"error\"")
                && !line.ends_with(" 0")
        }),
        "the recorded judge error must be visible:\n{exposition}"
    );
}

fn parse_config(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
    let map: std::collections::HashMap<String, String> = pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    Config::from_lookup(|key| map.get(key).cloned())
}

/// @verify=LAYAGR-1.1
#[test]
fn quality_floor_evaluates_absolute_floor_without_control_samples() {
    // #4621 P4: the small model is judged against the normal route on the same kind of
    // request, not against a fixed floor, so scoring below the old absolute floor with no
    // control arm is not a breach and backs off nothing.
    let floor = 0.8;
    let passing = QualitySummary {
        candidate_samples: 20,
        control_samples: 0,
        candidate_avg: Some(0.82),
        control_avg: None,
    };
    assert_eq!(passing.outcome(floor), "insufficient_control_samples");
    assert_eq!(passing.outcome(0.82), "insufficient_control_samples");
    let below_floor = QualitySummary {
        candidate_samples: 20,
        control_samples: 0,
        candidate_avg: Some(0.79),
        control_avg: None,
    };
    assert_eq!(below_floor.outcome(floor), "insufficient_control_samples");
    assert_eq!(
        below_floor.evidence_json(floor)["absolute_floor_breach"],
        json!(true),
        "the absolute floor is still reported, but never breaches on its own"
    );
    assert_eq!(
        below_floor.evidence_json(floor)["relative_control_evaluated"],
        json!(false)
    );
    assert_eq!(
        below_floor.evidence_json(floor)["breached_by"],
        json!(null)
    );
    let insufficient = QualitySummary {
        candidate_samples: 19,
        control_samples: 0,
        candidate_avg: Some(0.1),
        control_avg: None,
    };
    assert_eq!(
        insufficient.outcome(floor),
        "insufficient_candidate_samples"
    );

    // Without a control arm the absolute floor does not back off a policy.
    let previous = enabled_policy();
    let derived = derive_policy(
        tenant(),
        TrafficClass::ToolFreeShort,
        &PolicyEvidence {
            samples: vec![],
            previous: Some(previous.clone()),
            holdout_percent: previous.holdout_percent,
            quality_floor: 0.8,
            max_routed_share_percent: previous.max_routed_share_percent,
            min_net_saving_ms: previous.min_net_saving_ms,
            quality: Some(below_floor),
        },
    );
    assert_eq!(
        derived, previous,
        "without a control arm the policy stays enabled exactly as stored"
    );
    assert_eq!(derived.mode, PolicyMode::Enforce);
    assert!(derived.enabled);
}

/// @verify=LAYAGR-1.2
#[test]
fn quality_floor_evaluates_relative_control_delta_with_evidence() {
    let floor = 0.8;
    let relative_breach = QualitySummary {
        candidate_samples: 20,
        control_samples: 20,
        candidate_avg: Some(0.85),
        control_avg: Some(0.95),
    };
    assert_eq!(relative_breach.outcome(floor), "quality_floor_breach");
    let evidence = relative_breach.evidence_json(floor);
    assert_eq!(evidence["outcome"], "quality_floor_breach");
    assert_eq!(evidence["absolute_floor_breach"], json!(false));
    assert_eq!(evidence["relative_control_evaluated"], json!(true));
    assert_eq!(evidence["relative_control_breach"], json!(true));
    assert_eq!(evidence["breached_by"], "relative_control");
    assert_eq!(evidence["quality_floor"], 0.8);
    assert_eq!(evidence["epsilon"], 0.05);
    assert_eq!(evidence["candidate_samples"], 20);
    assert_eq!(evidence["control_samples"], 20);
    assert!((evidence["candidate_avg"].as_f64().unwrap() - 0.85).abs() < 1e-9);
    assert!((evidence["control_avg"].as_f64().unwrap() - 0.95).abs() < 1e-9);
    let within_epsilon = QualitySummary {
        candidate_samples: 20,
        control_samples: 20,
        candidate_avg: Some(0.86),
        control_avg: Some(0.90),
    };
    assert_eq!(within_epsilon.outcome(floor), "floor_ok");

    let previous = enabled_policy();
    let derived = derive_policy(
        tenant(),
        TrafficClass::ToolFreeShort,
        &PolicyEvidence {
            samples: vec![],
            previous: Some(previous.clone()),
            holdout_percent: previous.holdout_percent,
            quality_floor: 0.8,
            max_routed_share_percent: previous.max_routed_share_percent,
            min_net_saving_ms: previous.min_net_saving_ms,
            quality: Some(relative_breach),
        },
    );
    assert_eq!(derived.mode, PolicyMode::Shadow);
    assert!(!derived.enabled);
    assert_eq!(derived.evidence["reason"], "quality_floor_breach");
    assert_eq!(derived.evidence["breached_by"], "relative_control");
}

/// @verify=LAYAGR-3.1
#[test]
fn derive_policy_preserves_calibrated_thresholds_without_judged_evidence() {
    let mut previous = enabled_policy();
    previous.small_safe_min_probability = 0.72;
    previous.corroborating_min_probability = 0.68;
    previous.min_margin = 0.12;
    let shadow_sample = EvidenceSample {
        small_safe_probability: 0.99,
        corroborating_probability: 0.99,
        margin: 0.98,
        agrees: true,
        truncated: false,
        expected_saving_ms: 1500.0,
        laya_latency_ms: 10.0,
    };
    let base_evidence = PolicyEvidence {
        samples: vec![shadow_sample],
        previous: Some(previous.clone()),
        holdout_percent: previous.holdout_percent,
        quality_floor: previous.quality_floor,
        max_routed_share_percent: previous.max_routed_share_percent,
        min_net_saving_ms: previous.min_net_saving_ms,
        quality: None,
    };
    assert_eq!(
        derive_policy(tenant(), TrafficClass::ToolFreeShort, &base_evidence),
        previous,
        "shadow-only evidence must never rewrite calibrated thresholds"
    );
    let mut insufficient = base_evidence.clone();
    insufficient.quality = Some(QualitySummary {
        candidate_samples: 19,
        control_samples: 20,
        candidate_avg: Some(0.95),
        control_avg: Some(0.90),
    });
    assert_eq!(
        derive_policy(tenant(), TrafficClass::ToolFreeShort, &insufficient),
        previous
    );
    let mut floor_ok = base_evidence;
    floor_ok.quality = Some(QualitySummary {
        candidate_samples: 20,
        control_samples: 20,
        candidate_avg: Some(0.95),
        control_avg: Some(0.90),
    });
    let derived = derive_policy(tenant(), TrafficClass::ToolFreeShort, &floor_ok);
    assert_eq!(
        derived.small_safe_min_probability, 0.72,
        "automatic updates must not lower a calibrated threshold"
    );
    assert_eq!(derived.corroborating_min_probability, 0.68);
    assert_eq!(derived.min_margin, 0.12);
    assert_eq!(
        derived, previous,
        "automatic updates only back off; they never rewrite calibrated thresholds"
    );
}

/// @verify=LAYAGR-4.1
#[test]
fn config_laya_small_timeout_defaults_and_validation() {
    let defaults = parse_config(&[]).expect("defaults parse");
    assert_eq!(defaults.laya_timeout_ms, 5000);
    assert_eq!(defaults.laya_small_timeout_ms, 15000);

    let explicit = parse_config(&[
        ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "5000"),
        ("INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS", "18000"),
    ])
    .expect("explicit values parse");
    assert_eq!(explicit.laya_timeout_ms, 5000);
    assert_eq!(explicit.laya_small_timeout_ms, 18000);

    let classify_only = parse_config(&[("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "1200")])
        .expect("classify timeout parses independently");
    assert_eq!(classify_only.laya_timeout_ms, 1200);
    assert_eq!(classify_only.laya_small_timeout_ms, 15000);

    assert_eq!(
        parse_config(&[("INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS", "0")]),
        Err(ConfigError::InvalidLayaSmallTimeout("0".to_owned()))
    );
    assert_eq!(
        parse_config(&[("INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS", "soon")]),
        Err(ConfigError::InvalidLayaSmallTimeout("soon".to_owned()))
    );
}
