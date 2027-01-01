//! conveyor#1642 — an agent step keeps the judge-reject rerun contract.
//!
//! A computed step's action has already applied its effect, so its reject is final; an agent
//! step is a model the next attempt can improve, so a reject still reruns the position with the
//! judge's reason in the input, and the reject budget is unchanged.
//!
//! `cargo test -p conveyor-actions --test agent_judge_reject`.

use crate::support;

use std::sync::{Arc, Mutex};

use conveyor_actions::process::judge::{
    HARMLESS_TO_REPEAT, ROLLED_BACK_ON_FAILURE, RecordedEffect, agent_checker_verdict,
    attempt_wrote, may_be_rerun, recorded_effect,
};
use conveyor_domain::procedure::CheckerRule;
use conveyor_store::actions::AttemptToolCall;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use support::LayaStub;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const PROCESS_KEY: &str = "dev-agent-judge";

/// `CONVEYOR_EXTERNAL_LAYA_URL` is process-wide; this binary has one test, which holds the lock
/// for its whole body.
static LAYA_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// A project, its board and lane, and a feature card.
async fn board_card_and_lane(running: &support::Running) -> String {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Agent judge {}", Uuid::now_v7().simple()),
                   "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let lane_id = text(&lane["list"], "id");
    let (status, card) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({"board_id": board_id, "list_id": lane_id,
                   "name": "Agent judge", "card_type_code": "feature"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    text(output(&card), "id")
}

/// One active capability and one active process agent.
async fn seed_agent(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.agent.judge', 'Agent judge', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, process_key, status, model_ref,
              prompt_ref, params, allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'judged', 'process_agent', $3, 'active', 'model-judged',
                 'agent@1', '{}'::jsonb, ARRAY[]::text[], 4, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(PROCESS_KEY)
    .fetch_one(&mut *tx)
    .await
    .expect("insert executor");
    tx.commit().await.expect("commit");
    (capability_id, agent_id)
}

/// A one-step agent process with the SOP, published and started under its capability.
async fn published_and_started(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    sop: &str,
    capability: Uuid,
    agent: Uuid,
    card: &str,
) -> String {
    let step = json!({"kind": "agent", "process_agent_id": agent, "procedure_id": sop,
                      "input_template": {"messages": [{"role": "user", "content": "first"}]}});
    started_with(pg, seeded, running, step, capability, card).await
}

/// A process of this one step, published and started under its capability.
async fn started_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    step: Value,
    capability: Uuid,
    card: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": PROCESS_KEY,
                "title": "One judged agent",
                "steps": [step]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let process = text(output(&body), "id");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    sqlx::query("UPDATE process SET capability_id = $1 WHERE id = $2")
        .bind(capability)
        .bind(Uuid::parse_str(&process).expect("process id"))
        .execute(&mut *tx)
        .await
        .expect("bind capability");
    tx.commit().await.expect("commit");

    let (status, published) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    let (status, started) = running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({
                "card_id": card,
                "process_key": PROCESS_KEY,
                "inputs": {"limits": {"cost_budget_usd": 1.0}}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{started}");
    text(output(&started), "id")
}

/// A stub that records every inference request body and answers text (one turn).
async fn stub_router() -> (String, Arc<Mutex<Vec<Value>>>) {
    let bodies: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let state = bodies.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                state.lock().expect("bodies").push(body);
                axum::Json(json!({
                    "id": "chatcmpl-agent-judge",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "done"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 3}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, bodies)
}

async fn seal_laya_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "decision_model.token",
        b"test-laya-token",
        "tenant",
    )
    .await
    .expect("seal the laya token");
    tx.commit().await.expect("commit the laya token");
}

async fn publish_laya_sop(running: &support::Running) -> String {
    publish_sop(running, json!({"kind": "laya", "max_rejects": 2})).await
}

async fn publish_sop(running: &support::Running, inspection: Value) -> String {
    let (status, body) = running
        .invoke(
            "procedures.create",
            TOKEN,
            json!({
                "key": "judge.agent",
                "title": "SOP judge.agent",
                "acceptance_criteria": ["the step's output is complete"],
                "inspection": inspection,
                "outputs": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

async fn execute(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
    attempt: i32,
) {
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        Uuid::parse_str(run).expect("run id"),
        position,
        attempt,
    )
    .await
    .unwrap_or_else(|failure| panic!("step {position}/{attempt} failed: {}", failure.message));
}

async fn step_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
    attempt: i32,
) -> Option<(String, Value, Option<String>)> {
    sqlx::query_as(
        "SELECT status, input, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = $4",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .bind(position)
    .bind(attempt)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("the run_step row")
}

async fn live_jobs(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
    attempt: i32,
) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'process.step'
            AND payload->>'run_id' = $2
            AND payload->>'position' = $3
            AND payload->>'attempt' = $4
            AND status IN ('pending', 'running')",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .bind(position.to_string())
    .bind(attempt.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("live job count")
}

async fn attempt_count(pg: &support::Pg, seeded: &support::Seeded, run: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM run_step WHERE tenant_id = $1 AND run_id = $2 AND position = 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("attempt count")
}

async fn run_status(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
) -> (String, Option<String>) {
    sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(run).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row")
}

/// @verify=RETRY.2 — an agent step's reject still gives the model the reason, and the budget
/// still bounds the reruns.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_step_reruns_a_judge_reject_with_the_reason() {
    let _env = LAYA_ENV.lock().await;
    let (pg, running, seeded) = fixture().await;
    let (router, bodies) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let laya = LayaStub::start(json!({
        "answers": {"accept": {"score": 0.1, "reason": "does not meet the criteria"}}
    }))
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya.base, None)
        .await;
    seal_laya_token(&pg, &seeded).await;

    let card = board_card_and_lane(&running).await;
    let (capability, agent) = seed_agent(&pg, &seeded).await;
    let sop = publish_laya_sop(&running).await;
    let run = published_and_started(&pg, &seeded, &running, &sop, capability, agent, &card).await;

    execute(&pg, &seeded, &run, 1, 1).await;

    // Attempt 1: the agent ran and the judge rejected it; the rerun is appended.
    let (status, _, error) = step_row(&pg, &seeded, &run, 1, 1).await.expect("attempt 1");
    assert_eq!(status, "failed", "{error:?}");
    assert!(
        error
            .as_deref()
            .is_some_and(|error| error.starts_with("process.judge_rejected:")),
        "the record names the judge refusal, got {error:?}"
    );
    assert_eq!(
        attempt_count(&pg, &seeded, &run).await,
        2,
        "the agent rerun is appended"
    );
    assert_eq!(
        live_jobs(&pg, &seeded, &run, 1, 2).await,
        1,
        "the rerun's job is queued for the next attempt"
    );
    assert_eq!(bodies.lock().expect("bodies").len(), 1);
    assert_eq!(laya.hits.get(), 1);

    execute(&pg, &seeded, &run, 1, 2).await;

    // Attempt 2: the reason rode the input, the model ran again, and the budget (2) ended it.
    let (status, input, error) = step_row(&pg, &seeded, &run, 1, 2).await.expect("attempt 2");
    assert_eq!(status, "failed", "{error:?}");
    assert_eq!(
        input["_judge_reason"],
        json!("does not meet the criteria"),
        "the rerun is told what the last output was refused for"
    );
    assert_eq!(
        bodies.lock().expect("bodies").len(),
        2,
        "the model ran again"
    );
    assert_eq!(laya.hits.get(), 2);
    assert_eq!(
        attempt_count(&pg, &seeded, &run).await,
        2,
        "the budget appends no third"
    );
    let (state, error_class) = run_status(&pg, &seeded, &run).await;
    assert_eq!(state, "failed");
    assert_eq!(error_class.as_deref(), Some("process_step_failed"));
}

/// A router whose first turn calls `cards.get`, which the seeded executor may not call, and whose
/// next turn answers in text — the shape of a coach triage that was refused (#4594).
async fn refused_tool_router() -> String {
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(|axum::Json(body): axum::Json<Value>| async move {
            let answered = body["messages"]
                .as_array()
                .is_some_and(|messages| messages.iter().any(|message| message["role"] == "tool"));
            let message = if answered {
                json!({"role": "assistant", "content": "The call was refused, so I stopped."})
            } else {
                json!({
                    "role": "assistant",
                    "content": Value::Null,
                    "tool_calls": [{
                        "id": "call-1",
                        "type": "function",
                        "function": {"name": "cards.get", "arguments": "{}"}
                    }]
                })
            };
            axum::Json(json!({
                "id": "chatcmpl-refused-tool",
                "choices": [{"index": 0, "message": message, "finish_reason": "stop"}],
                "usage": {"total_tokens": 3}
            }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// @verify=AGCHK.1 — the step that stopped on a refused tool is the one that is rejected, and the
/// record names the tool.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_checker_rejects_an_agent_step_that_stopped_on_a_refused_tool() {
    let _env = LAYA_ENV.lock().await;
    let (pg, running, seeded) = fixture().await;
    let router = refused_tool_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let card = board_card_and_lane(&running).await;
    let (capability, agent) = seed_agent(&pg, &seeded).await;
    let sop = publish_sop(
        &running,
        json!({"kind": "checker", "rule": "tools_accepted"}),
    )
    .await;
    let run = published_and_started(&pg, &seeded, &running, &sop, capability, agent, &card).await;

    execute(&pg, &seeded, &run, 1, 1).await;

    let (status, _, error) = step_row(&pg, &seeded, &run, 1, 1).await.expect("attempt 1");
    assert_eq!(status, "failed", "{error:?}");
    let error = error.expect("the rejected attempt carries its reason");
    assert!(
        error.starts_with("process.judge_rejected:") && error.contains("`cards.get`"),
        "the record names the refused tool: {error}"
    );
    assert_eq!(
        live_jobs(&pg, &seeded, &run, 1, 2).await,
        1,
        "the reject queues the agent's rerun"
    );
}

/// An `agent.run` output with one tool call per `(action, is_error)`.
fn agent_output(answer: &str, calls: &[(&str, bool)]) -> Value {
    let calls: Vec<Value> = calls
        .iter()
        .map(|(name, is_error)| json!({"id": "call", "name": name, "is_error": is_error}))
        .collect();
    json!({"output": answer, "turns": 2, "tool_calls": calls})
}

/// The verdict of a step that was accepted only because it may already have written says so, names
/// the `cause`, and carries no score.
fn assert_withheld(verdict: &Value, cause: &str) {
    let reason = verdict["reason"].as_str().expect("a reason");
    assert!(
        reason.contains("may already have written something") && reason.contains(cause),
        "{reason}"
    );
    let withheld = verdict["raw"]["rejection_withheld"]
        .as_str()
        .expect("the searchable field");
    assert!(withheld.contains(cause), "{withheld}");
    assert_eq!(verdict["score"], Value::Null, "{verdict}");
}

/// @verify=AGCHK.2 — an error the agent recovered from is not a reject.
#[test]
fn a_checker_accepts_an_agent_step_that_recovered_from_a_tool_error() {
    for calls in [
        &[("cards.get", true), ("cards.get", false)][..],
        &[("cards.get", false)][..],
        &[][..],
    ] {
        let verdict =
            agent_checker_verdict(CheckerRule::ToolsAccepted, &agent_output("triaged", calls));
        assert!(verdict.accepted, "{calls:?}: {}", verdict.reason);
    }
}

/// @verify=AGCHK.3 — a blank answer is not an output; `always` still accepts anything.
#[test]
fn a_checker_rejects_a_blank_agent_answer() {
    let blank = agent_output("  ", &[("cards.get", false)]);
    assert!(!agent_checker_verdict(CheckerRule::NonEmpty, &blank).accepted);
    assert!(!agent_checker_verdict(CheckerRule::ToolsAccepted, &blank).accepted);
    assert!(agent_checker_verdict(CheckerRule::Always, &blank).accepted);
}

/// @verify=AGCHK.4 — a step that already wrote is not rerun: the coach's triage is recorded, so a
/// second attempt would be refused `coach.already_triaged` and the remedy would never run.
#[test]
fn a_checker_never_reruns_an_agent_step_that_already_wrote() {
    for calls in [
        &[("coach.triage", false), ("cards.get", true)][..],
        // A tool this build does not know cannot be shown to be read-only.
        &[("vendor.unknown", false), ("cards.get", true)][..],
    ] {
        for answer in ["triaged", " "] {
            let verdict =
                agent_checker_verdict(CheckerRule::ToolsAccepted, &agent_output(answer, calls));
            assert!(verdict.accepted, "{calls:?}: {}", verdict.reason);
            let stored =
                json!({"score": verdict.score, "reason": verdict.reason, "raw": verdict.raw});
            // A blank answer after a refused last call names both.
            assert_withheld(&stored, "`cards.get`");
            if answer.trim().is_empty() {
                assert_withheld(&stored, "gave no answer");
            }
        }
    }
    // A write followed by an answer the rule accepts is an ordinary accept.
    let ordinary = agent_checker_verdict(
        CheckerRule::ToolsAccepted,
        &agent_output("triaged", &[("coach.triage", false)]),
    );
    assert!(ordinary.accepted, "{}", ordinary.reason);
    assert_eq!(ordinary.score, Some(1.0));
    assert_eq!(ordinary.raw.get("rejection_withheld"), None);
    let refused = agent_output(
        "I stopped.",
        &[("cards.get", false), ("coach.triage", true)],
    );
    assert!(!agent_checker_verdict(CheckerRule::ToolsAccepted, &refused).accepted);
}

/// #4592 — a rule that had nothing to reject is an ordinary accept after a write: no field.
#[test]
fn an_accept_that_withheld_nothing_does_not_carry_the_field() {
    let calls = &[("coach.triage", false), ("cards.get", true)][..];
    for (rule, answer) in [
        (CheckerRule::Always, "triaged"),
        (CheckerRule::Always, " "),
        (CheckerRule::NonEmpty, "The card is not readable: 403."),
    ] {
        let verdict = agent_checker_verdict(rule, &agent_output(answer, calls));
        assert!(verdict.accepted, "{rule:?}: {}", verdict.reason);
        assert_eq!(verdict.score, Some(1.0), "{rule:?}");
        assert_eq!(verdict.raw.get("rejection_withheld"), None, "{rule:?}");
    }
}

/// #4592 — a reject names both causes when the answer is blank and the last call was refused.
#[test]
fn a_reject_names_a_blank_answer_and_a_refused_last_call() {
    let both = agent_output(" ", &[("cards.get", true)]);
    let verdict = agent_checker_verdict(CheckerRule::ToolsAccepted, &both);
    assert!(!verdict.accepted);
    assert!(
        verdict.reason.contains("gave no answer") && verdict.reason.contains("`cards.get`"),
        "{}",
        verdict.reason
    );
}

/// #4592 — the model writes the tool name, so a reason quotes it short and without control
/// characters or backticks.
#[test]
fn a_reason_quotes_a_tool_name_safely() {
    let name = format!("cards`get\n\u{1b}[31m{}", "x".repeat(500));
    for answer in ["I stopped.", " "] {
        let verdict = agent_checker_verdict(
            CheckerRule::ToolsAccepted,
            &agent_output(answer, &[(name.as_str(), true)]),
        );
        assert!(!verdict.accepted);
        let reason = &verdict.reason;
        assert!(!reason.contains(char::is_control), "{reason:?}");
        let quoted: Vec<&str> = reason.split('`').collect();
        assert_eq!(quoted.len(), 3, "one quoted name: {reason:?}");
        assert!(quoted[1].starts_with("cards?get??[31mxxx"), "{reason:?}");
        assert!(quoted[1].ends_with('…'), "{reason:?}");
        assert_eq!(quoted[1].chars().count(), 81, "{reason:?}");
    }
}

/// The engine's own row of a call.
fn direct(action: &str, outcome: &str) -> AttemptToolCall {
    AttemptToolCall {
        name: action.to_owned(),
        brokered: false,
        handler: None,
        outcome: outcome.to_owned(),
        http_status: None,
        error_class: None,
    }
}

/// The broker's row of a call by a tool that runs `handler`.
fn brokered(
    handler: &str,
    outcome: &str,
    http_status: i32,
    error_class: Option<&str>,
) -> AttemptToolCall {
    AttemptToolCall {
        name: "vendor.orders.list".to_owned(),
        brokered: true,
        handler: Some(handler.to_owned()),
        outcome: outcome.to_owned(),
        http_status: Some(http_status),
        error_class: error_class.map(str::to_owned),
    }
}

/// #4594, #4592 — a brokered call counts as a write for the checker unless its tool only reads.
#[test]
fn a_brokered_call_counts_as_a_write_for_the_checker() {
    assert!(!attempt_wrote(&[]));
    for (handler, wrote) in [
        ("coding_workspaces.apply", true),
        ("tools.dispatch", true),
        ("coding_workspaces.read", false),
    ] {
        let call = brokered(handler, "ok", 200, None);
        assert_eq!(attempt_wrote(&[call]), wrote, "{handler}");
    }
}

/// #4592 — the calls the answer lists must be accounted for by the records, each by one of its own.
#[test]
fn a_listed_call_without_its_own_record_stops_the_rerun_unless_it_is_harmless() {
    let read = || brokered("coding_workspaces.read", "ok", 200, None);
    let refused = || brokered("coding_workspaces.apply", "backend_error", 403, None);
    let listed = "vendor_orders_list";

    for (case, calls, records, rerun) in [
        ("no call", vec![], vec![], true),
        ("a read", vec![("cards.get", false)], vec![], true),
        ("a failed read", vec![("cards.get", true)], vec![], true),
        (
            "a failed write that is rolled back",
            vec![("cards.comment", true)],
            vec![],
            true,
        ),
        (
            "a failed triage, harmless to repeat",
            vec![("coach.triage", true)],
            vec![],
            true,
        ),
        (
            "a write without a record",
            vec![("cards.comment", false)],
            vec![],
            false,
        ),
        (
            "a failed outside write without a record",
            vec![("coding_workspaces.apply", true)],
            vec![],
            false,
        ),
        (
            "a refused outside write",
            vec![("coding_workspaces.apply", true)],
            vec![direct("coding_workspaces.apply", "refused")],
            true,
        ),
        ("a brokered read", vec![(listed, false)], vec![read()], true),
        (
            "a brokered call without its ledger row",
            vec![(listed, false)],
            vec![],
            false,
        ),
        (
            "two brokered calls with one ledger row",
            vec![(listed, false), (listed, false)],
            vec![read()],
            false,
        ),
        (
            "a refused brokered call",
            vec![(listed, true)],
            vec![refused()],
            true,
        ),
        (
            "a brokered call that succeeded, with only the row of a refused one",
            vec![(listed, false)],
            vec![refused()],
            false,
        ),
        (
            "a failed brokered call, with only the row of one that succeeded",
            vec![(listed, true)],
            vec![read()],
            false,
        ),
    ] {
        let output = agent_output("done", &calls);
        assert_eq!(may_be_rerun(&output, &records), rerun, "{case}");
    }
}

/// @verify=AGCHK.5 — a step whose SOP keeps `non_empty` may report a refusal as its result.
#[test]
fn a_non_empty_checker_accepts_an_agent_that_reports_a_refusal() {
    let report = agent_output("The card is not readable: 403.", &[("cards.get", true)]);
    assert!(agent_checker_verdict(CheckerRule::NonEmpty, &report).accepted);
}

/// A router whose first turn comments on the card and whose next turn answers `answer`. While
/// `down` is set, the turn after a tool call answers 503. Every first turn words the comment
/// differently, as a model that is asked again does.
async fn commenting_router(
    card: &str,
    answer: &'static str,
) -> (String, Arc<std::sync::atomic::AtomicBool>) {
    flaky_router("cards.comment", card, answer).await
}

/// [`commenting_router`] for any one `action` on the card.
async fn flaky_router(
    action: &str,
    card: &str,
    answer: &'static str,
) -> (String, Arc<std::sync::atomic::AtomicBool>) {
    use axum::response::IntoResponse as _;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    let down = Arc::new(AtomicBool::new(true));
    let first_turns = Arc::new(AtomicUsize::new(0));
    let state = (
        down.clone(),
        first_turns,
        card.to_owned(),
        action.to_owned(),
    );
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let (down, first_turns, card, action) = state.clone();
            async move {
                let after_a_tool = body["messages"].as_array().is_some_and(|messages| {
                    messages.iter().any(|message| message["role"] == "tool")
                });
                let message = if !after_a_tool {
                    let turn = first_turns.fetch_add(1, Ordering::SeqCst);
                    let arguments = if action == "cards.comment" {
                        json!({"id": card, "body": format!("triage {turn}")})
                    } else {
                        json!({"id": card})
                    };
                    json!({
                        "role": "assistant",
                        "content": Value::Null,
                        "tool_calls": [{
                            "id": "call-1",
                            "type": "function",
                            "function": {
                                "name": action,
                                "arguments": arguments.to_string()
                            }
                        }]
                    })
                } else if down.load(Ordering::SeqCst) {
                    return axum::http::StatusCode::SERVICE_UNAVAILABLE.into_response();
                } else {
                    json!({"role": "assistant", "content": answer})
                };
                axum::Json(json!({
                    "id": "chatcmpl-commenting",
                    "choices": [{"index": 0, "message": message, "finish_reason": "stop"}],
                    "usage": {"total_tokens": 3}
                }))
                .into_response()
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, down)
}

/// @verify=AGCHK.6 — the write is in the attempt's first pass, and only the second pass is in the
/// step's output.
///
/// A 5xx after the write makes the job run the agent again under the same attempt. The first
/// turn's stored answer normally replays, but it is kept for 24 hours only and `runs.resume`
/// re-enters the same attempt at any later time. The model is then asked again, words the call
/// differently, and the tool's key refuses it, so the last pass shows a refused call and no write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_checker_never_reruns_a_step_whose_earlier_pass_wrote() {
    let _env = LAYA_ENV.lock().await;
    for (rule, answer, cause) in [
        (
            "tools_accepted",
            "The call was refused, so I stopped.",
            "`cards.comment`",
        ),
        ("non_empty", " ", "gave no answer"),
    ] {
        let (pg, running, seeded) = fixture().await;
        let card = board_card_and_lane(&running).await;
        let (router, down) = commenting_router(&card, answer).await;
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
        let (capability, agent) = seed_agent(&pg, &seeded).await;
        sqlx::query(
            "UPDATE capability_agent SET allowed_actions = ARRAY['cards.comment'] WHERE id = $1",
        )
        .bind(agent)
        .execute(&pg.super_pool)
        .await
        .expect("allow the write");
        let sop = publish_sop(&running, json!({"kind": "checker", "rule": rule})).await;
        let run =
            published_and_started(&pg, &seeded, &running, &sop, capability, agent, &card).await;

        let failure = conveyor_actions::process::step::execute_step(
            &pg.runtime,
            seeded.tenant,
            "conveyor",
            Uuid::parse_str(&run).expect("run id"),
            1,
            1,
        )
        .await
        .expect_err("the router fails after the write");
        assert!(failure.retryable, "{}", failure.message);

        // The first turn's stored answer has passed its replay window; the tool's has not.
        let expired = sqlx::query(
            "UPDATE idempotency_key SET expires_at = now() - interval '1 second'
              WHERE tenant_id = $1 AND key LIKE '%:turn1'",
        )
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("expire the stored turn")
        .rows_affected();
        assert_eq!(expired, 1, "{rule}: one stored first turn");
        down.store(false, std::sync::atomic::Ordering::SeqCst);

        execute(&pg, &seeded, &run, 1, 1).await;

        let (last_pass,): (Value,) = sqlx::query_as(
            "SELECT output->'tool_calls' FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&run).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the recorded calls");
        assert_eq!(last_pass[0]["is_error"], json!(true), "{rule}: {last_pass}");
        let comments: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM action_invocation
              WHERE tenant_id = $1 AND action = 'cards.comment' AND outcome = 'ok'",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("comment count");
        assert_eq!(comments, 1, "{rule}: the first pass wrote");

        let (status, _, error) = step_row(&pg, &seeded, &run, 1, 1).await.expect("attempt 1");
        assert_eq!(status, "succeeded", "{rule}: {error:?}");
        assert_eq!(
            attempt_count(&pg, &seeded, &run).await,
            1,
            "{rule}: a step that wrote is not rerun"
        );
        let (stored,): (Value,) = sqlx::query_as(
            "SELECT judge FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1
                AND judge->'raw' ? 'rejection_withheld'",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&run).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the stored verdict is found by its field");
        assert_eq!(stored["decision"], "accept", "{rule}: {stored}");
        assert_withheld(&stored, cause);
    }
}

/// One agent step that must write two sections, run until its first attempt is recorded; the
/// agent leaves out `Next step`.
struct LeftOut {
    pg: support::Pg,
    seeded: support::Seeded,
    run: String,
    status: String,
    error: String,
}

impl LeftOut {
    /// `first_pass_fails` puts the write in a pass the step's output does not list.
    async fn run(action: &str, with_sop: bool, on_result: &str, first_pass_fails: bool) -> Self {
        Self::run_after(&[], action, with_sop, on_result, first_pass_fails).await
    }

    /// A step that only reads in its last pass, after an earlier pass that left `records`.
    async fn after(records: &[AttemptToolCall], with_sop: bool) -> Self {
        Self::run_after(records, "cards.get", with_sop, "retry", false).await
    }

    async fn run_after(
        records: &[AttemptToolCall],
        action: &str,
        with_sop: bool,
        on_result: &str,
        first_pass_fails: bool,
    ) -> Self {
        let (pg, running, seeded) = fixture().await;
        let card = board_card_and_lane(&running).await;
        let (router, down) = flaky_router(
            action,
            &card,
            "## Findings\nThe card was read and its state is known.",
        )
        .await;
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
        let (capability, agent) = seed_agent(&pg, &seeded).await;
        sqlx::query("UPDATE capability_agent SET allowed_actions = ARRAY[$2] WHERE id = $1")
            .bind(agent)
            .bind(action)
            .execute(&pg.super_pool)
            .await
            .expect("allow the call");
        let inspection = json!({"kind": "checker", "rule": "non_empty", "max_rejects": 3});
        let sop = publish_sop(&running, inspection).await;
        let step = json!({
            "kind": "agent", "process_agent_id": agent, "procedure_id": sop,
            "on_result": on_result, "max_attempts": 3,
            "input_template": {
                "messages": [{"role": "user", "content": "first"}],
                "required_sections": ["Findings", "Next step"]
            }
        });
        let run = started_with(&pg, &seeded, &running, step, capability, &card).await;
        if !with_sop {
            // Publish refuses a step without an SOP, but the column allows one, so a row written
            // another way may have none.
            let cleared = sqlx::query(
                "UPDATE process_step SET procedure_id = NULL
                  WHERE tenant_id = $1
                    AND process_id = (SELECT process_id FROM run WHERE tenant_id = $1 AND id = $2)",
            )
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&run).expect("run id"))
            .execute(&pg.super_pool)
            .await
            .expect("clear the step's SOP")
            .rows_affected();
            assert_eq!(cleared, 1, "the process has one step");
        }
        for call in records {
            record_call(&pg, &seeded, &run, call).await;
        }
        if first_pass_fails {
            let failure = conveyor_actions::process::step::execute_step(
                &pg.runtime,
                seeded.tenant,
                "conveyor",
                Uuid::parse_str(&run).expect("run id"),
                1,
                1,
            )
            .await
            .expect_err("the router fails after the call");
            assert!(failure.retryable, "{}", failure.message);
            // The model is asked again, words the call differently and is refused its key.
            sqlx::query(
                "UPDATE idempotency_key SET expires_at = now() - interval '1 second'
                  WHERE tenant_id = $1 AND key LIKE '%:turn1'",
            )
            .bind(seeded.tenant_id)
            .execute(&pg.super_pool)
            .await
            .expect("expire the stored turn");
        }
        down.store(false, std::sync::atomic::Ordering::SeqCst);
        execute(&pg, &seeded, &run, 1, 1).await;
        let (status, _, error) = step_row(&pg, &seeded, &run, 1, 1).await.expect("attempt 1");
        let error = error.expect("the attempt carries its reason");
        assert!(error.contains("headings: Next step."), "{error}");
        Self {
            pg,
            seeded,
            run,
            status,
            error,
        }
    }

    async fn successful_calls(&self, action: &str) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM action_invocation
              WHERE tenant_id = $1 AND action = $2 AND outcome = 'ok' AND trace_id = $3",
        )
        .bind(self.seeded.tenant_id)
        .bind(action)
        .bind(format!("run:{}", self.run))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("the call count")
    }

    /// The step failed and its second attempt is queued.
    async fn assert_rerun(&self, case: &str) {
        assert_eq!(self.status, "failed", "{case}");
        assert!(!self.error.contains("not rerun"), "{case}: {}", self.error);
        assert_eq!(
            live_jobs(&self.pg, &self.seeded, &self.run, 1, 2).await,
            1,
            "{case}: the rerun is queued"
        );
        let (state, _) = run_status(&self.pg, &self.seeded, &self.run).await;
        assert_eq!(state, "running", "{case}");
    }

    /// The run failed on its first attempt, and the record says why there is no second.
    async fn assert_final(&self, case: &str) {
        assert_eq!(self.status, "failed", "{case}: {}", self.error);
        assert!(
            self.error
                .contains("not rerun, because it may already have written something"),
            "{case}: {}",
            self.error
        );
        assert_eq!(
            attempt_count(&self.pg, &self.seeded, &self.run).await,
            1,
            "{case}: no second attempt"
        );
        assert_eq!(
            live_jobs(&self.pg, &self.seeded, &self.run, 1, 2).await,
            0,
            "{case}: no rerun is queued"
        );
        let (state, class) = run_status(&self.pg, &self.seeded, &self.run).await;
        assert_eq!(state, "failed", "{case}");
        assert_eq!(class.as_deref(), Some("process_step_failed"), "{case}");
    }
}

/// One test with an SOP and one without, so that each has its own result.
macro_rules! with_and_without_an_sop {
    ($($(#[$doc:meta])* $name:ident($sop:ident) $check:block)*) => {$(
        $(#[$doc])*
        mod $name {
            use super::*;

            #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
            async fn with_an_sop() {
                let $sop = true;
                $check
            }

            #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
            async fn without_an_sop() {
                let $sop = false;
                $check
            }
        }
    )*};
}

/// The attempt wrote, and its answer lacks a section.
async fn final_after_a_write(with_sop: bool, on_result: &str) {
    let left_out = LeftOut::run("cards.comment", with_sop, on_result, false).await;
    assert_eq!(left_out.successful_calls("cards.comment").await, 1);
    left_out.assert_final(on_result).await;
}

/// The attempt wrote in an earlier pass, which the step's output does not list.
async fn final_after_an_earlier_pass_wrote(with_sop: bool) {
    let left_out = LeftOut::run("cards.comment", with_sop, "retry", true).await;
    let last_pass: Value = sqlx::query_scalar(
        "SELECT COALESCE(output->'tool_calls', 'null') FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(left_out.seeded.tenant_id)
    .bind(Uuid::parse_str(&left_out.run).expect("run id"))
    .fetch_one(&left_out.pg.super_pool)
    .await
    .expect("the recorded calls");
    // Without an SOP a failed attempt keeps no output.
    if with_sop {
        assert_eq!(last_pass[0]["is_error"], json!(true), "{last_pass}");
    }
    assert_eq!(left_out.successful_calls("cards.comment").await, 1);
    left_out.assert_final("an earlier pass wrote").await;
}

async fn final_after(with_sop: bool, records: &[AttemptToolCall]) {
    let left_out = LeftOut::after(records, with_sop).await;
    left_out.assert_final(&format!("{records:?}")).await;
}

async fn rerun_after(with_sop: bool, records: &[AttemptToolCall]) {
    let left_out = LeftOut::after(records, with_sop).await;
    left_out.assert_rerun(&format!("{records:?}")).await;
}

with_and_without_an_sop! {
    /// #4592 — a step that wrote and left out a section fails its run: its answer is not accepted
    /// and the write is not repeated.
    a_step_that_wrote_and_left_out_a_section_fails_without_a_rerun(sop) {
        final_after_a_write(sop, "retry").await;
    }

    /// #4592 — the same when the step says `continue`.
    a_step_that_wrote_does_not_continue_without_its_section(sop) {
        final_after_a_write(sop, "continue").await;
    }

    /// #4592 — the same when the write is in an earlier pass.
    a_section_left_out_after_an_earlier_pass_wrote_fails_without_a_rerun(sop) {
        final_after_an_earlier_pass_wrote(sop).await;
    }

    /// #4592 — a brokered write.
    a_brokered_write_stops_the_rerun(sop) {
        final_after(sop, &[brokered("coding_workspaces.apply", "ok", 200, None)]).await;
    }

    /// #4592 — an authored tool, although its author declared it `read`.
    an_authored_tool_stops_the_rerun(sop) {
        final_after(sop, &[brokered("tools.dispatch", "ok", 200, None)]).await;
    }

    /// #4592 — a brokered write that timed out may have been carried out.
    a_brokered_write_that_timed_out_stops_the_rerun(sop) {
        let timed_out = Some("action-timeout");
        final_after(sop, &[
            brokered("coding_workspaces.apply", "backend_error", 504, timed_out),
            direct("coding_workspaces.apply", "timeout"),
        ])
        .await;
    }

    /// #4592 — so may an authored write whose connection was lost.
    an_authored_write_whose_connection_was_lost_stops_the_rerun(sop) {
        let lost = Some("tool_backend_error");
        final_after(sop, &[brokered("tools.dispatch", "backend_error", 502, lost)]).await;
    }

    /// #4592 — a failed internal write that is not known to roll back whole.
    a_failed_internal_write_that_may_not_roll_back_stops_the_rerun(sop) {
        final_after(sop, &[direct("development_projects.pr_open", "error")]).await;
    }

    /// #4592 — a step that only read is still rerun when it leaves out a section.
    a_step_that_wrote_nothing_is_rerun_for_a_section_it_left_out(sop) {
        let left_out = LeftOut::after(&[], sop).await;
        assert_eq!(left_out.successful_calls("cards.get").await, 1);
        left_out.assert_rerun("only read").await;
    }

    /// #4592 — a brokered read.
    a_brokered_read_allows_the_rerun(sop) {
        rerun_after(sop, &[brokered("coding_workspaces.read", "ok", 200, None)]).await;
    }

    /// #4592 — a brokered write without an address was never sent; the action behind the tool
    /// leaves its own `error` row.
    a_call_refused_before_it_was_sent_allows_the_rerun(sop) {
        let unsent = Some("unconfigured");
        rerun_after(sop, &[
            brokered("coding_workspaces.apply", "backend_error", 503, unsent),
            direct("coding_workspaces.apply", "error"),
        ])
        .await;
    }

    /// #4592 — a failed internal write that is rolled back whole.
    a_rolled_back_internal_write_allows_the_rerun(sop) {
        rerun_after(sop, &[direct("cards.comment", "error")]).await;
    }

    /// #4592 — a failed read.
    a_failed_read_allows_the_rerun(sop) {
        rerun_after(sop, &[direct("coding_workspaces.read", "timeout")]).await;
    }

    /// #4592 — a failed triage leaves at most a decision that nothing acts on, so repeating it
    /// does no harm.
    a_failed_triage_allows_the_rerun(sop) {
        rerun_after(sop, &[direct("coach.triage", "error")]).await;
    }
}

/// Record one call of an earlier pass on the run's first attempt, as the engine or the broker does.
/// A brokered call's tool row declares `read` every time, as an authored tool does when its author
/// names no effect: the decision must not rest on that column.
async fn record_call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    call: &AttemptToolCall,
) {
    let run = Uuid::parse_str(run).expect("run id");
    let Some(handler) = call.handler.as_deref() else {
        sqlx::query(
            "INSERT INTO action_invocation
                 (tenant_id, action, input_hash, idempotency_key, outcome, trace_id)
             VALUES ($1, $2, 'hash', $3, $4, $5)",
        )
        .bind(seeded.tenant_id)
        .bind(&call.name)
        .bind(format!(
            "{}:tool0",
            conveyor_store::process::process_step_idempotency_key(run, 1, 1)
        ))
        .bind(&call.outcome)
        .bind(format!("run:{run}"))
        .execute(&pg.super_pool)
        .await
        .expect("record the call");
        return;
    };
    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status)
         VALUES ($1, 'vendor', 1, 'Vendor toolkit', 'vendor', 'platform', 'published')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the toolkit");
    let tool: Uuid = sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'orders.list', '{}'::jsonb, 'read', 30, $3, 'published')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(toolkit)
    .bind(handler)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tool");
    let ledgered = sqlx::query(
        "INSERT INTO tool_call
             (tenant_id, run_id, run_step_id, tool_id, tool_key, toolkit_key, toolkit_version,
              input_hash, status, http_status, error_class, latency_ms)
         SELECT tenant_id, run_id, id, $3, $5, 'vendor', 1, $4, $6, $7, $8, 1
           FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .bind(tool)
    .bind("b".repeat(64))
    .bind(&call.name)
    .bind(&call.outcome)
    .bind(call.http_status)
    .bind(&call.error_class)
    .execute(&pg.super_pool)
    .await
    .expect("ledger the brokered call")
    .rows_affected();
    assert_eq!(ledgered, 1, "the first attempt's row exists before it runs");
}

/// #4594 — a name in a list that is renamed, moved to a service or made read-only fails here, and
/// so does one that is in both lists.
#[test]
fn every_action_with_a_rule_for_its_failure_is_a_registered_internal_write() {
    for action in HARMLESS_TO_REPEAT {
        assert!(!ROLLED_BACK_ON_FAILURE.contains(&action), "{action}");
    }
    for action in ROLLED_BACK_ON_FAILURE.into_iter().chain(HARMLESS_TO_REPEAT) {
        let spec = conveyor_actions::registry::registry()
            .get(action)
            .unwrap_or_else(|| panic!("{action} is not registered"));
        assert!(
            matches!(
                spec.handler,
                conveyor_actions::spec::HandlerRef::Internal(_)
            ),
            "{action} does not run in the invocation's transaction"
        );
        assert_ne!(
            spec.effect,
            conveyor_actions::spec::Effect::Read,
            "{action} only reads"
        );
    }
}

/// #4594, #4592 — the one judgement of a recorded call, on its recorded fields.
#[test]
fn a_recorded_call_wrote_may_have_written_or_did_not_write() {
    use RecordedEffect::{DidNotWrite, HarmlessToRepeat, MayHaveWritten, Wrote};

    for (action, outcome, expected) in [
        ("cards.comment", "ok", Wrote),
        ("coding_workspaces.apply", "ok", Wrote),
        ("vendor.unknown", "ok", Wrote),
        ("cards.get", "ok", DidNotWrite),
        ("coding_workspaces.read", "timeout", DidNotWrite),
        ("coding_workspaces.apply", "refused", DidNotWrite),
        ("coding_workspaces.apply", "error", MayHaveWritten),
        ("coding_workspaces.apply", "timeout", MayHaveWritten),
        // A detached action has no transaction around its work.
        ("benchmark_sandbox.edit_file", "error", MayHaveWritten),
        ("benchmark_sandbox.edit_file", "timeout", MayHaveWritten),
        ("vendor.unknown", "error", MayHaveWritten),
        // Internal, but the pull request it opened is not rolled back.
        ("development_projects.pr_open", "error", MayHaveWritten),
        ("cards.comment", "error", DidNotWrite),
        ("cards.comment", "timeout", DidNotWrite),
        ("documents.compose", "error", DidNotWrite),
        // Internal, but the decision it asked for is committed on its own. Nothing acts on it.
        ("coach.triage", "error", HarmlessToRepeat),
        ("coach.triage", "timeout", HarmlessToRepeat),
        ("coach.triage", "refused", DidNotWrite),
        ("coach.triage", "ok", Wrote),
        // The decision it can take is committed on its own, and its remedies reach further.
        ("coach.remedy", "error", MayHaveWritten),
        ("coach.remedy", "timeout", MayHaveWritten),
        // The dispatch of an authored tool is declared read-only; the tool may not be.
        ("tools.dispatch", "ok", Wrote),
    ] {
        let call = AttemptToolCall {
            name: action.to_owned(),
            brokered: false,
            handler: None,
            outcome: outcome.to_owned(),
            http_status: None,
            error_class: None,
        };
        assert_eq!(recorded_effect(&call), expected, "{action} {outcome}");
    }

    let write = Some("coding_workspaces.apply");
    let authored = Some("tools.dispatch");
    let internal = Some("cards.comment");
    for (handler, outcome, http_status, error_class, expected) in [
        (write, "ok", Some(200), None, Wrote),
        (authored, "ok", Some(200), None, Wrote),
        (None, "ok", Some(200), None, Wrote),
        (
            Some("coding_workspaces.read"),
            "ok",
            Some(200),
            None,
            DidNotWrite,
        ),
        (write, "pending", None, None, MayHaveWritten),
        (write, "refused", None, None, DidNotWrite),
        (write, "precondition_failed", Some(412), None, DidNotWrite),
        (
            write,
            "backend_error",
            Some(504),
            Some("action-timeout"),
            MayHaveWritten,
        ),
        (
            write,
            "backend_error",
            Some(502),
            Some("action-upstream-unreachable"),
            MayHaveWritten,
        ),
        (
            write,
            "backend_error",
            Some(502),
            Some("action-upstream-failed"),
            MayHaveWritten,
        ),
        (write, "backend_error", None, None, MayHaveWritten),
        (
            write,
            "backend_error",
            Some(403),
            Some("action-upstream-unauthenticated"),
            DidNotWrite,
        ),
        (
            write,
            "check_failed",
            Some(422),
            Some("action-external-refused"),
            DidNotWrite,
        ),
        (
            write,
            "check_failed",
            Some(422),
            Some("write_not_verified"),
            MayHaveWritten,
        ),
        (
            write,
            "check_failed",
            Some(422),
            Some("scope_not_confirmed"),
            MayHaveWritten,
        ),
        // The destination's own status, which the dispatch of an authored tool passes on.
        (authored, "backend_error", Some(401), None, DidNotWrite),
        (authored, "backend_error", Some(404), None, DidNotWrite),
        (authored, "backend_error", Some(409), None, DidNotWrite),
        (authored, "backend_error", Some(408), None, MayHaveWritten),
        // As for a compiled service, whose 408, 425 and 429 are recorded as an error.
        (authored, "backend_error", Some(425), None, MayHaveWritten),
        (authored, "backend_error", Some(429), None, MayHaveWritten),
        // A redirect that could not be followed.
        (authored, "backend_error", Some(302), None, MayHaveWritten),
        // A redirect that was followed: the status is that of the request it led to.
        (
            authored,
            "backend_error",
            Some(404),
            Some("destination_redirected"),
            MayHaveWritten,
        ),
        (authored, "backend_error", Some(500), None, MayHaveWritten),
        // An authored tool that ran and reported an error of its own.
        (authored, "check_failed", Some(422), None, MayHaveWritten),
        (
            internal,
            "backend_error",
            Some(500),
            Some("internal_error"),
            DidNotWrite,
        ),
        (
            internal,
            "backend_error",
            Some(502),
            Some("tool_response_too_large"),
            MayHaveWritten,
        ),
    ] {
        let call = AttemptToolCall {
            name: "vendor.tool".to_owned(),
            brokered: true,
            handler: handler.map(str::to_owned),
            outcome: outcome.to_owned(),
            http_status,
            error_class: error_class.map(str::to_owned),
        };
        assert_eq!(recorded_effect(&call), expected, "{call:?}");
    }
}

/// #4594 — the error code of a brokered call says whether the call was sent.
#[test]
fn an_error_code_proves_that_a_call_was_not_sent_only_when_it_is_raised_before_sending() {
    let brokered = |handler: &str, http_status: i32, error_class: &str| AttemptToolCall {
        name: "vendor.tool".to_owned(),
        brokered: true,
        handler: Some(handler.to_owned()),
        outcome: match http_status {
            422 => "check_failed",
            _ => "backend_error",
        }
        .to_owned(),
        http_status: Some(http_status),
        error_class: Some(error_class.to_owned()),
    };
    for (http_status, error_class) in [
        (503, "action-circuit-open"),
        (503, "action-service-unconfigured"),
        (503, "unconfigured"),
        (409, "credential_rotation_required"),
        (409, "tool_not_ready"),
        (403, "tool_egress_forbidden"),
        (500, "tool_misconfigured"),
    ] {
        for handler in ["coding_workspaces.apply", "tools.dispatch"] {
            let call = brokered(handler, http_status, error_class);
            assert_eq!(
                recorded_effect(&call),
                RecordedEffect::DidNotWrite,
                "{call:?}"
            );
        }
        // An action that does more than one call can raise the same code after its first one.
        let call = brokered("benchmark_sandbox.edit_file", http_status, error_class);
        assert_eq!(
            recorded_effect(&call),
            RecordedEffect::MayHaveWritten,
            "{call:?}"
        );
    }
    for (http_status, error_class) in [
        (504, "action-timeout"),
        (502, "action-upstream-unreachable"),
        (502, "tool_backend_error"),
        (422, "destination_not_allowed"),
        (409, "idempotency-conflict"),
        (422, "write_not_verified"),
        (422, "scope_not_confirmed"),
        (502, "tool_response_too_large"),
        // A refusal this build does not know.
        (403, "vendor_refused"),
    ] {
        for handler in ["coding_workspaces.apply", "tools.dispatch"] {
            let call = brokered(handler, http_status, error_class);
            assert_eq!(
                recorded_effect(&call),
                RecordedEffect::MayHaveWritten,
                "{call:?}"
            );
        }
    }
}

/// #4594 — the engine's own row for the action behind a tool does not hide that the broker's row
/// proves the call was never sent. Any other row of that action still counts.
#[test]
fn a_brokered_call_that_was_never_sent_is_judged_once() {
    let action = |outcome: &str| AttemptToolCall {
        name: "coding_workspaces.apply".to_owned(),
        brokered: false,
        handler: None,
        outcome: outcome.to_owned(),
        http_status: None,
        error_class: None,
    };
    let tool = |http_status: i32, error_class: &str| AttemptToolCall {
        name: "coding.workspace_apply".to_owned(),
        brokered: true,
        handler: Some("coding_workspaces.apply".to_owned()),
        outcome: "backend_error".to_owned(),
        http_status: Some(http_status),
        error_class: Some(error_class.to_owned()),
    };
    let unsent = || tool(503, "unconfigured");

    assert!(!attempt_wrote(&[action("error"), unsent()]));
    assert!(!attempt_wrote(&[
        action("error"),
        unsent(),
        action("error"),
        unsent()
    ]));
    for calls in [
        // One row more than the unsent call accounts for: a direct call that was sent.
        vec![action("error"), unsent(), action("error")],
        vec![action("timeout"), unsent()],
        vec![action("ok"), unsent()],
        vec![action("error"), tool(502, "action-upstream-failed")],
        // The engine refuses an open circuit with a `refused` row, so the other row is not its.
        vec![action("error"), tool(503, "action-circuit-open")],
        // The licence text was in an answer that was not a 4xx.
        vec![action("error"), tool(403, "action-licence-refused")],
    ] {
        assert!(attempt_wrote(&calls), "{calls:?}");
    }
}

/// A router whose turns make `calls` one after the other, and whose next turn answers `answer`.
async fn calling_router(calls: Vec<(&'static str, String)>, answer: &'static str) -> String {
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let calls = calls.clone();
            async move {
                let made = body["messages"].as_array().map_or(0, |messages| {
                    messages
                        .iter()
                        .filter(|message| message["role"] == "tool")
                        .count()
                });
                let message = match calls.get(made) {
                    None => json!({"role": "assistant", "content": answer}),
                    Some((tool, arguments)) => json!({
                        "role": "assistant",
                        "content": Value::Null,
                        "tool_calls": [{
                            "id": format!("call-{made}"),
                            "type": "function",
                            "function": {"name": tool, "arguments": arguments}
                        }]
                    }),
                };
                axum::Json(json!({
                    "id": "chatcmpl-calling",
                    "choices": [{"index": 0, "message": message, "finish_reason": "stop"}],
                    "usage": {"total_tokens": 3}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// How the coding service answers a write that reached it.
#[derive(Clone, Copy, Debug)]
enum Destination {
    /// It answers this status.
    Status(u16),
    /// It takes the request and closes the connection without an answer.
    LostConnection,
    /// It takes the request and keeps the connection open without an answer.
    Silent,
}

/// The coding service, and how many writes reached it.
async fn coding_service(answer: Destination) -> Arc<std::sync::atomic::AtomicUsize> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::AsyncReadExt as _;

    let delivered = Arc::new(AtomicUsize::new(0));
    let seen = delivered.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the coding stub");
    support::set_env(
        "CONVEYOR_EXTERNAL_CODING_URL",
        &format!("http://{}", listener.local_addr().expect("addr")),
    );
    match answer {
        Destination::Status(status) => {
            let status = axum::http::StatusCode::from_u16(status).expect("a status");
            let app = axum::Router::new().fallback(move || {
                seen.fetch_add(1, Ordering::SeqCst);
                async move { (status, axum::Json(json!({"detail": "stub"}))) }
            });
            tokio::spawn(async move {
                let _ = axum::serve(listener, app).await;
            });
        }
        Destination::LostConnection => {
            tokio::spawn(async move {
                while let Ok((mut socket, _)) = listener.accept().await {
                    let mut request = [0_u8; 4096];
                    if socket.read(&mut request).await.is_ok_and(|read| read > 0) {
                        seen.fetch_add(1, Ordering::SeqCst);
                    }
                }
            });
        }
        Destination::Silent => {
            tokio::spawn(async move {
                let mut open = Vec::new();
                while let Ok((mut socket, _)) = listener.accept().await {
                    let mut request = [0_u8; 4096];
                    if socket.read(&mut request).await.is_ok_and(|read| read > 0) {
                        seen.fetch_add(1, Ordering::SeqCst);
                    }
                    open.push(socket);
                }
            });
        }
    }
    delivered
}

/// One started agent step whose agent makes its calls and then answers.
struct CalledStep {
    pg: support::Pg,
    seeded: support::Seeded,
    run: String,
}

impl CalledStep {
    /// The agent makes one call and then answers nothing, which `non_empty` rejects.
    async fn blank_after(tool: &'static str, allowed: &str, arguments: Value) -> Self {
        Self::start(vec![(tool, arguments)], " ", "non_empty", &[allowed]).await
    }

    /// `allowed` is the agent's allowlist; `tools.call` also binds the coding toolkit.
    /// `THE_CARD` in the arguments stands for the run's card.
    async fn start(
        calls: Vec<(&'static str, Value)>,
        answer: &'static str,
        rule: &str,
        allowed: &[&str],
    ) -> Self {
        let (pg, running, seeded) = fixture().await;
        let card = board_card_and_lane(&running).await;
        let calls = calls
            .into_iter()
            .map(|(tool, arguments)| (tool, arguments.to_string().replace("THE_CARD", &card)))
            .collect();
        let router = calling_router(calls, answer).await;
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
        let (capability, agent) = seed_agent(&pg, &seeded).await;
        sqlx::query("UPDATE capability_agent SET allowed_actions = $2 WHERE id = $1")
            .bind(agent)
            .bind(allowed)
            .execute(&pg.super_pool)
            .await
            .expect("allow the call");
        let sop = publish_sop(&running, json!({"kind": "checker", "rule": rule})).await;
        let run =
            published_and_started(&pg, &seeded, &running, &sop, capability, agent, &card).await;
        if allowed.contains(&"tools.call") {
            let (status, body) = running
                .invoke("toolkits.publish", TOKEN, json!({}), None, None, None)
                .await;
            assert_eq!(status, 200, "{body}");
            let (status, body) = running
                .invoke(
                    "tool_bindings.create",
                    TOKEN,
                    json!({"run_id": run, "toolkit_key": "coding", "effect_ceiling": "write"}),
                    None,
                    None,
                    None,
                )
                .await;
            assert_eq!(status, 200, "{body}");
            // The whole toolkit's schemas may not fit in the agent's prompt budget.
            let narrowed = sqlx::query(
                "UPDATE tool_binding SET tool_keys = ARRAY['workspace_apply'] WHERE run_id = $1::uuid",
            )
            .bind(&run)
            .execute(&pg.super_pool)
            .await
            .expect("bind the one tool")
            .rows_affected();
            assert_eq!(narrowed, 1, "one binding");
        }
        Self { pg, seeded, run }
    }

    /// The attempt's own record of its tool calls: `(name, outcome)`.
    async fn recorded(&self) -> Vec<(String, String)> {
        sqlx::query_as(
            "SELECT action, outcome FROM action_invocation
              WHERE tenant_id = $1 AND trace_id = 'run:' || $2
                AND idempotency_key LIKE '%:tool%'
             UNION ALL
             SELECT tool_key, status || ' ' || http_status FROM tool_call
              WHERE tenant_id = $1 AND run_id = $2::uuid",
        )
        .bind(self.seeded.tenant_id)
        .bind(&self.run)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("the recorded calls")
    }

    /// The one write reached the service; otherwise the failure shows what the step did instead.
    async fn assert_delivered(&self, delivered: &std::sync::atomic::AtomicUsize, case: &str) {
        let recorded = self.recorded().await;
        let step = step_row(&self.pg, &self.seeded, &self.run, 1, 1).await;
        assert_eq!(
            delivered.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "{case}: {recorded:?}, {step:?}"
        );
    }

    /// The step is accepted, is not queued again, and its verdict says why.
    async fn assert_kept(&self, case: &str, cause: &str) {
        let recorded = self.recorded().await;
        let (status, _, error) = step_row(&self.pg, &self.seeded, &self.run, 1, 1)
            .await
            .expect("attempt 1");
        assert_eq!(status, "succeeded", "{case}: {error:?} after {recorded:?}");
        assert_eq!(
            live_jobs(&self.pg, &self.seeded, &self.run, 1, 2).await,
            0,
            "{case}: a step that may have written is not rerun"
        );
        assert_eq!(
            attempt_count(&self.pg, &self.seeded, &self.run).await,
            1,
            "{case}"
        );
        let verdict: Value = sqlx::query_scalar(
            "SELECT judge FROM run_step
              WHERE tenant_id = $1 AND run_id = $2::uuid AND position = 1 AND attempt = 1",
        )
        .bind(self.seeded.tenant_id)
        .bind(&self.run)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("the stored verdict");
        assert_withheld(&verdict, cause);
    }

    /// The step is rejected for `cause` and its rerun is queued.
    async fn assert_rerun(&self, case: &str, cause: &str) {
        let recorded = self.recorded().await;
        let (status, _, error) = step_row(&self.pg, &self.seeded, &self.run, 1, 1)
            .await
            .expect("attempt 1");
        assert_eq!(status, "failed", "{case}: {error:?} after {recorded:?}");
        assert!(
            error.as_ref().is_some_and(|error| error.contains(cause)),
            "{case}: {error:?}"
        );
        assert_eq!(
            live_jobs(&self.pg, &self.seeded, &self.run, 1, 2).await,
            1,
            "{case}: a step that wrote nothing is rerun"
        );
    }
}

fn workspace_write() -> Value {
    json!({"id": "ws-1", "ops": [{"op": "write", "path": "a.txt", "text": "x\n"}]})
}

/// The action an agent calls itself, and the same one behind a tool: `(tool, allowed)`.
const DIRECT: (&str, &str) = ("coding_workspaces.apply", "coding_workspaces.apply");
const BROKERED: (&str, &str) = ("coding_workspace_apply", "tools.call");

/// A step whose one write reached the coding service, which answered `answer`, and which the
/// attempt recorded as `expected`. The agent then gave a blank answer.
async fn step_after_an_outside_write(
    (tool, allowed): (&'static str, &str),
    answer: Destination,
    expected: (&str, &str),
) -> CalledStep {
    let case = format!("{allowed}, {answer:?}");
    let delivered = coding_service(answer).await;
    let step = CalledStep::blank_after(tool, allowed, workspace_write()).await;

    execute(&step.pg, &step.seeded, &step.run, 1, 1).await;

    step.assert_delivered(&delivered, &case).await;
    let recorded = step.recorded().await;
    assert!(
        recorded
            .iter()
            .any(|(name, outcome)| (name.as_str(), outcome.as_str()) == expected),
        "{case}: {recorded:?}"
    );
    step
}

/// #4594 — the service took the write and never answered, so it may have happened.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_not_rerun_after_a_write_whose_connection_was_lost() {
    let _env = LAYA_ENV.lock().await;
    let step = step_after_an_outside_write(
        DIRECT,
        Destination::LostConnection,
        ("coding_workspaces.apply", "error"),
    )
    .await;
    step.assert_kept(
        "a_step_is_not_rerun_after_a_write_whose_connection_was_lost",
        "gave no answer",
    )
    .await;
}

/// #4594 — a 5xx does not say that the write did not happen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_not_rerun_after_a_write_answered_503() {
    let _env = LAYA_ENV.lock().await;
    let step = step_after_an_outside_write(
        DIRECT,
        Destination::Status(503),
        ("coding_workspaces.apply", "error"),
    )
    .await;
    step.assert_kept(
        "a_step_is_not_rerun_after_a_write_answered_503",
        "gave no answer",
    )
    .await;
}

/// #4594 — the same 5xx, behind a tool.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_not_rerun_after_a_brokered_write_answered_503() {
    let _env = LAYA_ENV.lock().await;
    let step = step_after_an_outside_write(
        BROKERED,
        Destination::Status(503),
        ("coding.workspace_apply", "backend_error 502"),
    )
    .await;
    step.assert_kept(
        "a_step_is_not_rerun_after_a_brokered_write_answered_503",
        "gave no answer",
    )
    .await;
}

/// #4594 — a redirect can follow a completed write, so it is not recorded as a refusal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_not_rerun_after_a_write_answered_with_a_redirect() {
    let _env = LAYA_ENV.lock().await;
    let step = step_after_an_outside_write(
        DIRECT,
        Destination::Status(302),
        ("coding_workspaces.apply", "error"),
    )
    .await;
    step.assert_kept(
        "a_step_is_not_rerun_after_a_write_answered_with_a_redirect",
        "gave no answer",
    )
    .await;
}

/// #4594 — a refused write did nothing, whoever refused it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_rerun_after_a_write_answered_404() {
    let _env = LAYA_ENV.lock().await;
    let step = step_after_an_outside_write(
        DIRECT,
        Destination::Status(404),
        ("coding_workspaces.apply", "refused"),
    )
    .await;
    step.assert_rerun(
        "a_step_is_rerun_after_a_write_answered_404",
        "gave no answer",
    )
    .await;
}

/// #4594 — the same, refused for its credential behind a tool.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_rerun_after_a_brokered_write_answered_403() {
    let _env = LAYA_ENV.lock().await;
    let step = step_after_an_outside_write(
        BROKERED,
        Destination::Status(403),
        ("coding.workspace_apply", "backend_error 403"),
    )
    .await;
    step.assert_rerun(
        "a_step_is_rerun_after_a_brokered_write_answered_403",
        "gave no answer",
    )
    .await;
}

/// #4594 — the same, refused for its input behind a tool.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_rerun_after_a_brokered_write_answered_404() {
    let _env = LAYA_ENV.lock().await;
    let step = step_after_an_outside_write(
        BROKERED,
        Destination::Status(404),
        ("coding.workspace_apply", "check_failed 422"),
    )
    .await;
    step.assert_rerun(
        "a_step_is_rerun_after_a_brokered_write_answered_404",
        "gave no answer",
    )
    .await;
}

/// #4594 — a brokered write without an address was never sent. Its second row, of the action behind
/// the tool, says only `error`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_rerun_after_a_brokered_write_that_was_never_sent() {
    let _env = LAYA_ENV.lock().await;
    support::unset_env("CONVEYOR_EXTERNAL_CODING_URL");
    let step = CalledStep::blank_after(BROKERED.0, BROKERED.1, workspace_write()).await;

    execute(&step.pg, &step.seeded, &step.run, 1, 1).await;

    let mut recorded = step.recorded().await;
    recorded.sort();
    assert_eq!(
        recorded,
        [
            (
                "coding.workspace_apply".to_owned(),
                "backend_error 503".to_owned()
            ),
            ("coding_workspaces.apply".to_owned(), "error".to_owned()),
        ]
    );
    step.assert_rerun("never sent", "gave no answer").await;
}

/// A step whose attempt recorded `action` as timed out. The agent's own call is refused.
///
/// The row is the one the engine records for the timeout, under the attempt's own key: a detached
/// action needs a cluster.
async fn step_after_a_timeout(action: &str) -> CalledStep {
    let step = CalledStep::blank_after("cards.get", "cards.comment", json!({})).await;
    let run = Uuid::parse_str(&step.run).expect("run id");
    sqlx::query(
        "INSERT INTO action_invocation
             (tenant_id, action, input_hash, idempotency_key, outcome, trace_id)
         VALUES ($1, $2, 'hash', $3, 'timeout', $4)",
    )
    .bind(step.seeded.tenant_id)
    .bind(action)
    .bind(format!(
        "{}:tool0",
        conveyor_store::process::process_step_idempotency_key(run, 1, 1)
    ))
    .bind(format!("run:{run}"))
    .execute(&step.pg.super_pool)
    .await
    .expect("record the timeout");

    execute(&step.pg, &step.seeded, &step.run, 1, 1).await;
    step
}

/// #4594 — an external write that timed out may have happened. This waits for the action's real
/// deadline of 30 seconds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_not_rerun_after_an_outside_write_that_timed_out() {
    let _env = LAYA_ENV.lock().await;
    let step = step_after_an_outside_write(
        DIRECT,
        Destination::Silent,
        ("coding_workspaces.apply", "timeout"),
    )
    .await;
    step.assert_kept("external timeout", "gave no answer").await;
}

/// #4594 — the same rule for an agent that does answer, after a last write that failed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_that_hands_over_is_not_rerun_after_a_write_answered_503() {
    let _env = LAYA_ENV.lock().await;
    let delivered = coding_service(Destination::Status(503)).await;
    let step = CalledStep::start(
        vec![(DIRECT.0, workspace_write())],
        HANDOVER,
        "tools_accepted",
        &[DIRECT.1],
    )
    .await;

    execute(&step.pg, &step.seeded, &step.run, 1, 1).await;

    step.assert_delivered(&delivered, "handover").await;
    step.assert_kept("handover", "stopped after its call").await;
}

