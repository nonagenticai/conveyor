//! The Laya (Jev) shadow classifier: a detached observation of the tool-free requests the router
//! would route, recorded beside the deterministic route hint.
//!
//! SHADOW ONLY. The handler never awaits this module: [`record_shadow`] decides synchronously
//! (mode, token, sample, a free permit or the deterministic overflow bucket) and then spawns one
//! task that calls Laya and UPSERTs one latest-wins `inference_laya_shadow` row per
//! `request_sha256`. Nothing in `routing.rs` reads it, and there is no `enforce` path — a failure,
//! a timeout or a saturated permit can only lose an observation, never change or delay a
//! completion.
//!
//! Tool-bearing requests are never sent to Laya: the `/v1/systemone` wire contract carries only
//! `model`, `state` and `questions` (there is no tools field), so they record a structured abstain
//! row instead (`laya_error = 'abstain_tools'`, `tool_count`, `tool_names`) and the deterministic
//! tools rule keeps owning them. A future enforcement pass can never misroute one on this signal.
//!
//! When every classify permit is busy, admission is decided by a stable second hash bucket of
//! `request_sha256`: the selected overflow subset waits for a permit (bounded by one classify
//! timeout) and the rest are deterministically skipped, so coverage is a function of the request
//! fingerprint instead of instantaneous load.
//!
//! The endpoint is the licence-gated gateway (`https://api.nonagentic.ai/laya`, app `laya`),
//! the same path the agent API uses — no pod can dial the pgx bridge directly. The request is the
//! Jev System-1 contract: `POST /v1/systemone` with `model`, `state` (bounded conversation
//! context) and one fixed `score` question.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::config::LicenceToken;
use crate::contract::schemas::{ChatCompletionRequest, Role};
use crate::ledger::{self, ShadowRow};
use crate::route_hint::RouteHint;
use crate::state::AppState;

/// The fixed question id, mirrored in every stored `laya_probabilities` map.
const QUESTION_ID: &str = "complexity";

/// The answer bands map to routing actions: level 1 is small-model-safe, level 2 needs the
/// primary reasoning engine, and level 3 needs external data or tools. The examples are part of
/// the question so the classifier judges the task, not just its length.
const INSTRUCTIONS: &str = "Which model capability does answering the final user message require? Judge the task and conversation context, not wording or length.";
const CRITERIA: [&str; 3] = [
    "level 1 - small model: a direct answer needing no multi-step reasoning or code; e.g. extraction, rewriting, translation, a short summary, or a basic fact from general knowledge",
    "level 2 - primary reasoning model: writing or debugging code, maths, multi-step planning or analysis, or a task where a subtle mistake matters; no external data needed",
    "level 3 - external data or tools: current facts, live data, private documents, or an action outside the model's knowledge; e.g. checking today's status or looking up a record",
];

/// The Jev endpoint below the configured base URL.
pub const SYSTEMONE_PATH: &str = "/v1/systemone";

/// One accepted answer. `level` is 1-based (Jev's `score` is 0-based).
#[derive(Clone, Debug, PartialEq)]
pub struct LayaAnswer {
    pub level: i16,
    pub probabilities: Value,
    pub confidence: f64,
    /// The model Laya routed to, as the bridge reported it.
    pub model: String,
}

/// Why an observation produced no answer. `describe` is the only form a row or a log ever sees;
/// it never carries the URL, the token, the state or an upstream body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayaError {
    /// The mode is shadow but no licence token is configured.
    NoToken,
    /// The call exceeded `INFERENCE_ROUTER_LAYA_TIMEOUT_MS`.
    Timeout,
    /// DNS/connection/TLS failure.
    Connect,
    /// A non-2xx status (number only).
    Http(u16),
    /// A 2xx body that is not the Jev answer shape.
    InvalidBody,
    /// A `score` outside the three declared levels.
    InvalidLevel,
}

