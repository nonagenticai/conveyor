//! The Laya (Jev) classifier contract and detached shadow observation.
//!
//! The router asks two versioned binary choice questions (`small_safe` and a corroborating
//! `task_fit` question). Both answers, their probabilities and canonical margins are stored on
//! `inference_laya_shadow` together with the exact state Laya saw and its truncation facts.
//!
//! Tool-bearing requests are classified too: the Jev contract has no tools field, so the request's
//! declared tools (names, descriptions and parameter schemas) are rendered into the bounded state.
//! Laya's context window is small, so an oversized state is compacted deterministically and
//! records `state_chars`, `state_tokens`, `state_tokens_dropped` and `truncated`; nothing is
//! silently discarded.
//!
//! The shadow call is detached: a failure, timeout, saturated permit or open breaker can only
//! lose an observation, never change or delay a completion. A synchronous gate that reads the
//! policy and answer lives in `laya_policy`; this module only observes.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::config::LicenceToken;
use crate::contract::schemas::{ChatCompletionRequest, Role};
use crate::laya_policy::CircuitBreaker;
use crate::ledger::{self, ShadowRow};
use crate::route_hint::RouteHint;
use crate::state::AppState;

/// Version stamped on every tool-free row under this binary rubric.
pub const RUBRIC_VERSION: &str = "small_safe_corroborated_v2";
/// Version stamped on every tool-bearing row under the tool-specific binary rubric.
pub const TOOL_RUBRIC_VERSION: &str = "small_safe_corroborated_tools_v2";
/// Version stamped on every row for the state construction contract.
pub const PROMPT_VERSION: &str = "laya_state_v3";

/// The rubric version for one traffic class: tool-bearing requests ask the tool-specific question
/// set, tool-free requests ask the reworked v2 rubric.
pub fn rubric_version(traffic_class: TrafficClass) -> &'static str {
    match traffic_class {
        TrafficClass::ToolBearing => TOOL_RUBRIC_VERSION,
        TrafficClass::ToolFreeShort | TrafficClass::ToolFreeLong => RUBRIC_VERSION,
    }
}

/// The two question ids mirrored in the answer maps and stored rows.
pub const SMALL_SAFE_QUESTION_ID: &str = "small_safe";
pub const CORROBORATING_QUESTION_ID: &str = "task_fit";

/// The affirmative choices for the binary rubric.
pub const SMALL_CHOICE: &str = "small";
pub const CORROBORATING_SAFE_CHOICE: &str = "no_external_or_tools";

const SMALL_SAFE_INSTRUCTIONS: &str = "Which capability does answering the final user message require? Judge the task and conversation context, not wording or length.";
const SMALL_SAFE_CRITERIA: [(&str, &str); 2] = [
    (
        "small",
        "simple language task (translation, rewriting, extraction, short summary, basic fact); no external data, tools, or multi-step reasoning",
    ),
    (
        "not_small",
        "it needs a primary reasoning model, not a small local model: complex reasoning, code, maths, planning, external or live data, private documents, or tools",
    ),
];

const CORROBORATING_INSTRUCTIONS: &str = "Does answering the final user message need external data, tools, live state, private documents, or multi-step reasoning?";
const CORROBORATING_CRITERIA: [(&str, &str); 2] = [
    (
        "no_external_or_tools",
        "no: no external data, tools, or multi-step work is needed; general knowledge or simple language work is enough",
    ),
    (
        "needs_external_or_tools",
        "yes: it needs current facts, live data, private documents, tools, actions, code execution, or multi-step work",
    ),
];

/// The tool-bearing `small_safe` question: the only tools available are the declared ones, so the
/// question asks whether a small local model can finish the task with them.
const TOOL_SMALL_SAFE_INSTRUCTIONS: &str = "Which capability does answering the final user message require using only the declared tools? Judge the task and conversation context, not wording or length.";
const TOOL_SMALL_SAFE_CRITERIA: [(&str, &str); 2] = [
    (
        "small",
        "a single simple tool call from the declared tools, or a direct answer, with no planning or multi-step reasoning",
    ),
    (
        "not_small",
        "it needs a primary reasoning model, not a small local model: several or dependent tool calls, orchestration, planning, code execution, or undeclared tools",
    ),
];

/// The tool-bearing corroborating question: simple tool work versus multi-step/primary-model work.
const TOOL_CORROBORATING_INSTRUCTIONS: &str = "Does the task require multi-step work, several dependent tool calls, code execution, or primary-model reasoning, or is one simple declared tool call enough?";
const TOOL_CORROBORATING_CRITERIA: [(&str, &str); 2] = [
    (
        "no_external_or_tools",
        "no multi-step work: one simple declared tool call or a direct reply is enough",
    ),
    (
        "needs_external_or_tools",
        "multi-step work: planning, several dependent tool calls, code execution, or primary-model reasoning is needed",
    ),
];

/// The gate's two questions and their choice keys (#4621). The gate asks what kind of work the
/// request is and how hard it is, sends the last user message as `request` and the system prompt
/// as `assistant_role`; anything that is not clearly easy work stays on the normal route.
pub const WORK_KIND_QUESTION_ID: &str = "work_kind";
pub const DIFFICULTY_QUESTION_ID: &str = "difficulty";
pub const WORK_KIND_ANSWER_CHOICE: &str = "answer";
pub const WORK_KIND_REASONING_CHOICE: &str = "reasoning";
pub const WORK_KIND_EXTERNAL_CHOICE: &str = "external";
pub const DIFFICULTY_EASY_CHOICE: &str = "easy";
pub const DIFFICULTY_HARD_CHOICE: &str = "hard";
pub const DIFFICULTY_UNCLEAR_CHOICE: &str = "unclear";
/// Rubric version of the gate's question set.
pub const GATE_RUBRIC_VERSION: &str = "laya_gate_work_kind_difficulty_v1";

