//! Lease-owned Laya background workers: policy updater, asynchronous pgx-vLLM judge and
//! retention. The request path never writes a policy, never calls the judge and never waits for
//! retention; each worker takes a single-statement Postgres lease, does bounded work, refreshes
//! the cache where relevant and releases the lease.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::config::{Config, LicenceToken};
use crate::laya_policy::{
    EvidenceSample, LayaPolicy, LayaPolicyCache, PolicyEvidence, derive_policy, load_all_policies,
    store_policy,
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
/// Longest judge response prefix forwarded to the rubric prompt.
const JUDGE_RESPONSE_CHAR_LIMIT: usize = 8000;

/// The fixed judge rubric version recorded on every judged sample.
pub const JUDGE_RUBRIC_VERSION: &str = "laya_response_v1";

const JUDGE_SYSTEM_PROMPT: &str = "You are a strict evaluator. Score how well the ANSWER \
    addresses the QUESTION, on a 0.0 to 1.0 scale. Rubric: 1.0 = complete, correct and directly \
    answers the question; 0.75 = mostly correct with minor gaps; 0.5 = partially correct; \
    0.25 = largely incorrect or evasive; 0.0 = wrong, empty or unrelated. Reply with only a JSON \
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

/// Read recent shadow observations for one tenant/class, with each row's latest judged quality
/// score attached, and turn them into policy-updater evidence samples.
async fn recent_evidence_samples(
    pool: &PgPool,
    policy: &LayaPolicy,
) -> Result<Vec<EvidenceSample>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT s.small_safe_choice, s.corroborating_choice,
                s.small_safe_probability, s.corroborating_probability,
                s.small_safe_margin, s.corroborating_margin,
                s.truncated, s.laya_latency_ms,
                (SELECT q.judge_score
                   FROM inference_quality_sample q
                  WHERE q.tenant_id = s.tenant_id
                    AND q.traffic_class = s.traffic_class
                    AND q.request_sha256 = s.request_sha256
                    AND q.judge_score IS NOT NULL
                  ORDER BY q.created_at DESC
                  LIMIT 1) AS judge_score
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
        let judge_score: Option<f64> = row.try_get("judge_score")?;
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
            quality_score: judge_score,
        });
    }
    Ok(samples)
}

async fn policy_updater_body(
    pool: &PgPool,
    cache: &LayaPolicyCache,
    config: &Config,
) -> Result<usize, sqlx::Error> {
    let policies = load_all_policies(pool).await?;
    let mut stored = 0usize;
    for current in policies {
        let samples = recent_evidence_samples(pool, &current).await?;
        // No judged quality evidence means no basis to change an audited policy: shadow rows
        // are unjudged and an empty window would otherwise be read as a quality-floor breach
        // and auto-disable the policy. Leave the live row exactly as written.
        if !samples.iter().any(|sample| sample.quality_score.is_some()) {
            continue;
        }
        let evidence = PolicyEvidence {
            samples,
            previous: Some(current.clone()),
            holdout_percent: current.holdout_percent,
            quality_floor: current.quality_floor,
            max_routed_share_percent: current.max_routed_share_percent,
            min_net_saving_ms: current.min_net_saving_ms,
        };
        let mut derived = derive_policy(current.tenant_id, current.traffic_class, &evidence);
        // A preserved policy comes back unchanged (no eligible judged sample): store nothing and
        // leave the audited row and its guards exactly as written.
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
        // Only a real quality-floor backoff counts as a breach.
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
        derived.version = current.version.saturating_add(1);
        store_policy(pool, &derived).await?;
        stored += 1;
    }
    let refreshed = load_all_policies(pool).await?;
    cache.replace_all(refreshed);
    Ok(stored)
}

