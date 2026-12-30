//! Lease-owned Laya background workers: policy updater, asynchronous pgx-vLLM judge and
//! retention. The request path never writes a policy, never calls the judge and never waits for
//! retention; each worker takes a single-statement Postgres lease, does bounded work, refreshes
//! the cache where relevant and releases the lease.

use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use tokio::sync::{Semaphore, watch};
use tokio::task::JoinHandle;
use uuid::Uuid;

use crate::config::{Config, LicenceToken};
use crate::laya_policy::{
    EvidenceSample, LayaPolicy, LayaPolicyCache, PolicyEvidence, PolicyMode, QualitySummary,
    derive_policy, load_policy_snapshot, quality_floor_backoff, store_default_policy, store_policy,
};

const LEASE_POLICY_UPDATER: &str = "policy_updater";
const LEASE_JUDGE: &str = "judge";
const LEASE_RETENTION: &str = "retention";

/// The shadow re-calibration window and row cap per tenant/class.
const EVIDENCE_WINDOW_HOURS: i32 = 24;
const EVIDENCE_ROW_LIMIT: i64 = 2000;

/// Conservative projected saving used when the shadow row carries no measured saving.
const DEFAULT_EXPECTED_SAVING_MS: f64 = 1500.0;

/// Judge calls per minute ceiling used for the simple between-sample pacing (`60 / rate`).
const JUDGE_RATE_PER_MINUTE: f64 = 60.0;
/// Longest question excerpt or answer forwarded to the judge rubric prompt.
const JUDGE_TEXT_CHAR_LIMIT: usize = 8000;

/// The fixed judge rubric version recorded on every judged sample.
pub const JUDGE_RUBRIC_VERSION: &str = "laya_response_v2";

const JUDGE_SYSTEM_PROMPT: &str = "You are a strict evaluator. Score how well the ANSWER \
    addresses the QUESTION, on a 0.0 to 1.0 scale in explicit 0.25 bands: 1.0 = complete, \
    correct and directly answers the question; 0.75 = mostly correct with minor gaps; 0.5 = \
    partially correct or incomplete; 0.25 = largely incorrect, evasive or only loosely related; \
    0.0 = wrong, empty, unrelated or answers a different question. Reply with only a strict JSON \
    object of the form {\"score\": <number from 0.0 to 1.0>} and no other text.";

/// One held worker lease.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lease {
    pub worker: String,
    pub holder_id: String,
}

fn holder_id() -> String {
    format!("{}-{}", std::process::id(), Uuid::now_v7())
}

fn lease_ttl_seconds(ttl_seconds: u64) -> f64 {
    ttl_seconds.clamp(1, 2_147_483_647) as f64
}

/// Acquire the single-row lease for `worker` if it is free or expired. One atomic statement: the
/// conflicting row is updated only when `expires_at <= now()`, and the RETURNING holder proves
/// this caller owns it.
pub async fn acquire_lease(
    pool: &PgPool,
    worker: &str,
    holder: &str,
    ttl_seconds: u64,
) -> Result<Option<Lease>, sqlx::Error> {
    let ttl = lease_ttl_seconds(ttl_seconds);
    let row = sqlx::query(
        "INSERT INTO inference_laya_lease (worker, holder_id, acquired_at, renewed_at, expires_at)
         VALUES ($1, $2, now(), now(), now() + make_interval(secs => $3))
         ON CONFLICT (worker) DO UPDATE SET
            holder_id = EXCLUDED.holder_id,
            acquired_at = now(),
            renewed_at = now(),
            expires_at = EXCLUDED.expires_at
          WHERE inference_laya_lease.expires_at <= now()
         RETURNING holder_id",
    )
    .bind(worker)
    .bind(holder)
    .bind(ttl)
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let returned: String = row.try_get("holder_id")?;
    if returned != holder {
        return Ok(None);
    }
    Ok(Some(Lease {
        worker: worker.to_owned(),
        holder_id: holder.to_owned(),
    }))
}