const WORK_KIND_INSTRUCTIONS: &str = "What kind of work does answering the final user message require? Judge the task and conversation context, not wording or length.";
const WORK_KIND_CRITERIA: [(&str, &str); 3] = [
    (
        WORK_KIND_ANSWER_CHOICE,
        "a direct reply or simple language task (translation, rewriting, extraction, short summary, basic fact); no external data, tools, or multi-step reasoning",
    ),
    (
        WORK_KIND_REASONING_CHOICE,
        "code, maths, planning or multi-step reasoning",
    ),
    (
        WORK_KIND_EXTERNAL_CHOICE,
        "external or live data, tools, private documents, or actions",
    ),
];

const DIFFICULTY_INSTRUCTIONS: &str = "How hard is the final user message for a small local model?";
const DIFFICULTY_CRITERIA: [(&str, &str); 3] = [
    (
        DIFFICULTY_EASY_CHOICE,
        "a small local model can answer it correctly in one short reply",
    ),
    (DIFFICULTY_HARD_CHOICE, "it needs a primary reasoning model"),
    (
        DIFFICULTY_UNCLEAR_CHOICE,
        "the request is ambiguous or the work is not clear enough to say",
    ),
];

/// The bounded named fields the gate sends to the classifier: the last user message as
/// `request` and the system prompt as `assistant_role`, with their truncation facts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GateRequestFields {
    pub request: String,
    pub assistant_role: String,
    pub chars: usize,
    pub tokens: usize,
    pub dropped_tokens: usize,
    pub truncated: bool,
}

/// The gate's parsed two-question answer. `work_kind` says what kind of work it is and
/// `difficulty` how hard it is.
#[derive(Clone, Debug, PartialEq)]
pub struct GateAnswer {
    pub work_kind: QuestionAnswer,
    pub difficulty: QuestionAnswer,
    pub model: String,
    pub state_tokens: Option<i64>,
    pub state_tokens_used: Option<i64>,
    pub state_tokens_dropped: Option<i64>,
    pub truncated: bool,
}

/// The Jev endpoint below the configured base URL.
pub const SYSTEMONE_PATH: &str = "/v1/systemone";

/// The traffic class a shadow observation belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrafficClass {
    ToolFreeShort,
    ToolFreeLong,
    ToolBearing,
}

impl TrafficClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ToolFreeShort => "tool_free_short",
            Self::ToolFreeLong => "tool_free_long",
            Self::ToolBearing => "tool_bearing",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "tool_free_short" => Some(Self::ToolFreeShort),
            "tool_free_long" => Some(Self::ToolFreeLong),
            "tool_bearing" => Some(Self::ToolBearing),
            _ => None,
        }
    }
}

/// One parsed choice answer: the winning option, raw probability map, top probability, margin and
/// canonical confidence computed from its own probabilities.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestionAnswer {
    pub choice: String,
    pub probabilities: Value,
    pub probability: f64,
    pub margin: f64,
    pub confidence: f64,
}

/// The projected Laya answer for the two-question rubric.
#[derive(Clone, Debug, PartialEq)]
pub struct LayaAnswer {
    pub small_safe: QuestionAnswer,
    pub corroborating: QuestionAnswer,
    /// The model Laya routed to, as the bridge reported it.
    pub model: String,
    pub state_tokens: Option<i64>,
    pub state_tokens_used: Option<i64>,
    pub state_tokens_dropped: Option<i64>,
    pub truncated: bool,
}

