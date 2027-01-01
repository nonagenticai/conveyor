//! conveyor#1642 — an agent step keeps the judge-reject rerun contract.
//!
//! A computed step's action has already applied its effect, so its reject is final; an agent
//! step is a model the next attempt can improve, so a reject still reruns the position with the
//! judge's reason in the input, and the reject budget is unchanged.
//!
//! `cargo test -p conveyor-actions --test agent_judge_reject`.

use crate::support;

use std::sync::{Arc, Mutex};

use conveyor_actions::process::judge::{agent_checker_verdict, attempt_only_read, attempt_wrote};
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

/// The verdict of a step that was accepted only because it may have written says so, names the
/// `cause`, and carries no score.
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

fn direct(name: &str) -> AttemptToolCall {
    AttemptToolCall {
        name: name.to_owned(),
        brokered: false,
        handler: None,
    }
}

fn brokered(name: &str, handler: Option<&str>) -> AttemptToolCall {
    AttemptToolCall {
        name: name.to_owned(),
        brokered: true,
        handler: handler.map(str::to_owned),
    }
}

/// #4594 — a brokered call always counts as a write for the checker's accept, whatever it runs.
#[test]
fn a_brokered_call_counts_as_a_write_for_the_checker() {
    assert!(!attempt_wrote(&[]));
    assert!(!attempt_wrote(&[direct("cards.get")]));
    assert!(attempt_wrote(&[direct("cards.comment")]));
    // The tool's key is a read action's name here, and still counts.
    assert!(attempt_wrote(&[brokered(
        "cards.get",
        Some("coding_workspaces.read")
    )]));
}

/// #4592 — a brokered call is a read only when its tool runs one action that is.
#[test]
fn an_attempt_only_read_when_every_call_is_known_to_read() {
    let listed = |name: &str| agent_output("done", &[(name, false)]);
    let quiet = agent_output("done", &[]);
    let read = brokered("coding.workspaces.read", Some("coding_workspaces.read"));

    assert!(attempt_only_read(&quiet, &[]));
    assert!(attempt_only_read(
        &listed("cards.get"),
        &[direct("cards.get")]
    ));
    assert!(attempt_only_read(&quiet, std::slice::from_ref(&read)));
    // The output carries the name the model was given for the same call.
    assert!(attempt_only_read(
        &listed("coding_workspaces_read"),
        std::slice::from_ref(&read)
    ));
    // A refused call changed nothing.
    assert!(attempt_only_read(
        &agent_output("done", &[("cards.comment", true)]),
        &[]
    ));

    for (case, output, calls) in [
        (
            "a direct write",
            quiet.clone(),
            vec![direct("cards.comment")],
        ),
        (
            "an unknown action",
            quiet.clone(),
            vec![direct("vendor.unknown")],
        ),
        (
            "a brokered write next to a brokered read",
            quiet.clone(),
            vec![
                read.clone(),
                brokered("coding.workspaces.apply", Some("coding_workspaces.apply")),
            ],
        ),
        (
            "an authored tool, whose effect its author declares",
            quiet.clone(),
            vec![brokered("vendor.orders.list", Some("tools.dispatch"))],
        ),
        (
            "the dispatch of an authored tool without its ledger row",
            quiet.clone(),
            vec![direct("tools.dispatch")],
        ),
        (
            "a tool whose row is gone",
            quiet.clone(),
            vec![brokered("vendor.orders.list", None)],
        ),
        (
            "a brokered call without its ledger row",
            listed("coding_workspaces_read"),
            vec![],
        ),
    ] {
        assert!(!attempt_only_read(&output, &calls), "{case}");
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
    calling_router("cards.comment", card, answer).await
}

/// [`commenting_router`] for any one `action` on the card.
async fn calling_router(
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
        Self::run_after_brokered(None, action, with_sop, on_result, first_pass_fails).await
    }

    /// The same, after an earlier pass whose brokered call ran `handler`.
    async fn run_after_brokered(
        handler: Option<&str>,
        action: &str,
        with_sop: bool,
        on_result: &str,
        first_pass_fails: bool,
    ) -> Self {
        let (pg, running, seeded) = fixture().await;
        let card = board_card_and_lane(&running).await;
        let (router, down) = calling_router(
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
            // Publish refuses a step without an SOP; a process published before that check has one.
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
        if let Some(handler) = handler {
            ledger_brokered_call(&pg, &seeded, &run, handler).await;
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

/// #4592 — a step that wrote and left out a section fails its run: its answer is not accepted and
/// the write is not repeated, whatever the step's `on_result` says and with or without an SOP.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_that_wrote_and_left_out_a_section_fails_without_a_rerun() {
    for with_sop in [true, false] {
        for on_result in ["retry", "continue"] {
            let case = format!("sop {with_sop}, on_result {on_result}");
            let left_out = LeftOut::run("cards.comment", with_sop, on_result, false).await;
            let comments = left_out.successful_calls("cards.comment").await;
            assert_eq!(comments, 1, "{case}");
            left_out.assert_final(&case).await;
        }
    }
}

/// #4592 — the same when the write is in an earlier pass, which the step's output does not list.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_section_left_out_after_an_earlier_pass_wrote_fails_without_a_rerun() {
    for with_sop in [true, false] {
        let case = format!("sop {with_sop}");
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
        let comments = left_out.successful_calls("cards.comment").await;
        assert_eq!(comments, 1, "{case}");
        left_out.assert_final(&case).await;
    }
}

/// #4592 — a step that only read is still rerun when it leaves out a section.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_that_wrote_nothing_is_rerun_for_a_section_it_left_out() {
    for with_sop in [true, false] {
        let case = format!("sop {with_sop}");
        let left_out = LeftOut::run("cards.get", with_sop, "retry", false).await;
        assert_eq!(left_out.successful_calls("cards.get").await, 1, "{case}");
        left_out.assert_rerun(&case).await;
    }
}

/// #4592 — a brokered call that is known to only read does not stop the rerun; a brokered write
/// does, and so does an authored tool, although its author declared it `read`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_brokered_call_stops_the_rerun_unless_it_is_known_to_only_read() {
    for with_sop in [true, false] {
        for (handler, rerun) in [
            ("coding_workspaces.read", true),
            ("coding_workspaces.apply", false),
            ("tools.dispatch", false),
        ] {
            let case = format!("sop {with_sop}, {handler}");
            let left_out =
                LeftOut::run_after_brokered(Some(handler), "cards.get", with_sop, "retry", false)
                    .await;
            if rerun {
                left_out.assert_rerun(&case).await;
            } else {
                left_out.assert_final(&case).await;
            }
        }
    }
}

/// Ledger one successful brokered call, by a tool that runs `handler`, on the run's first attempt.
/// The tool row declares `read` every time, as an authored tool does when its author names no
/// effect: the decision must not rest on that column.
async fn ledger_brokered_call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    handler: &str,
) {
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
              input_hash, status, latency_ms)
         SELECT tenant_id, run_id, id, $3, 'vendor.orders.list', 'vendor', 1, $4, 'ok', 1
           FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .bind(tool)
    .bind("b".repeat(64))
    .execute(&pg.super_pool)
    .await
    .expect("ledger the brokered call")
    .rows_affected();
    assert_eq!(ledgered, 1, "the first attempt's row exists before it runs");
}