/// Extend the lease only while this holder still owns it.
pub async fn renew_lease(
    pool: &PgPool,
    worker: &str,
    holder: &str,
    ttl_seconds: u64,
) -> Result<bool, sqlx::Error> {
    let ttl = lease_ttl_seconds(ttl_seconds);
    let result = sqlx::query(
        "UPDATE inference_laya_lease
            SET renewed_at = now(),
                expires_at = now() + make_interval(secs => $3)
          WHERE worker = $1 AND holder_id = $2",
    )
    .bind(worker)
    .bind(holder)
    .bind(ttl)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Release the lease if this holder still owns it.
pub async fn release_lease(pool: &PgPool, worker: &str, holder: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM inference_laya_lease
          WHERE worker = $1 AND holder_id = $2",
    )
    .bind(worker)
    .bind(holder)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Read recent shadow observations for one tenant/class. Threshold derivation reads these
/// shadow rows only; judged quality is read separately by [`recent_quality_summary`].
async fn recent_evidence_samples(
    pool: &PgPool,
    policy: &LayaPolicy,
) -> Result<Vec<EvidenceSample>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT s.small_safe_choice, s.corroborating_choice,
                s.small_safe_probability, s.corroborating_probability,
                s.small_safe_margin, s.corroborating_margin,
                s.truncated, s.laya_latency_ms
           FROM inference_laya_shadow s
          WHERE s.tenant_id = $1
            AND s.traffic_class = $2
            AND s.created_at >= now() - make_interval(hours => $3)
            AND s.small_safe_probability IS NOT NULL
            AND s.corroborating_probability IS NOT NULL
          ORDER BY s.created_at DESC
          LIMIT $4",
    )
    .bind(policy.tenant_id)
    .bind(policy.traffic_class.as_str())
    .bind(EVIDENCE_WINDOW_HOURS)
    .bind(EVIDENCE_ROW_LIMIT)
    .fetch_all(pool)
    .await?;

    let mut samples = Vec::with_capacity(rows.len());
    for row in rows {
        let small_safe_probability: Option<f64> = row.try_get("small_safe_probability")?;
        let corroborating_probability: Option<f64> = row.try_get("corroborating_probability")?;
        let (Some(small_safe_probability), Some(corroborating_probability)) =
            (small_safe_probability, corroborating_probability)
        else {
            continue;
        };
        if !small_safe_probability.is_finite() || !corroborating_probability.is_finite() {
            continue;
        }
        let small_choice: Option<String> = row.try_get("small_safe_choice")?;
        let corroborating_choice: Option<String> = row.try_get("corroborating_choice")?;
        let small_margin: Option<f64> = row.try_get("small_safe_margin")?;
        let corroborating_margin: Option<f64> = row.try_get("corroborating_margin")?;
        let margin = match (small_margin, corroborating_margin) {
            (Some(left), Some(right)) => left.min(right).max(0.0),
            (Some(value), None) | (None, Some(value)) => value.max(0.0),
            (None, None) => 0.0,
        };
        let truncated: bool = row.try_get("truncated")?;
        let laya_latency_ms: i32 = row.try_get("laya_latency_ms")?;
        let agrees = match (small_choice.as_deref(), corroborating_choice.as_deref()) {
            (Some(small), Some(corroborating)) => {
                small == crate::laya::SMALL_CHOICE
                    && corroborating == crate::laya::CORROBORATING_SAFE_CHOICE
            }
            _ => small_safe_probability > 0.5 && corroborating_probability > 0.5,
        };
        samples.push(EvidenceSample {
            small_safe_probability,
            corroborating_probability,
            margin,
            agrees,
            truncated,
            expected_saving_ms: DEFAULT_EXPECTED_SAVING_MS,
            laya_latency_ms: f64::from(laya_latency_ms.max(0)),
        });
    }
    Ok(samples)
}

/// Read judged candidate/control quality samples directly from `inference_quality_sample` for
/// one tenant/class. No shadow join exists: the shadow, holdout and quality sampling buckets are
/// disjoint, so quality evidence must be aggregated by arm directly.
async fn recent_quality_summary(
    pool: &PgPool,
    tenant_id: Uuid,
    traffic_class: crate::laya::TrafficClass,
) -> Result<QualitySummary, sqlx::Error> {
    let row = sqlx::query(
        "SELECT count(*) FILTER (WHERE arm = 'candidate' AND judge_score IS NOT NULL)::bigint
                    AS candidate_samples,
                count(*) FILTER (WHERE arm = 'control' AND judge_score IS NOT NULL)::bigint
                    AS control_samples,
                avg(judge_score) FILTER (WHERE arm = 'candidate' AND judge_score IS NOT NULL)
                    ::double precision AS candidate_avg,
                avg(judge_score) FILTER (WHERE arm = 'control' AND judge_score IS NOT NULL)
                    ::double precision AS control_avg
           FROM inference_quality_sample
          WHERE tenant_id = $1
            AND traffic_class = $2
            AND created_at >= now() - make_interval(hours => $3)",
    )
    .bind(tenant_id)
    .bind(traffic_class.as_str())
    .bind(EVIDENCE_WINDOW_HOURS)
    .fetch_one(pool)
    .await?;
    let candidate_samples: i64 = row.try_get("candidate_samples")?;
    let control_samples: i64 = row.try_get("control_samples")?;
    Ok(QualitySummary {
        candidate_samples: usize::try_from(candidate_samples.max(0)).unwrap_or(usize::MAX),
        control_samples: usize::try_from(control_samples.max(0)).unwrap_or(usize::MAX),
        candidate_avg: row.try_get("candidate_avg")?,
        control_avg: row.try_get("control_avg")?,
    })
}

