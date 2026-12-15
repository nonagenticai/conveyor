//! #2738 F1 (P3) — `produce.film_plan`: a step whose action the registry does not carry is
//! reported blocked by name, while every registered step stays ready.

mod support;

use std::collections::BTreeSet;

use conveyor_auth::Role;
use conveyor_produce::film_plan::StepState;
use serde_json::{Value, json};
use uuid::Uuid;

/// The eight actions a persona film is produced through, in plan order.
const ALL: [&str; 8] = [
    "produce.film_storyboard",
    "produce.film_timeline",
    "media.record_browser",
    "media.capture_static_insert",
    "produce.vo_pack",
    "produce.demo_film",
    "decks.render",
    "produce.film_package",
];

/// The eight step names, in plan order.
const STEPS: [&str; 8] = [
    "storyboard",
    "timeline",
    "record_takes",
    "static_insert",
    "voice_over",
    "demo_film",
    "deck",
    "package_manifest",
];

fn request(action: &str, actor: Uuid, input: Value) -> conveyor_actions::InvokeRequest {
    conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some("trace-film-plan".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

// @verify=FST-3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plan_reports_a_step_blocked_by_an_absent_action() {
    // A registry without produce.demo_film blocks only the demo_film step, naming the action.
    let registered_without_demo: Vec<&str> = ALL
        .iter()
        .copied()
        .filter(|action| *action != "produce.demo_film")
        .collect();
    let plan = conveyor_produce::film_plan::plan("burger", &registered_without_demo);
    let demo = plan
        .steps
        .iter()
        .find(|step| step.step == "demo_film")
        .expect("the demo_film step");
    assert_eq!(demo.action, "produce.demo_film");
    assert_eq!(demo.state, StepState::Blocked);
    assert_eq!(demo.blocked_by.as_deref(), Some("produce.demo_film"));
    assert!(
        demo.detail
            .as_deref()
            .is_some_and(|detail| detail.contains("produce.demo_film")),
        "the blocked step names produce.demo_film: {demo:?}"
    );
    for step in &plan.steps {
        if step.step == "demo_film" {
            continue;
        }
        assert_eq!(
            step.state,
            StepState::Ready,
            "registered step {} stays ready",
            step.step
        );
        assert!(step.blocked_by.is_none(), "step {}", step.step);
    }

    // The served action checks the live compiled registry and reports the plan in step order.
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "produce.film_plan",
            seeded.user_id,
            json!({"persona": "burger"}),
        ),
    )
    .await
    .expect("produce.film_plan");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["persona"], "burger");
    let steps = output["steps"].as_array().expect("the plan steps");
    assert_eq!(steps.len(), 8);
    let names: Vec<&str> = steps
        .iter()
        .map(|step| step["step"].as_str().expect("a step name"))
        .collect();
    assert_eq!(names, STEPS);

    let known: BTreeSet<&str> = conveyor_actions::registry().names().into_iter().collect();
    for (index, step) in steps.iter().enumerate() {
        let action = step["action"].as_str().expect("a step action");
        assert_eq!(action, ALL[index], "step {} action", STEPS[index]);
        assert!(
            step["inputs"]
                .as_array()
                .is_some_and(|inputs| !inputs.is_empty()),
            "step {} names its input slots",
            STEPS[index]
        );
        assert!(
            step["output"].as_str().is_some_and(|name| !name.is_empty()),
            "step {} names its planned output",
            STEPS[index]
        );
        if known.contains(action) {
            assert_eq!(
                step["state"], "ready",
                "registered action {action} is ready: {step}"
            );
            assert!(step.get("blocked_by").is_none(), "{step}");
        } else {
            assert_eq!(
                step["state"], "blocked",
                "absent action {action} is blocked: {step}"
            );
            assert_eq!(step["blocked_by"], action, "{step}");
            assert!(
                step["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains(action)),
                "the blocked step names {action}: {step}"
            );
        }
    }
}
