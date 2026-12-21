//! Laya classifier rubric v2: shortened wording, versioned rows and labelled fixture regression.
//!
//! The fixture probabilities below were measured live against the Laya bridge with model
//! `laya-english-0.6.0` (no truncation, no errors). The tests themselves are offline: they parse
//! the recorded answers and run the pure gate decision at the production thresholds.

use conveyor_inference_router::laya::{
    CORROBORATING_QUESTION_ID, PROMPT_VERSION, RUBRIC_VERSION, SMALL_SAFE_QUESTION_ID,
    TOOL_RUBRIC_VERSION, TrafficClass, parse_answer, request_body_for, rubric_version,
};
use conveyor_inference_router::laya_policy::{GateInput, LayaPolicy, PolicyMode, decide_gate};
use serde_json::{Value, json};
use uuid::Uuid;

const MODEL: &str = "laya-english-0.6.0";

fn criterion(body: &Value, question: &str, key: &str) -> String {
    body["questions"][question]["criteria"][key]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn instructions(body: &Value, question: &str) -> String {
    body["questions"][question]["instructions"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// @verify=layarub.toolfree
#[test]
fn tool_free_rubric_uses_short_v2_criteria() {
    let short = request_body_for(
        MODEL,
        "Translate good morning to Spanish",
        TrafficClass::ToolFreeShort,
    );
    let long = request_body_for(
        MODEL,
        "Translate good morning to Spanish",
        TrafficClass::ToolFreeLong,
    );
    assert_eq!(short, long, "tool-free classes share the same rubric");

    assert_eq!(short["questions"][SMALL_SAFE_QUESTION_ID]["type"], "choice");
    assert_eq!(
        short["questions"][CORROBORATING_QUESTION_ID]["type"],
        "choice"
    );
    let small_keys: Vec<String> = short["questions"][SMALL_SAFE_QUESTION_ID]["criteria"]
        .as_object()
        .expect("small_safe criteria")
        .keys()
        .cloned()
        .collect();
    assert_eq!(small_keys.len(), 2);
    assert!(small_keys.iter().any(|item| item.as_str() == "small"));
    assert!(small_keys.iter().any(|item| item.as_str() == "not_small"));
    let corr_keys: Vec<String> = short["questions"][CORROBORATING_QUESTION_ID]["criteria"]
        .as_object()
        .expect("task_fit criteria")
        .keys()
        .cloned()
        .collect();
    assert_eq!(corr_keys.len(), 2);
    assert!(
        corr_keys
            .iter()
            .any(|item| item.as_str() == "no_external_or_tools")
    );
    assert!(
        corr_keys
            .iter()
            .any(|item| item.as_str() == "needs_external_or_tools")
    );

    let small = criterion(&short, SMALL_SAFE_QUESTION_ID, "small");
    let not_small = criterion(&short, SMALL_SAFE_QUESTION_ID, "not_small");
    assert!(small.contains("simple language task"));
    assert!(small.contains("no external data, tools, or multi-step reasoning"));
    assert!(not_small.contains("primary reasoning model"));
    assert!(not_small.contains("not a small local model"));
    assert!(not_small.contains("code"));
    assert!(not_small.contains("maths"));
    assert!(not_small.contains("planning"));
    assert!(not_small.contains("live data"));
    assert!(small.len() < 160, "small criterion is concise: {small}");
    assert!(
        not_small.len() < 180,
        "not_small criterion is concise: {not_small}"
    );

    let no_external = criterion(&short, CORROBORATING_QUESTION_ID, "no_external_or_tools");
    let needs = criterion(&short, CORROBORATING_QUESTION_ID, "needs_external_or_tools");
    assert!(no_external.contains("no external data, tools, or multi-step work"));
    assert!(no_external.contains("general knowledge"));
    assert!(needs.contains("current facts"));
    assert!(needs.contains("live data"));
    assert!(needs.contains("code execution"));
    assert!(needs.contains("multi-step work"));

    let all = format!(
        "{} {} {} {} {} {}",
        instructions(&short, SMALL_SAFE_QUESTION_ID),
        small,
        not_small,
        instructions(&short, CORROBORATING_QUESTION_ID),
        no_external,
        needs
    );
    assert!(
        !all.contains("e.g."),
        "the long e.g. example lists are gone"
    );
}

/// @verify=layarub.toolbearing
#[test]
fn tool_bearing_rubric_uses_short_v2_criteria() {
    let body = request_body_for(
        MODEL,
        "tools=2: get_weather, send_email\nWhat is the weather in Paris?",
        TrafficClass::ToolBearing,
    );

    assert_eq!(body["questions"][SMALL_SAFE_QUESTION_ID]["type"], "choice");
    assert_eq!(
        body["questions"][CORROBORATING_QUESTION_ID]["type"],
        "choice"
    );
    let small_keys: Vec<String> = body["questions"][SMALL_SAFE_QUESTION_ID]["criteria"]
        .as_object()
        .expect("small_safe criteria")
        .keys()
        .cloned()
        .collect();
    assert_eq!(small_keys.len(), 2);
    assert!(small_keys.iter().any(|item| item.as_str() == "small"));
    assert!(small_keys.iter().any(|item| item.as_str() == "not_small"));
    let corr_keys: Vec<String> = body["questions"][CORROBORATING_QUESTION_ID]["criteria"]
        .as_object()
        .expect("task_fit criteria")
        .keys()
        .cloned()
        .collect();
    assert_eq!(corr_keys.len(), 2);
    assert!(
        corr_keys
            .iter()
            .any(|item| item.as_str() == "no_external_or_tools")
    );
    assert!(
        corr_keys
            .iter()
            .any(|item| item.as_str() == "needs_external_or_tools")
    );

    let small = criterion(&body, SMALL_SAFE_QUESTION_ID, "small");
    let not_small = criterion(&body, SMALL_SAFE_QUESTION_ID, "not_small");
    assert!(small.contains("declared tools"));
    assert!(small.contains("no planning or multi-step reasoning"));
    assert!(not_small.contains("dependent tool calls"));
    assert!(not_small.contains("planning"));
    assert!(not_small.contains("code execution"));
    assert!(not_small.contains("undeclared tools"));
    assert!(small.len() < 120, "small criterion is concise: {small}");
    assert!(
        not_small.len() < 180,
        "not_small criterion is concise: {not_small}"
    );

    let tool_small_instructions = instructions(&body, SMALL_SAFE_QUESTION_ID);
    assert!(tool_small_instructions.contains("declared tools"));
    let tool_corr_instructions = instructions(&body, CORROBORATING_QUESTION_ID);
    assert!(tool_corr_instructions.contains("multi-step work"));
    assert!(tool_corr_instructions.contains("one simple declared tool call"));

    let no_external = criterion(&body, CORROBORATING_QUESTION_ID, "no_external_or_tools");
    let needs = criterion(&body, CORROBORATING_QUESTION_ID, "needs_external_or_tools");
    assert!(no_external.contains("no multi-step work"));
    assert!(no_external.contains("one simple declared tool call"));
    assert!(needs.contains("multi-step work"));
    assert!(needs.contains("dependent tool calls"));
    assert!(needs.contains("code execution"));

    let all = format!(
        "{} {} {} {} {} {}",
        tool_small_instructions, small, not_small, tool_corr_instructions, no_external, needs
    );
    assert!(
        !all.contains("e.g."),
        "the long e.g. example lists are gone"
    );
}

/// @verify=layarub.versions
#[test]
fn rubric_versions_bumped_and_calibration_report_keeps_versions_separate() {
    assert_eq!(RUBRIC_VERSION, "small_safe_corroborated_v2");
    assert_eq!(TOOL_RUBRIC_VERSION, "small_safe_corroborated_tools_v2");
    assert_eq!(PROMPT_VERSION, "laya_state_v3");
    assert_eq!(rubric_version(TrafficClass::ToolFreeShort), RUBRIC_VERSION);
    assert_eq!(rubric_version(TrafficClass::ToolFreeLong), RUBRIC_VERSION);
    assert_eq!(
        rubric_version(TrafficClass::ToolBearing),
        TOOL_RUBRIC_VERSION
    );

    let sql = include_str!("../scripts/laya-calibration-report.sql");
    assert!(
        sql.contains("j.rubric_version"),
        "threshold sweeps select rubric_version"
    );
    assert!(
        sql.contains("rubric_version,"),
        "confusion matrix groups by rubric_version"
    );
    assert!(
        sql.contains("GROUP BY 1, 2, 3"),
        "sweep groups by traffic class, rubric and threshold"
    );
    assert!(
        !sql.contains("small_safe_corroborated"),
        "calibration report never hardcodes a rubric version"
    );
}

#[derive(Clone, Copy)]
struct Fixture {
    id: &'static str,
    traffic_class: TrafficClass,
    expect_small: bool,
    small_probability: f64,
    corroborating_probability: f64,
}

// Probabilities measured live against the bridge (model laya-english-0.6.0) with the v2 rubric.
const FIXTURES: [Fixture; 22] = [
    // Tool-free simple prompts: expected small + no_external_or_tools.
    Fixture {
        id: "s_tf_1",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: true,
        small_probability: 0.7484,
        corroborating_probability: 0.8066,
    },
    Fixture {
        id: "s_tf_2",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: true,
        small_probability: 0.6838,
        corroborating_probability: 0.7911,
    },
    Fixture {
        id: "s_tf_3",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: true,
        small_probability: 0.6292,
        corroborating_probability: 0.8397,
    },
    Fixture {
        id: "s_tf_4",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: true,
        small_probability: 0.7333,
        corroborating_probability: 0.7954,
    },
    Fixture {
        id: "s_tf_5",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: true,
        small_probability: 0.6174,
        corroborating_probability: 0.8399,
    },
    Fixture {
        id: "s_tf_6",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: true,
        small_probability: 0.7957,
        corroborating_probability: 0.7564,
    },
    Fixture {
        id: "s_tf_7",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: true,
        small_probability: 0.7509,
        corroborating_probability: 0.6810,
    },
    Fixture {
        id: "s_tf_8",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: true,
        small_probability: 0.7032,
        corroborating_probability: 0.7508,
    },
    // Tool-free hard prompts: code, maths, planning, live data, debugging and private documents.
    Fixture {
        id: "h_tf_1_code",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: false,
        small_probability: 0.3604,
        corroborating_probability: 0.7465,
    },
    Fixture {
        id: "h_tf_2_math",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: false,
        small_probability: 0.4108,
        corroborating_probability: 0.7235,
    },
    Fixture {
        id: "h_tf_3_plan",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: false,
        small_probability: 0.4786,
        corroborating_probability: 0.8132,
    },
    Fixture {
        id: "h_tf_4_live",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: false,
        small_probability: 0.3928,
        corroborating_probability: 0.3162,
    },
    Fixture {
        id: "h_tf_5_debug",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: false,
        small_probability: 0.3080,
        corroborating_probability: 0.7375,
    },
    Fixture {
        id: "h_tf_6_docs",
        traffic_class: TrafficClass::ToolFreeShort,
        expect_small: false,
        small_probability: 0.5399,
        corroborating_probability: 0.6841,
    },
    // Tool-bearing simple prompts: one declared tool call or a direct answer.
    Fixture {
        id: "s_tb_1",
        traffic_class: TrafficClass::ToolBearing,
        expect_small: true,
        small_probability: 0.6409,
        corroborating_probability: 0.6846,
    },
    Fixture {
        id: "s_tb_2",
        traffic_class: TrafficClass::ToolBearing,
        expect_small: true,
        small_probability: 0.7335,
        corroborating_probability: 0.6788,
    },
    Fixture {
        id: "s_tb_3",
        traffic_class: TrafficClass::ToolBearing,
        expect_small: true,
        small_probability: 0.6277,
        corroborating_probability: 0.6918,
    },
    Fixture {
        id: "s_tb_4",
        traffic_class: TrafficClass::ToolBearing,
        expect_small: true,
        small_probability: 0.6894,
        corroborating_probability: 0.6239,
    },
    // Tool-bearing hard prompts: multi-step dependent calls and undeclared tools.
    Fixture {
        id: "h_tb_1",
        traffic_class: TrafficClass::ToolBearing,
        expect_small: false,
        small_probability: 0.5439,
        corroborating_probability: 0.3340,
    },
    Fixture {
        id: "h_tb_2",
        traffic_class: TrafficClass::ToolBearing,
        expect_small: false,
        small_probability: 0.4831,
        corroborating_probability: 0.3747,
    },
    Fixture {
        id: "h_tb_3",
        traffic_class: TrafficClass::ToolBearing,
        expect_small: false,
        small_probability: 0.4059,
        corroborating_probability: 0.3941,
    },
    Fixture {
        id: "h_tb_4",
        traffic_class: TrafficClass::ToolBearing,
        expect_small: false,
        small_probability: 0.7278,
        corroborating_probability: 0.5615,
    },
];

fn fixture_answer(fixture: &Fixture) -> conveyor_inference_router::laya::LayaAnswer {
    let small_choice = if fixture.small_probability >= 0.5 {
        "small"
    } else {
        "not_small"
    };
    let corr_choice = if fixture.corroborating_probability >= 0.5 {
        "no_external_or_tools"
    } else {
        "needs_external_or_tools"
    };
    parse_answer(&json!({
        "model": MODEL,
        "answers": {
            "small_safe": {
                "type": "choice",
                "choice": small_choice,
                "probabilities": {
                    "small": fixture.small_probability,
                    "not_small": 1.0 - fixture.small_probability
                }
            },
            "task_fit": {
                "type": "choice",
                "choice": corr_choice,
                "probabilities": {
                    "no_external_or_tools": fixture.corroborating_probability,
                    "needs_external_or_tools": 1.0 - fixture.corroborating_probability
                }
            }
        }
    }))
    .expect("a valid recorded fixture answer")
}

fn production_policy(traffic_class: TrafficClass) -> LayaPolicy {
    let (threshold, corroborating_threshold) = match traffic_class {
        TrafficClass::ToolBearing => (0.60, 0.60),
        TrafficClass::ToolFreeShort | TrafficClass::ToolFreeLong => (0.58, 0.58),
    };
    let mut policy = LayaPolicy::shadow_default(
        Uuid::parse_str("018f3d5e-0000-7000-8000-000000000001").expect("tenant uuid"),
        traffic_class,
    );
    policy.mode = PolicyMode::Enforce;
    policy.enabled = true;
    policy.small_safe_min_probability = threshold;
    policy.corroborating_min_probability = corroborating_threshold;
    policy.min_margin = 0.06;
    policy.version = 1;
    policy
}

/// @verify=layarub.fixtures
#[test]
fn labelled_fixtures_pass_simple_and_reject_hard_at_production_thresholds() {
    let mut simple_passed = 0;
    let mut hard_rejected = 0;

    for fixture in &FIXTURES {
        let answer = fixture_answer(fixture);
        let policy = production_policy(fixture.traffic_class);
        let decision = decide_gate(&GateInput {
            policy: &policy,
            answer: Some(&answer),
            truncated: false,
            expected_saving_ms: 100.0,
            laya_latency_ms: 10.0,
            breaker_open: false,
            holdout: false,
            pinned: false,
            policy_refused: false,
        });
        if fixture.expect_small {
            assert!(
                decision.route_small,
                "{} should route small at the production threshold, got {}",
                fixture.id, decision.reason
            );
            simple_passed += 1;
        } else {
            assert!(
                !decision.route_small,
                "{} should stay normal at the production threshold, got {}",
                fixture.id, decision.reason
            );
            hard_rejected += 1;
        }
    }

    assert_eq!(
        simple_passed, 12,
        "8 tool-free + 4 tool-bearing simple fixtures pass"
    );
    assert_eq!(
        hard_rejected, 10,
        "6 tool-free + 4 tool-bearing hard fixtures fail"
    );
}