/// Read judged candidate/control quality samples across every tenant that resolves to the
/// tenant-agnostic default for `traffic_class` in the evidence window. Tenants with any
/// per-tenant override row for the same class are excluded.
async fn recent_default_quality_summary(
    pool: &PgPool,
    traffic_class: crate::laya::TrafficClass,
) -> Result<QualitySummary, sqlx::Error> {
    let row = sqlx::query(
        "SELECT count(*) FILTER (WHERE q.arm = 'candidate' AND q.judge_score IS NOT NULL)::bigint
                    AS candidate_samples,
                count(*) FILTER (WHERE q.arm = 'control' AND q.judge_score IS NOT NULL)::bigint
                    AS control_samples,
                avg(q.judge_score) FILTER (WHERE q.arm = 'candidate' AND q.judge_score IS NOT NULL)
                    ::double precision AS candidate_avg,
                avg(q.judge_score) FILTER (WHERE q.arm = 'control' AND q.judge_score IS NOT NULL)
                    ::double precision AS control_avg
           FROM inference_quality_sample q
          WHERE q.traffic_class = $1
            AND q.created_at >= now() - make_interval(hours => $2)
            AND NOT EXISTS (
                SELECT 1
                  FROM inference_laya_policy p
                 WHERE p.tenant_id = q.tenant_id
                   AND p.traffic_class = q.traffic_class
            )",
    )
    .bind(traffic_class.as_str())
    .bind(EVIDENCE_WINDOW_HOURS)
    .fetch_one(pool)
    .await?;
    let candidate_samples: i64 = row.try_get("candidate_samples")?;
    let control_samples: i64 = row.try_get("control_samples")?;
    Ok(QualitySummary {
        candidate_samples: usize::try_from(candidate_samples.max(0)).unwrap_or(usize::MAX),
        control_samples: usize::try_from(control_samples.max(0)).unwrap_or(usize::MAX),
        candidate_avg: row.try_get("candidate_avg")?,
        control_avg: row.try_get("control_avg")?,
    })
}

async fn policy_updater_body(
    pool: &PgPool,
    cache: &LayaPolicyCache,
    config: &Config,
    shutdown: &mut Option<watch::Receiver<bool>>,
) -> Result<(usize, bool), sqlx::Error> {
    let snapshot = match cancellable(shutdown, load_policy_snapshot(pool)).await {
        Some(result) => result?,
        None => return Ok((0, true)),
    };
    let crate::laya_policy::PolicySnapshot {
        overrides,
        defaults,
    } = snapshot;
    let mut stored = 0usize;
    for current in overrides {
        if is_cancelled(shutdown) {
            return Ok((stored, true));
        }
        // An explicit mode=off row is the tenant kill switch; never churn its version.
        if current.mode == crate::laya_policy::PolicyMode::Off {
            continue;
        }
        let samples = match cancellable(shutdown, recent_evidence_samples(pool, &current)).await {
            Some(result) => result?,
            None => return Ok((stored, true)),
        };
        let quality = match cancellable(
            shutdown,
            recent_quality_summary(pool, current.tenant_id, current.traffic_class),
        )
        .await
        {
            Some(result) => result?,
            None => return Ok((stored, true)),
        };
        let evidence = PolicyEvidence {
            samples,
            previous: Some(current.clone()),
            holdout_percent: current.holdout_percent,
            quality_floor: current.quality_floor,
            max_routed_share_percent: current.max_routed_share_percent,
            min_net_saving_ms: current.min_net_saving_ms,
            quality: Some(quality),
        };
        let mut derived = derive_policy(current.tenant_id, current.traffic_class, &evidence);
        // A preserved policy comes back unchanged: store nothing and leave the audited row and
        // its guards exactly as written.
        if derived == current {
            continue;
        }
        // Guards are policy columns: preserve the live guard, else seed from the boot default.
        derived.max_prompt_tokens = current
            .max_prompt_tokens
            .or(config.laya_guard_max_prompt_tokens);
        derived.max_completion_tokens = current
            .max_completion_tokens
            .or(config.laya_guard_max_completion_tokens);
        derived.max_laya_latency_ms = current
            .max_laya_latency_ms
            .or(config.laya_guard_max_laya_latency_ms);
        let backoff = derived
            .evidence
            .get("backoff")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let breach_reason =
            derived.evidence.get("reason").and_then(Value::as_str) == Some("quality_floor_breach");
        if backoff && breach_reason {
            crate::metrics::record_laya_quality_floor_breach(derived.traffic_class.as_str());
        }
        if derived.same_routing_as(&current) {
            continue;
        }
        if is_cancelled(shutdown) {
            return Ok((stored, true));
        }
        derived.version = current.version.saturating_add(1);
        // The bounded write commits before a cancel takes effect, so an audited version is never
        // dropped half-way; cancellation is observed before the next unit of work.
        store_policy(pool, &derived).await?;
        stored += 1;
    }
    for current in defaults {
        if is_cancelled(shutdown) {
            return Ok((stored, true));
        }
        if current.mode != PolicyMode::Enforce || !current.enabled {
            continue;
        }
        let quality = match cancellable(
            shutdown,
            recent_default_quality_summary(pool, current.traffic_class),
        )
        .await
        {
            Some(result) => result?,
            None => return Ok((stored, true)),
        };
        let Some(mut backed_off) = quality_floor_backoff(&current, &quality, current.quality_floor)
        else {
            continue;
        };
        if let Some(object) = backed_off.evidence.as_object_mut() {
            object.insert("scope".to_owned(), Value::String("default".to_owned()));
        }
        if is_cancelled(shutdown) {
            return Ok((stored, true));
        }
        store_default_policy(pool, &backed_off).await?;
        crate::metrics::record_laya_quality_floor_breach(current.traffic_class.as_str());
        tracing::warn!(
            traffic_class = current.traffic_class.as_str(),
            candidate_samples = quality.candidate_samples,
            control_samples = quality.control_samples,
            candidate_avg = ?quality.candidate_avg,
            control_avg = ?quality.control_avg,
            quality_floor = current.quality_floor,
            "laya default policy backed off on quality-floor breach"
        );
        stored += 1;
    }
    let refreshed = match cancellable(shutdown, load_policy_snapshot(pool)).await {
        Some(result) => result?,
        None => return Ok((stored, true)),
    };
    cache.replace_snapshot(refreshed);
    let _ = cancellable(shutdown, crate::quality::refresh_judge_metrics(pool)).await;
    Ok((stored, false))
}

