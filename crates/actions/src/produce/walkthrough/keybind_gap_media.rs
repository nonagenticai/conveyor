//! Dedicated gap-unit scenario tests for the closed walkthrough-recording unit #2958 (#3411).
//!
//! These live inside `produce::walkthrough` because `Plan::parse` and the `walkthrough` module
//! are private to the crate. Every scenario carries a literal `@verify=<KEY>` tag on its own
//! dedicated test; no existing successor test was edited (strict owner ruling 2026-12-22).

use super::*;

/// @verify=MED.REC.3 — a produce.walkthrough input whose record.duration_ms is 180000 passes
/// validation and carries that duration.
#[test]
fn walkthrough_accepts_180_seconds() {
    let raw = json!({
        "html": "<p>a page</p>",
        "record": {"duration_ms": 180_000},
    });
    let input: WalkthroughIn = serde_json::from_value(raw).expect("valid walkthrough input");
    let plan = Plan::parse(input).expect("180 s is inside the ten-minute ceiling");
    assert_eq!(plan.duration_ms, 180_000);
}

/// @verify=MED.REC.4 — a produce.walkthrough input whose record.duration_ms is 600001 is
/// refused naming the range 100 and 600000.
#[test]
fn walkthrough_refuses_past_600_seconds() {
    let raw = json!({
        "html": "<p>a page</p>",
        "record": {"duration_ms": 600_001},
    });
    let input: WalkthroughIn = serde_json::from_value(raw).expect("valid walkthrough input");
    let error = Plan::parse(input).err().expect("600001 ms is refused");
    assert_eq!(error.status, 422, "{:?}", error.errors);
    assert!(
        error.errors.iter().any(|field| {
            field.field == "record.duration_ms" && field.detail.contains("100, 600000")
        }),
        "{:?}",
        error.errors
    );
}
