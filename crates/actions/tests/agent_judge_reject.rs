//! conveyor#1642 — an agent step keeps the judge-reject rerun contract.
//!
//! A computed step's action has already applied its effect, so its reject is final; an agent
//! step is a model the next attempt can improve, so a reject still reruns the position with the
//! judge's reason in the input, and the reject budget is unchanged.
//!
//! `cargo test -p conveyor-actions --test agent_judge_reject`.

use crate::support;

use std::sync::{Arc, Mutex};

use conveyor_actions::process::judge::agent_checker_verdict;
use conveyor_domain::procedure::CheckerRule;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use support::LayaStub;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const PROCESS_KEY: &str = "dev-agent-judge";

/// `CONVEYOR_EXTERNAL_LAYA_URL` is process-wide; each test that starts a
/// service holds the lock for its whole body.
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
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": PROCESS_KEY,
                "title": "One judged agent",
                "steps": [
                    {"kind": "agent", "process_agent_id": agent, "procedure_id": sop,
                     "input_template": {"messages": [{"role": "user", "content": "first"}]}}
                ]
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

/// One started agent step under a checker rule.
struct CalledStep {
    pg: support::Pg,
    seeded: support::Seeded,
    run: String,
}

impl CalledStep {
    /// The agent makes `calls` and then answers `answer`. `THE_CARD` in the arguments stands for
    /// the run's card.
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
        Self::start_on((pg, running, seeded), &card, &router, rule, allowed).await
    }

    /// The same, with the model behind `router`. `allowed` is the agent's allowlist.
    async fn start_on(
        (pg, running, seeded): (support::Pg, support::Running, support::Seeded),
        card: &str,
        router: &str,
        rule: &str,
        allowed: &[&str],
    ) -> Self {
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", router, None).await;
        let (capability, agent) = seed_agent(&pg, &seeded).await;
        sqlx::query("UPDATE capability_agent SET allowed_actions = $2 WHERE id = $1")
            .bind(agent)
            .bind(allowed)
            .execute(&pg.super_pool)
            .await
            .expect("allow the calls");
        let sop = publish_sop(&running, json!({"kind": "checker", "rule": rule})).await;
        let run =
            published_and_started(&pg, &seeded, &running, &sop, capability, agent, card).await;
        Self { pg, seeded, run }
    }

    async fn execute(&self, attempt: i32) {
        execute(&self.pg, &self.seeded, &self.run, 1, attempt).await;
    }

    /// The outcome and the idempotency key of every recorded call to `action`, oldest first.
    async fn recorded(&self, action: &str) -> Vec<(String, String)> {
        sqlx::query_as(
            "SELECT outcome, idempotency_key FROM action_invocation
              WHERE tenant_id = $1 AND trace_id = 'run:' || $2 AND action = $3
                AND idempotency_key LIKE '%:tool%'
              ORDER BY created_at, id",
        )
        .bind(self.seeded.tenant_id)
        .bind(&self.run)
        .bind(action)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("the recorded calls")
    }

    async fn assert_rejected(&self, attempt: i32, cause: &str) {
        let (status, _, error) = step_row(&self.pg, &self.seeded, &self.run, 1, attempt)
            .await
            .expect("the attempt");
        assert_eq!(status, "failed", "attempt {attempt}: {error:?}");
        assert!(
            error.as_deref().is_some_and(
                |error| error.starts_with("process.judge_rejected:") && error.contains(cause)
            ),
            "attempt {attempt}: {error:?}"
        );
    }

    /// Attempt 1 is rejected for `cause` and its rerun is queued.
    async fn assert_rerun(&self, cause: &str) {
        self.assert_rejected(1, cause).await;
        assert_eq!(
            live_jobs(&self.pg, &self.seeded, &self.run, 1, 2).await,
            1,
            "the rerun is queued"
        );
    }

    /// Attempt 2 is rejected for `cause` too: the budget of two is spent and the run fails.
    async fn assert_run_failed(&self, cause: &str) {
        self.assert_rejected(2, cause).await;
        assert_eq!(
            attempt_count(&self.pg, &self.seeded, &self.run).await,
            2,
            "the budget appends no third"
        );
        let (state, error_class) = run_status(&self.pg, &self.seeded, &self.run).await;
        assert_eq!(state, "failed");
        assert_eq!(error_class.as_deref(), Some("process_step_failed"));
    }
}