/// Run one policy-updater pass under the `policy_updater` lease. Returns the number of stored
/// policy versions (0 when the lease is held elsewhere or no routing changed).
pub async fn run_policy_updater_once(
    pool: &PgPool,
    cache: &LayaPolicyCache,
    config: &Config,
    holder: &str,
) -> Result<usize, sqlx::Error> {
    run_policy_updater_once_with_shutdown(pool, cache, config, holder, None).await
}

/// Cancellation-aware twin of [`run_policy_updater_once`]: on shutdown the pass stops at the next
/// bounded step or aborts an in-flight read, then releases the lease before returning. A cancelled
/// pass is not recorded as a successful updater run.
pub async fn run_policy_updater_once_with_shutdown(
    pool: &PgPool,
    cache: &LayaPolicyCache,
    config: &Config,
    holder: &str,
    mut shutdown: Option<watch::Receiver<bool>>,
) -> Result<usize, sqlx::Error> {
    if is_cancelled(&shutdown) {
        return Ok(0);
    }
    let Some(lease) = acquire_lease(
        pool,
        LEASE_POLICY_UPDATER,
        holder,
        config.laya_lease_ttl_seconds,
    )
    .await?
    else {
        crate::metrics::record_laya_updater_run("lease_busy");
        return Ok(0);
    };
    let result = policy_updater_body(pool, cache, config, &mut shutdown).await;
    let _ = release_lease(pool, &lease.worker, &lease.holder_id).await;
    match &result {
        Ok((_, false)) => {
            crate::metrics::record_laya_updater_run("ok");
            let seconds = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs())
                .unwrap_or(0);
            crate::metrics::set_laya_updater_last_success(seconds);
        }
        Ok((_, true)) => {
            tracing::info!("laya policy updater pass cancelled; lease released");
        }
        Err(_) => crate::metrics::record_laya_updater_run("error"),
    }
    result.map(|(stored, _)| stored)
}

/// The pgx-vLLM judge client: OpenAI-compatible chat completions with the vLLM bearer token.
pub struct JudgeClient {
    http: reqwest::Client,
    url: String,
    model: String,
    token: Option<LicenceToken>,
}

impl JudgeClient {
    pub fn from_config(config: &Config) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_millis(config.laya_judge_timeout_ms))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            http,
            url: format!(
                "{}/chat/completions",
                config.laya_judge_url.trim().trim_end_matches('/')
            ),
            model: config.laya_judge_model.clone(),
            token: config.vllm_licence_token.clone(),
        }
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    async fn score(
        &self,
        request_excerpt: Option<&str>,
        response_text: &str,
    ) -> Result<f64, String> {
        let Some(token) = self.token.as_ref() else {
            return Err("no_token".to_owned());
        };
        // `quality::request_excerpt` already stores the `QUESTION:` prefix. Strip any leading
        // copies here so the judge prompt carries exactly one QUESTION section, while an old row
        // without the prefix still gets one.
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
        let body = json!({
            "model": self.model,
            "messages": [
                {"role": "system", "content": JUDGE_SYSTEM_PROMPT},
                {"role": "user", "content": format!("{question}\n\nANSWER:\n{answer}")},
            ],
            "temperature": 0,
            "max_tokens": 256,
            "reasoning_effort": "none",
        });
        let response = self
            .http
            .post(&self.url)
            .bearer_auth(token.expose())
            .json(&body)
            .send()
            .await
            .map_err(|error| {
                if error.is_timeout() {
                    "timeout".to_owned()
                } else {
                    "connect".to_owned()
                }
            })?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("http_{}", status.as_u16()));
        }
        let value: Value = response.json().await.map_err(|error| {
            if error.is_timeout() {
                "timeout".to_owned()
            } else {
                "invalid_body".to_owned()
            }
        })?;
        let content = value
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| choices.first())
            .and_then(|choice| choice.get("message"))
            .and_then(|message| message.get("content"))
            .and_then(Value::as_str)
            .ok_or_else(|| "invalid_body".to_owned())?;
        parse_judge_score(content).ok_or_else(|| "invalid_body".to_owned())
    }
}

