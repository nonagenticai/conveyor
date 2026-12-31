//! The synchronous Laya gate: deterministic fixed-rule prefilter, holdout, per-class guards,
//! breaker fallback and the pure `decide_gate` call, all driven by the cached policy table.
//!
//! Every evaluated decision is recorded on `inference_laya_decision` with its bounded reason,
//! scores, requested model and added delay (never request text). A policy in `shadow` mode is
//! evaluated in a detached task: it records the decision without delaying or rerouting the
//! request.

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use uuid::Uuid;

use crate::contract::schemas::{ChatCompletionRequest, ResponseFormatType};
use crate::laya::{self, GateAnswer, TrafficClass};
use crate::laya_policy::{
    GateDecision, GateInput, LayaPolicy, PolicyMode, decide_gate, guard_abstain_reason,
};
use crate::quality::{QualityArm, holdout_selected};
use crate::state::AppState;

/// Tokens reserved on the small host's context for chat-template overhead and framing, on top of
/// the estimated prompt and the caller's answer budget.
pub const SMALL_CONTEXT_MARGIN_TOKENS: i64 = 256;

/// The outcome of one gate evaluation. `arm` tells the request path whether the response belongs
/// to the candidate or control quality arm: holdout is control, a `route_small` decision is a
/// tentative candidate (the completion path downgrades it to control when the base provider
/// served as fallback), and pinned/policy-routed/stay-normal/guard/error decisions are `None`.
#[derive(Clone, Debug, PartialEq)]
pub struct GateEvaluation {
    pub decision: GateDecision,
    pub arm: Option<QualityArm>,
    pub traffic_class: TrafficClass,
    pub request_sha256: String,
    pub truncated: bool,
    pub policy_version: Option<i64>,
}

/// The deterministic quality-sample bucket (`0..100`): hex characters 12..16 of the request
/// fingerprint, disjoint from shadow sampling (0..4), saturation (4..8) and holdout (8..12).
pub fn quality_selected(request_sha256: &str, percent: u8) -> bool {
    if percent == 0 {
        return false;
    }
    if percent >= 100 {
        return true;
    }
    let slice = request_sha256.get(12..16).unwrap_or("0");
    let bucket = u16::from_str_radix(slice, 16).unwrap_or(0) % 100;
    bucket < u16::from(percent)
}

/// The projected provider-time saving used by the pure gate's positive-net-benefit check.
///
/// Policy evidence may carry a measured `expected_saving_ms`; until the first measured wave
/// supplies one, the fallback is `max(1000 ms, min_net_saving_ms + laya_latency_ms + 1 ms)` so a
/// policy that clears every answer/threshold guard can route and the net check still prices the
/// measured Laya latency. This is a first-wave projection, not a measured saving.
fn projected_saving_ms(policy: &LayaPolicy, laya_latency_ms: f64) -> f64 {
    policy
        .evidence
        .get("expected_saving_ms")
        .and_then(serde_json::Value::as_f64)
        .filter(|value| value.is_finite())
        .unwrap_or_else(|| (1000.0_f64).max(policy.min_net_saving_ms + laya_latency_ms + 1.0))
}

fn stay_decision(policy_version: i64, reason: &'static str) -> GateDecision {
    GateDecision {
        route_small: false,
        reason,
        policy_version,
    }
}

fn emit_gate_decision(decision: &GateDecision, traffic_class: TrafficClass, label: &str) {
    crate::metrics::record_laya_gate_decision(label, decision.reason, traffic_class.as_str());
    tracing::info!(
        policy_version = decision.policy_version,
        decision = decision.reason,
        route_small = decision.route_small,
        traffic_class = traffic_class.as_str(),
        "laya gate"
    );
}

fn emit_state_truncated(traffic_class: TrafficClass, truncated: bool) {
    crate::metrics::record_laya_state_truncated(traffic_class.as_str(), truncated);
}

fn evaluation(
    decision: GateDecision,
    arm: Option<QualityArm>,
    traffic_class: TrafficClass,
    request_sha256: String,
    truncated: bool,
    policy_version: Option<i64>,
) -> GateEvaluation {
    GateEvaluation {
        decision,
        arm,
        traffic_class,
        request_sha256,
        truncated,
        policy_version,
    }
}

/// Whether any message carries an image part: an image can never be answered by the text-only
/// small model.
fn request_has_image(request: &ChatCompletionRequest) -> bool {
    request
        .messages
        .iter()
        .any(|message| match &message.content {
            Value::Array(parts) => parts.iter().any(|part| {
                matches!(
                    part.get("type").and_then(Value::as_str),
                    Some("image_url" | "image" | "input_image")
                )
            }),
            _ => false,
        })
}

