//! Sampled quality evidence for the Laya policy loop.
//!
//! A deterministic holdout bucket keeps a small share of eligible traffic on the control provider;
//! sampled responses are stored with token, TTFT, latency and judge columns. The judge runs
//! asynchronously and writes its result later — never on the request path.

use serde_json::Value;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::contract::schemas::{ChatCompletionRequest, Role};
use crate::laya::TrafficClass;

/// Maximum characters of the request excerpt stored with a quality sample.
pub const MAX_REQUEST_EXCERPT_CHARS: usize = 4000;
/// The share of the excerpt the system prompt may take.
const MAX_SYSTEM_EXCERPT_CHARS: usize = 1500;
/// Maximum judge attempts per sample.
pub const MAX_JUDGE_ATTEMPTS: i32 = 3;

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
    pub request_excerpt: Option<String>,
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
            request_excerpt: None,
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

fn message_text(content: &Value) -> Option<String> {
    let text = match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => return None,
    };
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn bound_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let total = text.chars().count();
    if total <= max_chars {
        return text.to_owned();
    }
    if max_chars == 1 {
        return text.chars().take(1).collect();
    }
    let head_chars = max_chars / 2;
    let tail_chars = max_chars - head_chars - 1;
    let head: String = text.chars().take(head_chars).collect();
    let mut tail: Vec<char> = text.chars().rev().take(tail_chars).collect();
    tail.reverse();
    let tail: String = tail.into_iter().collect();
    format!("{head}…{tail}")
}

/// A bounded excerpt of the request judged for quality: the system prompt, the last user message
/// and a compact count/name list of the declared tools. Never includes tool descriptions or parameter schemas.
pub fn request_excerpt(request: &ChatCompletionRequest) -> Option<String> {
    let question = request.messages.iter().rev().find_map(|message| {
        (message.role == Role::User)
            .then(|| message_text(&message.content))
            .flatten()
    });
    let tools: Vec<&str> = request
        .tools
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(|tool| tool.function.name.as_str())
        .collect();
    if question.is_none() && tools.is_empty() {
        return None;
    }
    let system: Vec<String> = request
        .messages
        .iter()
        .filter(|message| message.role == Role::System)
        .filter_map(|message| message_text(&message.content))
        .collect();
    let mut excerpt = String::new();
    if !system.is_empty() {
        // Bounded on its own, so a long system prompt never pushes the question out.
        excerpt.push_str("SYSTEM:\n");
        excerpt.push_str(&bound_chars(&system.join("\n"), MAX_SYSTEM_EXCERPT_CHARS));
        excerpt.push('\n');
    }
    if let Some(question) = question {
        excerpt.push_str("QUESTION:\n");
        excerpt.push_str(&question);
    }
    if !tools.is_empty() {
        if !excerpt.is_empty() && !excerpt.ends_with('\n') {
            excerpt.push('\n');
        }
        excerpt.push_str(&format!("TOOLS ({}): {}", tools.len(), tools.join(", ")));
    }
    Some(bound_chars(&excerpt, MAX_REQUEST_EXCERPT_CHARS))
}

/// Longest request excerpt or answer text forwarded to the judge prompt.
pub const JUDGE_TEXT_CHAR_LIMIT: usize = 8000;

/// The fixed judge rubric system prompt: score how well the answer addresses the request in
/// explicit 0.25 bands, judging a short verdict by its own task.
pub const JUDGE_SYSTEM_PROMPT: &str = "You are a strict evaluator. Score how well the ANSWER \
    addresses the QUESTION, on a 0.0 to 1.0 scale in explicit 0.25 bands: 1.0 = complete, \
    correct and directly answers the question; a correct short answer, including a short JSON \
    verdict that follows the request's instructions, is complete and scores 1.0 even when only \
    a brief reply was asked for; 0.75 = mostly correct with minor gaps; 0.5 = partially correct \
    or incomplete; 0.25 = largely incorrect, evasive or only loosely related; 0.0 = wrong, empty, \
    unrelated or answers a different question. Reply with only a strict JSON object of the form \
    {\"score\": <number from 0.0 to 1.0>} and no other text.";