fn strip_code_fences(content: &str) -> &str {
    let trimmed = content.trim();
    let Some(rest) = trimmed.strip_prefix("```") else {
        return trimmed;
    };
    let rest = rest.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let rest = rest.trim_start_matches('\n').trim_start();
    rest.strip_suffix("```")
        .map(str::trim)
        .unwrap_or_else(|| rest.trim())
}

fn score_from_value(value: &Value) -> Option<f64> {
    let score = value.get("score")?.as_f64()?;
    if score.is_finite() {
        Some(score.clamp(0.0, 1.0))
    } else {
        None
    }
}

/// Extract balanced top-level JSON objects from prose, never splitting a quoted brace.
fn balanced_json_objects(text: &str) -> Vec<String> {
    let mut objects = Vec::new();
    let mut depth = 0usize;
    let mut start: Option<usize> = None;
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in text.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => {
                if depth == 0 {
                    start = Some(index);
                }
                depth += 1;
            }
            '}' if depth > 0 => {
                depth -= 1;
                if depth == 0
                    && let Some(begin) = start.take()
                    && let Some(end) = index.checked_add(ch.len_utf8())
                {
                    objects.push(text[begin..end].to_owned());
                }
            }
            _ => {}
        }
    }
    objects
}

fn parse_judge_score(content: &str) -> Option<f64> {
    let text = strip_code_fences(content);
    if let Ok(value) = serde_json::from_str::<Value>(text)
        && let Some(score) = score_from_value(&value)
    {
        return Some(score);
    }
    for object in balanced_json_objects(content) {
        if let Ok(value) = serde_json::from_str::<Value>(&object)
            && let Some(score) = score_from_value(&value)
        {
            return Some(score);
        }
    }
    None
}

fn is_cancelled(shutdown: &Option<watch::Receiver<bool>>) -> bool {
    shutdown.as_ref().is_some_and(|receiver| *receiver.borrow())
}

async fn wait_for_cancel(shutdown: &mut Option<watch::Receiver<bool>>) {
    if let Some(receiver) = shutdown.as_mut() {
        if *receiver.borrow() {
            return;
        }
        let _ = receiver.changed().await;
    } else {
        std::future::pending::<()>().await;
    }
}

/// Run one bounded await step unless shutdown fires first. The dropped future is cancelled; the
/// caller still owns the lease and explicitly releases it after this returns `None` or a result.
async fn cancellable<T>(
    shutdown: &mut Option<watch::Receiver<bool>>,
    future: impl Future<Output = T>,
) -> Option<T> {
    if is_cancelled(shutdown) {
        return None;
    }
    if shutdown.is_none() {
        return Some(future.await);
    }
    tokio::select! {
        biased;
        _ = wait_for_cancel(shutdown) => None,
        value = future => Some(value),
    }
}