impl LayaAnswer {
    /// Whether both questions independently say the request is small-safe.
    pub fn agrees_small(&self) -> bool {
        self.small_safe.choice == SMALL_CHOICE
            && self.corroborating.choice == CORROBORATING_SAFE_CHOICE
    }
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
    /// A `choice` outside the declared options.
    InvalidChoice,
    /// The circuit breaker is open; the call was not dialled.
    BreakerOpen,
    /// The synchronous gate found every classify permit busy for the bounded wait.
    Saturated,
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
            Self::InvalidChoice => "invalid_choice".to_owned(),
            Self::BreakerOpen => "breaker_open".to_owned(),
            Self::Saturated => "saturated".to_owned(),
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
            Self::InvalidChoice => "invalid_choice",
            Self::BreakerOpen => "breaker_open",
            Self::Saturated => "saturated",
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
    max_state_tokens: usize,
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
    breaker: CircuitBreaker,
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
        .with_state_tokens(config.laya_max_state_tokens)
        .with_extra_ca_cert(config.laya_extra_ca_cert.as_deref())
        .with_abstain(config.laya_min_top_probability, config.laya_min_margin)
        .with_breaker(
            config.laya_breaker_failures,
            Duration::from_millis(config.laya_breaker_cooldown_ms),
        )
    }

    /// Configure the shadow-only legacy abstain thresholds (`0` records the argmax as before).
    pub fn with_abstain(mut self, min_top_probability: f64, min_margin: f64) -> Self {
        self.min_top_probability = min_top_probability;
        self.min_margin = min_margin;
        self
    }

    /// Configure the state token budget.
    pub fn with_state_tokens(mut self, max_state_tokens: usize) -> Self {
        self.max_state_tokens = max_state_tokens.max(1);
        self
    }

    /// Configure the circuit breaker threshold and cooldown.
    pub fn with_breaker(mut self, failure_threshold: u32, cooldown: Duration) -> Self {
        self.breaker = CircuitBreaker::new(failure_threshold, cooldown);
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
            max_state_tokens: 512,
            token,
            permits: Arc::new(Semaphore::new(max_concurrency.max(1))),
            wait_timeout: timeout,
            extra_ca_loaded: false,
            min_top_probability: 0.0,
            min_margin: 0.0,
            breaker: CircuitBreaker::new(5, Duration::from_secs(30)),
        }
    }

    /// The disabled client used by `AppDeps::default` (unit tests, health tests).
    pub fn disabled() -> Self {
        Self::new(
            "https://api.nonagentic.ai/laya".to_owned(),
            "jev-latest".to_owned(),
            5000,
            2,
            4096,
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

    pub fn max_state_tokens(&self) -> usize {
        self.max_state_tokens
    }

    /// The configured Laya model name (the bounded fallback model label for a drop or an error).
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Whether the breaker currently blocks a synchronous call.
    pub fn breaker_open(&self) -> bool {
        self.breaker.is_open()
    }

    /// The bounded reason this answer abstains under the legacy config thresholds, or `None` when
    /// it clears both (or both thresholds are zero). Dynamic routing uses the policy table instead.
    fn abstain_reason(&self, answer: &LayaAnswer) -> Option<&'static str> {
        abstain_reason(answer, self.min_top_probability, self.min_margin)
    }

    /// One classify call under the v1 tool-free rubric. Every failure maps to [`LayaError`]; the
    /// breaker records success or failure without ever surfacing its own state as a routing change.
    pub async fn classify(&self, state: &str) -> Result<LayaAnswer, LayaError> {
        self.classify_for(TrafficClass::ToolFreeShort, state).await
    }

    /// One classify call asking the legacy observation question set for `traffic_class`
    /// (tool-bearing gets the tool-specific rubric).
    pub async fn classify_for(
        &self,
        traffic_class: TrafficClass,
        state: &str,
    ) -> Result<LayaAnswer, LayaError> {
        let Some(token) = self.token.as_ref() else {
            return Err(LayaError::NoToken);
        };
        if !self.breaker.allow() {
            return Err(LayaError::BreakerOpen);
        }
        let result = self.classify_legacy_call(token, traffic_class, state).await;
        match &result {
            Ok(_) => self.breaker.record_success(),
            Err(error) if !matches!(error, LayaError::NoToken) => self.breaker.record_failure(),
            Err(_) => {}
        }
        result
    }

    /// One synchronous gate call bounded by a single wall-clock budget, asking the gate's
    /// `work_kind` and `difficulty` questions about the named `request`/`assistant_role` fields.
    ///
    /// The permit wait and the classify call share one `budget`. A permit timeout, a closed pool
    /// or an already-spent budget returns `Saturated` without touching the circuit breaker: Laya
    /// was never dialled. Only a wrapper timeout after the permit was held (or a real classify
    /// failure) counts as a breaker failure.
    pub async fn classify_within_for(
        &self,
        input: &GateRequestFields,
        budget: Duration,
    ) -> Result<(GateAnswer, Duration), LayaError> {
        let started = Instant::now();
        let deadline = tokio::time::Instant::now() + budget;
        let permit = match tokio::time::timeout_at(
            deadline,
            Arc::clone(&self.permits).acquire_owned(),
        )
        .await
        {
            Ok(Ok(permit)) => permit,
            Ok(Err(_)) | Err(_) => return Err(LayaError::Saturated),
        };
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            drop(permit);
            return Err(LayaError::Saturated);
        }
        let outcome = tokio::time::timeout(remaining, self.classify_gate_call(input)).await;
        let elapsed = started.elapsed();
        drop(permit);
        match outcome {
            Ok(result) => result.map(|answer| (answer, elapsed)),
            Err(_) => {
                // The wrapper timeout dropped the call before it could record its own failure;
                // the call had dialled Laya, so this is one breaker failure.
                self.breaker.record_failure();
                Err(LayaError::Timeout)
            }
        }
    }

    async fn classify_legacy_call(
        &self,
        token: &LicenceToken,
        traffic_class: TrafficClass,
        state: &str,
    ) -> Result<LayaAnswer, LayaError> {
        let body = request_body_for(&self.model, state, traffic_class);
        let value = self.send_systemone(token, &body).await?;
        let mut answer = parse_answer(&value)?;
        if answer.model.is_empty() {
            answer.model = self.model.clone();
        }
        Ok(answer)
    }

    async fn classify_gate_call(
        &self,
        input: &GateRequestFields,
    ) -> Result<GateAnswer, LayaError> {
        let Some(token) = self.token.as_ref() else {
            return Err(LayaError::NoToken);
        };
        if !self.breaker.allow() {
            return Err(LayaError::BreakerOpen);
        }
        let body = gate_request_body(&self.model, input);
        let result: Result<GateAnswer, LayaError> = async {
            let value = self.send_systemone(token, &body).await?;
            let mut answer = parse_gate_answer(&value)?;
            if answer.model.is_empty() {
                answer.model = self.model.clone();
            }
            Ok(answer)
        }
        .await;
        match &result {
            Ok(_) => self.breaker.record_success(),
            Err(error) if !matches!(error, LayaError::NoToken) => self.breaker.record_failure(),
            Err(_) => {}
        }
        result
    }

    async fn send_systemone(
        &self,
        token: &LicenceToken,
        body: &Value,
    ) -> Result<Value, LayaError> {
        let response = self
            .http
            .post(&self.url)
            .bearer_auth(token.expose())
            .json(body)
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
        response.json().await.map_err(|error| {
            if error.is_timeout() {
                LayaError::Timeout
            } else {
                LayaError::InvalidBody
            }
        })
    }
}

/// The Jev request body under the v2 tool-free rubric: two versioned binary choice questions.
pub fn request_body(model: &str, state: &str) -> Value {
    request_body_for(model, state, TrafficClass::ToolFreeShort)
}

/// The Jev request body for one traffic class: tool-free requests ask the v2 questions and
/// tool-bearing requests ask the tool-specific criteria, using the same question ids and choice
/// keys so the answer shape, storage columns and gate stay identical.
pub fn request_body_for(model: &str, state: &str, traffic_class: TrafficClass) -> Value {
    let (small_instructions, small_criteria_src, corr_instructions, corr_criteria_src) =
        match traffic_class {
            TrafficClass::ToolBearing => (
                TOOL_SMALL_SAFE_INSTRUCTIONS,
                TOOL_SMALL_SAFE_CRITERIA,
                TOOL_CORROBORATING_INSTRUCTIONS,
                TOOL_CORROBORATING_CRITERIA,
            ),
            TrafficClass::ToolFreeShort | TrafficClass::ToolFreeLong => (
                SMALL_SAFE_INSTRUCTIONS,
                SMALL_SAFE_CRITERIA,
                CORROBORATING_INSTRUCTIONS,
                CORROBORATING_CRITERIA,
            ),
        };
    let mut small_criteria = serde_json::Map::new();
    for (key, value) in small_criteria_src {
        small_criteria.insert(key.to_owned(), json!(value));
    }
    let mut corr_criteria = serde_json::Map::new();
    for (key, value) in corr_criteria_src {
        corr_criteria.insert(key.to_owned(), json!(value));
    }
    json!({
        "model": model,
        "state": state,
        "questions": {
            SMALL_SAFE_QUESTION_ID: {
                "type": "choice",
                "instructions": small_instructions,
                "criteria": Value::Object(small_criteria),
            },
            CORROBORATING_QUESTION_ID: {
                "type": "choice",
                "instructions": corr_instructions,
                "criteria": Value::Object(corr_criteria),
            }
        }
    })
}

