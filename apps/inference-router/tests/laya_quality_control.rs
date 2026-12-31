//! #4621 P4 — the quality loop compares with a control: a class that matches its control stays
//! on, a class that loses to its control returns to shadow and keeps recording, and a short
//! verdict is judged by its task.

use crate::common;

use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::laya::TrafficClass;
use conveyor_inference_router::laya_policy::{
    LayaPolicy, MIN_CONTROL_SAMPLES, MIN_QUALITY_SAMPLES, PolicyEvidence, PolicyMode,
    QualitySummary, derive_policy, load_policy, store_policy,
};
use conveyor_inference_router::quality;
use serde_json::json;
use uuid::Uuid;

const TENANT: &str = "018f3d5e-0000-7000-8000-000000000001";

fn tenant() -> Uuid {
    Uuid::parse_str(TENANT).expect("tenant uuid")
}

fn enabled_policy() -> LayaPolicy {
    let mut policy = LayaPolicy::shadow_default(tenant(), TrafficClass::ToolFreeShort);
    policy.mode = PolicyMode::Enforce;
    policy.enabled = true;
    policy.small_safe_min_probability = 0.7;
    policy.corroborating_min_probability = 0.7;
    policy.min_margin = 0.1;
    policy.quality_floor = 0.8;
    policy.version = 7;
    policy
}

fn evidence(previous: &LayaPolicy, quality: QualitySummary) -> PolicyEvidence {
    PolicyEvidence {
        samples: vec![],
        previous: Some(previous.clone()),
        holdout_percent: previous.holdout_percent,
        quality_floor: previous.quality_floor,
        max_routed_share_percent: previous.max_routed_share_percent,
        min_net_saving_ms: previous.min_net_saving_ms,
        quality: Some(quality),
    }
}

/// @verify=LAYAG.8
#[test]
fn a_class_that_matches_its_control_stays_on() {
    let previous = enabled_policy();
    // Candidate answers score below the old fixed floor (0.8) but no worse than their control.
    let matching = QualitySummary {
        candidate_samples: MIN_QUALITY_SAMPLES,
        control_samples: MIN_CONTROL_SAMPLES,
        candidate_avg: Some(0.60),
        control_avg: Some(0.60),
    };
    assert_eq!(matching.outcome(previous.quality_floor), "floor_ok");
    assert_eq!(
        matching.evidence_json(previous.quality_floor)["absolute_floor_breach"],
        json!(true),
        "the fixed floor is still reported, but never decides on its own"
    );
    let derived = derive_policy(
        tenant(),
        TrafficClass::ToolFreeShort,
        &evidence(&previous, matching),
    );
    assert_eq!(
        derived, previous,
        "matching the control keeps the class enabled exactly as stored"
    );
    assert_eq!(derived.mode, PolicyMode::Enforce);
    assert!(derived.enabled);

    // Slightly better than the control is floor_ok too.
    let better = QualitySummary {
        candidate_samples: 20,
        control_samples: 20,
        candidate_avg: Some(0.62),
        control_avg: Some(0.60),
    };
    assert_eq!(better.outcome(previous.quality_floor), "floor_ok");
    assert_eq!(
        derive_policy(
            tenant(),
            TrafficClass::ToolFreeShort,
            &evidence(&previous, better),
        ),
        previous
    );
}

/// @verify=LAYAG.9
#[tokio::test]
async fn a_class_that_loses_to_its_control_returns_to_shadow() {
    let previous = enabled_policy();

    // Not enough samples in the control arm: no backoff, even when the candidate is far worse.
    let thin_control = QualitySummary {
        candidate_samples: MIN_QUALITY_SAMPLES,
        control_samples: MIN_CONTROL_SAMPLES - 1,
        candidate_avg: Some(0.1),
        control_avg: Some(0.95),
    };
    assert_eq!(
        thin_control.outcome(previous.quality_floor),
        "insufficient_control_samples"
    );
    let unchanged = derive_policy(
        tenant(),
        TrafficClass::ToolFreeShort,
        &evidence(&previous, thin_control),
    );
    assert_eq!(
        unchanged, previous,
        "a thin control arm must back off nothing"
    );

    // Enough samples in both arms and the candidate clearly worse: return to shadow.
    let losing = QualitySummary {
        candidate_samples: MIN_QUALITY_SAMPLES,
        control_samples: MIN_CONTROL_SAMPLES,
        candidate_avg: Some(0.2),
        control_avg: Some(0.9),
    };
    assert_eq!(
        losing.outcome(previous.quality_floor),
        "quality_floor_breach"
    );
    let backed_off = derive_policy(
        tenant(),
        TrafficClass::ToolFreeShort,
        &evidence(&previous, losing),
    );
    assert_eq!(
        backed_off.mode,
        PolicyMode::Shadow,
        "a losing class returns to shadow and keeps recording"
    );
    assert_ne!(
        backed_off.mode,
        PolicyMode::Off,
        "shadow is not the off kill switch"
    );
    assert!(!backed_off.enabled);
    assert_eq!(backed_off.version, previous.version + 1);
    assert_eq!(backed_off.evidence["backoff"], json!(true));
    assert_eq!(backed_off.evidence["reason"], "quality_floor_breach");
    assert_eq!(backed_off.evidence["breached_by"], "relative_control");
    assert_eq!(backed_off.evidence["candidate_samples"], 20);
    assert_eq!(backed_off.evidence["control_samples"], 20);

    // The shadow policy round-trips through the policy table.
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    store_policy(&db.pool, &previous)
        .await
        .expect("store previous policy");
    store_policy(&db.pool, &backed_off)
        .await
        .expect("store backed-off policy");
    let loaded = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(loaded.mode, PolicyMode::Shadow);
    assert_eq!(loaded.version, previous.version + 1);
}

/// @verify=LAYAG.10
#[test]
fn a_short_verdict_is_judged_by_its_task() {
    let request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "medium",
        "messages": [
            {
                "role": "system",
                "content": "You are a verifier. Reply with only a JSON object {\"verdict\": \"pass\"} or {\"verdict\": \"fail\"} and no other text."
            },
            {"role": "user", "content": "Is 2 + 2 = 4? Return the verdict as JSON."}
        ]
    }))
    .expect("request");
    let excerpt = quality::request_excerpt(&request).expect("request excerpt");
    assert!(excerpt.starts_with("SYSTEM:\n"), "{excerpt}");
    let prompt = quality::judge_prompt(Some(&excerpt), "{\"verdict\": \"pass\"}");
    assert!(
        prompt.contains("You are a verifier."),
        "the judge prompt carries the request's system prompt: {prompt}"
    );
    assert!(prompt.contains("Reply with only a JSON object"), "{prompt}");
    assert!(
        prompt.contains(quality::SHORT_ANSWER_COMPLETE_RULE),
        "{prompt}"
    );
    let lowered = prompt.to_lowercase();
    assert!(
        lowered.contains("short answer") && lowered.contains("complete"),
        "the judge prompt says a correct short answer is complete: {prompt}"
    );
    assert!(
        prompt.contains("ANSWER:\n{\"verdict\": \"pass\"}"),
        "{prompt}"
    );
    assert_eq!(
        prompt.matches("QUESTION:").count(),
        1,
        "the judge prompt carries exactly one QUESTION section: {prompt}"
    );
    let system = quality::JUDGE_SYSTEM_PROMPT.to_lowercase();
    assert!(
        system.contains("short answer") && system.contains("complete"),
        "the judge rubric says a correct short answer is complete: {system}"
    );
    assert!(system.contains("strict json"), "{system}");
}