async fn judge_body(
    pool: &PgPool,
    judge: &JudgeClient,
    config: &Config,
    lease: &Lease,
    mut shutdown: Option<watch::Receiver<bool>>,
) -> Result<usize, sqlx::Error> {
    if judge.token.is_none() {
        tracing::warn!(
            "INFERENCE_ROUTER_VLLM_LICENCE_TOKEN is absent; pending Laya quality samples are not judged"
        );
        return Ok(0);
    }
    let pending = match cancellable(
        &mut shutdown,
        crate::quality::pending_judge_samples(pool, config.laya_judge_batch_size),
    )
    .await
    {
        Some(result) => result?,
        None => return Ok(0),
    };
    if pending.is_empty() {
        let _ = cancellable(&mut shutdown, crate::quality::refresh_judge_metrics(pool)).await;
        return Ok(0);
    }
    let semaphore = Semaphore::new(config.laya_judge_max_concurrency.max(1));
    let pace = Duration::from_secs_f64(60.0 / JUDGE_RATE_PER_MINUTE);
    let mut processed = 0usize;
    for (index, (sample_id, response_text, request_excerpt, attempts)) in
        pending.into_iter().enumerate()
    {
        if is_cancelled(&shutdown) {
            break;
        }
        let Ok(_permit) = semaphore.acquire().await else {
            break;
        };
        let renewed = match cancellable(
            &mut shutdown,
            renew_lease(
                pool,
                &lease.worker,
                &lease.holder_id,
                config.laya_lease_ttl_seconds,
            ),
        )
        .await
        {
            Some(result) => result?,
            None => break,
        };
        if !renewed {
            break;
        }
        if index > 0 && !pace.is_zero() {
            if shutdown.is_some() {
                tokio::select! {
                    _ = tokio::time::sleep(pace) => {}
                    _ = wait_for_cancel(&mut shutdown) => break,
                }
            } else {
                tokio::time::sleep(pace).await;
            }
        }
        let result = if shutdown.is_some() {
            tokio::select! {
                result = judge.score(request_excerpt.as_deref(), &response_text) => result,
                _ = wait_for_cancel(&mut shutdown) => break,
            }
        } else {
            judge
                .score(request_excerpt.as_deref(), &response_text)
                .await
        };
        match crate::quality::record_judge_result_attempt(
            pool,
            sample_id,
            attempts,
            judge.model(),
            JUDGE_RUBRIC_VERSION,
            result,
        )
        .await
        {
            Ok(true) => processed += 1,
            Ok(false) => tracing::debug!(
                sample_id,
                "laya judge result update skipped: stale attempt or already scored"
            ),
            Err(error) => {
                tracing::warn!(%error, sample_id, "laya judge result write failed");
            }
        }
    }
    let _ = cancellable(&mut shutdown, crate::quality::refresh_judge_metrics(pool)).await;
    Ok(processed)
}

async fn run_judge_once_with_shutdown(
    pool: &PgPool,
    judge: &JudgeClient,
    config: &Config,
    holder: &str,
    shutdown: Option<watch::Receiver<bool>>,
) -> Result<usize, sqlx::Error> {
    if is_cancelled(&shutdown) {
        return Ok(0);
    }
    let Some(lease) =
        acquire_lease(pool, LEASE_JUDGE, holder, config.laya_lease_ttl_seconds).await?
    else {
        return Ok(0);
    };
    let result = judge_body(pool, judge, config, &lease, shutdown).await;
    let _ = release_lease(pool, &lease.worker, &lease.holder_id).await;
    result
}

/// Run one judge pass under the `judge` lease. Judge failures are recorded on the sample as a
/// bounded error and counted; they never fail the pass or touch routing.
pub async fn run_judge_once(
    pool: &PgPool,
    judge: &JudgeClient,
    config: &Config,
    holder: &str,
) -> Result<usize, sqlx::Error> {
    run_judge_once_with_shutdown(pool, judge, config, holder, None).await
}

/// Run one retention pass under the `retention` lease. Policy history is never purged.
pub async fn run_retention_once(
    pool: &PgPool,
    config: &Config,
    holder: &str,
) -> Result<(u64, u64), sqlx::Error> {
    run_retention_once_with_shutdown(pool, config, holder, None).await
}

/// Cancellation-aware retention pass: the DELETE transaction is raced against shutdown, and the
/// lease is explicitly released before returning even when the pass was cancelled.
pub async fn run_retention_once_with_shutdown(
    pool: &PgPool,
    config: &Config,
    holder: &str,
    mut shutdown: Option<watch::Receiver<bool>>,
) -> Result<(u64, u64), sqlx::Error> {
    if is_cancelled(&shutdown) {
        return Ok((0, 0));
    }
    let Some(lease) =
        acquire_lease(pool, LEASE_RETENTION, holder, config.laya_lease_ttl_seconds).await?
    else {
        return Ok((0, 0));
    };
    let result = cancellable(
        &mut shutdown,
        crate::ledger::purge_laya_retention(pool, config.laya_retention_days),
    )
    .await;
    let _ = release_lease(pool, &lease.worker, &lease.holder_id).await;
    match result {
        Some(result) => result,
        None => {
            tracing::info!("laya retention pass cancelled; lease released");
            Ok((0, 0))
        }
    }
}