/// The authored tool `vendor.create`, bound to the step's run. It sends `method` to `/items` of a
/// service that does the work, redirects to `/items/1` with `status`, and answers 404 there.
///
/// Returns how many calls `/items` and `/items/1` got.
async fn bind_a_redirecting_tool(
    step: &CalledStep,
    method: &str,
    effect: &str,
    status: u16,
) -> [Arc<std::sync::atomic::AtomicUsize>; 2] {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let (calls, follows) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let (called, followed) = (calls.clone(), follows.clone());
    let redirect = axum::http::StatusCode::from_u16(status).expect("a redirect status");
    let app = axum::Router::new()
        .route(
            "/items",
            axum::routing::any(move || {
                called.fetch_add(1, Ordering::SeqCst);
                async move { (redirect, [(axum::http::header::LOCATION, "/items/1")]) }
            }),
        )
        .route(
            "/items/1",
            axum::routing::any(move || {
                followed.fetch_add(1, Ordering::SeqCst);
                async { (axum::http::StatusCode::NOT_FOUND, axum::Json(json!({}))) }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the vendor stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    sqlx::query(
        "WITH source AS (
             INSERT INTO tool_source
                 (tenant_id, key, title, kind, base_url, auth_adapter, egress)
             VALUES ($1, 'vendor', 'Vendor', 'openapi', $3, 'none', '[\"127.0.0.1\"]'::jsonb)
             RETURNING id),
         kit AS (
             INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status,
                                  auth_adapter)
             VALUES ($1, 'vendor', 1, 'Vendor', 'vendor', 'tenant', 'published', 'none')
             RETURNING id),
         made AS (
             INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                               handler_action, source_id, destination, status)
             SELECT $1, kit.id, 'create', '{\"type\": \"object\"}'::jsonb, $4, 30,
                    'tools.dispatch', source.id,
                    jsonb_build_object('kind', 'openapi', 'method', $5::text, 'path', '/items'),
                    'published'
               FROM kit, source)
         INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling)
         SELECT $1, $2::uuid, kit.id, 'write' FROM kit",
    )
    .bind(step.seeded.tenant_id)
    .bind(&step.run)
    .bind(&base)
    .bind(effect)
    .bind(method)
    .execute(&step.pg.super_pool)
    .await
    .expect("bind the authored tool");
    [calls, follows]
}

