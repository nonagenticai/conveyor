//! Laya shadow abstain threshold tests for issue #2850.

use conveyor_inference_router::laya::{abstain_reason, parse_answer};
use serde_json::json;

fn answer() -> conveyor_inference_router::laya::LayaAnswer {
    parse_answer(&json!({
        "model": "jev-test",
        "answers": {
            "small_safe": {
                "type": "choice",
                "choice": "small",
                "probabilities": {"small": 0.6, "not_small": 0.4}
            },
            "task_fit": {
                "type": "choice",
                "choice": "no_external_or_tools",
                "probabilities": {"no_external_or_tools": 0.8, "needs_external_or_tools": 0.2}
            }
        }
    }))
    .expect("answer parses")
}

/// @verify=IRH-4.1
#[test]
fn low_confidence_answer_records_abstain() {
    let answer = answer();
    assert_eq!(
        abstain_reason(&answer, 0.0, 0.0),
        None,
        "zero thresholds keep argmax"
    );
    assert_eq!(abstain_reason(&answer, 0.7, 0.0), Some("top_probability"));
    assert_eq!(abstain_reason(&answer, 0.0, 0.4), Some("margin"));
    assert_eq!(abstain_reason(&answer, 0.5, 0.1), None);
}