async fn policy_epoch_poll_loop(
    pool: PgPool,
    cache: Arc<LayaPolicyCache>,
    every: Duration,
    mut shutdown: Option<watch::Receiver<bool>>,
) {
    let mut last: Option<i64> = None;
    loop {
        if is_cancelled(&shutdown) {
            break;
        }
        if shutdown.is_some() {
            tokio::select! {
                _ = tokio::time::sleep(every) => {}
                _ = wait_for_cancel(&mut shutdown) => break,
            }
        } else {
            tokio::time::sleep(every).await;
        }
        if is_cancelled(&shutdown) {
            break;
        }
        let epoch = match cancellable(
            &mut shutdown,
            sqlx::query_scalar::<_, i64>("SELECT epoch FROM policy_epoch WHERE id = 1")
                .fetch_one(&pool),
        )
        .await
        {
            Some(Ok(epoch)) => epoch,
            Some(Err(error)) => {
                tracing::warn!(%error, "laya policy epoch poll failed");
                continue;
            }
            None => break,
        };
        if last != Some(epoch) {
            match cancellable(&mut shutdown, load_policy_snapshot(&pool)).await {
                Some(Ok(snapshot)) => {
                    cache.replace_snapshot(snapshot);
                    if last.is_some() {
                        tracing::info!(epoch, "laya policy epoch moved; cache refreshed");
                    }
                    last = Some(epoch);
                }
                Some(Err(error)) => {
                    tracing::warn!(%error, "laya policy cache refresh failed");
                }
                None => break,
            }
        }
        let _ = cancellable(&mut shutdown, crate::quality::refresh_judge_metrics(&pool)).await;
    }
    tracing::info!("laya policy epoch poller stopped");
}

/// Reload `cache` whenever `policy_epoch` differs from the last epoch this poller applied
/// successfully. The first poll always reloads and a failed reload leaves the epoch unrecorded
/// so the next tick retries.
pub fn spawn_laya_policy_epoch_poller(
    pool: PgPool,
    cache: Arc<LayaPolicyCache>,
    every: Duration,
) -> JoinHandle<()> {
    tokio::spawn(policy_epoch_poll_loop(pool, cache, every, None))
}

/// A cloneable trigger that cancels the Laya workers without waiting for HTTP drain. `main`
/// calls `cancel()` from the graceful-shutdown signal so judge/updater/retention stop immediately
/// while in-flight request streams are still draining.
#[derive(Clone)]
pub struct LayaCancelHandle {
    shutdown: watch::Sender<bool>,
}

impl LayaCancelHandle {
    pub fn cancel(&self) {
        let _ = self.shutdown.send(true);
    }
}