impl LayaError {
    /// The stored/logged form: a short enum-shaped token, never free text from the response.
    pub fn describe(&self) -> String {
        match self {
            Self::NoToken => "no_token".to_owned(),
            Self::Timeout => "timeout".to_owned(),
            Self::Connect => "connect".to_owned(),
            Self::Http(code) => format!("http_{code}"),
            Self::InvalidBody => "invalid_body".to_owned(),
            Self::InvalidLevel => "invalid_level".to_owned(),
        }
    }

    /// The bounded metric class for a failed observation: HTTP statuses collapse to
    /// `http_4xx` / `http_5xx` / `http_other`, so no status code can fan out the label set.
    pub fn coverage_class(&self) -> &'static str {
        match self {
            Self::NoToken => "no_token",
            Self::Timeout => "timeout",
            Self::Connect => "connect",
            Self::Http(code) if (400..500).contains(code) => "http_4xx",
            Self::Http(code) if (500..600).contains(code) => "http_5xx",
            Self::Http(_) => "http_other",
            Self::InvalidBody => "invalid_body",
            Self::InvalidLevel => "invalid_level",
        }
    }
}

/// The one client per process. Built once at boot so reqwest's connection pool keeps the warm
/// path (measured: cold TLS ~1.2–1.5 s through the gateway, warm ~0.2 s).
pub struct LayaClient {
    http: reqwest::Client,
    url: String,
    model: String,
    max_state_chars: usize,
    token: Option<LicenceToken>,
    permits: Arc<Semaphore>,
    /// Upper bound on how long a deterministically selected overflow request waits for a permit
    /// when the pool is full: one classify timeout.
    wait_timeout: Duration,
    /// Whether an extra PEM root certificate (`INFERENCE_ROUTER_EXTRA_CA_CERT`) was loaded into
    /// the HTTP client beside the default public roots.
    extra_ca_loaded: bool,
    min_top_probability: f64,
    min_margin: f64,
}

/// Build the Laya HTTP client: no redirects (the gateway route must stay licensed) and the
/// classify timeout. When `extra_ca` is present it is ADDED to the default public roots.
fn build_laya_http(
    timeout: Duration,
    extra_ca: Option<reqwest::Certificate>,
) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        // The gateway route must not redirect; following one would leave the licensed path.
        .redirect(reqwest::redirect::Policy::none())
        .timeout(timeout);
    if let Some(cert) = extra_ca {
        builder = builder.add_root_certificate(cert);
    }
    builder.build().map_err(|error| error.to_string())
}