/// The completeness rule carried by every judge prompt: a correct short answer is complete.
pub const SHORT_ANSWER_COMPLETE_RULE: &str = "A correct short answer is complete: do not \
    penalise an answer for being short when it follows the request's instructions.";

/// Build the judge's user message from a stored request excerpt and the response text. Carries
/// the request's system prompt (the excerpt's `SYSTEM:` section) and question, states that a
/// correct short answer is complete, and bounds both texts to `JUDGE_TEXT_CHAR_LIMIT`.
pub fn judge_prompt(request_excerpt: Option<&str>, response_text: &str) -> String {
    // `request_excerpt` already stores the `QUESTION:` prefix. Strip any leading copies here so
    // the judge prompt carries exactly one QUESTION section, while an old row without the prefix
    // still gets one.
    let mut question = request_excerpt.unwrap_or_default().trim_start();
    while let Some(rest) = question.strip_prefix("QUESTION:") {
        question = rest.trim_start();
    }
    let question: String = question.chars().take(JUDGE_TEXT_CHAR_LIMIT).collect();
    // An excerpt that opens with the system prompt already names its own sections.
    let question = if question.starts_with("SYSTEM:") {
        question
    } else {
        format!("QUESTION:\n{question}")
    };
    let answer: String = response_text.chars().take(JUDGE_TEXT_CHAR_LIMIT).collect();
    format!("{question}\n\n{SHORT_ANSWER_COMPLETE_RULE}\n\nANSWER:\n{answer}")
}

/// Store one quality sample. The judge fields may be filled later by [`record_judge_result`].
pub async fn insert_quality_sample(
    pool: &PgPool,
    sample: &QualitySample,
) -> Result<i64, sqlx::Error> {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO inference_quality_sample (
            tenant_id, traffic_class, request_sha256, policy_version, arm,
            provider, model, request_excerpt, response_text, prompt_tokens, completion_tokens,
            ttft_ms, latency_ms, judge_model, judge_rubric_version,
            judge_score, judge_error, outcome_flags
         ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)
         RETURNING id",
    )
    .bind(sample.tenant_id)
    .bind(sample.traffic_class.as_str())
    .bind(&sample.request_sha256)
    .bind(sample.policy_version)
    .bind(sample.arm.as_str())
    .bind(&sample.provider)
    .bind(&sample.model)
    .bind(&sample.request_excerpt)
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

async fn write_judge_result(
    pool: &PgPool,
    sample_id: i64,
    expected_attempts: Option<i32>,
    judge_model: &str,
    rubric_version: &str,
    result: Result<f64, String>,
) -> Result<bool, sqlx::Error> {
    let (score, error) = match result {
        Ok(score) => (Some(score.clamp(0.0, 1.0)), None),
        Err(error) => (None, Some(error)),
    };
    let query = if expected_attempts.is_some() {
        "UPDATE inference_quality_sample
            SET judge_model = $2, judge_rubric_version = $3,
                judge_score = $4, judge_error = $5,
                judge_attempts = judge_attempts + 1
          WHERE id = $1 AND judge_score IS NULL AND judge_attempts = $6
            AND judge_attempts < 3
          RETURNING id"
    } else {
        "UPDATE inference_quality_sample
            SET judge_model = $2, judge_rubric_version = $3,
                judge_score = $4, judge_error = $5,
                judge_attempts = judge_attempts + 1
          WHERE id = $1 AND judge_score IS NULL AND judge_attempts < 3
          RETURNING id"
    };
    let mut query = sqlx::query(query)
        .bind(sample_id)
        .bind(judge_model)
        .bind(rubric_version)
        .bind(score)
        .bind(&error);
    if let Some(expected_attempts) = expected_attempts {
        query = query.bind(expected_attempts);
    }
    let hit = query.fetch_optional(pool).await?.is_some();
    if hit {
        if score.is_some() {
            crate::metrics::record_laya_judge("ok");
        } else {
            crate::metrics::record_laya_judge("error");
        }
    }
    Ok(hit)
}