/// Handles for the spawned Laya background loops; `shutdown` cancels them cooperatively and
/// waits for their leases to be released within a bounded drain. Each worker's lease holder id is
/// tracked so an aborted task can still have its lease explicitly released.
pub struct LayaWorkerHandles {
    shutdown: watch::Sender<bool>,
    tasks: Vec<(&'static str, JoinHandle<()>)>,
    pool: PgPool,
    leases: Vec<(&'static str, String)>,
}

impl LayaWorkerHandles {
    /// A handle that can signal cancellation immediately (used at the start of SIGTERM handling,
    /// concurrently with the HTTP server's graceful drain).
    pub fn cancel_handle(&self) -> LayaCancelHandle {
        LayaCancelHandle {
            shutdown: self.shutdown.clone(),
        }
    }

    /// Cancel the workers now; `shutdown` waits for them to finish and releases their leases.
    pub fn cancel(&self) {
        let _ = self.shutdown.send(true);
    }

    pub async fn shutdown(mut self, timeout: Duration) -> bool {
        let _ = self.shutdown.send(true);
        let deadline = tokio::time::Instant::now() + timeout;
        let mut clean = true;
        for (name, mut task) in self.tasks.drain(..) {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            match tokio::time::timeout(remaining, &mut task).await {
                Ok(_) => {}
                Err(_) => {
                    task.abort();
                    let _ = task.await;
                    clean = false;
                    tracing::warn!(
                        worker = name,
                        "laya worker did not stop within the shutdown drain; aborted"
                    );
                }
            }
        }
        // Guarantee the lease rows do not outlive shutdown: a pass normally releases its own
        // lease, but an aborted task cannot run its cleanup, so release by the tracked holder id.
        for (worker, holder) in &self.leases {
            match tokio::time::timeout(
                Duration::from_secs(1),
                release_lease(&self.pool, worker, holder.as_str()),
            )
            .await
            {
                Ok(Ok(true)) => {
                    tracing::warn!(
                        worker = *worker,
                        "released a Laya worker lease left by a stopped worker"
                    );
                }
                Ok(Ok(false)) => {}
                Ok(Err(error)) => {
                    clean = false;
                    tracing::warn!(
                        %error,
                        worker = *worker,
                        "failed to release the Laya worker lease on shutdown"
                    );
                }
                Err(_) => {
                    clean = false;
                    tracing::warn!(
                        worker = *worker,
                        "timed out releasing the Laya worker lease on shutdown"
                    );
                }
            }
        }
        clean
    }
}

/// Spawn the three periodic Laya background loops plus the policy epoch poller and the DB-metrics
/// refresh loop. Each ticks immediately, then sleeps its configured interval; every loop observes
/// the returned cancellation handle so SIGTERM stops the workers and releases their leases.
pub fn spawn_laya_workers(
    pool: PgPool,
    cache: Arc<LayaPolicyCache>,
    config: Config,
) -> LayaWorkerHandles {
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let mut tasks: Vec<(&'static str, JoinHandle<()>)> = Vec::new();
    let pool_for_handles = pool.clone();
    let mut leases: Vec<(&'static str, String)> = Vec::new();
    let poll_every = Duration::from_secs_f64(config.policy_epoch_poll_seconds.max(0.1));
    tasks.push((
        "epoch_poller",
        tokio::spawn(policy_epoch_poll_loop(
            pool.clone(),
            Arc::clone(&cache),
            poll_every,
            Some(shutdown_rx.clone()),
        )),
    ));

    let updater_pool = pool.clone();
    let updater_cache = Arc::clone(&cache);
    let updater_config = config.clone();
    let updater_holder = holder_id();
    leases.push((LEASE_POLICY_UPDATER, updater_holder.clone()));
    let mut updater_shutdown = Some(shutdown_rx.clone());
    tasks.push((
        "policy_updater",
        tokio::spawn(async move {
            let holder = updater_holder;
            let interval = Duration::from_secs_f64(updater_config.laya_updater_interval_seconds);
            loop {
                if is_cancelled(&updater_shutdown) {
                    break;
                }
                match run_policy_updater_once_with_shutdown(
                    &updater_pool,
                    &updater_cache,
                    &updater_config,
                    &holder,
                    updater_shutdown.clone(),
                )
                .await
                {
                    Ok(stored) => {
                        if stored > 0 {
                            tracing::info!(stored, "laya policy updater stored policy versions");
                        }
                    }
                    Err(error) => tracing::warn!(%error, "laya policy updater failed"),
                }
                if is_cancelled(&updater_shutdown) {
                    break;
                }
                tokio::select! {
                    _ = tokio::time::sleep(interval) => {}
                    _ = wait_for_cancel(&mut updater_shutdown) => break,
                }
            }
            tracing::info!("laya policy updater stopped");
        }),
    ));

    if config.vllm_licence_token.is_some() {
        let judge = JudgeClient::from_config(&config);
        let judge_pool = pool.clone();
        let judge_config = config.clone();
        let judge_holder = holder_id();
        leases.push((LEASE_JUDGE, judge_holder.clone()));
        let mut judge_shutdown = Some(shutdown_rx.clone());
        tasks.push((
            "judge",
            tokio::spawn(async move {
                let holder = judge_holder;
                let interval = Duration::from_secs_f64(judge_config.laya_judge_interval_seconds);
                loop {
                    if is_cancelled(&judge_shutdown) {
                        break;
                    }
                    match run_judge_once_with_shutdown(
                        &judge_pool,
                        &judge,
                        &judge_config,
                        &holder,
                        judge_shutdown.clone(),
                    )
                    .await
                    {
                        Ok(processed) => {
                            if processed > 0 {
                                tracing::info!(processed, "laya judge processed quality samples");
                            }
                        }
                        Err(error) => tracing::warn!(%error, "laya judge worker failed"),
                    }
                    if is_cancelled(&judge_shutdown) {
                        break;
                    }
                    tokio::select! {
                        _ = tokio::time::sleep(interval) => {}
                        _ = wait_for_cancel(&mut judge_shutdown) => break,
                    }
                }
                tracing::info!("laya judge worker stopped");
            }),
        ));
    } else {
        tracing::info!(
            "laya judge worker not spawned: INFERENCE_ROUTER_VLLM_LICENCE_TOKEN is unset"
        );
    }

    let retention_config = config;
    let retention_holder = holder_id();
    leases.push((LEASE_RETENTION, retention_holder.clone()));
    let mut retention_shutdown = Some(shutdown_rx);
    tasks.push((
        "retention",
        tokio::spawn(async move {
            let holder = retention_holder;
            let interval =
                Duration::from_secs_f64(retention_config.laya_retention_interval_seconds);
            loop {
                if is_cancelled(&retention_shutdown) {
                    break;
                }
                match run_retention_once_with_shutdown(
                    &pool,
                    &retention_config,
                    &holder,
                    retention_shutdown.clone(),
                )
                .await
                {
                    Ok((shadow, quality)) => {
                        tracing::info!(shadow, quality, "laya retention purged rows");
                    }
                    Err(error) => tracing::warn!(%error, "laya retention worker failed"),
                }
                if is_cancelled(&retention_shutdown) {
                    break;
                }
                tokio::select! {
                    _ = tokio::time::sleep(interval) => {}
                    _ = wait_for_cancel(&mut retention_shutdown) => break,
                }
            }
            tracing::info!("laya retention worker stopped");
        }),
    ));

    LayaWorkerHandles {
        shutdown: shutdown_tx,
        tasks,
        pool: pool_for_handles,
        leases,
    }
}