/// Build the gate's named classifier fields from `request`: the last user message as `request`
/// and the joined system prompt as `assistant_role`, bounded to the classifier budget. Returns
/// `None` when the request has no user text. `truncated` is true when either field had to be cut.
pub fn build_gate_fields(
    request: &ChatCompletionRequest,
    max_chars: usize,
    max_tokens: usize,
) -> Option<GateRequestFields> {
    let budget = max_chars
        .min(max_tokens.saturating_mul(4))
        .min(STATE_TOTAL_CHARS);
    if budget == 0 {
        return None;
    }
    let last_user = request.messages.iter().rposition(|message| {
        message.role == Role::User && message_text(&message.content).is_some()
    })?;
    let current = message_text(&request.messages[last_user].content)?;
    let assistant_role = request
        .messages
        .iter()
        .filter(|message| message.role == Role::System)
        .filter_map(|message| message_text(&message.content))
        .collect::<Vec<_>>()
        .join("\n");
    let request_len = current.chars().count();
    let role_len = assistant_role.chars().count();
    let request_budget = request_len.min(budget);
    let role_budget = role_len.min(budget - request_budget);
    let kept_request = head_tail(&current, request_budget);
    let kept_role = head_tail(&assistant_role, role_budget);
    let chars = kept_request.chars().count() + kept_role.chars().count();
    let dropped_chars = request_len
        .saturating_add(role_len)
        .saturating_sub(chars);
    Some(GateRequestFields {
        request: kept_request,
        assistant_role: kept_role,
        chars,
        tokens: token_estimate(chars),
        dropped_tokens: token_estimate(dropped_chars),
        truncated: dropped_chars > 0,
    })
}

/// The classifier request body for the gate: named `request` and `assistant_role` fields and
/// the `work_kind` and `difficulty` questions.
pub fn gate_request_body(model: &str, fields: &GateRequestFields) -> Value {
    let mut work_kind_criteria = serde_json::Map::new();
    for (key, value) in WORK_KIND_CRITERIA {
        work_kind_criteria.insert(key.to_owned(), json!(value));
    }
    let mut difficulty_criteria = serde_json::Map::new();
    for (key, value) in DIFFICULTY_CRITERIA {
        difficulty_criteria.insert(key.to_owned(), json!(value));
    }
    json!({
        "model": model,
        "request": &fields.request,
        "assistant_role": &fields.assistant_role,
        "questions": {
            WORK_KIND_QUESTION_ID: {
                "type": "choice",
                "instructions": WORK_KIND_INSTRUCTIONS,
                "criteria": Value::Object(work_kind_criteria),
            },
            DIFFICULTY_QUESTION_ID: {
                "type": "choice",
                "instructions": DIFFICULTY_INSTRUCTIONS,
                "criteria": Value::Object(difficulty_criteria),
            }
        }
    })
}