/// Load a PEM CA certificate from `path` (the internal CA mounted by the deployment). The file is
/// read as bytes and parsed by `reqwest::Certificate::from_pem`; the caller keeps the default
/// public roots and adds this certificate beside them.
pub fn load_extra_ca_cert(path: &str) -> Result<reqwest::Certificate, String> {
    let pem = std::fs::read(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    reqwest::Certificate::from_pem(&pem)
        .map_err(|error| format!("not a valid PEM certificate at {path}: {error}"))
}

impl LayaClient {
    /// The real client from the parsed config.
    pub fn from_config(config: &crate::config::Config) -> Self {
        Self::new(
            config.laya_url.clone(),
            config.laya_model.clone(),
            config.laya_timeout_ms,
            config.laya_max_concurrency,
            config.laya_max_state_chars,
            config.laya_licence_token.clone(),
        )
        .with_extra_ca_cert(config.laya_extra_ca_cert.as_deref())
        .with_abstain(config.laya_min_top_probability, config.laya_min_margin)
    }

    /// Configure the shadow-only abstain thresholds (`0` records the argmax as before).
    pub fn with_abstain(mut self, min_top_probability: f64, min_margin: f64) -> Self {
        self.min_top_probability = min_top_probability;
        self.min_margin = min_margin;
        self
    }

    /// Add an extra PEM root certificate (`INFERENCE_ROUTER_EXTRA_CA_CERT`) to the HTTP client's
    /// default public roots. `None`/blank leaves the client untouched. An unreadable or invalid
    /// file is logged clearly and keeps the default roots — the shadow is observation-only and
    /// must never turn a CA problem into a boot or completion failure.
    pub fn with_extra_ca_cert(mut self, path: Option<&str>) -> Self {
        let Some(path) = path.map(str::trim).filter(|path| !path.is_empty()) else {
            return self;
        };
        match load_extra_ca_cert(path)
            .and_then(|cert| build_laya_http(self.wait_timeout, Some(cert)))
        {
            Ok(http) => {
                self.http = http;
                self.extra_ca_loaded = true;
            }
            Err(error) => {
                tracing::error!(%error, %path, "extra CA certificate not loaded; keeping default public roots");
            }
        }
        self
    }

    /// Whether an extra CA certificate was loaded into this client.
    pub fn extra_ca_loaded(&self) -> bool {
        self.extra_ca_loaded
    }

    /// Explicit constructor (tests point it at a stub).
    pub fn new(
        base_url: String,
        model: String,
        timeout_ms: u64,
        max_concurrency: usize,
        max_state_chars: usize,
        token: Option<LicenceToken>,
    ) -> Self {
        let timeout = Duration::from_millis(timeout_ms);
        let http = build_laya_http(timeout, None).expect("the Laya HTTP client builds");
        Self {
            http,
            url: format!("{}{SYSTEMONE_PATH}", base_url.trim_end_matches('/')),
            model,
            max_state_chars,
            token,
            permits: Arc::new(Semaphore::new(max_concurrency.max(1))),
            wait_timeout: timeout,
            extra_ca_loaded: false,
            min_top_probability: 0.0,
            min_margin: 0.0,
        }
    }

    /// The disabled client used by `AppDeps::default` (unit tests, health tests).
    pub fn disabled() -> Self {
        Self::new(
            "https://api.nonagentic.ai/laya".to_owned(),
            "jev-latest".to_owned(),
            3000,
            1,
            4000,
            None,
        )
    }

    /// Whether an observation can be made at all (a token is the only hard requirement).
    pub fn enabled(&self) -> bool {
        self.token.is_some()
    }

    pub fn max_state_chars(&self) -> usize {
        self.max_state_chars
    }

    /// The configured Laya model name (the bounded fallback model label for a drop or an error).
    pub fn model(&self) -> &str {
        &self.model
    }

    /// One classify call. The caller holds a permit; every failure maps to [`LayaError`].
    /// The bounded reason this answer abstains, or `None` when it clears both thresholds.
    fn abstain_reason(&self, answer: &LayaAnswer) -> Option<&'static str> {
        abstain_reason(answer, self.min_top_probability, self.min_margin)
    }

    pub async fn classify(&self, state: &str) -> Result<LayaAnswer, LayaError> {
        let Some(token) = self.token.as_ref() else {
            return Err(LayaError::NoToken);
        };
        let body = request_body(&self.model, state);
        let response = self
            .http
            .post(&self.url)
            .bearer_auth(token.expose())
            .json(&body)
            .send()
            .await
            .map_err(|error| {
                if error.is_timeout() {
                    LayaError::Timeout
                } else {
                    LayaError::Connect
                }
            })?;
        let status = response.status();
        if !status.is_success() {
            return Err(LayaError::Http(status.as_u16()));
        }
        // A timeout while reading the body is the same failure class as a connect/read timeout,
        // not `invalid_body` (which is reserved for a completed 2xx body that does not parse).
        let value: Value = response.json().await.map_err(|error| {
            if error.is_timeout() {
                LayaError::Timeout
            } else {
                LayaError::InvalidBody
            }
        })?;
        let mut answer = parse_answer(&value)?;
        if answer.model.is_empty() {
            answer.model = self.model.clone();
        }
        Ok(answer)
    }
}

/// The Jev request body: one score question with the three declared levels.
pub fn request_body(model: &str, state: &str) -> Value {
    json!({
        "model": model,
        "state": state,
        "questions": {
            QUESTION_ID: {
                "type": "score",
                "instructions": INSTRUCTIONS,
                "criteria": CRITERIA,
            }
        }
    })
}