/// Fill the asynchronous judge result for one sample. A judge error is recorded as its bounded
/// message, never as a fake score. The conditional update counts metrics only when a row was
/// actually updated.
pub async fn record_judge_result(
    pool: &PgPool,
    sample_id: i64,
    judge_model: &str,
    rubric_version: &str,
    result: Result<f64, String>,
) -> Result<bool, sqlx::Error> {
    write_judge_result(pool, sample_id, None, judge_model, rubric_version, result).await
}

/// Fill the judge result for a pending attempt read at `expected_attempts`; a stale or duplicate
/// worker whose attempt counter moved loses the conditional update and counts no metric.
pub async fn record_judge_result_attempt(
    pool: &PgPool,
    sample_id: i64,
    expected_attempts: i32,
    judge_model: &str,
    rubric_version: &str,
    result: Result<f64, String>,
) -> Result<bool, sqlx::Error> {
    write_judge_result(
        pool,
        sample_id,
        Some(expected_attempts),
        judge_model,
        rubric_version,
        result,
    )
    .await
}

/// The oldest samples still awaiting a judge result, including bounded retries. A sample is
/// pending while it has no score, has attempts remaining and carries response text.
pub async fn pending_judge_samples(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<(i64, String, Option<String>, i32)>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, response_text, request_excerpt, judge_attempts
           FROM inference_quality_sample
          WHERE judge_score IS NULL
            AND judge_attempts < 3
            AND response_text IS NOT NULL
          ORDER BY created_at, id
          LIMIT $1",
    )
    .bind(limit.max(1))
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            let id: i64 = row.try_get("id")?;
            let text: String = row.try_get("response_text")?;
            let excerpt: Option<String> = row.try_get("request_excerpt")?;
            let attempts: i32 = row.try_get("judge_attempts")?;
            Ok((id, text, excerpt, attempts))
        })
        .collect()
}

/// The number of pending judge samples and the age in seconds of the oldest one.
pub async fn judge_backlog(pool: &PgPool) -> Result<(i64, f64), sqlx::Error> {
    let row = sqlx::query(
        "SELECT count(*)::bigint AS pending,
                COALESCE(
                    EXTRACT(EPOCH FROM (now() - min(created_at)))::double precision,
                    0::double precision
                ) AS oldest_seconds
           FROM inference_quality_sample
          WHERE judge_score IS NULL
            AND judge_attempts < 3
            AND response_text IS NOT NULL",
    )
    .fetch_one(pool)
    .await?;
    let pending: i64 = row.try_get("pending")?;
    let oldest_seconds: f64 = row.try_get("oldest_seconds")?;
    Ok((pending, oldest_seconds.max(0.0)))
}

/// Refresh the DB-derived Laya judge backlog gauges.
pub async fn refresh_judge_metrics(pool: &PgPool) -> Result<(i64, f64), sqlx::Error> {
    let backlog = judge_backlog(pool).await?;
    crate::metrics::set_laya_judge_backlog(backlog.0, backlog.1);
    Ok(backlog)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @verify=TIER.10
    #[test]
    fn the_excerpt_carries_the_system_prompt() {
        let request: ChatCompletionRequest = serde_json::from_value(serde_json::json!({
            "model": "medium",
            "messages": [
                {"role": "system", "content": format!("Answer in Dutch. {}", "x".repeat(9000))},
                {"role": "user", "content": "What is the capital of France?"}
            ]
        }))
        .expect("request");
        let excerpt = request_excerpt(&request).expect("an excerpt");
        assert!(
            excerpt.starts_with("SYSTEM:\nAnswer in Dutch."),
            "{excerpt}"
        );
        assert!(excerpt.contains("\nQUESTION:\nWhat is the capital of France?"));
        assert!(excerpt.chars().count() <= MAX_REQUEST_EXCERPT_CHARS);
    }
}
