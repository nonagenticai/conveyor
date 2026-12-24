//! The deterministic route hint: the abstract tier the router's rules would choose for a request.
//!
//! The hint is an observation; it never reroutes a request from prompt length alone (#2842).
//! In `shadow` mode it is computed in the handler and recorded on the ledger row (and the Laya
//! shadow row) beside the provider actually chosen, and selection ignores it. In `enforce` mode
//! the ONLY thing that may act on it is the guarded deterministic-hint canary in
//! [`canary_selected`]: a single allow-listed tenant, non-streamed, tool-free `short_prompt`
//! requests with a local-llm/router-pick model, a bounded prompt estimate and `max_tokens`, a
//! configured sample percent (default 0) and a deterministic hash bucket. Everything outside
//! that guard is routed exactly as `shadow`/`off`.
//!
//! The hint tier labels recorded on the ledger are `tier-small` / `tier-medium` / `tier-high`
//! (the DB check constraint's vocabulary). They are distinct from catalog model aliases
//! (`local-llm`, `small`, `medium`, `large`, `tier-low`, `tier-flash`, `tier-medium`,
//! `tier-high`) and from the per-tenant policy document's tier keys (`small` / `medium` /
//! `high`).

use std::time::Duration;

use crate::config::RouteHintMode;
use crate::contract::schemas::ChatCompletionRequest;
use crate::router::completions::estimate_tokens;
use crate::routing::{LOCAL_MODEL, router_picks};

/// The ledger's small hint-tier label (migrations 0017/0018); not a catalog model alias.
pub const TIER_SMALL: &str = "tier-small";
/// The ledger's medium hint-tier label.
pub const TIER_MEDIUM: &str = "tier-medium";

/// Default canary tenant identifier (the plan's `svc-strata-rag`). The deployment overrides the
/// value when its licence introspection emits the tenant's opaque id instead of the human name.
pub const CANARY_DEFAULT_TENANT: &str = "svc-strata-rag";
/// Default provider the guarded canary dispatches to.
pub const CANARY_DEFAULT_PROVIDER: &str = "mini3-local";
/// Default prompt-token estimate ceiling for a canary-eligible request.
pub const CANARY_DEFAULT_MAX_PROMPT_TOKENS: i64 = 32_768;
/// Default request `max_tokens` ceiling for a canary-eligible request.
pub const CANARY_DEFAULT_MAX_COMPLETION_TOKENS: u32 = 2048;
/// Default wall-clock budget for one canary attempt before falling back.
pub const CANARY_DEFAULT_TIMEOUT_MS: u64 = 30_000;

/// One computed hint: the tier, plus the rule that fired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteHint {
    pub tier: &'static str,
    pub reason: &'static str,
}

impl RouteHint {
    /// Whether the hint names the small tier. Recorded for analysis only; selection no longer
    /// acts on this (#2842).
    pub fn is_small(&self) -> bool {
        self.tier == TIER_SMALL
    }
}

/// Compute the hint for a request, or `None` when the mode is off (the kill switch: nothing is
/// computed, the columns stay NULL, and selection does not change).
pub fn compute(
    mode: RouteHintMode,
    request: &ChatCompletionRequest,
    small_max_tokens: u32,
) -> Option<RouteHint> {
    match mode {
        RouteHintMode::Off => None,
        RouteHintMode::Shadow | RouteHintMode::Enforce => Some(hint_for(request, small_max_tokens)),
    }
}

/// The rules, first match wins:
///
/// 1. any request carrying tool definitions is `tier-medium` (`tools`) — agentic work stays on
///    the primary engine, which is the capability decision, not a latency one;
/// 2. a tool-free prompt at or below `small_max_tokens` (estimated the way the budget gate
///    estimates, `estimate_tokens`) is `tier-small` (`short_prompt`);
/// 3. everything else is `tier-medium` (`long_prompt`).
fn hint_for(request: &ChatCompletionRequest, small_max_tokens: u32) -> RouteHint {
    let has_tools = request
        .tools
        .as_ref()
        .is_some_and(|tools| !tools.is_empty());
    if has_tools {
        return RouteHint {
            tier: TIER_MEDIUM,
            reason: "tools",
        };
    }
    if estimate_tokens(request) <= i64::from(small_max_tokens) {
        RouteHint {
            tier: TIER_SMALL,
            reason: "short_prompt",
        }
    } else {
        RouteHint {
            tier: TIER_MEDIUM,
            reason: "long_prompt",
        }
    }
}