/// Shadow-only abstain decision: the bounded reason `top_probability` or `margin` when the
/// answer does not clear the thresholds, `None` when it does (or both thresholds are zero).
pub fn abstain_reason(
    answer: &LayaAnswer,
    min_top_probability: f64,
    min_margin: f64,
) -> Option<&'static str> {
    if min_top_probability <= 0.0 && min_margin <= 0.0 {
        return None;
    }
    let mut probabilities: Vec<f64> = answer
        .probabilities
        .as_object()
        .map(|map| map.values().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    probabilities.sort_by(|a, b| b.total_cmp(a));
    let top = probabilities.first().copied().unwrap_or(answer.confidence);
    let second = probabilities.get(1).copied().unwrap_or(0.0);
    let margin = (top - second).max(0.0);
    if top < min_top_probability {
        return Some("top_probability");
    }
    if margin < min_margin {
        return Some("margin");
    }
    None
}

/// Parse the bridge's projected answer. `score` is 0-based over the three criteria.
/// ⚠️ Measured live 2026-12-04: laya-serve's `score` is a FLOAT on the 0..=2 level scale (e.g.
/// `0.5987` with probabilities `{0: 0.596, 1: 0.209, 2: 0.195}`), not the integer index the
/// first cut assumed. The discrete level is therefore the ARGMAX of `probabilities` (the model's
/// own level distribution); `round(score)` is only the fallback when no probabilities are sent.
/// Both raw forms are stored, so a threshold can be re-tuned offline.
pub fn parse_answer(value: &Value) -> Result<LayaAnswer, LayaError> {
    let answer = value
        .get("answers")
        .and_then(|answers| answers.get(QUESTION_ID))
        .ok_or(LayaError::InvalidBody)?;
    if answer.get("type").and_then(Value::as_str) != Some("score") {
        return Err(LayaError::InvalidBody);
    }
    let probabilities = answer.get("probabilities").cloned().unwrap_or(Value::Null);
    let confidence = answer
        .get("confidence")
        .and_then(Value::as_f64)
        .ok_or(LayaError::InvalidBody)?;
    let score_level = level_from_probabilities(&probabilities).or_else(|| {
        answer
            .get("score")
            .and_then(Value::as_f64)
            .map(|score| score.round() as i64)
    });
    let Some(level) = score_level else {
        return Err(LayaError::InvalidBody);
    };
    if !(0..=2).contains(&level) {
        return Err(LayaError::InvalidLevel);
    }
    Ok(LayaAnswer {
        level: (level + 1) as i16,
        probabilities,
        confidence,
        model: value
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    })
}

/// The 0-based level with the highest probability in `{"0": p0, "1": p1, "2": p2}`.
fn level_from_probabilities(probabilities: &Value) -> Option<i64> {
    let map = probabilities.as_object()?;
    let mut best: Option<(f64, i64)> = None;
    for (key, value) in map {
        let Ok(level) = key.parse::<i64>() else {
            continue;
        };
        if !(0..=2).contains(&level) {
            continue;
        }
        let probability = value.as_f64()?;
        if best.is_none_or(|(best_probability, _)| probability > best_probability) {
            best = Some((probability, level));
        }
    }
    best.map(|(_, level)| level)
}

