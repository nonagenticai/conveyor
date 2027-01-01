//! #4781: an agent with the whole coding toolkit fits its context budget and can start its step.
//!
//! The bound half of the agent resolver computes the prompt limit from the agent's own projected
//! tools plus a fixed headroom, so a grant that no longer fits fails in CI (TKBUD.2) and not on a
//! card (TKBUD.1). The projection stays the validation source (TKBUD.3), and an agent with few
//! tools keeps the default limit (TKBUD.4).

use crate::support;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use conveyor_actions::registry::registry;
use conveyor_actions::workflow::agent::{projected_tool, prompt_bound};
use conveyor_store::begin_scoped;
use conveyor_workflow::agent::prompt_chars;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

/// The coding toolkit manifest: every tool key mapped to its registry action name.
fn coding_tools() -> Vec<(String, String)> {
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(repo_root().join("seed/toolkits/coding.json"))
            .expect("seed/toolkits/coding.json"),
    )
    .expect("the coding toolkit manifest is JSON");
    manifest["tools"]
        .as_array()
        .expect("the coding manifest lists tools")
        .iter()
        .map(|tool| {
            (
                tool["key"].as_str().expect("tool key").to_owned(),
                tool["action"].as_str().expect("tool action").to_owned(),
            )
        })
        .collect()
}

/// The 29 coding tools projected exactly as the broker does: canonical `<toolkit>.<key>`, wire
/// `coding_<key>`, and the canonical registry input schema.
fn projected_coding_tools() -> Vec<Value> {
    coding_tools()
        .into_iter()
        .map(|(key, action)| {
            let spec = registry()
                .get(&action)
                .unwrap_or_else(|| panic!("the coding action {action} is registered"));
            let canonical = format!("coding.{key}");
            let wire = format!("coding_{}", key.replace('.', "_"));
            projected_tool(&wire, &canonical, &spec.input_schema())
        })
        .collect()
}

