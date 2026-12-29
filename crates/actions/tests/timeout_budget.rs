//! conveyor#3769 P6 — compile-time ordering assertions for nested timeout budgets.
//!
//! Each inner budget is strictly below its outer bound with a documented margin, and each
//! constant is pinned here so a change updates the pin.
//!
//! @verify=JUDGE-ROUTER.6.1
//! Scenario: the const assertions encode the nested timeout ordering
//!
//! @verify=JUDGE-ROUTER.6.2
//! Scenario: no nested budget pair has zero margin

use conveyor_actions::integrations::inference::{
    COMPLETIONS_CREATE_TIMEOUT_MS, INFERENCE_CHAT_TIMEOUT_MS,
};
use conveyor_actions::invoke::BOOKKEEPING_TIMEOUT_MS;
use conveyor_actions::process::judge::{
    LAYA_DEFAULT_TIMEOUT_MS, LAYA_HARD_TIMEOUT_MS, ROUTER_JUDGE_DEADLINE_MS,
    ROUTER_JUDGE_MAX_DEADLINE_MS,
};
use conveyor_actions::registry::registry;
use conveyor_actions::toolkits::manifest::TOOL_TIMEOUT_SECS_CAP;
use conveyor_domain::capability::MAX_TIMEOUT_SECS;
use conveyor_workflow::agent::MAX_TIMEOUT_MS as AGENT_MAX_TIMEOUT_MS;
use conveyor_workflow::definition::MAX_TIMEOUT_MS as DEFINITION_MAX_TIMEOUT_MS;

/// @verify=JUDGE-ROUTER.6.1
#[test]
fn nested_timeout_budgets_are_strictly_ordered() {
    // Router judge 25 s < completions.create 60 s < inference.chat 1,200 s < workflow agent
    // 1,260 s < workflow definition 1,320 s.
    assert_eq!(ROUTER_JUDGE_DEADLINE_MS, 25_000);
    assert_eq!(COMPLETIONS_CREATE_TIMEOUT_MS, 60_000);
    assert_eq!(INFERENCE_CHAT_TIMEOUT_MS, 1_200_000);
    assert_eq!(AGENT_MAX_TIMEOUT_MS, 1_260_000);
    assert_eq!(DEFINITION_MAX_TIMEOUT_MS, 1_320_000);
    const {
        assert!(ROUTER_JUDGE_DEADLINE_MS < COMPLETIONS_CREATE_TIMEOUT_MS);
    };
    const {
        assert!(COMPLETIONS_CREATE_TIMEOUT_MS < INFERENCE_CHAT_TIMEOUT_MS);
    };
    assert!(i64::from(INFERENCE_CHAT_TIMEOUT_MS) < AGENT_MAX_TIMEOUT_MS);
    const {
        assert!(AGENT_MAX_TIMEOUT_MS < DEFINITION_MAX_TIMEOUT_MS);
    };
    // A tenant-configured deadline is clamped below completions.create.
    assert_eq!(ROUTER_JUDGE_MAX_DEADLINE_MS, 55_000);
    const {
        assert!(ROUTER_JUDGE_MAX_DEADLINE_MS < COMPLETIONS_CREATE_TIMEOUT_MS);
    };

    // laya default 1,500 ms strictly below its 3,000 ms hard bound.
    assert_eq!(LAYA_DEFAULT_TIMEOUT_MS, 1_500);
    assert_eq!(LAYA_HARD_TIMEOUT_MS, 3_000);
    const {
        assert!(LAYA_DEFAULT_TIMEOUT_MS < LAYA_HARD_TIMEOUT_MS);
    };

    // Bookkeeping 2 s fits inside every registered action's bound.
    assert_eq!(BOOKKEEPING_TIMEOUT_MS, 2_000);
    let mut minimum = u32::MAX;
    for spec in registry()
        .iter()
        .filter(|spec| !spec.name.starts_with("fixtures."))
    {
        assert!(
            BOOKKEEPING_TIMEOUT_MS < spec.timeout_ms,
            "{} declares a {} ms bound too small for the {} ms bookkeeping timeout",
            spec.name,
            spec.timeout_ms,
            BOOKKEEPING_TIMEOUT_MS
        );
        minimum = minimum.min(spec.timeout_ms);
    }
    assert!(
        minimum > BOOKKEEPING_TIMEOUT_MS,
        "the smallest action bound {minimum} ms must exceed the bookkeeping timeout"
    );

    // Tool cap 1,500 s strictly below the capability ceiling 1,560 s.
    assert_eq!(TOOL_TIMEOUT_SECS_CAP, 1_500);
    assert_eq!(MAX_TIMEOUT_SECS, 1_560);
    const {
        assert!(TOOL_TIMEOUT_SECS_CAP < MAX_TIMEOUT_SECS);
    };
}

/// @verify=JUDGE-ROUTER.6.2
#[test]
fn no_zero_margin_equality_between_levels() {
    let pairs: [(&str, i64, i64); 6] = [
        (
            "router judge deadline < completions.create",
            i64::from(ROUTER_JUDGE_DEADLINE_MS),
            i64::from(COMPLETIONS_CREATE_TIMEOUT_MS),
        ),
        (
            "completions.create < inference.chat",
            i64::from(COMPLETIONS_CREATE_TIMEOUT_MS),
            i64::from(INFERENCE_CHAT_TIMEOUT_MS),
        ),
        (
            "inference.chat < workflow agent MAX_TIMEOUT_MS",
            i64::from(INFERENCE_CHAT_TIMEOUT_MS),
            AGENT_MAX_TIMEOUT_MS,
        ),
        (
            "workflow agent < workflow definition MAX_TIMEOUT_MS",
            AGENT_MAX_TIMEOUT_MS,
            DEFINITION_MAX_TIMEOUT_MS,
        ),
        (
            "laya default < laya hard",
            i64::from(LAYA_DEFAULT_TIMEOUT_MS),
            i64::from(LAYA_HARD_TIMEOUT_MS),
        ),
        (
            "tool timeout cap < capability MAX_TIMEOUT_SECS",
            i64::from(TOOL_TIMEOUT_SECS_CAP),
            i64::from(MAX_TIMEOUT_SECS),
        ),
    ];
    for (label, inner, outer) in pairs {
        assert!(
            inner < outer,
            "{label}: inner {inner} must be strictly below outer {outer}"
        );
        assert_ne!(inner, outer, "{label}: zero margin");
        assert!(
            outer - inner >= 60,
            "{label}: the documented margin is at least 60"
        );
    }
}