/// Bounded conversation context for the classifier: system instructions, recent prior turns and
/// the last usable user message, all within `max_chars` characters. The current message keeps
/// both ends on overflow, so a pasted file followed by the actual question does not hide the
/// question. `None` when no user text exists.
pub fn state_text(request: &ChatCompletionRequest, max_chars: usize) -> Option<String> {
    if max_chars == 0 {
        return None;
    }
    let last_user = request.messages.iter().rposition(|message| {
        message.role == Role::User && message_text(&message.content).is_some()
    })?;
    let current = message_text(&request.messages[last_user].content)?;

    let mut context_lines = Vec::new();
    let prior = &request.messages[..last_user];
    let recent_start = prior.len().saturating_sub(8);
    for (index, message) in prior.iter().enumerate() {
        if index < recent_start && message.role != Role::System {
            continue;
        }
        if let Some(text) = message_text(&message.content) {
            context_lines.push(format!("{}: {text}", role_name(&message.role)));
        }
    }

    if context_lines.is_empty() || max_chars < 16 {
        return Some(head_tail(&current, max_chars));
    }

    let current_need = current.chars().count();
    let current_budget = current_need.min((max_chars * 2 / 3).max(1));
    let context_budget = max_chars.saturating_sub(current_budget + 1);
    if context_budget == 0 {
        return Some(head_tail(&current, max_chars));
    }
    let context = head_tail(&context_lines.join("\n"), context_budget);
    let remaining = max_chars.saturating_sub(context.chars().count() + 1);
    let current = head_tail(&current, remaining);
    Some(format!("{context}\n{current}"))
}

/// The text parts of one message, whitespace-trimmed; arrays join their text parts with a
/// newline exactly as the captured reference does.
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

fn role_name(role: &Role) -> &'static str {
    match role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    }
}

