//! The deterministic route hint: the abstract tier the router's rules would choose for a request.
//!
//! Shadow only. The hint is computed in the handler and recorded on the ledger row beside the
//! provider that was actually chosen; it NEVER takes part in selection — `routing.rs` and
//! `policy.rs` do not read it. Enforcement (routing on the hint) is a later unit gated on the
//! rows this module makes measurable.
//!
//! The vocabulary is the per-tenant policy's (`tier-small` / `tier-medium` / `tier-high`), so a
//! future enforcement pass can hand a hint to `policy::resolve` unchanged.

use crate::config::RouteHintMode;
use crate::contract::schemas::ChatCompletionRequest;
use crate::router::completions::estimate_tokens;

pub const TIER_SMALL: &str = "tier-small";
pub const TIER_MEDIUM: &str = "tier-medium";

/// One computed hint: the tier, plus the rule that fired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteHint {
    pub tier: &'static str,
    pub reason: &'static str,
}

/// Compute the hint for a request, or `None` when the mode is off (the kill switch: nothing is
/// computed and the columns stay NULL).
pub fn compute(
    mode: RouteHintMode,
    request: &ChatCompletionRequest,
    small_max_tokens: u32,
) -> Option<RouteHint> {
    match mode {
        RouteHintMode::Off => None,
        RouteHintMode::Shadow => Some(hint_for(request, small_max_tokens)),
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
}