/// Parse the gate's two-question answer (`work_kind` and `difficulty`).
pub fn parse_gate_answer(value: &Value) -> Result<GateAnswer, LayaError> {
    let work_kind = parse_choice_answer(
        value,
        WORK_KIND_QUESTION_ID,
        &[
            WORK_KIND_ANSWER_CHOICE,
            WORK_KIND_REASONING_CHOICE,
            WORK_KIND_EXTERNAL_CHOICE,
        ],
    )?;
    let difficulty = parse_choice_answer(
        value,
        DIFFICULTY_QUESTION_ID,
        &[
            DIFFICULTY_EASY_CHOICE,
            DIFFICULTY_HARD_CHOICE,
            DIFFICULTY_UNCLEAR_CHOICE,
        ],
    )?;
    let usage = value.get("usage");
    let state_tokens = usage
        .and_then(|usage| usage.get("state_tokens"))
        .and_then(Value::as_i64)
        .or_else(|| value.get("state_tokens").and_then(Value::as_i64));
    let state_tokens_used = usage
        .and_then(|usage| usage.get("state_tokens_used"))
        .and_then(Value::as_i64)
        .or_else(|| value.get("state_tokens_used").and_then(Value::as_i64));
    let state_tokens_dropped = usage
        .and_then(|usage| usage.get("state_tokens_dropped"))
        .and_then(Value::as_i64)
        .or_else(|| value.get("state_tokens_dropped").and_then(Value::as_i64));
    let truncated = value
        .get("truncated")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || usage
            .and_then(|usage| usage.get("truncated"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
        || state_tokens_dropped.is_some_and(|dropped| dropped > 0);
    Ok(GateAnswer {
        work_kind,
        difficulty,
        model: value
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        state_tokens,
        state_tokens_used,
        state_tokens_dropped,
        truncated,
    })
}

/// Shadow-only abstain decision: the bounded reason `top_probability` or `margin` when the
/// `small_safe` answer does not clear the legacy thresholds, `None` when it does.
pub fn abstain_reason(
    answer: &LayaAnswer,
    min_top_probability: f64,
    min_margin: f64,
) -> Option<&'static str> {
    if min_top_probability <= 0.0 && min_margin <= 0.0 {
        return None;
    }
    if answer.small_safe.probability < min_top_probability {
        return Some("top_probability");
    }
    if answer.small_safe.margin < min_margin {
        return Some("margin");
    }
    None
}

/// Parse the bridge's projected answers. Both `small_safe` and `task_fit` are required choice
/// answers; the argmax of each answer's probabilities is the discrete choice.
pub fn parse_answer(value: &Value) -> Result<LayaAnswer, LayaError> {
    let small_safe = parse_choice_answer(value, SMALL_SAFE_QUESTION_ID, &["small", "not_small"])?;
    let corroborating = parse_choice_answer(
        value,
        CORROBORATING_QUESTION_ID,
        &["no_external_or_tools", "needs_external_or_tools"],
    )?;
    let usage = value.get("usage");
    let state_tokens = usage
        .and_then(|usage| usage.get("state_tokens"))
        .and_then(Value::as_i64)
        .or_else(|| value.get("state_tokens").and_then(Value::as_i64));
    let state_tokens_used = usage
        .and_then(|usage| usage.get("state_tokens_used"))
        .and_then(Value::as_i64)
        .or_else(|| value.get("state_tokens_used").and_then(Value::as_i64));
    let state_tokens_dropped = usage
        .and_then(|usage| usage.get("state_tokens_dropped"))
        .and_then(Value::as_i64)
        .or_else(|| value.get("state_tokens_dropped").and_then(Value::as_i64));
    let truncated = value
        .get("truncated")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || usage
            .and_then(|usage| usage.get("truncated"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
        || state_tokens_dropped.is_some_and(|dropped| dropped > 0);
    Ok(LayaAnswer {
        small_safe,
        corroborating,
        model: value
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        state_tokens,
        state_tokens_used,
        state_tokens_dropped,
        truncated,
    })
}

fn parse_choice_answer(
    value: &Value,
    question_id: &str,
    allowed: &[&str],
) -> Result<QuestionAnswer, LayaError> {
    let answer = value
        .get("answers")
        .and_then(|answers| answers.get(question_id))
        .ok_or(LayaError::InvalidBody)?;
    if answer.get("type").and_then(Value::as_str) != Some("choice") {
        return Err(LayaError::InvalidBody);
    }
    let probabilities = answer.get("probabilities").cloned().unwrap_or(Value::Null);
    let map = probabilities.as_object();
    let mut ranked: Vec<(String, f64)> = map
        .map(|map| {
            map.iter()
                .filter_map(|(key, value)| value.as_f64().map(|v| (key.clone(), v)))
                .filter(|(_, value)| value.is_finite())
                .collect()
        })
        .unwrap_or_default();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let (choice, probability, margin, confidence) = if let Some((top_key, top)) = ranked.first() {
        let second = ranked.get(1).map(|(_, v)| *v).unwrap_or(0.0);
        let confidence = choice_confidence(map);
        (top_key.clone(), *top, (top - second).max(0.0), confidence)
    } else if let Some(choice) = answer.get("choice").and_then(Value::as_str) {
        (choice.to_owned(), 1.0, 1.0, 1.0)
    } else {
        return Err(LayaError::InvalidBody);
    };
    if !allowed.contains(&choice.as_str()) {
        return Err(LayaError::InvalidChoice);
    }
    Ok(QuestionAnswer {
        choice,
        probabilities,
        probability,
        margin,
        confidence,
    })
}

fn choice_confidence(map: Option<&serde_json::Map<String, Value>>) -> f64 {
    let Some(map) = map else {
        return 1.0;
    };
    let values: Vec<f64> = map
        .values()
        .filter_map(Value::as_f64)
        .filter(|value| value.is_finite())
        .collect();
    let n = values.len();
    if n <= 1 {
        return 1.0;
    }
    let total: f64 = values.iter().sum();
    if total <= 0.0 {
        return 0.0;
    }
    let top = values.iter().copied().fold(0.0_f64, f64::max) / total;
    ((n as f64 * top - 1.0) / (n as f64 - 1.0)).clamp(0.0, 1.0)
}

/// The bounded state actually sent to Laya, with its truncation facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltState {
    pub text: String,
    pub chars: usize,
    pub tokens: usize,
    pub dropped_tokens: usize,
    pub truncated: bool,
}

/// Per-class character budgets for the classifier state. The newest user message and the
/// tool-name section are capped; conversation context has no fixed cap and receives whatever
/// budget remains. The total stays within 6144 characters (1536 four-character tokens); under
/// one-character-per-token worst-case tokenisation the 6144-character state plus the ~120-token
/// question head is 6264 tokens, inside laya-serve's 8192-position ModernBERT window.
const STATE_TOTAL_CHARS: usize = 6144;
const TOOL_BEARING_CURRENT_CHARS: usize = 2304;
const TOOL_BEARING_TOOLS_CHARS: usize = 768;
const TOOL_FREE_SHORT_CURRENT_CHARS: usize = 3072;
const TOOL_FREE_LONG_CURRENT_CHARS: usize = 4608;

/// Bounded conversation context and tool declarations for the classifier under the per-class
/// `laya_state_v3` budgets. Tool-bearing requests render only the declared tool count and names
/// (never descriptions or JSON parameter schemas); the current user message keeps both ends on
/// overflow. Context is sized dynamically from the remaining budget so a fitting state is kept
/// whole. `truncated` is set only when decisive text or tool names are actually cut, never for
/// the intentional omission of tool parameter schemas. `None` when no user text exists.
pub fn build_state_for(
    request: &ChatCompletionRequest,
    traffic_class: TrafficClass,
    max_chars: usize,
    max_tokens: usize,
) -> Option<BuiltState> {
    let budget = max_chars
        .min(max_tokens.saturating_mul(4))
        .min(STATE_TOTAL_CHARS);
    if budget == 0 {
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
    let context = context_lines.join("\n");
    let tools = match traffic_class {
        TrafficClass::ToolBearing => tools_section(request),
        TrafficClass::ToolFreeShort | TrafficClass::ToolFreeLong => String::new(),
    };

    let full = join_sections(&context, &tools, &current);
    let full_chars = full.chars().count();
    let context_len = context.chars().count();
    let tools_len = tools.chars().count();
    let current_len = current.chars().count();

    // Per-class caps: the current user message and (for tool-bearing) the tools names are
    // bounded; conversation context takes whatever budget remains, up to its full length. A
    // state that fits within the per-class caps and the total budget is kept whole.
    let current_cap = match traffic_class {
        TrafficClass::ToolBearing => TOOL_BEARING_CURRENT_CHARS,
        TrafficClass::ToolFreeShort => TOOL_FREE_SHORT_CURRENT_CHARS,
        TrafficClass::ToolFreeLong => TOOL_FREE_LONG_CURRENT_CHARS,
    };
    let tools_cap = match traffic_class {
        TrafficClass::ToolBearing => TOOL_BEARING_TOOLS_CHARS,
        TrafficClass::ToolFreeShort | TrafficClass::ToolFreeLong => 0,
    };
    let desired_current = current_len.min(current_cap);
    let desired_tools = tools_len.min(tools_cap);
    let desired_total = desired_current
        .saturating_add(desired_tools)
        .saturating_add(context_len);

    let present = [&context, &tools]
        .iter()
        .filter(|part| !part.is_empty())
        .count()
        + 1;
    let separators = present.saturating_sub(1);
    let available = budget.saturating_sub(separators);
    let (context_budget, tools_budget, current_budget) = if desired_total <= available {
        // Everything within the per-class caps fits: keep the whole context and current message
        // (and tools names up to their cap) with no unnecessary truncation.
        (context_len, desired_tools, desired_current)
    } else if available >= desired_current {
        // Keep the latest user message up to its cap, then tool names up to their cap, and give
        // the remaining budget to context up to its full length.
        let remaining = available - desired_current;
        let tools_budget = desired_tools.min(remaining);
        let remaining = remaining - tools_budget;
        let context_budget = context_len.min(remaining);
        (context_budget, tools_budget, desired_current)
    } else {
        // The budget is smaller than the current-message cap itself. Split the available
        // characters so the state still carries some context; tool names take at most a quarter.
        let tools_budget = desired_tools.min(available / 4);
        let remaining = available - tools_budget;
        let context_budget = context_len.min(remaining / 2);
        let current_budget = current_len.min(remaining - context_budget);
        (context_budget, tools_budget, current_budget)
    };
    let kept_context = head_tail(&context, context_budget);
    let kept_tools = head_tail(&tools, tools_budget);
    let kept_current = head_tail(&current, current_budget);
    let joined = join_sections(&kept_context, &kept_tools, &kept_current);
    let text = if joined.chars().count() > budget {
        head_tail(&joined, budget)
    } else {
        joined
    };
    let chars = text.chars().count();
    let dropped_chars = full_chars.saturating_sub(chars);
    let truncated = kept_context.chars().count() < context_len
        || kept_tools.chars().count() < tools_len
        || kept_current.chars().count() < current_len
        || dropped_chars > 0;
    Some(BuiltState {
        text,
        chars,
        tokens: token_estimate(chars),
        dropped_tokens: token_estimate(dropped_chars),
        truncated,
    })
}

/// Bounded conversation context and tool declarations for the classifier, inferring the traffic
/// class from the request shape. Production callers pass their configured class through
/// [`build_state_for`].
pub fn build_state(
    request: &ChatCompletionRequest,
    max_chars: usize,
    max_tokens: usize,
) -> Option<BuiltState> {
    let class = if request
        .tools
        .as_ref()
        .is_some_and(|tools| !tools.is_empty())
    {
        TrafficClass::ToolBearing
    } else if estimate_prompt_tokens(request) <= 1500 {
        TrafficClass::ToolFreeShort
    } else {
        TrafficClass::ToolFreeLong
    };
    build_state_for(request, class, max_chars, max_tokens)
}

fn join_sections(context: &str, tools: &str, current: &str) -> String {
    [context, tools, current]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn token_estimate(chars: usize) -> usize {
    chars.div_ceil(4)
}

/// The tool section for the classifier state: count and names only, never descriptions or
/// parameter schemas. The full declared definitions remain in [`prompt_tools_section`] for the
/// prompt-token estimate guard.
fn tools_section(request: &ChatCompletionRequest) -> String {
    let tools = request.tools.as_deref().unwrap_or(&[]);
    if tools.is_empty() {
        return String::new();
    }
    let names = tools
        .iter()
        .map(|tool| tool.function.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    format!("tools={}: {names}", tools.len())
}

/// The full declared tool definitions used by [`estimate_prompt_tokens`]. Kept byte-for-byte
/// with the original estimator so the prompt-size guard semantics do not change.
fn prompt_tools_section(request: &ChatCompletionRequest) -> String {
    request
        .tools
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(|tool| {
            let function = &tool.function;
            let parameters = serde_json::to_string(&function.parameters).unwrap_or_default();
            format!(
                "tool {}: {}; parameters={}",
                function.name,
                function.description.clone().unwrap_or_default(),
                parameters
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Compatibility wrapper returning only the text. New code should use [`build_state`] so the
/// truncation facts are recorded.
pub fn state_text(request: &ChatCompletionRequest, max_chars: usize) -> Option<String> {
    build_state(request, max_chars, usize::MAX).map(|state| state.text)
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
/// stable hash bucket lets them wait for a permit instead of being skipped.
pub const SATURATION_WAIT_PERCENT: u16 = 25;

/// The primary sampling bucket (`0..100`): the first four hex characters of `request_sha256`.
pub fn sampling_bucket(request_sha256: &str) -> u16 {
    bucket(request_sha256, 0)
}

/// The independent overflow bucket (`0..100`): hex characters 4..8 of `request_sha256`.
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

/// Classify the request's traffic shape. Tool-bearing always wins; tool-free requests split at the
/// deterministic hint's prompt-token threshold.
pub fn traffic_class(request: &ChatCompletionRequest, small_max_tokens: u32) -> TrafficClass {
    if request
        .tools
        .as_ref()
        .is_some_and(|tools| !tools.is_empty())
    {
        return TrafficClass::ToolBearing;
    }
    if estimate_prompt_tokens(request) <= i64::from(small_max_tokens) {
        TrafficClass::ToolFreeShort
    } else {
        TrafficClass::ToolFreeLong
    }
}

/// A cheap token estimate for routing class, guards and row metadata (roughly four characters
/// per token).
pub fn estimate_prompt_tokens(request: &ChatCompletionRequest) -> i64 {
    let mut chars = 0usize;
    for message in &request.messages {
        if let Some(text) = message_text(&message.content) {
            chars += text.chars().count();
        }
    }
    chars += prompt_tools_section(request).chars().count();
    i64::try_from(chars.div_ceil(4)).unwrap_or(i64::MAX)
}

/// Observe `request` if the shadow is armed and this request is in the population.
///
/// Synchronous and cheap: every skip (mode off, no token, outside the sample, no user text, no
/// ledger, no free permit and no overflow-bucket slot) returns before anything is spawned. The
/// detached task owns its permit and writes one tenant-scoped, versioned row.
pub fn record_shadow(
    state: &AppState,
    tenant_id: Option<&str>,
    request: &ChatCompletionRequest,
    hint: Option<RouteHint>,
) {
    if !state.config().laya_mode.shadowing() {
        if state.config().laya_mode == crate::config::LayaMode::Off {
            crate::metrics::record_laya_shadow("mode_off", state.deps().laya.model());
        }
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
    let tenant = tenant_id
        .and_then(|value| Uuid::parse_str(value.trim()).ok())
        .unwrap_or_else(Uuid::nil);
    let route_hint = hint.map(|hint| hint.tier.to_owned());
    let route_hint_reason = hint.map(|hint| hint.reason.to_owned());
    let traffic = traffic_class(request, state.config().route_hint_small_max_tokens);
    let names = declared_tool_names(request);
    let tool_count_usize = names.len();
    let tool_count = i32::try_from(tool_count_usize).unwrap_or(i32::MAX);
    let tool_names = if names.is_empty() {
        None
    } else {
        Some(json!(names))
    };
    let prompt_tokens_estimate = i32::try_from(estimate_prompt_tokens(request)).unwrap_or(i32::MAX);
    let Some(built) = build_state_for(
        request,
        traffic,
        client.max_state_chars(),
        client.max_state_tokens(),
    ) else {
        crate::metrics::record_laya_shadow("no_text", &model);
        return;
    };
    if traffic == TrafficClass::ToolBearing {
        crate::metrics::record_laya_tools(tool_count_usize, &model);
    }
    crate::metrics::record_laya_shadow("sampled", &model);
    crate::metrics::record_laya_state_truncated(traffic.as_str(), built.truncated);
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
    let streamed = request.stream;
    let traffic_class_value = traffic.as_str().to_owned();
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
        let result = client.classify_for(traffic, &built.text).await;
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
        let state_chars = i32::try_from(built.chars).ok();
        let built_tokens = i32::try_from(built.tokens).ok();
        let built_dropped = i32::try_from(built.dropped_tokens).ok();
        let row = match result {
            Ok(answer) => {
                // `state_tokens` records the tokens actually sent to Laya: the bridge's
                // `state_tokens_used` when it reports one, else the kept-state estimate. The
                // bridge's original-input count is kept in `laya_answer.state_tokens`; model
                // drops and router cuts are stored in separate columns.
                let state_tokens = answer
                    .state_tokens_used
                    .and_then(|value| i32::try_from(value).ok())
                    .or(built_tokens);
                let state_tokens_dropped = answer
                    .state_tokens_dropped
                    .and_then(|value| i32::try_from(value).ok());
                let state_tokens_router_dropped = built_dropped;
                let truncated = built.truncated || answer.truncated;
                let small = answer.small_safe.clone();
                let corr = answer.corroborating.clone();
                let answer_json = json!({
                    "small_safe": {
                        "choice": &small.choice,
                        "probabilities": &small.probabilities,
                        "probability": small.probability,
                        "margin": small.margin,
                        "confidence": small.confidence,
                    },
                    "corroborating": {
                        "choice": &corr.choice,
                        "probabilities": &corr.probabilities,
                        "probability": corr.probability,
                        "margin": corr.margin,
                        "confidence": corr.confidence,
                    },
                    "model": &answer.model,
                    "state_tokens_original": answer.state_tokens,
                    "state_tokens": state_tokens,
                    "state_tokens_used": answer.state_tokens_used,
                    "state_tokens_dropped": state_tokens_dropped,
                    "state_tokens_router_dropped": state_tokens_router_dropped,
                    "truncated": truncated,
                });
                let probabilities = json!({
                    "small_safe": &small.probabilities,
                    "corroborating": &corr.probabilities,
                });
                ShadowRow {
                    request_sha256: sha,
                    tenant_id: tenant,
                    traffic_class: traffic_class_value,
                    route_hint,
                    route_hint_reason,
                    rubric_version: rubric_version(traffic).to_owned(),
                    prompt_version: PROMPT_VERSION.to_owned(),
                    laya_model: answer.model,
                    laya_answer: Some(answer_json),
                    laya_probabilities: Some(probabilities),
                    small_safe_choice: Some(small.choice),
                    small_safe_probability: Some(small.probability),
                    small_safe_margin: Some(small.margin),
                    corroborating_choice: Some(corr.choice),
                    corroborating_probability: Some(corr.probability),
                    corroborating_margin: Some(corr.margin),
                    laya_confidence: Some(small.confidence),
                    laya_latency_ms: latency_ms,
                    laya_error: abstain.map(|reason| format!("abstain_{reason}")),
                    called_laya: true,
                    skip_reason: None,
                    tool_count,
                    tool_names: tool_names.clone(),
                    prompt_tokens_estimate: Some(prompt_tokens_estimate),
                    streamed,
                    endpoint: None,
                    state_text: Some(built.text.clone()),
                    state_chars,
                    state_tokens,
                    state_tokens_dropped,
                    state_tokens_router_dropped,
                    truncated,
                }
            }
            Err(error) => ShadowRow {
                request_sha256: sha,
                tenant_id: tenant,
                traffic_class: traffic_class_value,
                route_hint,
                route_hint_reason,
                rubric_version: rubric_version(traffic).to_owned(),
                prompt_version: PROMPT_VERSION.to_owned(),
                laya_model: client.model.clone(),
                laya_answer: None,
                laya_probabilities: None,
                small_safe_choice: None,
                small_safe_probability: None,
                small_safe_margin: None,
                corroborating_choice: None,
                corroborating_probability: None,
                corroborating_margin: None,
                laya_confidence: None,
                laya_latency_ms: latency_ms,
                laya_error: Some(error.describe()),
                called_laya: true,
                skip_reason: None,
                tool_count,
                tool_names: tool_names.clone(),
                prompt_tokens_estimate: Some(prompt_tokens_estimate),
                streamed,
                endpoint: None,
                state_text: Some(built.text.clone()),
                state_chars,
                state_tokens: built_tokens,
                state_tokens_dropped: None,
                state_tokens_router_dropped: built_dropped,
                truncated: built.truncated,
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
    fn the_body_carries_the_two_binary_choice_questions() {
        let body = request_body("jev-latest", "hello");
        assert_eq!(body["model"], "jev-latest");
        assert_eq!(body["state"], "hello");
        assert_eq!(body["questions"][SMALL_SAFE_QUESTION_ID]["type"], "choice");
        assert_eq!(
            body["questions"][SMALL_SAFE_QUESTION_ID]["criteria"]
                .as_object()
                .expect("small_safe criteria")
                .len(),
            2
        );
        assert_eq!(
            body["questions"][CORROBORATING_QUESTION_ID]["type"],
            "choice"
        );
        assert_eq!(
            body["questions"][CORROBORATING_QUESTION_ID]["criteria"]
                .as_object()
                .expect("corroborating criteria")
                .len(),
            2
        );
    }

    #[test]
    fn criteria_are_actionable_route_bands() {
        let body = request_body("jev-latest", "hello");
        let small = serde_json::to_string(&body["questions"][SMALL_SAFE_QUESTION_ID]["criteria"])
            .expect("criteria");
        assert!(small.contains("small local model"));
        assert!(small.contains("primary reasoning model"));
        assert!(small.contains("external data"));
        assert!(small.contains("code"));
        assert!(small.contains("multi-step reasoning"));
        let corr = serde_json::to_string(&body["questions"][CORROBORATING_QUESTION_ID]["criteria"])
            .expect("criteria");
        assert!(corr.contains("current facts"));
        assert!(corr.contains("tool"));
        assert!(corr.contains("multi-step work"));
    }

    #[test]
    fn the_binary_answers_use_probabilities_and_margins() {
        let answer = parse_answer(&json!({
            "model": "laya-english-0.4.2",
            "answers": {
                "small_safe": {
                    "type": "choice",
                    "choice": "small",
                    "probabilities": {"small": 0.82, "not_small": 0.18},
                    "confidence": 0.64
                },
                "task_fit": {
                    "type": "choice",
                    "choice": "no_external_or_tools",
                    "probabilities": {"no_external_or_tools": 0.7, "needs_external_or_tools": 0.3}
                }
            },
            "usage": {"state_tokens": 400, "state_tokens_dropped": 12}
        }))
        .expect("parses");
        assert_eq!(answer.small_safe.choice, "small");
        assert!((answer.small_safe.probability - 0.82).abs() < 1e-9);
        assert!((answer.small_safe.margin - 0.64).abs() < 1e-9);
        assert!((answer.small_safe.confidence - 0.64).abs() < 1e-9);
        assert_eq!(answer.corroborating.choice, "no_external_or_tools");
        assert!((answer.corroborating.probability - 0.7).abs() < 1e-9);
        assert_eq!(answer.model, "laya-english-0.4.2");
        assert!(answer.agrees_small());
        assert_eq!(answer.state_tokens, Some(400));
        assert_eq!(answer.state_tokens_dropped, Some(12));
        assert!(answer.truncated);
    }

    #[test]
    fn an_unknown_choice_and_a_broken_body_are_distinct_errors() {
        let invalid = parse_answer(&json!({
            "answers": {
                "small_safe": {
                    "type": "choice",
                    "probabilities": {"huge": 0.9, "not_small": 0.1}
                },
                "task_fit": {
                    "type": "choice",
                    "probabilities": {"no_external_or_tools": 0.9, "needs_external_or_tools": 0.1}
                }
            }
        }));
        assert_eq!(invalid, Err(LayaError::InvalidChoice));
        assert_eq!(
            parse_answer(&json!({"answers": {}})),
            Err(LayaError::InvalidBody)
        );
        assert_eq!(
            parse_answer(&json!({
                "answers": {
                    "small_safe": {"type": "score", "score": 1, "confidence": 0.5},
                    "task_fit": {
                        "type": "choice",
                        "probabilities": {"no_external_or_tools": 0.9, "needs_external_or_tools": 0.1}
                    }
                }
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
        assert_eq!(LayaError::BreakerOpen.describe(), "breaker_open");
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

    #[test]
    fn a_tool_bearing_state_carries_the_tool_and_records_truncation() {
        let request = request(json!({
            "messages": [{"role": "user", "content": "look up the record"}],
            "tools": [{
                "type": "function",
                "function": {
                    "name": "lookup_record",
                    "description": "Fetch one record by id",
                    "parameters": {"type": "object", "properties": {"id": {"type": "string"}}}
                }
            }]
        }));
        let built = build_state(&request, 4000, 512).expect("state");
        assert!(built.text.contains("tools=1: lookup_record"));
        assert!(!built.text.contains("Fetch one record by id"));
        assert!(!built.text.contains("parameters="));
        assert!(
            !built.truncated,
            "intentional schema omission is not truncation"
        );

        let tiny = build_state(&request, 30, 512).expect("state");
        assert!(tiny.truncated);
        assert!(tiny.dropped_tokens > 0);
        assert!(tiny.chars <= 30);
    }
}