/// A step whose authored tool was redirected, and how the broker recorded that call.
///
/// The record is checked because it decides when the call is in an earlier pass of the attempt. In
/// the last pass the step is kept anyway: the output does not mark this call as failed.
async fn step_after_a_redirect(
    method: &str,
    effect: &str,
    status: u16,
) -> (
    CalledStep,
    Vec<conveyor_store::actions::AttemptToolCall>,
    Option<String>,
) {
    let case = format!("{method} declared {effect}, {status}");
    let step = CalledStep::blank_after("vendor_create", "tools.call", json!({})).await;
    let [calls, follows] = bind_a_redirecting_tool(&step, method, effect, status).await;

    execute(&step.pg, &step.seeded, &step.run, 1, 1).await;

    step.assert_delivered(&calls, &case).await;
    step.assert_delivered(&follows, &format!("{case}: the address it leads to"))
        .await;
    let run = Uuid::parse_str(&step.run).expect("run id");
    let step_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(step.seeded.tenant_id)
    .bind(run)
    .fetch_one(&step.pg.super_pool)
    .await
    .expect("attempt 1");
    let mut tx = begin_scoped(&step.pg.runtime, step.seeded.tenant)
        .await
        .expect("scope");
    let recorded = conveyor_store::actions::attempt_tool_calls(
        &mut tx,
        step.seeded.tenant,
        run,
        step_id,
        &conveyor_store::process::process_step_idempotency_key(run, 1, 1),
    )
    .await
    .expect("the attempt's calls");
    let call = recorded
        .iter()
        .find(|call| call.name == "vendor.create")
        .expect("the brokered call");
    assert_eq!(call.http_status, Some(404), "{case}");
    let class = call.error_class.clone();
    (step, recorded, class)
}