/// @verify=AGCHK.1 — the step that stopped on a refused tool is the one that is rejected, and the
/// record names the tool.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_checker_rejects_an_agent_step_that_stopped_on_a_refused_tool() {
    let _env = LAYA_ENV.lock().await;
    let step = CalledStep::start(
        vec![("cards.get", json!({}))],
        "The call was refused, so I stopped.",
        "tools_accepted",
        &[],
    )
    .await;

    step.execute(1).await;

    step.assert_rerun("`cards.get`").await;
}

/// An `agent.run` output with one tool call per `(action, is_error)`.
fn agent_output(answer: &str, calls: &[(&str, bool)]) -> Value {
    let calls: Vec<Value> = calls
        .iter()
        .map(|(name, is_error)| json!({"id": "call", "name": name, "is_error": is_error}))
        .collect();
    json!({"output": answer, "turns": 2, "tool_calls": calls})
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

/// @verify=AGCHK.4 — what the step wrote does not keep it: a rerun makes the write again, and the
/// reject budget ends in a failed run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_that_wrote_is_rerun_until_the_reject_limit() {
    let _env = LAYA_ENV.lock().await;
    let step = CalledStep::start(
        vec![("cards.comment", json!({"id": "THE_CARD", "body": "paid"}))],
        " ",
        "non_empty",
        &["cards.comment"],
    )
    .await;

    step.execute(1).await;
    step.assert_rerun("gave no answer").await;
    step.execute(2).await;
    step.assert_run_failed("gave no answer").await;

    let writes = step.recorded("cards.comment").await;
    assert_eq!(writes.len(), 2, "{writes:?}");
    assert!(writes.iter().all(|(outcome, _)| outcome == "ok"));
    assert_ne!(writes[0].1, writes[1].1, "a new attempt has a new key");
    let comments: i64 =
        sqlx::query_scalar("SELECT count(*) FROM comment WHERE tenant_id = $1 AND body = 'paid'")
            .bind(step.seeded.tenant_id)
            .fetch_one(&step.pg.super_pool)
            .await
            .expect("the comments");
    assert_eq!(comments, 2, "the rerun wrote a second time");
}