/// Run one policy-updater pass under the `policy_updater` lease. Returns the number of stored
/// policy versions (0 when the lease is held elsewhere or no routing changed).
pub async fn run_policy_updater_once(
    pool: &PgPool,
    cache: &LayaPolicyCache,
    config: &Config,
    holder: &str,
) -> Result<usize, sqlx::Error> {
    let Some(lease) = acquire_lease(
        pool,
        LEASE_POLICY_UPDATER,
        holder,
        config.laya_lease_ttl_seconds,
    )
    .await?
    else {
        return Ok(0);
    };
    let result = policy_updater_body(pool, cache, config).await;
    let _ = release_lease(pool, &lease.worker, &lease.holder_id).await;
    result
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

    async fn score(&self, response_text: &str) -> Result<f64, String> {
        let Some(token) = self.token.as_ref() else {
            return Err("no_token".to_owned());
        };
        let answer: String = response_text
            .chars()
            .take(JUDGE_RESPONSE_CHAR_LIMIT)
            .collect();
        let body = json!({
            "model": self.model,
            "messages": [
                {"role": "system", "content": JUDGE_SYSTEM_PROMPT},
                {"role": "user", "content": format!("ANSWER:\n{answer}")},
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

fn parse_judge_score(content: &str) -> Option<f64> {
    let text = strip_code_fences(content);
    let value = match serde_json::from_str::<Value>(text) {
        Ok(value) => value,
        Err(_) => {
            let start = text.find('{')?;
            let end = text.rfind('}')?;
            if start >= end {
                return None;
            }
            serde_json::from_str::<Value>(&text[start..=end]).ok()?
        }
    };
    let score = value.get("score")?.as_f64()?;
    if score.is_finite() {
        Some(score.clamp(0.0, 1.0))
    } else {
        None
    }
}

async fn judge_body(
    pool: &PgPool,
    judge: &JudgeClient,
    config: &Config,
    lease: &Lease,
) -> Result<usize, sqlx::Error> {
    if judge.token.is_none() {
        tracing::warn!(
            "INFERENCE_ROUTER_VLLM_LICENCE_TOKEN is absent; pending Laya quality samples are not judged"
        );
        return Ok(0);
    }
    let pending = crate::quality::pending_judge_samples(pool, config.laya_judge_batch_size).await?;
    if pending.is_empty() {
        return Ok(0);
    }
    let semaphore = Semaphore::new(config.laya_judge_max_concurrency.max(1));
    let pace = Duration::from_secs_f64(60.0 / JUDGE_RATE_PER_MINUTE);
    let mut processed = 0usize;
    for (index, (sample_id, response_text)) in pending.into_iter().enumerate() {
        let Ok(_permit) = semaphore.acquire().await else {
            break;
        };
        if !renew_lease(
            pool,
            &lease.worker,
            &lease.holder_id,
            config.laya_lease_ttl_seconds,
        )
        .await?
        {
            continue;
        }
        if index > 0 && !pace.is_zero() {
            tokio::time::sleep(pace).await;
        }
        let result = judge.score(&response_text).await;
        match crate::quality::record_judge_result(
            pool,
            sample_id,
            judge.model(),
            JUDGE_RUBRIC_VERSION,
            result,
        )
        .await
        {
            Ok(()) => processed += 1,
            Err(error) => {
                tracing::warn!(%error, sample_id, "laya judge result write failed");
            }
        }
    }
    Ok(processed)
}

/// Run one judge pass under the `judge` lease. Judge failures are recorded on the sample as a
/// bounded error and counted; they never fail the pass or touch routing.
pub async fn run_judge_once(
    pool: &PgPool,
    judge: &JudgeClient,
    config: &Config,
    holder: &str,
) -> Result<usize, sqlx::Error> {
    let Some(lease) =
        acquire_lease(pool, LEASE_JUDGE, holder, config.laya_lease_ttl_seconds).await?
    else {
        return Ok(0);
    };
    let result = judge_body(pool, judge, config, &lease).await;
    let _ = release_lease(pool, &lease.worker, &lease.holder_id).await;
    result
}

/// Run one retention pass under the `retention` lease. Policy history is never purged.
pub async fn run_retention_once(
    pool: &PgPool,
    config: &Config,
    holder: &str,
) -> Result<(u64, u64), sqlx::Error> {
    let Some(lease) =
        acquire_lease(pool, LEASE_RETENTION, holder, config.laya_lease_ttl_seconds).await?
    else {
        return Ok((0, 0));
    };
    let result = crate::ledger::purge_laya_retention(pool, config.laya_retention_days).await;
    let _ = release_lease(pool, &lease.worker, &lease.holder_id).await;
    result
}

/// Reload `cache` whenever `policy_epoch` differs from the last epoch this poller applied
/// successfully. The first poll always reloads (so a write between the boot preload and the
/// first tick is not lost), and a failed reload leaves the epoch unrecorded so the next tick
/// retries instead of dropping the change. Admin writes and updater versions both bump the
/// epoch, so an arm or rollback reaches every replica within this interval.
pub fn spawn_laya_policy_epoch_poller(pool: PgPool, cache: Arc<LayaPolicyCache>, every: Duration) {
    tokio::spawn(async move {
        let mut last: Option<i64> = None;
        loop {
            tokio::time::sleep(every).await;
            match sqlx::query_scalar::<_, i64>("SELECT epoch FROM policy_epoch WHERE id = 1")
                .fetch_one(&pool)
                .await
            {
                Ok(epoch) => {
                    if last != Some(epoch) {
                        match load_all_policies(&pool).await {
                            Ok(policies) => {
                                cache.replace_all(policies);
                                if last.is_some() {
                                    tracing::info!(
                                        epoch,
                                        "laya policy epoch moved; cache refreshed"
                                    );
                                }
                                last = Some(epoch);
                            }
                            Err(error) => {
                                // Keep `last` unchanged so the next tick retries this epoch.
                                tracing::warn!(%error, "laya policy cache refresh failed");
                            }
                        }
                    }
                }
                Err(error) => tracing::warn!(%error, "laya policy epoch poll failed"),
            }
        }
    });
}

/// Spawn the three periodic Laya background loops plus the policy epoch poller. Each ticks
/// immediately, then sleeps its configured interval; each worker has its own holder id and logs
/// errors without exiting.
pub fn spawn_laya_workers(pool: PgPool, cache: Arc<LayaPolicyCache>, config: Config) {
    let poll_every = Duration::from_secs_f64(config.policy_epoch_poll_seconds.max(0.1));
    spawn_laya_policy_epoch_poller(pool.clone(), Arc::clone(&cache), poll_every);

    let updater_pool = pool.clone();
    let updater_cache = Arc::clone(&cache);
    let updater_config = config.clone();
    tokio::spawn(async move {
        let holder = holder_id();
        let interval = Duration::from_secs_f64(updater_config.laya_updater_interval_seconds);
        loop {
            match run_policy_updater_once(&updater_pool, &updater_cache, &updater_config, &holder)
                .await
            {
                Ok(stored) => {
                    if stored > 0 {
                        tracing::info!(stored, "laya policy updater stored policy versions");
                    }
                }
                Err(error) => tracing::warn!(%error, "laya policy updater failed"),
            }
            tokio::time::sleep(interval).await;
        }
    });

    if config.vllm_licence_token.is_some() {
        let judge = JudgeClient::from_config(&config);
        let judge_pool = pool.clone();
        let judge_config = config.clone();
        tokio::spawn(async move {
            let holder = holder_id();
            let interval = Duration::from_secs_f64(judge_config.laya_judge_interval_seconds);
            loop {
                match run_judge_once(&judge_pool, &judge, &judge_config, &holder).await {
                    Ok(processed) => {
                        if processed > 0 {
                            tracing::info!(processed, "laya judge processed quality samples");
                        }
                    }
                    Err(error) => tracing::warn!(%error, "laya judge worker failed"),
                }
                tokio::time::sleep(interval).await;
            }
        });
    } else {
        tracing::info!(
            "laya judge worker not spawned: INFERENCE_ROUTER_VLLM_LICENCE_TOKEN is unset"
        );
    }

    let retention_config = config;
    tokio::spawn(async move {
        let holder = holder_id();
        let interval = Duration::from_secs_f64(retention_config.laya_retention_interval_seconds);
        loop {
            match run_retention_once(&pool, &retention_config, &holder).await {
                Ok((shadow, quality)) => {
                    tracing::info!(shadow, quality, "laya retention purged rows");
                }
                Err(error) => tracing::warn!(%error, "laya retention worker failed"),
            }
            tokio::time::sleep(interval).await;
        }
    });
}