/// The call is recorded as one that may have written, and the step is not run again.
async fn assert_redirected_write(method: &str, status: u16) {
    let (step, recorded, class) = step_after_a_redirect(method, "write", status).await;
    assert_eq!(
        class.as_deref(),
        Some("destination_redirected"),
        "{method} {status}"
    );
    assert!(attempt_wrote(&recorded), "{method} {status}: {recorded:?}");
    step.assert_kept("redirected", "gave no answer").await;
}

/// #4594 — an authored tool's client follows a redirect, so the status it ends with is not the
/// answer to the write. Here the write was done, and the page it leads to is missing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_authored_write_that_was_redirected_is_recorded_as_possibly_done() {
    let _env = LAYA_ENV.lock().await;
    assert_redirected_write("POST", 303).await;
}

/// #4594 — the same after a redirect that sends the write itself again, to the new address.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_authored_write_that_was_sent_on_is_recorded_as_possibly_done() {
    let _env = LAYA_ENV.lock().await;
    assert_redirected_write("POST", 307).await;
}

/// #4594 — the tool's declared effect decides, not the method: a `GET` can be declared a write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_redirected_get_that_is_declared_a_write_is_recorded_as_possibly_done() {
    let _env = LAYA_ENV.lock().await;
    assert_redirected_write("GET", 302).await;
}