/// The config-derived policy for the guarded deterministic-hint canary. Nothing here is read
/// from the request except through [`canary_bucket`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintCanaryPolicy {
    pub mode: RouteHintMode,
    /// Deterministic sample percentage `0..=100`; `0` is the default and keeps the canary off.
    pub percent: u8,
    /// The single effective tenant identifier the canary may route.
    pub tenant: String,
    /// The provider a selected request dispatches to.
    pub provider: String,
    /// Prompt-token estimate ceiling (the same `estimate_tokens` the hint and budget gate use).
    pub max_prompt_tokens: i64,
    /// Request `max_tokens` ceiling; a request with no `max_tokens` is not eligible.
    pub max_completion_tokens: u32,
    /// Wall-clock budget for the canary attempt before falling back to the default route.
    pub timeout: Duration,
}

impl HintCanaryPolicy {
    pub fn from_config(config: &crate::config::Config) -> Self {
        Self {
            mode: config.route_hint_mode,
            percent: config.route_hint_canary_percent,
            tenant: config.route_hint_canary_tenant.clone(),
            provider: config.route_hint_canary_provider.clone(),
            max_prompt_tokens: config.route_hint_canary_max_prompt_tokens,
            max_completion_tokens: config.route_hint_canary_max_tokens,
            timeout: Duration::from_millis(config.route_hint_canary_timeout_ms),
        }
    }
}

/// Why a request was not admitted to the guarded canary. Every variant is a bounded, stable
/// `reason` label value; the caller records it as a skip metric, never as caller text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanarySkip {
    ModeNotEnforce,
    SampleZero,
    Streaming,
    TenantMismatch,
    ToolBearing,
    ModelNotLocal,
    ExplicitProvider,
    PolicyRouted,
    NotShortPrompt,
    PromptTooLarge,
    MaxTokensMissing,
    MaxTokensTooLarge,
    SampledOut,
}

impl CanarySkip {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ModeNotEnforce => "mode_not_enforce",
            Self::SampleZero => "sample_zero",
            Self::Streaming => "streaming",
            Self::TenantMismatch => "tenant_mismatch",
            Self::ToolBearing => "tool_bearing",
            Self::ModelNotLocal => "model_not_local",
            Self::ExplicitProvider => "explicit_provider",
            Self::PolicyRouted => "policy_routed",
            Self::NotShortPrompt => "not_short_prompt",
            Self::PromptTooLarge => "prompt_too_large",
            Self::MaxTokensMissing => "max_tokens_missing",
            Self::MaxTokensTooLarge => "max_tokens_too_large",
            Self::SampledOut => "sampled_out",
        }
    }
}

/// Deterministic `0..100` canary bucket for a request.
///
/// The bucket comes from the ledger's canonical request fingerprint (`request_sha256`, SHA-256
/// over the canonical fingerprint), so an identical request always lands in the same bucket and
/// changing only the sample percent never reshuffles who is in the sample.
pub fn canary_bucket(request: &ChatCompletionRequest) -> u8 {
    let digest = crate::ledger::request_sha256(request);
    let prefix = digest.get(..16).unwrap_or("");
    let value = u64::from_str_radix(prefix, 16).unwrap_or(u64::MAX);
    (value % 100) as u8
}

