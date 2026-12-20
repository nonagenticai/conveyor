//! Sampled quality evidence for the Laya policy loop.
//!
//! A deterministic holdout bucket keeps a small share of eligible traffic on the control provider;
//! sampled responses are stored with token, TTFT, latency and judge columns. The judge runs
//! asynchronously and writes its result later — never on the request path.

use serde_json::Value;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::laya::TrafficClass;

/// The quality arm of one sampled request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QualityArm {
    Candidate,
    Control,
}

impl QualityArm {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Candidate => "candidate",
            Self::Control => "control",
        }
    }
}

/// One sampled response row.
#[derive(Clone, Debug)]
pub struct QualitySample {
    pub tenant_id: Uuid,
    pub traffic_class: TrafficClass,
    pub request_sha256: String,
    pub policy_version: Option<i64>,
    pub arm: QualityArm,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub response_text: Option<String>,
    pub prompt_tokens: Option<i32>,
    pub completion_tokens: Option<i32>,
    pub ttft_ms: Option<i32>,
    pub latency_ms: Option<i32>,
    pub judge_model: Option<String>,
    pub judge_rubric_version: Option<String>,
    pub judge_score: Option<f64>,
    pub judge_error: Option<String>,
    pub outcome_flags: Value,
}

impl QualitySample {
    pub fn new(
        tenant_id: Uuid,
        traffic_class: TrafficClass,
        request_sha256: String,
        arm: QualityArm,
    ) -> Self {
        Self {
            tenant_id,
            traffic_class,
            request_sha256,
            policy_version: None,
            arm,
            provider: None,
            model: None,
            response_text: None,
            prompt_tokens: None,
            completion_tokens: None,
            ttft_ms: None,
            latency_ms: None,
            judge_model: None,
            judge_rubric_version: None,
            judge_score: None,
            judge_error: None,
            outcome_flags: serde_json::json!({}),
        }
    }
}

/// The independent holdout bucket (`0..100`): hex characters 8..12 of the request fingerprint,
/// disjoint from the shadow sample (0..4) and saturation (4..8) buckets.
pub fn holdout_bucket(request_sha256: &str) -> u16 {
    let slice = request_sha256.get(8..12).unwrap_or("0");
    u16::from_str_radix(slice, 16).unwrap_or(0) % 100
}

/// Whether a request is in the deterministic holdout. `percent` is 0..=100; 0 selects nobody.
pub fn holdout_selected(request_sha256: &str, percent: f64) -> bool {
    if !percent.is_finite() || percent <= 0.0 {
        return false;
    }
    if percent >= 100.0 {
        return true;
    }
    f64::from(holdout_bucket(request_sha256)) < percent
}

/// Store one quality sample. The judge fields may be filled later by [`record_judge_result`].
pub async fn insert_quality_sample(
    pool: &PgPool,
    sample: &QualitySample,
) -> Result<i64, sqlx::Error> {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO inference_quality_sample (
            tenant_id, traffic_class, request_sha256, policy_version, arm,
            provider, model, response_text, prompt_tokens, completion_tokens,
            ttft_ms, latency_ms, judge_model, judge_rubric_version,
            judge_score, judge_error, outcome_flags
         ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17)
         RETURNING id",
    )
    .bind(sample.tenant_id)
    .bind(sample.traffic_class.as_str())
    .bind(&sample.request_sha256)
    .bind(sample.policy_version)
    .bind(sample.arm.as_str())
    .bind(&sample.provider)
    .bind(&sample.model)
    .bind(&sample.response_text)
    .bind(sample.prompt_tokens)
    .bind(sample.completion_tokens)
    .bind(sample.ttft_ms)
    .bind(sample.latency_ms)
    .bind(&sample.judge_model)
    .bind(&sample.judge_rubric_version)
    .bind(sample.judge_score)
    .bind(&sample.judge_error)
    .bind(&sample.outcome_flags)
    .fetch_one(pool)
    .await?;
    crate::metrics::record_laya_quality_sample(sample.arm.as_str());
    Ok(id)
}

/// Fill the asynchronous judge result for one sample. A judge error is recorded as its bounded
/// message, never as a fake score.
pub async fn record_judge_result(
    pool: &PgPool,
    sample_id: i64,
    judge_model: &str,
    rubric_version: &str,
    result: Result<f64, String>,
) -> Result<(), sqlx::Error> {
    match result {
        Ok(score) => {
            sqlx::query(
                "UPDATE inference_quality_sample
                    SET judge_model = $2, judge_rubric_version = $3,
                        judge_score = $4, judge_error = NULL
                  WHERE id = $1",
            )
            .bind(sample_id)
            .bind(judge_model)
            .bind(rubric_version)
            .bind(score.clamp(0.0, 1.0))
            .execute(pool)
            .await?;
            crate::metrics::record_laya_judge("ok");
        }
        Err(error) => {
            sqlx::query(
                "UPDATE inference_quality_sample
                    SET judge_model = $2, judge_rubric_version = $3,
                        judge_score = NULL, judge_error = $4
                  WHERE id = $1",
            )
            .bind(sample_id)
            .bind(judge_model)
            .bind(rubric_version)
            .bind(error)
            .execute(pool)
            .await?;
            crate::metrics::record_laya_judge("error");
        }
    }
    Ok(())
}

/// The oldest samples still awaiting a judge result.
pub async fn pending_judge_samples(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<(i64, String)>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, response_text
           FROM inference_quality_sample
          WHERE judge_score IS NULL AND judge_error IS NULL AND response_text IS NOT NULL
          ORDER BY created_at
          LIMIT $1",
    )
    .bind(limit.max(1))
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            let id: i64 = row.try_get("id")?;
            let text: String = row.try_get("response_text")?;
            Ok((id, text))
        })
        .collect()
}