/// #4594 — and a redirected read keeps the record it had.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_redirected_read_is_not_recorded_as_possibly_done() {
    let _env = LAYA_ENV.lock().await;
    let (_, _, class) = step_after_a_redirect("GET", "read", 302).await;
    assert_eq!(class, None);
}

/// #4594 — a detached action has no transaction that rolls back, so its timeout may have written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_is_not_rerun_after_a_detached_write_that_timed_out() {
    let _env = LAYA_ENV.lock().await;
    let step = step_after_a_timeout("benchmark_sandbox.edit_file").await;
    step.assert_kept("detached timeout", "gave no answer").await;
}

const HANDOVER: &str = "The decision gate is unavailable, so I hand this over.";

/// The tenant's classifier, answering `class` with `confidence`.
async fn classifier(class: &str, confidence: f64) -> LayaStub {
    LayaStub::start(json!({"answers": {"decision": {
        "choice": class,
        "confidence": confidence,
        "probabilities": {class: confidence},
    }}}))
    .await
}

/// A started `tools_accepted` step whose agent triages a real interruption under the shipped
/// decision policy, makes the calls in `then`, and hands over.
async fn triaging_step(
    laya: Option<&LayaStub>,
    then: Vec<(&'static str, Value)>,
) -> (CalledStep, Uuid) {
    let interruption = Uuid::now_v7();
    let mut calls = vec![(
        "coach.triage",
        json!({
            "interruption_id": interruption,
            "triage_class": "transient",
            "confidence": 0.9,
            "narrative": "the job failed at its first step",
        }),
    )];
    calls.extend(then);
    let step = CalledStep::start(
        calls,
        HANDOVER,
        "tools_accepted",
        &["coach.triage", "cards.get"],
    )
    .await;
    conveyor_store::seed_ladder::seed_decision_policies(&step.pg.owner, Some("dev-a"))
        .await
        .expect("seed the shipped decision policies");
    if let Some(laya) = laya {
        seal_laya_token(&step.pg, &step.seeded).await;
        support::register_service_endpoint(
            &step.pg,
            step.seeded.tenant,
            "decision_model",
            &laya.base,
            None,
        )
        .await;
    }
    sqlx::query(
        "INSERT INTO coach_interruption
             (id, tenant_id, coach_card_id, interrupted_card_id, failed_run_id, trigger_kind,
              signature, signature_parts, window_ends_at)
         SELECT $1, tenant_id, card_id, card_id, id, 'failed_run', 'sig-4594', '{}'::jsonb,
                now() + interval '1 hour'
           FROM run WHERE tenant_id = $2 AND id = $3::uuid",
    )
    .bind(interruption)
    .bind(step.seeded.tenant_id)
    .bind(&step.run)
    .execute(&step.pg.super_pool)
    .await
    .expect("seed the interruption");
    (step, interruption)
}

/// `(triage decisions, triaged interruptions, runs, approvals)`.
async fn triage_traces(step: &CalledStep) -> (i64, i64, i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM decision WHERE tenant_id = $1 AND kind = 'coach.triage'),
                (SELECT count(*) FROM coach_interruption
                  WHERE tenant_id = $1 AND triage_class IS NOT NULL),
                (SELECT count(*) FROM run WHERE tenant_id = $1),
                (SELECT count(*) FROM approval WHERE tenant_id = $1)",
    )
    .bind(step.seeded.tenant_id)
    .fetch_one(&step.pg.super_pool)
    .await
    .expect("count what the triage left")
}