/// The `allowed_actions` of one seeded process agent, read from its type file.
fn agent_allowed_actions(agent_key: &str) -> Vec<String> {
    let path = repo_root().join(format!("seed/processes/types/{agent_key}.yaml"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("allowed_actions:"))
        .unwrap_or_else(|| panic!("{agent_key} declares allowed_actions"));
    let rest = line
        .split_once("allowed_actions:")
        .expect("the colon")
        .1
        .trim();
    let inner = rest.trim_start_matches('[').trim_end_matches(']').trim();
    inner
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

fn projected_own_actions(actions: &[String]) -> Vec<Value> {
    actions
        .iter()
        .filter(|name| name.as_str() != "tools.call")
        .map(|name| {
            let spec = registry()
                .get(name)
                .unwrap_or_else(|| panic!("the action {name} is registered"));
            projected_tool(spec.name.as_ref(), spec.name.as_ref(), &spec.input_schema())
        })
        .collect()
}

/// TKBUD.2: every seeded coding grant fits — the tool part of each of the 38 agents stays at
/// most 100,000 characters and leaves at least 40,000 characters for the task and conversation.
#[test]
fn every_seeded_grant_fits_the_context_budget() {
    let grants: Value = serde_json::from_str(
        &std::fs::read_to_string(repo_root().join("seed/agent-grants.json"))
            .expect("seed/agent-grants.json"),
    )
    .expect("the agent grants are JSON");

    let coding = projected_coding_tools();
    let coding_chars = prompt_chars(&[], &coding);
    assert!(
        coding_chars <= 100_000,
        "the coding toolkit grows over the 100,000 cap: {coding_chars}"
    );

    let mut agents = 0usize;
    for grant in grants["grants"]
        .as_array()
        .expect("the grants are an array")
    {
        if grant["toolkit_key"].as_str() != Some("coding") {
            continue;
        }
        let key = grant["agent_key"].as_str().expect("agent key");
        let own = agent_allowed_actions(key);
        if !own.iter().any(|name| name == "tools.call") {
            continue;
        }
        let mut tools = projected_own_actions(&own);
        tools.extend(coding.clone());
        let size = prompt_chars(&[], &tools);
        let bound = prompt_bound(&tools);
        assert!(
            size <= 100_000,
            "{key} tool part {size} is over the 100,000 cap"
        );
        assert!(
            bound.saturating_sub(size) >= 40_000,
            "{key} leaves less than 40,000 characters of its limit {bound}: tool part {size}"
        );
        agents += 1;
    }
    assert_eq!(agents, 38, "all 38 coding process agents are covered");
}

/// TKBUD.4: an agent with few tools keeps the default limit; one with many tools gets its own
/// tool part plus the headroom; the bound never exceeds the loop's hard ceiling.
#[test]
fn an_agent_with_few_tools_keeps_the_default_budget() {
    assert_eq!(prompt_bound(&[]), 60_000, "no tools keep the default");

    let few: Vec<Value> = projected_coding_tools()
        .into_iter()
        .filter(|tool| {
            tool["function"]["name"]
                .as_str()
                .is_some_and(|name| name == "coding_capabilities_get" || name == "coding_jobs_get")
        })
        .collect();
    let few_chars = prompt_chars(&[], &few);
    assert!(
        few_chars < 20_000,
        "the two small tools stay under the headroom: {few_chars}"
    );
    assert_eq!(prompt_bound(&few), 60_000, "small tools keep the default");

    let many = projected_coding_tools();
    let many_chars = prompt_chars(&[], &many);
    assert_eq!(
        prompt_bound(&many),
        many_chars + 40_000,
        "many tools get their own size plus the headroom"
    );

    let oversized = json!({
        "type": "function",
        "function": {
            "name": "oversized",
            "description": "padded",
            "parameters": {
                "type": "object",
                "properties": {"pad": {"type": "string", "description": "x".repeat(200_000)}}
            }
        }
    });
    assert!(
        prompt_bound(std::slice::from_ref(&oversized))
            <= conveyor_workflow::agent::MAX_PROMPT_CHARS,
        "the bound never exceeds the loop ceiling"
    );
}

/// The process-global inference URL guard, shared with every stub-backed test in this binary.
static STUBS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn board_lane_card(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Budget {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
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
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({"board_id": board_id, "list_id": lane_id,
                   "name": "Start the coding agent", "card_type_code": "feature"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    (project_id, board_id, text(output(&created), "id"))
}

/// One active coding agent: a process agent whose whole surface is the broker gate, with the
/// `agent@1` prompt the compile needs.
async fn seed_executor(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the agent fixture");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.coding.budget', 'Coding budget', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    let allowed = vec!["tools.call".to_owned()];
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, process_key, status, model_ref, prompt_ref,
              params, allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'coding_budget_agent', 'process_agent', 'dev-agent-coding-budget',
                 'active', 'resolved-model', 'agent@1', '{}'::jsonb, $3, 12, 300)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(&allowed)
    .fetch_one(&mut *tx)
    .await
    .expect("insert executor");
    tx.commit().await.expect("commit the agent fixture");
    agent_id
}

async fn bind_capability(
    pg: &support::Pg,
    seeded: &support::Seeded,
    process: &str,
    agent_id: Uuid,
) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) =
        sqlx::query_as("SELECT capability_id FROM capability_agent WHERE id = $1")
            .bind(agent_id)
            .fetch_one(&mut *tx)
            .await
            .expect("capability id");
    sqlx::query("UPDATE process SET capability_id = $1 WHERE id = $2")
        .bind(capability_id)
        .bind(Uuid::parse_str(process).expect("process id"))
        .execute(&mut *tx)
        .await
        .expect("bind the capability");
    tx.commit().await.expect("commit");
}

async fn create_process(running: &support::Running, sop: &str, agent: Uuid) -> String {
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": "dev-agent-coding-budget",
                "title": "Process dev-agent-coding-budget",
                "steps": [{
                    "kind": "agent",
                    "action": "agent.run",
                    "process_agent_id": agent,
                    "procedure_id": sop,
                    "input_template": {"messages": [{"role": "user", "content": "go"}]}
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn publish(running: &support::Running, process: &str) {
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn start(running: &support::Running, card: &str) -> String {
    let (status, body) = running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({
                "card_id": card,
                "process_key": "dev-agent-coding-budget",
                "inputs": {"limits": {"cost_budget_usd": 5.0}}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A stub router that records every request body and answers text.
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
                    "id": "chatcmpl-budget",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "resolved answer"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 9}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the router stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, bodies)
}

/// TKBUD.1: the seeded bug-fix grant — an agent whose whole surface is `tools.call` bound to the
/// published coding toolkit — reaches the model with all 29 tools and no budget refusal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bug_fix_step_with_its_seeded_coding_grant_reaches_the_model() {
    let _guard = STUBS.lock().await;
    let (pg, running, seeded) = fixture().await;
    let (base, bodies) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    let (_project, _board, card) = board_lane_card(&running).await;
    let agent_id = seed_executor(&pg, &seeded).await;

    let (status, published) = running
        .invoke("toolkits.publish", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the embedded toolkits: {published}");
    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            TOKEN,
            json!({
                "capability_agent_id": agent_id,
                "toolkit_key": "coding",
                "effect_ceiling": "write",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bind coding to the agent: {binding}");

    let sop = support::publish_sop(&running, "process-agent-coding-budget").await;
    let process = create_process(&running, &sop, agent_id).await;
    bind_capability(&pg, &seeded, &process, agent_id).await;
    publish(&running, &process).await;
    let run = start(&running, &card).await;
    let run_id = Uuid::parse_str(&run).expect("run id");

    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_id,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step failed: {}", failure.message));

    let (status, out, error): (String, Value, Option<String>) = sqlx::query_as(
        "SELECT status, output, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("step row");
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(out["output"], "resolved answer");

    let sent = bodies.lock().expect("bodies").clone();
    assert_eq!(sent.len(), 1, "one model call: {sent:?}");
    let tools = sent[0]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("the request carries the tools: {sent:?}"));
    assert_eq!(
        tools.len(),
        29,
        "all 29 coding tools reach the model: {tools:?}"
    );
}

/// A stub coding service answering the create route, counting every dispatch.
async fn coding_stub() -> (String, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let state = calls.clone();
    let app = axum::Router::new().route(
        "/api/jobs",
        axum::routing::post(move |axum::Json(_body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                state.fetch_add(1, Ordering::SeqCst);
                (
                    axum::http::StatusCode::ACCEPTED,
                    axum::Json(json!({"id": "job-budget-1", "status": "queued"})),
                )
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the coding stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, calls)
}

async fn seed_coding_run(pg: &support::Pg, seeded: &support::Seeded, agent: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the run fixture");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(format!("TKB-COD-{}", Uuid::now_v7().simple()))
    .bind("Coding budget proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status, capability_agent_id)
         VALUES ($1, $2, 'running', $3) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(project_id)
    .bind(agent)
    .fetch_one(&mut *tx)
    .await
    .expect("insert run");
    tx.commit().await.expect("commit the run fixture");
    run_id
}

/// TKBUD.3: the projected tool stays callable — the broker accepts a valid nested input against
/// the full input schema and refuses one with an unknown member, naming it, before the service.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_bug_fix_agent_can_still_create_a_coding_job() {
    let _guard = STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, calls) = coding_stub().await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &base);
    let running = support::Running::start(&pg).await;

    let (status, published) = running
        .invoke("toolkits.publish", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the embedded toolkits: {published}");
    let agent = seed_executor(&pg, &seeded).await;
    let run = seed_coding_run(&pg, &seeded, agent).await;
    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            TOKEN,
            json!({
                "capability_agent_id": agent,
                "toolkit_key": "coding",
                "effect_ceiling": "write",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bind coding to the agent: {binding}");

    let body = json!({
        "kind": "check",
        "input": {
            "source": {
                "kind": "git",
                "url": "https://github.com/nonagenticai/template-rust-service",
                "ref": "main"
            }
        },
        "timeout_seconds": 120
    });
    let (status, created) = running
        .invoke(
            "tools.call",
            TOKEN,
            json!({"run_id": run, "tool": "coding.jobs_create", "input": body.clone()}),
            None,
            Some("tkbud-3-create"),
            None,
        )
        .await;
    assert_eq!(status, 200, "create through the broker: {created}");
    assert_eq!(output(&created)["id"], json!("job-budget-1"), "{created}");

    let bad = json!({
        "kind": "check",
        "input": {
            "source": {
                "kind": "git",
                "url": "https://github.com/nonagenticai/template-rust-service",
                "ref": "main"
            }
        },
        "timeout_seconds": 120,
        "nonsense_field": 1
    });
    let (status, refused) = running
        .invoke(
            "tools.call",
            TOKEN,
            json!({"run_id": run, "tool": "coding.jobs_create", "input": bad}),
            None,
            Some("tkbud-3-bad"),
            None,
        )
        .await;
    assert_eq!(status, 422, "an unknown member is refused: {refused}");
    assert!(
        refused.to_string().contains("nonsense_field"),
        "the refusal names the member: {refused}"
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "the refused call never reached the coding service"
    );

    running.shutdown().await;
}