/// Keep at most `max_chars` characters. When truncation is needed, keep the opening and the
/// ending with a single-character marker between them; never split a multi-byte scalar.
fn head_tail(text: &str, max_chars: usize) -> String {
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

/// The ledger's own canonical request fingerprint, so a shadow row joins its `inference_call`.
pub fn request_sha(request: &ChatCompletionRequest) -> String {
    ledger::sha256_hex(&ledger::canonical_json(&ledger::request_fingerprint(
        request,
    )))
}

/// Percentage of overflow observations (a request that found every classify permit busy) whose
/// stable hash bucket lets them wait for a permit instead of being skipped. Bounds the waiting
/// set to a deterministic, load-independent share of traffic while the semaphore keeps the Laya
/// concurrency cap unchanged.
pub const SATURATION_WAIT_PERCENT: u16 = 25;

/// The primary sampling bucket (`0..100`): the first four hex characters of `request_sha256`.
pub fn sampling_bucket(request_sha256: &str) -> u16 {
    bucket(request_sha256, 0)
}

/// The independent overflow bucket (`0..100`): hex characters 4..8 of `request_sha256`, used only
/// when every permit is busy so the waiting subset is stable per request fingerprint.
pub fn saturation_bucket(request_sha256: &str) -> u16 {
    bucket(request_sha256, 4)
}

fn bucket(sha: &str, offset: usize) -> u16 {
    let slice = sha.get(offset..offset + 4).unwrap_or("0");
    u16::from_str_radix(slice, 16).unwrap_or(0) % 100
}

/// The declared tool names for a tool-bearing request, in request order.
fn declared_tool_names(request: &ChatCompletionRequest) -> Vec<String> {
    request
        .tools
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(|tool| tool.function.name.clone())
        .collect()
}

/// Observe `request` if the shadow is armed and this request is in the population.
///
/// Synchronous and cheap: every skip (mode off, no token, outside the sample, no user text, no
/// ledger, no free permit and no overflow-bucket slot) returns before anything is spawned. The
/// detached task owns its permit and can only write a latest-wins row. A tool-bearing request
/// never calls Laya; it records a structured abstain row instead.
pub fn record_shadow(
    state: &AppState,
    tenant_id: Option<&str>,
    request: &ChatCompletionRequest,
    hint: Option<RouteHint>,
) {
    if !state.config().laya_mode.shadowing() {
        crate::metrics::record_laya_shadow("mode_off", state.deps().laya.model());
        return;
    }
    let client = Arc::clone(&state.deps().laya);
    let model = client.model().to_owned();
    if !client.enabled() {
        crate::metrics::record_laya_shadow("disabled", &model);
        return;
    }
    let sha = request_sha(request);
    let bucket = sampling_bucket(&sha);
    if u32::from(bucket) >= u32::from(state.config().laya_sample_percent) {
        crate::metrics::record_laya_shadow("sampled_out", &model);
        return;
    }
    let tenant = tenant_id.and_then(|value| Uuid::parse_str(value.trim()).ok());
    let route_hint = hint.map(|hint| hint.tier.to_owned());
    let route_hint_reason = hint.map(|hint| hint.reason.to_owned());

    // The deterministic tools rule owns every tool-bearing request, and `/v1/systemone` has no
    // tools input to classify one. Record the tool path as a structured abstain instead of
    // inventing a rubric: tool count and names, `abstain_tools`, the `tools` route hint.
    if request
        .tools
        .as_ref()
        .is_some_and(|tools| !tools.is_empty())
    {
        let names = declared_tool_names(request);
        crate::metrics::record_laya_shadow("tools", &model);
        crate::metrics::record_laya_abstain("tools", &model);
        crate::metrics::record_laya_tools(names.len(), &model);
        let Some(pool) = state.deps().ledger.clone() else {
            crate::metrics::record_laya_shadow("no_ledger", &model);
            return;
        };
        let row = ShadowRow {
            request_sha256: sha,
            tenant_id: tenant,
            route_hint,
            route_hint_reason,
            laya_level: None,
            laya_probabilities: None,
            laya_confidence: None,
            laya_latency_ms: 0,
            laya_error: Some("abstain_tools".to_owned()),
            laya_model: model.clone(),
            tool_count: Some(i32::try_from(names.len()).unwrap_or(i32::MAX)),
            tool_names: Some(json!(names)),
        };
        tokio::spawn(async move {
            if let Err(error) = ledger::insert_shadow(&pool, &row).await {
                crate::metrics::record_laya_shadow("write_failed", &model);
                tracing::warn!(%error, "laya shadow row write failed");
            }
        });
        return;
    }

    let Some(text) = state_text(request, client.max_state_chars()) else {
        crate::metrics::record_laya_shadow("no_text", &model);
        return;
    };
    crate::metrics::record_laya_shadow("sampled", &model);
    let Some(pool) = state.deps().ledger.clone() else {
        crate::metrics::record_laya_shadow("no_ledger", &model);
        return;
    };
    // A free permit admits immediately. When the pool is full, a stable second bucket of the
    // request fingerprint selects the overflow subset that may wait (bounded) for a permit; the
    // rest are skipped deterministically, so coverage never collapses to whatever arrived first.
    let immediate_permit = match Arc::clone(&client.permits).try_acquire_owned() {
        Ok(permit) => Some(permit),
        Err(_) => {
            if saturation_bucket(&sha) >= SATURATION_WAIT_PERCENT {
                crate::metrics::record_laya_shadow("saturated", &model);
                return;
            }
            crate::metrics::record_laya_shadow("saturated_wait", &model);
            None
        }
    };
    tokio::spawn(async move {
        let _permit = match immediate_permit {
            Some(permit) => permit,
            None => match tokio::time::timeout(
                client.wait_timeout,
                Arc::clone(&client.permits).acquire_owned(),
            )
            .await
            {
                Ok(Ok(permit)) => permit,
                _ => {
                    crate::metrics::record_laya_shadow("saturated", client.model());
                    return;
                }
            },
        };
        crate::metrics::record_laya_shadow("started", client.model());
        let started = Instant::now();
        let result = client.classify(&text).await;
        let elapsed = started.elapsed();
        let latency_ms = i32::try_from(elapsed.as_millis()).unwrap_or(i32::MAX);
        let answer_model = result
            .as_ref()
            .map(|answer| answer.model.clone())
            .unwrap_or_else(|_| client.model.clone());
        let abstain = result
            .as_ref()
            .ok()
            .and_then(|answer| client.abstain_reason(answer));
        match (&result, abstain) {
            (Ok(_), Some(reason)) => {
                crate::metrics::record_laya_shadow("abstain", &answer_model);
                crate::metrics::record_laya_abstain(reason, &answer_model);
                crate::metrics::record_laya_shadow_latency("ok", elapsed, &answer_model);
            }
            (Ok(_), None) => {
                crate::metrics::record_laya_shadow("ok", &answer_model);
                crate::metrics::record_laya_shadow_latency("ok", elapsed, &answer_model);
            }
            (Err(error), _) => {
                crate::metrics::record_laya_shadow("error", &answer_model);
                crate::metrics::record_laya_shadow_error(error.coverage_class(), &answer_model);
                crate::metrics::record_laya_shadow_latency("error", elapsed, &answer_model);
            }
        }
        let row = match result {
            Ok(answer) if abstain.is_none() => ShadowRow {
                request_sha256: sha,
                tenant_id: tenant,
                route_hint,
                route_hint_reason,
                laya_level: Some(answer.level),
                laya_probabilities: Some(answer.probabilities),
                laya_confidence: Some(answer.confidence),
                laya_latency_ms: latency_ms,
                laya_error: None,
                laya_model: answer.model,
                tool_count: None,
                tool_names: None,
            },
            Ok(answer) => ShadowRow {
                request_sha256: sha,
                tenant_id: tenant,
                route_hint,
                route_hint_reason,
                laya_level: None,
                laya_probabilities: Some(answer.probabilities),
                laya_confidence: Some(answer.confidence),
                laya_latency_ms: latency_ms,
                laya_error: Some(format!("abstain_{}", abstain.unwrap_or("top_probability"))),
                laya_model: answer.model,
                tool_count: None,
                tool_names: None,
            },
            Err(error) => ShadowRow {
                request_sha256: sha,
                tenant_id: tenant,
                route_hint,
                route_hint_reason,
                laya_level: None,
                laya_probabilities: None,
                laya_confidence: None,
                laya_latency_ms: latency_ms,
                laya_error: Some(error.describe()),
                laya_model: client.model.clone(),
                tool_count: None,
                tool_names: None,
            },
        };
        if let Err(error) = ledger::insert_shadow(&pool, &row).await {
            // The observation is optional; the request it observed is already answered.
            crate::metrics::record_laya_shadow("write_failed", &row.laya_model);
            tracing::warn!(%error, "laya shadow row write failed");
        }
    });
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn request(value: Value) -> ChatCompletionRequest {
        serde_json::from_value(value).expect("a request")
    }

    #[test]
    fn the_body_carries_the_fixed_score_question() {
        let body = request_body("jev-latest", "hello");
        assert_eq!(body["model"], "jev-latest");
        assert_eq!(body["state"], "hello");
        assert_eq!(body["questions"][QUESTION_ID]["type"], "score");
        assert_eq!(
            body["questions"][QUESTION_ID]["criteria"]
                .as_array()
                .expect("criteria")
                .len(),
            3
        );
    }

    /// @verify=LAYA-CTX-2.1
    #[test]
    fn criteria_are_actionable_route_bands() {
        let body = request_body("jev-latest", "hello");
        let criteria = body["questions"][QUESTION_ID]["criteria"]
            .as_array()
            .expect("criteria");
        let text = criteria
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(" | ");
        assert!(text.contains("small model"));
        assert!(text.contains("primary reasoning model"));
        assert!(text.contains("external data"));
        assert!(text.contains("code"));
        assert!(text.contains("e.g."));
    }

    /// @verify=LAYA-CTX-2.2
    #[test]
    fn a_live_float_score_uses_the_probability_argmax_for_the_level() {
        // The live bridge's exact shape (measured 2026-12-04): a FLOAT expected-level score,
        // the legend, and the level distribution. The argmax is the discrete decision.
        let answer = parse_answer(&json!({
            "model": "laya-english-0.4.2",
            "answers": {
                "complexity": {
                    "type": "score",
                    "score": 0.5987,
                    "legend": {"0": "simple", "1": "reasoning", "2": "external"},
                    "probabilities": {"0": 0.5959, "1": 0.2094, "2": 0.1946},
                    "confidence": 0.102
                }
            }
        }))
        .expect("parses");
        assert_eq!(answer.level, 1);
        assert_eq!(answer.confidence, 0.102);
        assert_eq!(answer.model, "laya-english-0.4.2");
        assert_eq!(answer.probabilities["0"], 0.5959);

        let reasoning = parse_answer(&json!({
            "answers": {"complexity": {
                "type": "score",
                "score": 1.2,
                "probabilities": {"0": 0.1, "1": 0.8, "2": 0.1},
                "confidence": 0.7
            }}
        }))
        .expect("parses");
        assert_eq!(reasoning.level, 2);

        // No probabilities at all: the rounded float score is the fallback.
        let fallback = parse_answer(&json!({
            "answers": {"complexity": {"type": "score", "score": 1.6, "confidence": 0.5}}
        }))
        .expect("parses");
        assert_eq!(fallback.level, 3);
    }

    #[test]
    fn an_out_of_range_score_and_a_broken_body_are_distinct_errors() {
        let out_of_range = parse_answer(&json!({
            "answers": {"complexity": {"type": "score", "score": 3, "confidence": 0.5}}
        }));
        assert_eq!(out_of_range, Err(LayaError::InvalidLevel));
        assert_eq!(
            parse_answer(&json!({"answers": {}})),
            Err(LayaError::InvalidBody)
        );
        assert_eq!(
            parse_answer(&json!({
                "answers": {"complexity": {"type": "choice", "score": 1, "confidence": 0.5}}
            })),
            Err(LayaError::InvalidBody)
        );
    }

    #[test]
    fn describe_never_carries_anything_but_the_classification() {
        assert_eq!(LayaError::Timeout.describe(), "timeout");
        assert_eq!(LayaError::Http(503).describe(), "http_503");
        assert_eq!(LayaError::Connect.describe(), "connect");
        assert_eq!(LayaError::NoToken.describe(), "no_token");
        assert_eq!(LayaError::InvalidBody.describe(), "invalid_body");
    }

    #[test]
    fn state_includes_system_and_prior_turns_with_the_last_user_message() {
        let request = request(json!({
            "messages": [
                {"role": "system", "content": "be brief"},
                {"role": "user", "content": "first"},
                {"role": "assistant", "content": "ok"},
                {"role": "user", "content": "  second  "}
            ]
        }));
        let state = state_text(&request, 4000).expect("state");
        assert!(state.contains("system: be brief"));
        assert!(state.contains("user: first"));
        assert!(state.contains("assistant: ok"));
        assert!(state.ends_with("second"));
    }

    /// @verify=LAYA-CTX-1.1
    #[test]
    fn state_text_keeps_context_and_both_ends_of_the_current_message() {
        let long = format!("{}TAIL_QUESTION", "x".repeat(500));
        let request = request(json!({
            "messages": [
                {"role": "system", "content": "Follow repo rules"},
                {"role": "user", "content": "earlier"},
                {"role": "assistant", "content": "noted"},
                {"role": "user", "content": long}
            ]
        }));
        let state = state_text(&request, 200).expect("state");
        assert!(state.chars().count() <= 200);
        assert!(state.starts_with("system: Follow repo rules"));
        assert!(state.contains("TAIL_QUESTION"));
        assert!(state.contains('…'));
    }

    #[test]
    fn content_parts_are_joined_and_truncated_by_chars() {
        let request = request(json!({
            "messages": [{"role": "user", "content": [
                {"type": "text", "text": "héllo"},
                {"type": "image_url", "image_url": {"url": "data:…"}},
                {"type": "text", "text": "wörld"}
            ]}]
        }));
        assert_eq!(state_text(&request, 4000).as_deref(), Some("héllo\nwörld"));
        assert_eq!(state_text(&request, 5).as_deref(), Some("hé…ld"));
    }

    /// @verify=LAYA-CTX-1.2
    #[test]
    fn no_user_text_is_no_observation() {
        let system_only = request(json!({
            "messages": [{"role": "system", "content": "only a system prompt"}]
        }));
        assert_eq!(state_text(&system_only, 4000), None);
        let blank = request(json!({
            "messages": [{"role": "user", "content": "   "}]
        }));
        assert_eq!(state_text(&blank, 4000), None);
    }
}