/// A coding service that answers every request 503, and the `Idempotency-Key` of each one.
async fn failing_coding_service() -> Arc<Mutex<Vec<Option<String>>>> {
    let keys: Arc<Mutex<Vec<Option<String>>>> = Arc::default();
    let seen = keys.clone();
    let app = axum::Router::new().fallback(move |headers: axum::http::HeaderMap| {
        let key = headers
            .get("idempotency-key")
            .and_then(|key| key.to_str().ok())
            .map(str::to_owned);
        seen.lock().expect("keys").push(key);
        async {
            (
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                axum::Json(json!({"detail": "stub"})),
            )
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the coding stub");
    support::set_env(
        "CONVEYOR_EXTERNAL_CODING_URL",
        &format!("http://{}", listener.local_addr().expect("addr")),
    );
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    keys
}

/// @verify=AGCHK.4 — a 5xx does not say whether the service did the work. The step is rerun, and
/// the service gets the write again under a key it has not seen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_with_an_unclear_write_is_rerun_and_sends_it_again() {
    let _env = LAYA_ENV.lock().await;
    let received = failing_coding_service().await;
    let step = CalledStep::start(
        vec![(
            "coding_workspaces.apply",
            json!({"id": "ws-1", "ops": [{"op": "write", "path": "a.txt", "text": "x\n"}]}),
        )],
        "The service failed, so I hand this over.",
        "tools_accepted",
        &["coding_workspaces.apply"],
    )
    .await;

    step.execute(1).await;
    assert_eq!(received.lock().expect("keys").len(), 1);
    step.assert_rerun("`coding_workspaces.apply`").await;
    step.execute(2).await;
    step.assert_run_failed("`coding_workspaces.apply`").await;

    let received = received.lock().expect("keys").clone();
    assert_eq!(received.len(), 2, "the write was sent again: {received:?}");
    assert!(received.iter().all(Option::is_some), "{received:?}");
    assert_ne!(received[0], received[1], "the service cannot match the two");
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
    use axum::response::IntoResponse as _;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    let down = Arc::new(AtomicBool::new(true));
    let first_turns = Arc::new(AtomicUsize::new(0));
    let state = (down.clone(), first_turns, card.to_owned());
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let (down, first_turns, card) = state.clone();
            async move {
                let after_a_tool = body["messages"].as_array().is_some_and(|messages| {
                    messages.iter().any(|message| message["role"] == "tool")
                });
                let message = if !after_a_tool {
                    let turn = first_turns.fetch_add(1, Ordering::SeqCst);
                    let arguments = json!({"id": card, "body": format!("triage {turn}")});
                    json!({
                        "role": "assistant",
                        "content": Value::Null,
                        "tool_calls": [{
                            "id": "call-1",
                            "type": "function",
                            "function": {
                                "name": "cards.comment",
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

/// @verify=AGCHK.6 — a write in the attempt's first pass does not keep the step either.
///
/// A 5xx after the write makes the job run the agent again under the same attempt. The first
/// turn's stored answer normally replays, but it is kept for 24 hours only and `runs.resume`
/// re-enters the same attempt at any later time. The model is then asked again, words the call
/// differently, and the tool's key refuses it, so the last pass shows a refused call and no write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_whose_earlier_pass_wrote_is_rerun() {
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
        let step = CalledStep::start_on(
            (pg, running, seeded),
            &card,
            &router,
            rule,
            &["cards.comment"],
        )
        .await;

        let failure = conveyor_actions::process::step::execute_step(
            &step.pg.runtime,
            step.seeded.tenant,
            "conveyor",
            Uuid::parse_str(&step.run).expect("run id"),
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
        .bind(step.seeded.tenant_id)
        .execute(&step.pg.super_pool)
        .await
        .expect("expire the stored turn")
        .rows_affected();
        assert_eq!(expired, 1, "{rule}: one stored first turn");
        down.store(false, std::sync::atomic::Ordering::SeqCst);

        step.execute(1).await;

        let wrote = step.recorded("cards.comment").await;
        assert_eq!(
            wrote.iter().filter(|(outcome, _)| outcome == "ok").count(),
            1,
            "{rule}: the first pass wrote: {wrote:?}"
        );
        step.assert_rerun(cause).await;
    }
}

/// #4594 — the coach's price of the same rule: its triage can be recorded only once, so the rerun
/// of a step that triaged and then stopped on a refused call is refused, and the run fails.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coach_step_that_triaged_and_then_stopped_is_rerun_and_fails() {
    let _env = LAYA_ENV.lock().await;
    let laya = LayaStub::start(json!({"answers": {"decision": {
        "choice": "job_defect",
        "confidence": 0.9,
        "probabilities": {"job_defect": 0.9},
    }}}))
    .await;
    let interruption = Uuid::now_v7();
    let step = CalledStep::start(
        vec![
            (
                "coach.triage",
                json!({
                    "interruption_id": interruption,
                    "triage_class": "transient",
                    "confidence": 0.9,
                    "narrative": "the job failed at its first step",
                }),
            ),
            ("cards.get", json!({})),
        ],
        "The card is not readable, so I hand this over.",
        "tools_accepted",
        &["coach.triage", "cards.get"],
    )
    .await;
    conveyor_store::seed_ladder::seed_decision_policies(&step.pg.owner, Some("dev-a"))
        .await
        .expect("seed the shipped decision policies");
    seal_laya_token(&step.pg, &step.seeded).await;
    support::register_service_endpoint(
        &step.pg,
        step.seeded.tenant,
        "decision_model",
        &laya.base,
        None,
    )
    .await;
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

    step.execute(1).await;
    step.assert_rerun("`cards.get`").await;
    step.execute(2).await;
    step.assert_run_failed("`cards.get`").await;

    let triages: Vec<String> = step
        .recorded("coach.triage")
        .await
        .into_iter()
        .map(|(outcome, _)| outcome)
        .collect();
    assert_eq!(triages, ["ok", "refused"]);
}