/// Whether the request asks for a structured output format (JSON object or JSON schema).
fn request_strict_output(request: &ChatCompletionRequest) -> bool {
    request
        .response_format
        .as_ref()
        .is_some_and(|format| format.r#type != ResponseFormatType::Text)
}

/// The classifier scores stored on the decision row: both questions with the chosen option,
/// its probability and its margin. Never carries request or answer text.
fn score_json(answer: &GateAnswer) -> Value {
    json!({
        "work_kind": {
            "choice": answer.work_kind.choice,
            "probability": answer.work_kind.probability,
            "margin": answer.work_kind.margin,
        },
        "difficulty": {
            "choice": answer.difficulty.choice,
            "probability": answer.difficulty.probability,
            "margin": answer.difficulty.margin,
        },
    })
}

/// The deterministic fixed-rule reason a request cannot move to the small model, evaluated
/// before any classifier call: `tools`, `image`, `strict_output`, `small_busy` (the small host
/// has no free slot) or `cannot_fit` (prompt, margin and answer budget exceed the small model's
/// known context window). `None` means the fixed rules allow the request to be classified.
fn prefilter_reason(state: &AppState, request: &ChatCompletionRequest) -> Option<&'static str> {
    if request
        .tools
        .as_ref()
        .is_some_and(|tools| !tools.is_empty())
    {
        return Some("tools");
    }
    if request_has_image(request) {
        return Some("image");
    }
    if request_strict_output(request) {
        return Some("strict_output");
    }
    let small = state.config().laya_small_provider.as_str();
    if !state.router().provider_has_capacity(small) {
        return Some("small_busy");
    }
    if let Some(context) = state.router().provider_context_window(small) {
        let prompt = laya::estimate_prompt_tokens(request);
        let answer = request.max_tokens.map(i64::from).unwrap_or(0);
        let needed = prompt
            .saturating_add(SMALL_CONTEXT_MARGIN_TOKENS)
            .saturating_add(answer);
        if needed > i64::from(context) {
            return Some("cannot_fit");
        }
    }
    None
}

/// One gate evaluation's immutable inputs.
struct GateRun<'a> {
    state: &'a AppState,
    tenant: Uuid,
    request: &'a ChatCompletionRequest,
    x_provider: Option<&'a str>,
    policy_routed: bool,
    traffic_class: TrafficClass,
    request_sha256: &'a str,
    policy: &'a LayaPolicy,
    shadow: bool,
}

impl GateRun<'_> {
    fn mode(&self) -> &'static str {
        if self.shadow { "shadow" } else { "enforce" }
    }

    fn stay(&self, reason: &'static str) -> GateDecision {
        stay_decision(self.policy.version, reason)
    }

    /// Emit the routing-decision metric/log pair for an enforce decision; shadow decisions stay
    /// out of the routing-decision metric so dashboards count only real routing paths.
    fn emit(&self, decision: &GateDecision, label: &str) {
        if !self.shadow {
            emit_gate_decision(decision, self.traffic_class, label);
        }
    }

    /// Record the evaluated decision on `inference_laya_decision`. A missing ledger (unit
    /// tests) or a write failure never fails the request.
    async fn record(
        &self,
        route_small: bool,
        reason: &str,
        added_delay_ms: u64,
        scores: Option<Value>,
    ) {
        let Some(pool) = self.state.deps().ledger.clone() else {
            return;
        };
        let row = crate::ledger::DecisionRow {
            tenant_id: self.tenant,
            request_sha256: self.request_sha256.to_owned(),
            traffic_class: self.traffic_class.as_str().to_owned(),
            policy_version: self.policy.version,
            mode: self.mode().to_owned(),
            route_small,
            reason: reason.to_owned(),
            requested_model: self.request.model.clone(),
            added_delay_ms: i32::try_from(added_delay_ms).unwrap_or(i32::MAX),
            scores,
        };
        if let Err(error) = crate::ledger::insert_decision(&pool, &row).await {
            tracing::warn!(%error, "laya decision row write failed");
        }
    }
}

