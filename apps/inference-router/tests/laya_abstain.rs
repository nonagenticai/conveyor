//! Laya shadow abstain threshold tests for issue #2850.

use conveyor_inference_router::laya::{abstain_reason, parse_answer};
use serde_json::json;

fn answer() -> conveyor_inference_router::laya::LayaAnswer {
    parse_answer(&json!({
        "model": "jev-test",
        "answers": {
            "complexity": {
                "type": "score",
                "score": 0.4,
                "confidence": 0.6,
                "probabilities": {"0": 0.6, "1": 0.3, "2": 0.1}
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
    assert_eq!(abstain_reason(&answer, 0.5, 0.25), None);
}