/// Decide whether a request enters the guarded deterministic-hint enforce canary.
///
/// Every check is a hard allow-list gate; the first failed check returns its reason. `hint` is
/// the computed deterministic hint, `x_provider` the caller's pin header, and `policy_routed`
/// whether a tenant policy already selected hops for this request.
pub fn canary_selected(
    policy: &HintCanaryPolicy,
    request: &ChatCompletionRequest,
    hint: Option<RouteHint>,
    tenant_id: Option<&str>,
    x_provider: Option<&str>,
    policy_routed: bool,
) -> Result<(), CanarySkip> {
    if policy.mode != RouteHintMode::Enforce {
        return Err(CanarySkip::ModeNotEnforce);
    }
    if policy.percent == 0 {
        return Err(CanarySkip::SampleZero);
    }
    if request.stream {
        return Err(CanarySkip::Streaming);
    }
    let configured = policy.tenant.trim();
    if configured.is_empty()
        || !tenant_id
            .map(str::trim)
            .is_some_and(|tenant| tenant.eq_ignore_ascii_case(configured))
    {
        return Err(CanarySkip::TenantMismatch);
    }
    if request
        .tools
        .as_ref()
        .is_some_and(|tools| !tools.is_empty())
    {
        return Err(CanarySkip::ToolBearing);
    }
    if !router_picks(&request.model) && request.model != LOCAL_MODEL {
        return Err(CanarySkip::ModelNotLocal);
    }
    if x_provider
        .map(str::trim)
        .is_some_and(|provider| !provider.is_empty())
    {
        return Err(CanarySkip::ExplicitProvider);
    }
    if policy_routed {
        return Err(CanarySkip::PolicyRouted);
    }
    let Some(hint) = hint else {
        return Err(CanarySkip::NotShortPrompt);
    };
    if hint.reason != "short_prompt" || !hint.is_small() {
        return Err(CanarySkip::NotShortPrompt);
    }
    if estimate_tokens(request) > policy.max_prompt_tokens {
        return Err(CanarySkip::PromptTooLarge);
    }
    match request.max_tokens {
        None => return Err(CanarySkip::MaxTokensMissing),
        Some(max) if max > policy.max_completion_tokens => {
            return Err(CanarySkip::MaxTokensTooLarge);
        }
        Some(_) => {}
    }
    if canary_bucket(request) >= policy.percent {
        return Err(CanarySkip::SampledOut);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn request(value: Value) -> ChatCompletionRequest {
        serde_json::from_value(value).expect("a request")
    }

    fn prompt(chars: usize) -> ChatCompletionRequest {
        request(json!({
            "messages": [{"role": "user", "content": "x".repeat(chars)}]
        }))
    }

    #[test]
    fn tools_win_over_a_short_prompt() {
        let request = request(json!({
            "messages": [{"role": "user", "content": "hi"}],
            "tools": [{"type": "function", "function": {"name": "lookup", "parameters": {}}}]
        }));
        assert_eq!(
            compute(RouteHintMode::Shadow, &request, 1500),
            Some(RouteHint {
                tier: TIER_MEDIUM,
                reason: "tools"
            })
        );
    }

    #[test]
    fn an_empty_tool_list_is_not_tools() {
        let request = request(json!({
            "messages": [{"role": "user", "content": "hi"}],
            "tools": []
        }));
        assert_eq!(
            compute(RouteHintMode::Shadow, &request, 1500),
            Some(RouteHint {
                tier: TIER_SMALL,
                reason: "short_prompt"
            })
        );
    }

    #[test]
    fn a_tool_free_short_prompt_is_tier_small() {
        // 1000 chars -> estimate_tokens 250, under the 1500 default.
        assert_eq!(
            compute(RouteHintMode::Shadow, &prompt(1000), 1500),
            Some(RouteHint {
                tier: TIER_SMALL,
                reason: "short_prompt"
            })
        );
    }

    #[test]
    fn the_threshold_is_inclusive() {
        // 6000 chars -> 1500 tokens: exactly at the boundary is still small.
        assert_eq!(
            compute(RouteHintMode::Shadow, &prompt(6000), 1500)
                .expect("a hint")
                .tier,
            TIER_SMALL
        );
        // 6004 chars -> 1501 tokens: one over flips it.
        assert_eq!(
            compute(RouteHintMode::Shadow, &prompt(6004), 1500)
                .expect("a hint")
                .tier,
            TIER_MEDIUM
        );
    }

    #[test]
    fn a_tool_free_long_prompt_is_tier_medium() {
        assert_eq!(
            compute(RouteHintMode::Shadow, &prompt(20_000), 1500),
            Some(RouteHint {
                tier: TIER_MEDIUM,
                reason: "long_prompt"
            })
        );
    }

    #[test]
    fn off_computes_nothing() {
        assert_eq!(compute(RouteHintMode::Off, &prompt(10), 1500), None);
    }

    #[test]
    fn enforce_computes_the_same_hint_as_shadow_and_names_small() {
        let enforce = compute(RouteHintMode::Enforce, &prompt(10), 1500).expect("a hint");
        assert_eq!(
            Some(enforce),
            compute(RouteHintMode::Shadow, &prompt(10), 1500)
        );
        assert!(enforce.is_small());
        assert!(
            !compute(RouteHintMode::Enforce, &prompt(20_000), 1500)
                .expect("a hint")
                .is_small()
        );
    }
}