/// #4594 — the coach's own case: the decision gate answers 503 `gate_unavailable`, which is
/// recorded as `error` and not as `refused`, and the agent hands over. The step is rejected.
///
/// The low-confidence decision stays. The same triage again adds a second one and starts nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coach_step_is_rejected_after_its_triage_answered_gate_unavailable() {
    let _env = LAYA_ENV.lock().await;
    let laya = classifier("transient", 0.1).await;
    let (step, interruption) = triaging_step(Some(&laya), vec![]).await;

    execute(&step.pg, &step.seeded, &step.run, 1, 1).await;

    assert_eq!(
        step.recorded().await,
        [("coach.triage".to_owned(), "error".to_owned())]
    );
    assert_eq!(laya.calls(), 1, "the classifier was asked");
    step.assert_rerun("gate unavailable", "`coach.triage`")
        .await;
    let once = triage_traces(&step).await;
    assert_eq!((once.0, once.1), (1, 0), "one decision, no triage");

    let running = support::Running::start(&step.pg).await;
    let (status, body) = running
        .invoke(
            "coach.triage",
            TOKEN,
            json!({
                "interruption_id": interruption,
                "triage_class": "transient",
                "confidence": 0.9,
                "narrative": "the job failed at its first step",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert!(body.to_string().contains("gate_unavailable"), "{body}");
    assert_eq!(
        triage_traces(&step).await,
        (2, 0, once.2, once.3),
        "a second decision, and no triage, run or approval"
    );
}

/// #4594 — the same 503 when the classifier could not be asked at all: no decision is stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coach_step_is_rejected_after_its_classifier_could_not_be_reached() {
    let _env = LAYA_ENV.lock().await;
    let (step, _) = triaging_step(None, vec![]).await;

    execute(&step.pg, &step.seeded, &step.run, 1, 1).await;

    assert_eq!(
        step.recorded().await,
        [("coach.triage".to_owned(), "error".to_owned())]
    );
    step.assert_rerun("no classifier", "`coach.triage`").await;
    let traces = triage_traces(&step).await;
    assert_eq!((traces.0, traces.1), (0, 0));
}

/// #4594 — a triage that succeeded is a write, so a failed last call does not reject the step.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coach_step_is_not_rerun_when_its_triage_succeeded_and_a_later_call_failed() {
    let _env = LAYA_ENV.lock().await;
    let laya = classifier("job_defect", 0.9).await;
    let (step, _) = triaging_step(Some(&laya), vec![("cards.get", json!({}))]).await;

    execute(&step.pg, &step.seeded, &step.run, 1, 1).await;

    let recorded = step.recorded().await;
    assert!(
        recorded.contains(&("coach.triage".to_owned(), "ok".to_owned())),
        "{recorded:?}"
    );
    step.assert_kept("triaged", "`cards.get`").await;
    let traces = triage_traces(&step).await;
    assert_eq!((traces.0, traces.1), (1, 1));
}

/// #4594 — a failed internal write is rolled back with its transaction, so the blank answer is
/// rejected.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_checker_still_rejects_a_blank_answer_after_a_rolled_back_write() {
    let _env = LAYA_ENV.lock().await;
    let step = CalledStep::blank_after(
        "cards.comment",
        "cards.comment",
        json!({"id": "THE_CARD", "body": "triage"}),
    )
    .await;
    sqlx::raw_sql(
        "CREATE FUNCTION refuse_comment() RETURNS trigger LANGUAGE plpgsql AS
             $$ BEGIN RAISE EXCEPTION 'the disk is full' USING ERRCODE = '53100'; END $$;
         CREATE TRIGGER refuse_comment BEFORE INSERT ON comment
             FOR EACH ROW EXECUTE FUNCTION refuse_comment();",
    )
    .execute(&step.pg.super_pool)
    .await
    .expect("make the write fail");

    execute(&step.pg, &step.seeded, &step.run, 1, 1).await;

    let recorded = step.recorded().await;
    assert_eq!(
        recorded,
        [("cards.comment".to_owned(), "error".to_owned())],
        "the write failed in the engine"
    );
    step.assert_rerun("a rolled back write", "gave no answer")
        .await;
}