/// Evaluate the synchronous Laya gate for one request.
///
/// Returns `None` whenever routing must stay exactly as the pre-gate router: Laya mode is not
/// `enforce`, the tenant is not a valid UUID, no policy is cached for the tenant×class, the
/// policy is `off`, or the cached `enforce` policy is disabled. A `shadow` policy is evaluated
/// in a detached task and always returns `None`: it records the decision without delaying the
/// request or changing the route. A holdout request becomes the control arm without calling
/// Laya. Fixed rules run before the classifier: pinned/policy-routed requests, requests that
/// carry tools, images or a strict response format, a small host with no free slot, a request
/// that cannot fit the small model's known context, and a state that would be cut all stay on
/// the normal route with no classifier call. Pinned/policy-routed requests and every guard,
/// breaker or call failure stay on the normal route with a bounded reason. The only
/// `route_small: true` outcome is the pure [`decide_gate`] verdict on a successful synchronous
/// Laya answer that is clearly easy work.
pub async fn evaluate_gate(
    state: &AppState,
    tenant_id: Option<&str>,
    request: &ChatCompletionRequest,
    x_provider: Option<&str>,
    policy_routed: bool,
) -> Option<GateEvaluation> {
    let config = state.config();
    if !config.laya_mode.enforcing() {
        return None;
    }
    let tenant = tenant_id.and_then(|raw| Uuid::parse_str(raw.trim()).ok())?;
    let traffic_class = laya::traffic_class(request, config.route_hint_small_max_tokens);
    let request_sha256 = laya::request_sha(request);
    let policy = state.deps().laya_policy.get(tenant, traffic_class)?;
    match policy.mode {
        PolicyMode::Off => return None,
        PolicyMode::Enforce if !policy.enabled => return None,
        PolicyMode::Shadow => {
            let state = state.clone();
            let request = request.clone();
            let x_provider = x_provider.map(str::to_owned);
            let request_sha256 = request_sha256.clone();
            let policy = policy.clone();
            tokio::spawn(async move {
                let run = GateRun {
                    state: &state,
                    tenant,
                    request: &request,
                    x_provider: x_provider.as_deref(),
                    policy_routed,
                    traffic_class,
                    request_sha256: &request_sha256,
                    policy: &policy,
                    shadow: true,
                };
                let _ = evaluate_for_policy(&run).await;
            });
            return None;
        }
        PolicyMode::Enforce => {}
    }
    let run = GateRun {
        state,
        tenant,
        request,
        x_provider,
        policy_routed,
        traffic_class,
        request_sha256: &request_sha256,
        policy: &policy,
        shadow: false,
    };
    evaluate_for_policy(&run).await
}

