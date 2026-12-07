//! @verify=B08.8 — an SOP may name a registry action as its inspection judge.
//!
//! Then: the action is invoked and its `{accepted, detail}` verdict decides the step, and an
//! inspection naming an unregistered action is refused at publish.
//!
//! The test action below is registered in this test binary only (inventory collects per final
//! binary). It is the shape B06's `blog.check` will take: the step output is its input, and its
//! answer is the verdict.

mod support;

use conveyor_actions::process::judge::{self, JudgeError, JudgeKind};
use conveyor_actions::schemars::JsonSchema;
use conveyor_actions::sqlx::PgConnection;
use conveyor_actions::{ActionError, HandlerCtx, HandlerOutput};
use conveyor_domain::procedure::Inspection;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
struct ProbeJudgeIn {
    accepted: bool,
    #[serde(default)]
    detail: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
struct ProbeJudgeOut {
    accepted: bool,
    detail: Option<String>,
}

#[conveyor_actions::action(
    name = "probe.judge",
    version = 1,
    kind = "internal",
    scopes = ["jobs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn probe_judge(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ProbeJudgeIn,
) -> Result<HandlerOutput<ProbeJudgeOut>, ActionError> {
    Ok(HandlerOutput::ok(ProbeJudgeOut {
        accepted: input.accepted,
        detail: input.detail,
    }))
}

fn action_inspection(name: &str) -> Inspection {
    Inspection::Action {
        action: name.to_owned(),
        max_rejects: None,
    }
}

#[test]
fn an_action_inspection_maps_to_an_action_judge() {
    assert_eq!(
        judge::judge_of(&action_inspection("probe.judge")),
        JudgeKind::Action {
            action: "probe.judge".to_owned()
        }
    );
}

#[test]
fn only_a_readable_accepted_boolean_is_a_verdict() {
    let accepted = judge::action_verdict(&json!({"accepted": true, "detail": "looks right"}))
        .expect("verdict");
    assert!(accepted.accepted);
    assert_eq!(accepted.reason, "looks right");
    let rejected = judge::action_verdict(&json!({"accepted": false})).expect("verdict");
    assert!(!rejected.accepted);
    // An answer with no `accepted` is an outage, never a default rejection.
    assert_eq!(
        judge::action_verdict(&json!({"detail": "hm"})),
        Err(JudgeError::Unreadable)
    );
}

#[tokio::test]
async fn the_registered_action_is_invoked_and_its_verdict_decides() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The judge invokes the named action with the step output and reads its answer. Invoking the
    // compiled action here proves it runs; the pure parser below is what turns the answer into
    // the step's decision (`JudgeKind::Action` -> `action_verdict`).
    let (status, accepted) = running
        .invoke(
            "probe.judge",
            "dev:alice",
            json!({"accepted": true, "detail": "the draft is complete"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{accepted}");
    let verdict = judge::action_verdict(&accepted["output"]).expect("a verdict");
    assert!(verdict.accepted, "{verdict:?}");
    assert_eq!(verdict.reason, "the draft is complete");

    let (status, rejected) = running
        .invoke(
            "probe.judge",
            "dev:alice",
            json!({"accepted": false, "detail": "missing a section"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{rejected}");
    let verdict = judge::action_verdict(&rejected["output"]).expect("a verdict");
    assert!(!verdict.accepted, "{verdict:?}");
}

#[tokio::test]
async fn publishing_an_sop_with_an_unregistered_judge_is_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "procedures.create",
            "dev:alice",
            json!({
                "key": "blog-check-unregistered",
                "title": "Blog check (unregistered)",
                "acceptance_criteria": ["the draft is complete"],
                "inspection": {"kind": "action", "action": "missing.judge"},
                "outputs": []
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = body["output"]["id"]
        .as_str()
        .expect("procedure id")
        .to_owned();

    let (status, body) = running
        .invoke(
            "procedures.publish",
            "dev:alice",
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], json!("procedure.inspection"), "{body}");
}
