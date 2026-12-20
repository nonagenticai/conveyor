//! @verify=B08.8 — an SOP may name a registry action as its inspection judge.
//!
//! Then: the action is invoked and its `{accepted, detail}` verdict decides the step, and an
//! inspection naming an unregistered action is refused at publish.
//!
//! The test action below is registered in this test binary only (inventory collects per final
//! binary). It is the shape B06's `blog.check` will take: the step output is its input, and its
//! answer is the verdict.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::process::judge::{self, JudgeError, JudgeKind};
use conveyor_actions::schemars::JsonSchema;
use conveyor_actions::sqlx::PgConnection;
use conveyor_actions::{ActionError, HandlerCtx, HandlerOutput};
use conveyor_domain::procedure::Inspection;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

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

// ── the settle/park drive path ──────────────────────────────────────────────────────────────

/// A computed step whose only job is to emit the verdict the action judge will read: the step's
/// output `{"accepted": bool}` is the judge's input, so the judge's verdict is the step's own.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
struct ProbeEmitIn {
    accepted: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
struct ProbeEmitOut {
    accepted: bool,
}

#[conveyor_actions::action(
    name = "probe.emit",
    version = 1,
    kind = "internal",
    scopes = ["jobs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn probe_emit(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ProbeEmitIn,
) -> Result<HandlerOutput<ProbeEmitOut>, ActionError> {
    Ok(HandlerOutput::ok(ProbeEmitOut {
        accepted: input.accepted,
    }))
}

fn body_value(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn board_lane_card(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": format!("Action judge {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(body_value(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&body_value(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = body_value(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let lane_id = text(&lane["list"], "id");
    let (status, created) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({"board_id": board_id, "list_id": lane_id,
                   "name": "Judge the output", "card_type_code": "feature"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    (project_id, board_id, text(body_value(&created), "id"))
}

/// A published SOP whose inspection is the named registry action judge.
async fn publish_action_sop(
    running: &support::Running,
    key: &str,
    action: &str,
    max_rejects: u32,
) -> String {
    let (status, body) = running
        .invoke(
            "procedures.create",
            "dev:alice",
            json!({
                "key": key,
                "title": key,
                "acceptance_criteria": ["the output is complete"],
                "inspection": {"kind": "action", "action": action, "max_rejects": max_rejects},
                "outputs": []
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "procedures.create {key}: {body}");
    let id = text(body_value(&body), "id");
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
    assert_eq!(status, 200, "procedures.publish {key}: {body}");
    id
}

async fn create_process(running: &support::Running, key: &str, steps: Value) -> String {
    let (status, body) = running
        .invoke(
            "processes.create",
            "dev:alice",
            json!({"key": key, "title": format!("Process {key}"), "steps": steps}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "processes.create {key}: {body}");
    text(body_value(&body), "id")
}

async fn publish_process(running: &support::Running, process: &str) {
    let (status, body) = running
        .invoke(
            "processes.publish",
            "dev:alice",
            json!({"process_id": process}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn start_process(running: &support::Running, card: &str, key: &str) -> Uuid {
    let (status, body) = running
        .invoke(
            "process_runs.start",
            "dev:alice",
            json!({"card_id": card, "process_key": key, "inputs": {}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    Uuid::parse_str(&text(body_value(&body), "id")).expect("run id")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_action_judge_decides_the_step() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // `projects.create` mints a board and lanes from the active catalogue, so it must be seeded.
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let (_project, _board, card) = board_lane_card(&running).await;

    // `max_rejects: 1`, so a rejected output exhausts the budget on this attempt and the computed
    // step's verdict is final (a computed action already applied its effect) — the run fails.
    let sop = publish_action_sop(&running, "probe-action-judge", "probe.judge", 1).await;
    let process = create_process(
        &running,
        "dev-probe-judge",
        json!([
            {"kind": "computed", "action": "probe.emit", "procedure_id": sop,
             "input_template": {"accepted": true}},
            {"kind": "computed", "action": "probe.emit", "procedure_id": sop,
             "input_template": {"accepted": false}}
        ]),
    )
    .await;
    publish_process(&running, &process).await;
    let run_id = start_process(&running, &card, "dev-probe-judge").await;

    // Step 1: the action judge accepts, so it settles the step.
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_id,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step 1: {}", failure.message));
    let (status, decision): (String, Option<Value>) = sqlx::query_as(
        "SELECT status, judge FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("step 1 row");
    assert_eq!(status, "succeeded", "an accepted verdict settles the step");
    assert_eq!(
        decision
            .as_ref()
            .and_then(|d| d.get("decision"))
            .and_then(Value::as_str),
        Some("accept"),
        "the action's verdict is the step's recorded decision: {decision:?}"
    );

    // Step 2: the action judge rejects. A computed step's verdict is final, so the run fails with
    // the judge's reason on the row — the action decided, it did not merely parse.
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_id,
        2,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step 2: {}", failure.message));
    let (status, error, decision): (String, Option<String>, Option<Value>) = sqlx::query_as(
        "SELECT status, error, judge FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 2 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("step 2 row");
    assert_eq!(status, "failed", "a rejected verdict fails the step");
    assert!(
        error
            .as_deref()
            .is_some_and(|e| e.starts_with("process.judge_rejected:")),
        "the step names the judge's rejection: {error:?}"
    );
    assert_eq!(
        decision
            .as_ref()
            .and_then(|d| d.get("decision"))
            .and_then(Value::as_str),
        Some("reject"),
        "the action's rejection is the step's recorded decision: {decision:?}"
    );
    let run_status: String =
        sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run row");
    assert_eq!(
        run_status, "failed",
        "an exhausted reject budget fails the run"
    );
}
