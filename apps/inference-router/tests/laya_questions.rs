//! #4621 P2 — the gate asks answerable questions: the classifier receives the last user
//! message as `request` and the system prompt as `assistant_role`, and answers `work_kind` and
//! `difficulty`; only clearly easy work above the threshold moves to the small model.

use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::laya::{
    DIFFICULTY_EASY_CHOICE, DIFFICULTY_HARD_CHOICE, DIFFICULTY_QUESTION_ID,
    DIFFICULTY_UNCLEAR_CHOICE, GateAnswer, TrafficClass, WORK_KIND_ANSWER_CHOICE,
    WORK_KIND_EXTERNAL_CHOICE, WORK_KIND_QUESTION_ID, WORK_KIND_REASONING_CHOICE,
    build_gate_fields, gate_request_body, parse_gate_answer,
};
use conveyor_inference_router::laya_policy::{
    GateDecision, GateInput, LayaPolicy, PolicyMode, decide_gate,
};
use serde_json::{Map, Value, json};
use uuid::Uuid;

const TENANT: &str = "018f3d5e-0000-7000-8000-000000000001";

/// @verify=LAYAG.4
#[test]
fn the_request_is_a_named_field_with_both_questions() {
    let request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "small",
        "messages": [
            {"role": "system", "content": "You are a terse translator."},
            {"role": "user", "content": "Translate good morning to Spanish."}
        ]
    }))
    .expect("request");
    let fields = build_gate_fields(&request, 6144, 1536).expect("gate fields");
    let body = gate_request_body("jev-latest", &fields);
    assert_eq!(body["model"], "jev-latest");
    assert_eq!(body["request"], "Translate good morning to Spanish.");
    assert_eq!(body["assistant_role"], "You are a terse translator.");
    assert_eq!(body["questions"][WORK_KIND_QUESTION_ID]["type"], "choice");
    assert_eq!(body["questions"][DIFFICULTY_QUESTION_ID]["type"], "choice");
    for choice in [
        WORK_KIND_ANSWER_CHOICE,
        WORK_KIND_REASONING_CHOICE,
        WORK_KIND_EXTERNAL_CHOICE,
    ] {
        assert!(
            body["questions"][WORK_KIND_QUESTION_ID]["criteria"][choice].is_string(),
            "work_kind criterion {choice}"
        );
    }
    for choice in [
        DIFFICULTY_EASY_CHOICE,
        DIFFICULTY_HARD_CHOICE,
        DIFFICULTY_UNCLEAR_CHOICE,
    ] {
        assert!(
            body["questions"][DIFFICULTY_QUESTION_ID]["criteria"][choice].is_string(),
            "difficulty criterion {choice}"
        );
    }
    assert!(
        body.get("state").is_none(),
        "the gate sends named request fields, not the old state blob"
    );

    // The last user message is the request even in a longer conversation.
    let request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "small",
        "messages": [
            {"role": "system", "content": "Be brief."},
            {"role": "user", "content": "first question"},
            {"role": "assistant", "content": "first answer"},
            {"role": "user", "content": "final question"}
        ]
    }))
    .expect("request");
    let fields = build_gate_fields(&request, 6144, 1536).expect("gate fields");
    let body = gate_request_body("jev-latest", &fields);
    assert_eq!(body["request"], "final question");
    assert_eq!(body["assistant_role"], "Be brief.");
}

fn policy() -> LayaPolicy {
    let mut policy = LayaPolicy::shadow_default(
        Uuid::parse_str(TENANT).expect("tenant uuid"),
        TrafficClass::ToolFreeShort,
    );
    policy.mode = PolicyMode::Enforce;
    policy.enabled = true;
    policy.small_safe_min_probability = 0.7;
    policy.corroborating_min_probability = 0.7;
    policy.min_margin = 0.1;
    policy.version = 1;
    policy
}

fn probabilities(choices: [&str; 3], chosen: &str, probability: f64) -> Value {
    let other = (1.0 - probability).max(0.0) / 2.0;
    let mut map = Map::new();
    for choice in choices {
        map.insert(
            choice.to_owned(),
            json!(if choice == chosen { probability } else { other }),
        );
    }
    Value::Object(map)
}

fn answer(
    difficulty: (&str, f64),
    work_kind: (&str, f64),
) -> GateAnswer {
    let (difficulty_choice, difficulty_probability) = difficulty;
    let (work_kind_choice, work_kind_probability) = work_kind;
    parse_gate_answer(&json!({
        "model": "laya-test",
        "answers": {
            DIFFICULTY_QUESTION_ID: {
                "type": "choice",
                "choice": difficulty_choice,
                "probabilities": probabilities(
                    [DIFFICULTY_EASY_CHOICE, DIFFICULTY_HARD_CHOICE, DIFFICULTY_UNCLEAR_CHOICE],
                    difficulty_choice,
                    difficulty_probability,
                ),
            },
            WORK_KIND_QUESTION_ID: {
                "type": "choice",
                "choice": work_kind_choice,
                "probabilities": probabilities(
                    [WORK_KIND_ANSWER_CHOICE, WORK_KIND_REASONING_CHOICE, WORK_KIND_EXTERNAL_CHOICE],
                    work_kind_choice,
                    work_kind_probability,
                ),
            },
        }
    }))
    .expect("a valid gate answer")
}

fn decide(policy: &LayaPolicy, answer: &GateAnswer) -> GateDecision {
    decide_gate(&GateInput {
        policy,
        answer: Some(answer),
        truncated: false,
        expected_saving_ms: 100.0,
        laya_latency_ms: 10.0,
        breaker_open: false,
        holdout: false,
        pinned: false,
        policy_refused: false,
    })
}

/// @verify=LAYAG.5
#[test]
fn only_clear_easy_work_moves_to_small() {
    let policy = policy();

    let easy = answer(
        (DIFFICULTY_EASY_CHOICE, 0.9),
        (WORK_KIND_ANSWER_CHOICE, 0.9),
    );
    let routed = decide(&policy, &easy);
    assert!(routed.route_small, "{}", routed.reason);
    assert_eq!(routed.reason, "both_agree_above_threshold");

    for (label, difficulty, work_kind) in [
        (
            "hard work",
            (DIFFICULTY_HARD_CHOICE, 0.9),
            (WORK_KIND_ANSWER_CHOICE, 0.9),
        ),
        (
            "unclear work",
            (DIFFICULTY_UNCLEAR_CHOICE, 0.9),
            (WORK_KIND_ANSWER_CHOICE, 0.9),
        ),
        (
            "reasoning work",
            (DIFFICULTY_EASY_CHOICE, 0.9),
            (WORK_KIND_REASONING_CHOICE, 0.9),
        ),
        (
            "external work",
            (DIFFICULTY_EASY_CHOICE, 0.9),
            (WORK_KIND_EXTERNAL_CHOICE, 0.9),
        ),
    ] {
        let answer = answer(difficulty, work_kind);
        let decision = decide(&policy, &answer);
        assert!(
            !decision.route_small,
            "{label} must stay on the normal route, got {}",
            decision.reason
        );
    }

    // Easy work below the probability threshold stays on the normal route.
    let unsure = answer(
        (DIFFICULTY_EASY_CHOICE, 0.6),
        (WORK_KIND_ANSWER_CHOICE, 0.9),
    );
    let decision = decide(&policy, &unsure);
    assert!(!decision.route_small);
    assert_eq!(decision.reason, "small_safe_below_threshold");
}