async fn evaluate_for_policy(run: &GateRun<'_>) -> Option<GateEvaluation> {
    let request = run.request;
    let policy = run.policy;
    let config = run.state.config();
    let version = policy.version;

    // Pinned / tenant-policy-routed first, matching `decide_gate` precedence: those requests
    // must never consume the holdout control arm or call Laya. A caller that names a tier has
    // made the choice this gate would make.
    let named = crate::tiers::named(&request.model).is_some();
    let provider_pin = run
        .x_provider
        .map(str::trim)
        .is_some_and(|provider| !provider.is_empty());
    if named || provider_pin || run.policy_routed {
        let reason = if named || provider_pin {
            "pinned"
        } else {
            "policy_refused"
        };
        let decision = run.stay(reason);
        run.emit(&decision, "stay_normal");
        run.record(false, reason, 0, None).await;
        return Some(evaluation(
            decision,
            None,
            run.traffic_class,
            run.request_sha256.to_owned(),
            false,
            Some(version),
        ));
    }

    // Holdout: the control arm never calls Laya.
    if holdout_selected(run.request_sha256, policy.holdout_percent) {
        if !run.shadow {
            crate::metrics::record_laya_holdout(run.traffic_class.as_str());
        }
        let decision = run.stay("holdout");
        run.emit(&decision, "stay_normal");
        run.record(false, "holdout", 0, None).await;
        return Some(evaluation(
            decision,
            Some(QualityArm::Control),
            run.traffic_class,
            run.request_sha256.to_owned(),
            false,
            Some(version),
        ));
    }

    // P1 — fixed rules first: a request that can never move to the small model is decided
    // without a classifier call and without added delay.
    if let Some(reason) = prefilter_reason(run.state, request) {
        let decision = run.stay(reason);
        run.emit(&decision, "stay_normal");
        run.record(false, reason, 0, None).await;
        return Some(evaluation(
            decision,
            None,
            run.traffic_class,
            run.request_sha256.to_owned(),
            false,
            Some(version),
        ));
    }

    let client = run.state.deps().laya.as_ref();
    let Some(fields) =
        laya::build_gate_fields(request, client.max_state_chars(), client.max_state_tokens())
    else {
        let decision = run.stay("no_text");
        run.emit(&decision, "stay_normal");
        run.record(false, "no_text", 0, None).await;
        return Some(evaluation(
            decision,
            None,
            run.traffic_class,
            run.request_sha256.to_owned(),
            false,
            Some(version),
        ));
    };
    if fields.truncated {
        // "The state would be cut": a cut state can never route, so skip the classifier.
        let decision = run.stay("state_truncated");
        run.emit(&decision, "stay_normal");
        run.record(false, "state_truncated", 0, None).await;
        emit_state_truncated(run.traffic_class, true);
        return Some(evaluation(
            decision,
            None,
            run.traffic_class,
            run.request_sha256.to_owned(),
            true,
            Some(version),
        ));
    }

    let prompt_tokens_estimate = laya::estimate_prompt_tokens(request);
    let request_max_tokens = request.max_tokens.map(i64::from);
    // Prompt/completion guards are deterministic and evaluated before any Laya call.
    if let Some(reason) =
        guard_abstain_reason(policy, prompt_tokens_estimate, request_max_tokens, None)
    {
        let decision = run.stay(reason);
        run.emit(&decision, "stay_normal");
        run.record(false, reason, 0, None).await;
        emit_state_truncated(run.traffic_class, false);
        return Some(evaluation(
            decision,
            None,
            run.traffic_class,
            run.request_sha256.to_owned(),
            false,
            Some(version),
        ));
    }

    if client.breaker_open() {
        let decision = run.stay("breaker_open");
        run.emit(&decision, "stay_normal");
        run.record(false, "breaker_open", 0, None).await;
        emit_state_truncated(run.traffic_class, false);
        return Some(evaluation(
            decision,
            None,
            run.traffic_class,
            run.request_sha256.to_owned(),
            false,
            Some(version),
        ));
    }

    let started = Instant::now();
    let call = client
        .classify_within_for(&fields, Duration::from_millis(config.laya_timeout_ms))
        .await;
    let added_delay_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let (answer, elapsed) = match call {
        Ok(result) => {
            if !run.shadow {
                crate::metrics::record_laya_gate_latency(run.traffic_class.as_str(), result.1);
            }
            result
        }
        Err(error) => {
            let reason = error.coverage_class();
            if !run.shadow {
                crate::metrics::record_laya_gate_latency(
                    run.traffic_class.as_str(),
                    started.elapsed(),
                );
            }
            let decision = run.stay(reason);
            run.emit(&decision, "fallback");
            run.record(false, reason, added_delay_ms, None).await;
            emit_state_truncated(run.traffic_class, false);
            return Some(evaluation(
                decision,
                None,
                run.traffic_class,
                run.request_sha256.to_owned(),
                false,
                Some(version),
            ));
        }
    };
    let laya_latency_ms = elapsed.as_secs_f64() * 1000.0;
    let truncated = fields.truncated || answer.truncated;
    let scores = score_json(&answer);

    if run.shadow {
        // Shadow records the classifier's scores and added delay; it never reroutes.
        let decision = run.stay("shadow");
        run.record(false, "shadow", added_delay_ms, Some(scores))
            .await;
        return Some(evaluation(
            decision,
            None,
            run.traffic_class,
            run.request_sha256.to_owned(),
            truncated,
            Some(version),
        ));
    }

    // The synchronous Laya latency guard runs on the measured call, after the response returns.
    if let Some(reason) = guard_abstain_reason(
        policy,
        prompt_tokens_estimate,
        request_max_tokens,
        Some(laya_latency_ms),
    ) {
        let decision = run.stay(reason);
        run.emit(&decision, "stay_normal");
        run.record(false, reason, added_delay_ms, Some(scores))
            .await;
        emit_state_truncated(run.traffic_class, truncated);
        return Some(evaluation(
            decision,
            None,
            run.traffic_class,
            run.request_sha256.to_owned(),
            truncated,
            Some(version),
        ));
    }

    let expected_saving_ms = projected_saving_ms(policy, laya_latency_ms);
    let decision = decide_gate(&GateInput {
        policy,
        answer: Some(&answer),
        truncated,
        expected_saving_ms,
        laya_latency_ms,
        breaker_open: false,
        holdout: false,
        pinned: false,
        policy_refused: false,
    });
    let label = if decision.route_small {
        "route_small"
    } else {
        "stay_normal"
    };
    run.emit(&decision, label);
    run.record(
        decision.route_small,
        decision.reason,
        added_delay_ms,
        Some(scores),
    )
    .await;
    emit_state_truncated(run.traffic_class, truncated);
    let arm = decision.route_small.then_some(QualityArm::Candidate);
    Some(evaluation(
        decision,
        arm,
        run.traffic_class,
        run.request_sha256.to_owned(),
        truncated,
        Some(version),
    ))
}
