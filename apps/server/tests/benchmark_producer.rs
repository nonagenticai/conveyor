//! S18 step 1 — the `conveyor` arm's producer, end to end (P1–P4).
//!
//! The properties, each a way the producer could lie about what the arm measured:
//!
//! 1. **The workspace is the answer.** The conveyor arm ensures its case session, hands the model
//!    the snapshot's `allowed_actions` as tools (`@verify=EXECTOOLS-P4.1`), drives the one loop,
//!    and records the session's `git diff HEAD` — never a final text answer.
//! 2. **No patch is `no_attempt`, not a failure.** An empty workspace diff is withheld from the
//!    graded denominator; a session that cannot start is the same typed refusal.
//! 3. **A typed refusal is `no_attempt`, not a retried job.** A 4xx from the router records the
//!    case and returns `Ok`, so the worker does not re-run it for ever.
//! 4. **A transport fault is retryable.** A 5xx spends the attempt and returns a retryable
//!    `JobFailure` — the one class that may be retried.
//! 5. **A re-delivered job replays.** The second `produce()` buys no second model call and does
//!    not rewrite the case; a new attempt gets a new session name.
//!
//! One binary: `CONVEYOR_EXTERNAL_INFERENCE_URL` is process-global and the stub's call log is
//! asserted, so the tests serialise on a mutex.
//!
//! `cargo test -p conveyor-server --test benchmark_producer`.

use crate::common;

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{
    Json, Router,
    routing::{get, post},
};
use conveyor_domain::TenantId;
use conveyor_runner::session::ExecOut;
use conveyor_server::benchmark_producer::{SessionOps, produce, produce_with};
use conveyor_store as store;
use conveyor_store::benchmark::{NewRun, SeedDocument, SeedInstance};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// The three sandbox actions the fixture agent's snapshot pins (#1735 P3/P4).
const SANDBOX_ACTIONS: [&str; 3] = [
    "benchmark_sandbox.read_file",
    "benchmark_sandbox.edit_file",
    "benchmark_sandbox.run_tests",
];

/// The diffs the producer extracts from the fake session's `git diff HEAD`.
const WORKSPACE_DIFF: &str = "diff --git a/django/core.py b/django/core.py\n\
--- a/django/core.py\n\
+++ b/django/core.py\n\
@@ -1 +1 @@\n\
-a\n\
+b\n";

/// The patch the baseline stub answers with, in `git diff` format.
const DIFF: &str = WORKSPACE_DIFF;

/// The measured 2026-11-27 failure shape (#908): a three-line header over seven changed lines,
/// which no apply tool accepts.
const MALFORMED_DIFF: &str = "--- a/django/core.py\n\
+++ b/django/core.py\n\
@@ -1,3 +1,3 @@\n\
-a\n\
-b\n\
+a\n\
+b\n\
+c\n\
+d\n\
+e\n\
+f\n\
+g\n";

fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Serialises the tests: the stub and its call log are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Default)]
struct Stub {
    calls: Mutex<Vec<Value>>,
}

static STUB: OnceLock<Arc<Stub>> = OnceLock::new();
static STUB_BASE: OnceLock<String> = OnceLock::new();

/// The shared router stub's base URL, starting it on first use.
fn stub_base() -> &'static str {
    let _ = stub();
    STUB_BASE
        .get()
        .expect("the stub's base is set when it starts")
        .as_str()
}

/// Start the router stub once per process; tenants register their `llm_medium` row at it.
fn stub() -> &'static Arc<Stub> {
    STUB.get_or_init(|| {
        let stub = Arc::new(Stub::default());
        let state = stub.clone();
        let (ready, address) = std::sync::mpsc::channel();
        // A thread, not a `tokio::spawn`: `#[tokio::test]` drops its runtime when the test ends,
        // so a server spawned inside the first test is dead for the second.
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("the stub's runtime");
            runtime.block_on(async move {
                let app = Router::new()
                    .route("/api/chat/completions", post(answer))
                    .route("/{*path}", get(source))
                    .with_state(state);
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                    .await
                    .expect("bind the router stub");
                let address = listener.local_addr().expect("stub address");
                ready
                    .send(format!("http://{address}"))
                    .expect("publish the stub");
                axum::serve(listener, app).await.expect("serve the stub");
            });
        });
        let base = address.recv().expect("the stub's address");
        let _ = STUB_BASE.set(base.clone());
        // SAFETY: set once before the first invocation in this binary; the engine reads it per
        // call and nothing here changes it again.
        unsafe {
            std::env::set_var("BENCHMARK_SOURCE_BASE", &base);
        }
        stub
    })
}

/// The router's answer. The markers live in the problem statement — the only thing a test can
/// vary without touching process-global state.
///
/// A request that carries tools is a tool-using conversation: the first turn answers with one
/// `benchmark_sandbox.run_tests` call (P4.1's loop path), and the turn that sees a tool result
/// answers with a final text. A request without tools (the baseline, or a snapshot whose
/// `allowed_actions` is empty) answers directly.
async fn answer(
    State(stub): State<Arc<Stub>>,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    stub.calls.lock().expect("calls").push(body.clone());
    let text = body.to_string();
    if text.contains("BOOM") {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": {"message": "the router fell over"}})),
        );
    }
    if text.contains("REFUSE") {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": {"message": "the router refused the request"}})),
        );
    }
    let messages = body["messages"].as_array().cloned().unwrap_or_default();
    let has_tool_result = messages.iter().any(|message| message["role"] == "tool");
    let tool = body["tools"].as_array().and_then(|tools| {
        tools
            .iter()
            .find(|tool| tool["function"]["name"] == "benchmark_sandbox.run_tests")
            .or_else(|| tools.first())
    });
    if let Some(tool) = tool
        && !has_tool_result
    {
        let name = tool["function"]["name"]
            .as_str()
            .unwrap_or("benchmark_sandbox.run_tests");
        return (
            StatusCode::OK,
            Json(json!({
                "id": "chatcmpl-producer",
                "object": "chat.completion",
                "model": "test-model",
                "choices": [{
                    "index": 0,
                    "message": {
                        "role": "assistant",
                        "content": null,
                        "tool_calls": [{
                            "id": "call_bench_1",
                            "type": "function",
                            "function": {"name": name, "arguments": "{}"}
                        }]
                    },
                    "finish_reason": "tool_calls",
                }],
                "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15},
            })),
        );
    }
    let content = if text.contains("EMPTY") {
        ""
    } else if text.contains("MALFORMED") {
        MALFORMED_DIFF
    } else {
        DIFF
    };
    (
        StatusCode::OK,
        Json(json!({
            "id": "chatcmpl-producer",
            "object": "chat.completion",
            "model": "test-model",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": content},
                "finish_reason": "stop",
            }],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15},
        })),
    )
}

/// The baseline's source fetch, served from the stub.
async fn source(Path(path): Path<String>) -> (StatusCode, String) {
    if path.ends_with("django/core.py") {
        (StatusCode::OK, "SOURCE-MARKER\n".to_owned())
    } else if path.ends_with("django/big.py") {
        let mut big = String::from("HEAD-MARKER\n");
        big.push_str(&"a".repeat(40_000));
        big.push_str("\nMIDDLE-MARKER\n");
        big.push_str(&"b".repeat(40_000));
        big.push_str("\nTAIL-MARKER\n");
        (StatusCode::OK, big)
    } else if path.ends_with("django/utf8.py") {
        let mut utf8 = String::from("HEAD-MARKER\n"); // 12 bytes
        utf8.push_str(&"a".repeat(32_755)); // ends at byte 32,767
        utf8.push('é'); // occupies 32,767..32,769; cut at 32,768 is inside it
        utf8.push_str(&"b".repeat(10_000)); // ends at 42,769
        utf8.push('é'); // occupies 42,769..42,771
        utf8.push_str(&"c".repeat(32_754)); // tail start (len-32,768) lands at 42,770, inside the é
        utf8.push_str("\nTAIL-MARKER\n");
        (StatusCode::OK, utf8)
    } else {
        (StatusCode::NOT_FOUND, String::new())
    }
}

fn document(problem: &str) -> SeedDocument {
    document_with_files(problem, vec!["django/core.py".to_owned()])
}

fn document_with_files(problem: &str, files: Vec<String>) -> SeedDocument {
    document_with_instances(problem, files, 1)
}

/// `count` instances of one problem, named `repo__i-0`, `repo__i-1` and so on.
fn document_with_instances(problem: &str, files: Vec<String>, count: usize) -> SeedDocument {
    let mut document = one_instance_document(problem, files);
    let first = document.instances[0].clone();
    document.instances = (0..count)
        .map(|index| SeedInstance {
            instance_id: format!("repo__i-{index}"),
            ..first.clone()
        })
        .collect();
    document
}

fn one_instance_document(problem: &str, files: Vec<String>) -> SeedDocument {
    SeedDocument {
        schema: 1,
        slug: format!("producer-{}", Uuid::now_v7()),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "lock".to_owned(),
        seed_sha256: format!("seed-{}", Uuid::now_v7()),
        instances: vec![SeedInstance {
            instance_id: "repo__i-0".to_owned(),
            repo: "django/django".to_owned(),
            base_commit: "0".repeat(40),
            image: "registry.example.com:5000/swebench/repo@sha256:abc".to_owned(),
            problem_statement: problem.to_owned(),
            oracle_files: files,
            gold_patch: "GOLD-ANSWER-MUST-NOT-REACH-THE-MODEL".to_owned(),
            // A real test patch: the session applies it, and the producer derives the paths it
            // must reset to HEAD before the workspace diff (P4). Its content is admitted to the
            // session but never to a message.
            test_patch: concat!(
                "diff --git a/tests/test_core.py b/tests/test_core.py\n",
                "--- a/tests/test_core.py\n",
                "+++ b/tests/test_core.py\n",
                "@@ -1 +1 @@\n",
                "-TEST-ANSWER-MUST-NOT-REACH-THE-MODEL\n",
                "+fixed\n",
            )
            .to_owned(),
            fail_to_pass: vec!["tests/test_core.py::test_fix".to_owned()],
            pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
            // The P1.2 marker pair every golden eval script carries; the fixed test command is
            // extracted from between them.
            eval_script: "#!/bin/bash\n: '>>>>> Start Test Output'\npython -m pytest tests/test_core.py\n: '>>>>> End Test Output'\n"
                .to_owned(),
            parser: "parse_log_django".to_owned(),
        }],
    }
}

struct Fixture {
    tenant: TenantId,
    run_id: Uuid,
    case_id: Uuid,
    instance_id: String,
}

/// One tenant with one active member (the principal an agent run acts as), one active capability
/// agent (tool-less, and pinned to its own system-only recipe since SPEC_V2 §7.7 requires compiled
/// text for every call), one seeded suite and one `conveyor` run over its single instance.
async fn fixture(db: &common::TestDb, problem: &str) -> Fixture {
    fixture_with_files(db, problem, vec!["django/core.py".to_owned()]).await
}

async fn fixture_with_files(db: &common::TestDb, problem: &str, files: Vec<String>) -> Fixture {
    fixture_with_instances(db, problem, files, 1).await
}

/// [`fixture_with_files`] over `count` cases; the returned fixture names the first one.
async fn fixture_with_instances(
    db: &common::TestDb,
    problem: &str,
    files: Vec<String>,
    count: usize,
) -> Fixture {
    let slug = format!("producer-{}", Uuid::now_v7());
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
            .bind(&slug)
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    common::register_service_endpoint(db, tenant_id, "llm_medium", stub_base()).await;

    // An agent invocation acts as a real principal (CONTRACT §17): the loop resolves the tenant's
    // first active admin, so the fixture must have one.
    let actor: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (display_name) VALUES ('benchmark actor') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("actor");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(tenant_id)
        .bind(actor)
        .execute(&db.super_pool)
        .await
        .expect("the tenant's actor");

    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'bench', 'Bench', 'active') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    // 0035 makes a `process_agent` name its process; this arm measures a tool-less agent that
    // answers from the problem statement alone, so it is a `tool_agent`.
    // SPEC_V2 §7.7 (#697): an active executor must name a resolvable prompt; the fixture carries
    // its own so the arm does not depend on the tenant's catalogue.
    let (bench_prompt,): (Uuid,) = sqlx::query_as(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'bench_prompt', 1, 'active', 'Benchmark prompt') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the benchmark prompt");
    sqlx::query(
        "INSERT INTO prompt_section
             (tenant_id, prompt_id, position, source_kind, required, template)
         VALUES ($1, $2, 1, 'system', true, 'Answer the benchmark case.')",
    )
    .bind(tenant_id)
    .bind(bench_prompt)
    .execute(&mut *tx)
    .await
    .expect("the benchmark prompt section");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref,
              max_iterations, timeout_secs, allowed_actions)
         VALUES ($1, $2, 'bench-agent', 'tool_agent', 'active', 'test-model',
                 'bench_prompt@1', 8, 300, $3)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(capability)
    // The fixture agent carries the three sandbox actions (#1735 P3): the producer's tool
    // surface is this list projected through the registry. The column is `text[]`.
    .bind(SANDBOX_ACTIONS.map(str::to_owned).to_vec())
    .fetch_one(&mut *tx)
    .await
    .expect("capability agent");

    let (suite, _) = store::benchmark::seed_suite_tx(
        &mut tx,
        tenant,
        &document_with_instances(problem, files, count),
    )
    .await
    .expect("suite");
    let instance_ids: Vec<String> = (0..count).map(|index| format!("repo__i-{index}")).collect();
    let run = store::benchmark::create_run_tx(
        &mut tx,
        tenant,
        &NewRun {
            suite_id: suite.id,
            arm: "conveyor",
            subject_kind: "capability_agent",
            capability_agent_id: Some(agent),
            process_id: None,
            subject_version: Some(1),
            label: "producer-proof",
            // The run pins the configuration it measures (S18 §3); the producer executes the
            // snapshot, never the live row. `runs.rs` builds this snapshot in production; a
            // store-level test builds the same shape here.
            options: &json!({
                "agent_snapshot": {
                    "model_ref": "test-model",
                    "prompt_ref": null,
                    "allowed_actions": SANDBOX_ACTIONS,
                    "max_iterations": 8,
                    "timeout_secs": 300,
                    "version": 1,
                },
                // `benchmark_runs.start` records the ceiling; the spend gate refuses a run
                // without one.
                "limits": {"cost_budget_usd": 5.0},
            }),
            instance_ids: &instance_ids,
        },
    )
    .await
    .expect("run");
    let case_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM benchmark_case
          WHERE tenant_id = $1 AND benchmark_run_id = $2 AND instance_id = $3",
    )
    .bind(tenant_id)
    .bind(run.id)
    .bind("repo__i-0")
    .fetch_one(&mut *tx)
    .await
    .expect("case");
    tx.commit().await.expect("commit");

    Fixture {
        tenant,
        run_id: run.id,
        case_id,
        instance_id: "repo__i-0".to_owned(),
    }
}

fn payload(fixture: &Fixture) -> Value {
    json!({
        "run_id": fixture.run_id.to_string(),
        "instance_id": fixture.instance_id,
    })
}

/// A fake case session: records the producer's lifecycle calls and answers `git diff HEAD` with
/// a configured workspace diff, so the producer's flow is proved without a cluster.
struct FakeSession {
    events: Mutex<Vec<String>>,
    execs: Mutex<Vec<Vec<String>>>,
    ensure_names: Mutex<Vec<String>>,
    diff: Mutex<String>,
    ready: Mutex<Result<(), String>>,
}

impl FakeSession {
    fn new(diff: &str) -> Self {
        Self {
            events: Mutex::new(Vec::new()),
            execs: Mutex::new(Vec::new()),
            ensure_names: Mutex::new(Vec::new()),
            diff: Mutex::new(diff.to_owned()),
            ready: Mutex::new(Ok(())),
        }
    }

    fn events(&self) -> Vec<String> {
        self.events.lock().expect("events").clone()
    }

    fn execs(&self) -> Vec<Vec<String>> {
        self.execs.lock().expect("execs").clone()
    }

    fn ensure_names(&self) -> Vec<String> {
        self.ensure_names.lock().expect("ensure names").clone()
    }

    fn fail_ready(&self, reason: &str) {
        *self.ready.lock().expect("ready") = Err(reason.to_owned());
    }

    fn make_ready(&self) {
        *self.ready.lock().expect("ready") = Ok(());
    }
}

impl SessionOps for FakeSession {
    fn ensure<'a>(
        &'a self,
        run: Uuid,
        instance: &'a str,
        attempt: i32,
        _image: &'a str,
        _test_patch: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'a>> {
        Box::pin(async move {
            let name = format!(
                "swbs-fake-{}-{instance}-a{attempt}",
                &run.simple().to_string()[..12]
            );
            self.events
                .lock()
                .expect("events")
                .push(format!("ensure:{name}"));
            self.ensure_names
                .lock()
                .expect("ensure names")
                .push(name.clone());
            Ok(name)
        })
    }

    fn wait_ready<'a>(
        &'a self,
        job: &'a str,
        _timeout: Duration,
    ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        Box::pin(async move {
            self.events
                .lock()
                .expect("events")
                .push(format!("wait_ready:{job}"));
            self.ready.lock().expect("ready").clone()
        })
    }

    fn exec<'a>(
        &'a self,
        job: &'a str,
        argv: Vec<String>,
        _timeout: Duration,
        _cap: usize,
    ) -> Pin<Box<dyn Future<Output = Result<ExecOut, String>> + Send + 'a>> {
        Box::pin(async move {
            self.events
                .lock()
                .expect("events")
                .push(format!("exec:{job}:{}", argv.join(" ")));
            let is_diff = argv.join(" ") == "git diff HEAD";
            self.execs.lock().expect("execs").push(argv);
            Ok(ExecOut {
                stdout: if is_diff {
                    self.diff.lock().expect("diff").clone()
                } else {
                    String::new()
                },
                stderr: String::new(),
                exit_code: 0,
                timed_out: false,
            })
        })
    }

    fn delete<'a>(&'a self, job: &'a str) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            self.events
                .lock()
                .expect("events")
                .push(format!("delete:{job}"));
        })
    }
}

/// `(produce_status, patch, patch_sha256, attempts)`.
async fn case_row(
    db: &common::TestDb,
    fixture: &Fixture,
) -> (String, Option<String>, Option<String>, i32) {
    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    let row = sqlx::query_as(
        "SELECT produce_status, patch, patch_sha256, attempts
           FROM benchmark_case WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.case_id)
    .fetch_one(&mut *tx)
    .await
    .expect("case row");
    tx.commit().await.expect("commit");
    row
}

/// `(produce_status, patch, verdict, sandbox_ref, detail)` — the whole case row a verdict needs.
async fn verdict_row(
    db: &common::TestDb,
    fixture: &Fixture,
) -> (String, Option<String>, String, Option<String>, Value) {
    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    let row = sqlx::query_as(
        "SELECT produce_status, patch, verdict, sandbox_ref, detail
           FROM benchmark_case WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.case_id)
    .fetch_one(&mut *tx)
    .await
    .expect("case row");
    tx.commit().await.expect("commit");
    row
}

/// `(prompt_ref, run_id, caller_kind)` of the tenant's most recent model call.
async fn inference_row(
    db: &common::TestDb,
    fixture: &Fixture,
) -> (Option<String>, Option<Uuid>, String) {
    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    let row = sqlx::query_as(
        "SELECT prompt_ref, run_id, caller_kind FROM inference_call
          WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(fixture.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("inference call");
    tx.commit().await.expect("commit");
    row
}

/// `@verify=EXECTOOLS-P4.1` — the snapshot's allowed actions are the model's tool surface, the
/// trusted case id rides the step input, and the workspace diff (not the final text) is recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_snapshot_allowed_actions_are_the_model_tool_surface_and_the_workspace_is_the_patch() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "The ordering endpoint returns the wrong total.").await;
    let ops = FakeSession::new(WORKSPACE_DIFF);
    let before = stub.calls.lock().expect("calls").len();

    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("produce");

    // The loop ran: the stub answered a tool call, then the final answer after the tool result.
    let calls = stub.calls.lock().expect("calls").clone();
    assert_eq!(
        calls.len(),
        before + 2,
        "one tool call and one final answer: {:#?}",
        &calls[before..]
    );
    let request = &calls[before];
    assert_eq!(request["model"], json!("test-model"));

    // The request's tools are exactly the snapshot's allowed_actions, with the registry schemas.
    let tools = request["tools"].as_array().expect("the tool surface");
    assert_eq!(
        tools.len(),
        SANDBOX_ACTIONS.len(),
        "one tool per allowed action: {tools:#?}"
    );
    for (tool, name) in tools.iter().zip(SANDBOX_ACTIONS) {
        assert_eq!(tool["type"], json!("function"));
        assert_eq!(tool["function"]["name"], json!(name));
        let schema = conveyor_actions::registry::registry()
            .get(name)
            .unwrap_or_else(|| panic!("{name} must be registered"))
            .input_schema();
        assert_eq!(
            tool["function"]["parameters"], schema,
            "the tool carries the registry's own input schema: {tool:#?}"
        );
        assert!(
            schema["properties"].is_object() || schema.get("properties").is_none(),
            "the schema is a real projection, not an empty stub: {schema}"
        );
        // The model cannot name the case: the tool inputs are closed and carry no case field.
        assert!(
            schema.to_string().find("benchmark_case_id").is_none()
                && schema.to_string().find("case_id").is_none(),
            "a tool schema must not carry a case id: {schema}"
        );
    }
    // The trusted case id and the tool-call cap ride the producer's step input, not the model
    // wire: `benchmark_producer`'s unit test `the_session_step_input_carries_the_trusted_case_
    // and_the_tool_cap` pins them, and the loop records the case id on every tool invocation's
    // usage context. What the wire must prove is that the model cannot name a case itself.
    for tool in tools {
        assert!(
            tool["function"]["parameters"]
                .to_string()
                .find("case")
                .is_none(),
            "a tool schema must not carry a case field: {tool:#?}"
        );
    }

    // The patch is the workspace: the producer resets the test-patch paths, stages untracked
    // files and diffs HEAD through the session.
    let execs = ops.execs();
    assert!(
        execs.iter().any(|argv| {
            argv.len() > 4
                && argv[0] == "git"
                && argv[1] == "checkout"
                && argv[2] == "HEAD"
                && argv[3] == "--"
        }),
        "the test-patch paths are reset before the diff: {execs:#?}"
    );
    assert!(
        execs
            .iter()
            .any(|argv| argv == &["git".to_owned(), "diff".to_owned(), "HEAD".to_owned()]),
        "the patch is git diff HEAD: {execs:#?}"
    );

    // The message carries the instruction, the problem and the oracle file PATHS — not the
    // source contents, and none of the answer key.
    let text = request.to_string();
    assert!(
        text.contains("wrong total"),
        "the problem statement must reach the model: {text}"
    );
    assert!(
        text.contains("/testbed") && text.contains("django/core.py"),
        "the agent is told where to work and which paths are expected: {text}"
    );
    assert!(
        !text.contains("GOLD-ANSWER"),
        "the gold patch must never reach the model: {text}"
    );
    assert!(
        !text.contains("TEST-ANSWER"),
        "the test-patch content must never reach the model: {text}"
    );
    assert!(
        !text.contains("test_fix") && !text.contains("test_keep"),
        "FAIL_TO_PASS and PASS_TO_PASS must never reach the conveyor arm: {text}"
    );

    // The session lifecycle: exactly one ensure, one wait_ready, one delete.
    let events = ops.events();
    assert_eq!(
        events
            .iter()
            .filter(|event| event.starts_with("ensure:"))
            .count(),
        1,
        "one session per attempt: {events:?}"
    );
    assert_eq!(
        events
            .iter()
            .filter(|event| event.starts_with("wait_ready:"))
            .count(),
        1,
        "{events:?}"
    );
    assert_eq!(
        events
            .iter()
            .filter(|event| event.starts_with("delete:"))
            .count(),
        1,
        "the session is deleted on the success path: {events:?}"
    );
    let ensure = ops.ensure_names();
    assert!(
        ensure[0].ends_with("-a1"),
        "the first attempt's session name carries the attempt: {ensure:?}"
    );

    // The patch is the fake session's diff, not the model's final text.
    let (status, patch, sha, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "ok");
    assert_eq!(patch.as_deref(), Some(WORKSPACE_DIFF));
    assert_eq!(sha.as_deref(), Some(sha256_hex(WORKSPACE_DIFF).as_str()));
    assert_eq!(attempts, 1);
    let session_ref: Option<String> = sqlx::query_scalar(
        "SELECT session_ref FROM benchmark_case WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.case_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("session ref");
    assert!(
        session_ref.is_none(),
        "the binding is cleared on the success path: {session_ref:?}"
    );

    let (_prompt_ref, run_id, caller_kind) = inference_row(&db, &fixture).await;
    assert_eq!(
        run_id,
        Some(fixture.run_id),
        "the benchmark run is the correlation id on the ledger row"
    );
    assert_eq!(caller_kind, "agent_run");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_empty_workspace_is_no_attempt_not_a_model_failure() {
    let _serial = SERIAL.lock().await;
    let _stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "EMPTY: the agent has nothing to say.").await;
    let ops = FakeSession::new("");

    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("produce");

    let (status, patch, sha, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "no_attempt", "no patch is withheld, never graded");
    assert!(patch.is_none());
    assert!(sha.is_none());
    assert_eq!(attempts, 1);
}

/// `@verify=SESSRETRY.1` (conveyor#1942 P2): a session that is not ready within the timeout is a
/// retryable job failure — attempt 1 writes no case outcome and deletes its session; a re-delivery
/// that finds the session ready produces and records the patch.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn session_not_ready_is_retryable() {
    let _serial = SERIAL.lock().await;
    let _stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "The session is not ready yet.").await;
    let ops = FakeSession::new(WORKSPACE_DIFF);
    ops.fail_ready("CONVEYOR_SESSION_TEST_PATCH_FAIL");

    // Attempt 1: the session never becomes ready — a retryable failure, never a withheld case.
    let failure = produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect_err("an unready session must retry the job");
    assert!(
        !failure.permanent,
        "an unready session is retryable, never a dead-letter"
    );

    let (status, patch, _, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "pending", "an unready session writes no outcome");
    assert!(patch.is_none());
    assert_eq!(
        attempts, 1,
        "the attempt was spent before the session started"
    );
    assert!(
        ops.events()
            .iter()
            .any(|event| event.starts_with("delete:")),
        "the session is deleted on the error path"
    );

    // The worker's re-delivery: the session starts ready this time and needs no new code path.
    ops.make_ready();
    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("a ready re-delivery produces the patch");

    let (status, patch, _, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "ok");
    assert_eq!(patch.as_deref(), Some(WORKSPACE_DIFF));
    assert_eq!(attempts, 2, "the retry spends its own attempt");
    let names = ops.ensure_names();
    assert_eq!(names.len(), 2, "each attempt ensures its own session");
    assert_ne!(names[0], names[1], "the session name is attempt-scoped");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_malformed_diff_is_withheld_without_a_sandbox_job() {
    let _serial = SERIAL.lock().await;
    let _stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(
        &db,
        "MALFORMED: the ordering endpoint returns the wrong total.",
    )
    .await;
    let ops = FakeSession::new(MALFORMED_DIFF);

    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("produce");

    let (status, patch, verdict, sandbox_ref, detail) = verdict_row(&db, &fixture).await;
    assert_eq!(
        status, "ok",
        "the workspace answered; the patch exists and is stored"
    );
    assert!(
        patch.is_some_and(|patch| patch.contains("@@ -1,3 +1,3 @@")),
        "the malformed patch is kept as evidence"
    );
    assert_eq!(
        verdict, "apply_failed",
        "the class the grader would have written; no count changes"
    );
    assert!(
        sandbox_ref.is_none(),
        "a shape that cannot apply spends no sandbox Job"
    );
    assert_eq!(
        detail["reason"], "the produced patch is not a valid unified diff",
        "the reason separates a malformed diff from a base/patch mismatch"
    );
    assert!(
        detail["shape"]
            .as_str()
            .unwrap_or_default()
            .contains("declares -3 +3"),
        "the detail names the header's counts: {detail}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_typed_refusal_is_no_attempt_not_a_retried_job() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "REFUSE: the router will not answer.").await;
    let ops = FakeSession::new(WORKSPACE_DIFF);
    let before = stub.calls.lock().expect("calls").len();

    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("a typed refusal finishes the job");

    let after = stub.calls.lock().expect("calls").len();
    assert_eq!(after, before + 1, "the refusal still reached the router");
    let (status, patch, _, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "no_attempt");
    assert!(patch.is_none());
    assert_eq!(attempts, 1);
    assert!(
        ops.events()
            .iter()
            .any(|event| event.starts_with("delete:")),
        "the session is deleted on the refusal path"
    );
}

/// `@verify=S18-RQ08.3` — a benchmark run that has spent its budget buys no further model call:
/// the next case is refused before the router is reached and records why, and every call already
/// made has a priced ledger row.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_benchmark_run_stops_at_its_spend_budget() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let first = fixture_with_instances(
        &db,
        "Two cases share one budget.",
        vec!["django/core.py".to_owned()],
        2,
    )
    .await;
    // The stub reports 10 prompt tokens per call, so one call costs 5 USD at this price.
    sqlx::query(
        "INSERT INTO commercial_price (model, equivalent, input_usd_per_1m, output_usd_per_1m, source)
         VALUES ('test-model', 'budget proof', 500000, 0, 'S18-RQ08.3 fixture')",
    )
    .execute(&db.super_pool)
    .await
    .expect("price the stub's model");
    let mut tx = store::begin_scoped(&db.runtime, first.tenant)
        .await
        .expect("scoped");
    // The first case's two calls cost 10 USD: the second starts under the ceiling and crosses it.
    sqlx::query(
        "UPDATE benchmark_run
            SET options = jsonb_set(options, '{limits,cost_budget_usd}', '8'::jsonb)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(first.tenant.as_uuid())
    .bind(first.run_id)
    .execute(&mut *tx)
    .await
    .expect("declare the run's budget");
    let second_case: Uuid = sqlx::query_scalar(
        "SELECT id FROM benchmark_case
          WHERE tenant_id = $1 AND benchmark_run_id = $2 AND instance_id = 'repo__i-1'",
    )
    .bind(first.tenant.as_uuid())
    .bind(first.run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the second case");
    tx.commit().await.expect("commit");
    let second = Fixture {
        tenant: first.tenant,
        run_id: first.run_id,
        case_id: second_case,
        instance_id: "repo__i-1".to_owned(),
    };
    let ops = FakeSession::new(WORKSPACE_DIFF);
    let before = stub.calls.lock().expect("calls").len();

    produce_with(
        &db.runtime,
        first.tenant,
        "conveyor",
        &payload(&first),
        &ops,
    )
    .await
    .expect("the first case is inside the budget");
    let after_first = stub.calls.lock().expect("calls").len();
    assert_eq!(after_first, before + 2, "one tool call, one final answer");
    assert_eq!(case_row(&db, &first).await.0, "ok");

    produce_with(
        &db.runtime,
        second.tenant,
        "conveyor",
        &payload(&second),
        &ops,
    )
    .await
    .expect("a budget refusal finishes the job");
    assert_eq!(
        stub.calls.lock().expect("calls").len(),
        after_first,
        "the refused call never reached the router"
    );
    let (status, patch, _, _) = case_row(&db, &second).await;
    assert_eq!(status, "no_attempt");
    assert!(patch.is_none());

    let mut tx = store::begin_scoped(&db.runtime, first.tenant)
        .await
        .expect("scoped");
    let note: Option<String> = sqlx::query_scalar(
        "SELECT produce_note FROM benchmark_case WHERE tenant_id = $1 AND id = $2",
    )
    .bind(second.tenant.as_uuid())
    .bind(second.case_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the case's note");
    let note = note.expect("the refusal is recorded on the case");
    assert!(
        note.contains("has spent") && note.contains("spend budget"),
        "the case records the budget refusal: {note}"
    );
    let ledger: (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(p.model)
           FROM inference_call ic
           LEFT JOIN commercial_price p ON p.model = coalesce(ic.served_model, ic.model)
          WHERE ic.tenant_id = $1 AND ic.run_id = $2",
    )
    .bind(first.tenant.as_uuid())
    .bind(first.run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the run's ledger");
    tx.commit().await.expect("commit");
    assert_eq!(ledger, (2, 2), "both calls are ledgered and priced");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_transport_fault_is_retryable_and_spends_the_attempt() {
    let _serial = SERIAL.lock().await;
    let _stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "BOOM: the router falls over.").await;
    let ops = FakeSession::new(WORKSPACE_DIFF);

    let failure = produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect_err("a 5xx must retry the job");
    assert!(
        !failure.permanent,
        "an outage is retryable, never a dead-letter"
    );

    let (status, patch, _, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "pending", "a transport fault writes no outcome");
    assert!(patch.is_none());
    assert_eq!(attempts, 1, "the attempt was spent before the call");
    assert!(
        ops.events()
            .iter()
            .any(|event| event.starts_with("delete:")),
        "the session is deleted on the error path"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_redelivered_job_replays_and_buys_no_second_call() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "The same case, delivered twice.").await;
    let ops = FakeSession::new(WORKSPACE_DIFF);

    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("first delivery");
    let after_first = stub.calls.lock().expect("calls").len();

    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("re-delivery");

    let after_second = stub.calls.lock().expect("calls").len();
    assert_eq!(
        after_second, after_first,
        "the idempotency key replays the model call"
    );
    let (status, patch, _, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "ok");
    assert_eq!(patch.as_deref(), Some(WORKSPACE_DIFF));
    assert_eq!(
        attempts, 1,
        "a re-delivered job does not spend a second attempt"
    );
    assert_eq!(
        ops.ensure_names().len(),
        1,
        "a re-delivered job ensures no second session"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_redelivery_with_a_new_attempt_gets_a_new_session() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "A re-opened case is produced again.").await;
    let ops = FakeSession::new(WORKSPACE_DIFF);

    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("attempt one");
    let after_first = stub.calls.lock().expect("calls").len();
    // A dead producer leaves its case pending with the attempt spent (the measured 2026-11-28
    // shape); the next delivery is a new attempt and must not reuse the dead session.
    sqlx::query(
        "UPDATE benchmark_case
            SET produce_status = 'pending', patch = NULL, patch_sha256 = NULL, session_ref = NULL
          WHERE id = $1",
    )
    .bind(fixture.case_id)
    .execute(&db.super_pool)
    .await
    .expect("re-open the case");

    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("attempt two");
    let after_second = stub.calls.lock().expect("calls").len();
    assert!(
        after_second > after_first,
        "a new attempt buys its own model calls, never an earlier attempt's replay: \
         {after_first} -> {after_second}"
    );

    let names = ops.ensure_names();
    assert_eq!(names.len(), 2, "a second attempt ensures its own session");
    assert_ne!(names[0], names[1], "the session name is attempt-scoped");
    assert!(
        names[0].ends_with("-a1") && names[1].ends_with("-a2"),
        "the P2 name carries the attempt: {names:?}"
    );
    let (status, _, _, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "ok");
    assert_eq!(attempts, 2);
}

/// A key held by a call that has not settled is a WAIT, not a refusal (#900).
///
/// The measured production case: a deploy SIGKILLed the worker mid-`inference.chat`, the claim was
/// never released, and the producer wrote a terminal `no_attempt` — three of twelve pipeline cases.
/// The same input must now come back after the claim's own lifetime; only the same key naming a
/// DIFFERENT input (which no retry can satisfy) stays terminal.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_held_key_defers_and_a_reused_key_still_refuses() {
    let _serial = SERIAL.lock().await;
    let _stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "The ordering endpoint returns the wrong total.").await;
    let ops = FakeSession::new(WORKSPACE_DIFF);

    // One real production writes the claim with the hash the engine computes for this input.
    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("the first production");
    assert_eq!(
        case_row(&db, &fixture).await.3,
        1,
        "the first production spent one attempt"
    );
    let key = format!("benchmark.produce:{}:a1:turn1", fixture.case_id);

    // Re-open the row as an unsettled claim — exactly what a holder killed mid-call leaves — and
    // put the case back to pending with its attempts refunded (this delivery is attempt one of a
    // fresh produce).
    sqlx::query(
        "UPDATE idempotency_key
            SET status_code = NULL, response = NULL, expires_at = now() + interval '5 minutes'
          WHERE key = $1",
    )
    .bind(&key)
    .execute(&db.super_pool)
    .await
    .expect("re-open the claim");
    sqlx::query(
        "UPDATE benchmark_case
            SET produce_status = 'pending', patch = NULL, patch_sha256 = NULL,
                session_ref = NULL, attempts = 0
          WHERE id = $1",
    )
    .bind(fixture.case_id)
    .execute(&db.super_pool)
    .await
    .expect("re-open the case");

    let failure = produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect_err("a held key writes no outcome");
    assert!(
        failure.deferred,
        "the job comes back on the SAME attempt, not as a retry: {failure}"
    );
    assert!(
        failure.retry_after >= std::time::Duration::from_secs(1),
        "the wait is the claim's own remaining life: {:?}",
        failure.retry_after
    );
    let (status, patch, _, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "pending", "a wait invents no outcome");
    assert!(patch.is_none());
    assert_eq!(
        attempts, 0,
        "a wait returns the attempt it spent; only a real produce keeps it"
    );

    // The same key naming a DIFFERENT input is a client bug: no retry can satisfy it. It answers
    // the same 409 slug, so it must be pinned to the terminal arm.
    sqlx::query(
        "UPDATE idempotency_key SET request_hash = 'fnv1a64:0000000000000000' WHERE key = $1",
    )
    .bind(&key)
    .execute(&db.super_pool)
    .await
    .expect("rehash the claim");
    sqlx::query(
        "UPDATE benchmark_case
            SET produce_status = 'pending', patch = NULL, patch_sha256 = NULL,
                session_ref = NULL, attempts = 0
          WHERE id = $1",
    )
    .bind(fixture.case_id)
    .execute(&db.super_pool)
    .await
    .expect("re-open the case");

    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("a different-input conflict finishes the job");
    let (status, patch, _, attempts) = case_row(&db, &fixture).await;
    assert_eq!(
        status, "no_attempt",
        "the reused key is recorded, never retried"
    );
    assert!(patch.is_none());
    assert_eq!(attempts, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_edit_to_the_agent_row_cannot_change_a_started_run() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "The pinned configuration must win.").await;
    let ops = FakeSession::new(WORKSPACE_DIFF);

    // The run carries the configuration it was started with; the live row is then edited to a
    // different model and tool surface, which must not reach the loop.
    let snapshot = json!({
        "model_ref": "test-model",
        "prompt_ref": null,
        "allowed_actions": SANDBOX_ACTIONS,
        "max_iterations": 8,
        "timeout_secs": 300,
        "version": 1,
    });
    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    sqlx::query(
        "UPDATE benchmark_run
            SET options = jsonb_set(options, '{agent_snapshot}', $3::jsonb)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .bind(snapshot.to_string())
    .execute(&mut *tx)
    .await
    .expect("pin the run");
    sqlx::query(
        "UPDATE capability_agent
            SET model_ref = 'edited-model', max_iterations = 1,
                allowed_actions = ARRAY['benchmark_sandbox.read_file']
          WHERE tenant_id = $1
            AND id = (SELECT capability_agent_id FROM benchmark_run
                       WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .execute(&mut *tx)
    .await
    .expect("edit the live agent");
    tx.commit().await.expect("commit");
    let stored: Value =
        sqlx::query_scalar("SELECT options FROM benchmark_run WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(fixture.run_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the stored options");
    assert_eq!(
        stored["agent_snapshot"]["model_ref"],
        json!("test-model"),
        "the fixture pinned the snapshot: {stored}"
    );

    let before = stub.calls.lock().expect("calls").len();
    produce_with(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &payload(&fixture),
        &ops,
    )
    .await
    .expect("produce");

    let calls = stub.calls.lock().expect("calls").clone();
    assert_eq!(
        calls.len(),
        before + 2,
        "one tool call and one final answer"
    );
    assert_eq!(
        calls[before]["model"],
        json!("test-model"),
        "the pinned model, never the edited live row: {}",
        calls[before]
    );
    // @verify=EXECTOOLS-P4.1 — a mid-run edit to the agent row does not change the tool surface.
    let tools = calls[before]["tools"].as_array().expect("tools");
    let names: Vec<&str> = tools
        .iter()
        .filter_map(|tool| tool["function"]["name"].as_str())
        .collect();
    assert_eq!(
        names, SANDBOX_ACTIONS,
        "the snapshot's actions, never the edited row's: {tools:#?}"
    );
}

struct ProcessFixture {
    tenant: TenantId,
    run_id: Uuid,
    case_id: Uuid,
    instance_id: String,
    process_id: Uuid,
    problem: String,
}

/// One tenant with the published `swebench-fix` process (its capability, its process agent and
/// one agent step), the `benchmark` card type, one seeded suite and one `process`-subject
/// benchmark run. `agent_status` is the process agent's status, so a test can make the process
/// unready without touching anything else.
async fn process_fixture(db: &common::TestDb, problem: &str, agent_status: &str) -> ProcessFixture {
    let slug = format!("producer-{}", Uuid::now_v7());
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
            .bind(&slug)
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    common::register_service_endpoint(db, tenant_id, "llm_medium", stub_base()).await;
    let actor: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (display_name) VALUES ('benchmark actor') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("actor");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(tenant_id)
        .bind(actor)
        .execute(&db.super_pool)
        .await
        .expect("the tenant's actor");

    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'development', 'Development', 'active') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    // 0035 makes a `process_agent` name its process. SPEC_V2 §7.7 (#697): it must also name a
    // resolvable prompt; the fixture carries its own.
    let (fix_prompt,): (Uuid,) = sqlx::query_as(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'swebench_prompt', 1, 'active', 'SWE-bench prompt') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the process prompt");
    sqlx::query(
        "INSERT INTO prompt_section
             (tenant_id, prompt_id, position, source_kind, required, template)
         VALUES ($1, $2, 1, 'system', true, 'Fix the benchmark case.')",
    )
    .bind(tenant_id)
    .bind(fix_prompt)
    .execute(&mut *tx)
    .await
    .expect("the process prompt section");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, process_key, status, model_ref, prompt_ref,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'swebench-fix', 'process_agent', 'swebench-fix', $3, 'test-model',
                 'swebench_prompt@1', 12, 300)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(capability)
    .bind(agent_status)
    .fetch_one(&mut *tx)
    .await
    .expect("process agent");
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process
             (tenant_id, key, title, status, version, capability_id, outputs)
         VALUES ($1, 'swebench-fix', 'SWE-bench fix', 'published', 1, $2, $3::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(capability)
    // P3a's seed: the process declares its answer as `patch`, which `runs.get` composes from
    // the terminal agent step's `output.output`.
    .bind(json!(["patch"]).to_string())
    .fetch_one(&mut *tx)
    .await
    .expect("the published swebench-fix process");
    sqlx::query(
        "INSERT INTO process_step
             (tenant_id, process_id, position, action, input_template, kind, actor,
              process_agent_id, on_result, max_attempts)
         VALUES ($1, $2, 1, 'agent.run', '{\"function\":\"fix\"}'::jsonb, 'agent',
                 'process_agent', $3, 'fail', 1)",
    )
    .bind(tenant_id)
    .bind(process)
    .bind(agent)
    .execute(&mut *tx)
    .await
    .expect("the process's one agent step");
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label, definition)
         VALUES ($1, 'benchmark', 'Benchmark', '{}'::jsonb)",
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await
    .expect("the benchmark card type");

    let (suite, _) = store::benchmark::seed_suite_tx(&mut tx, tenant, &document(problem))
        .await
        .expect("suite");
    let instance_ids = vec!["repo__i-0".to_owned()];
    let run = store::benchmark::create_run_tx(
        &mut tx,
        tenant,
        &NewRun {
            suite_id: suite.id,
            arm: "conveyor",
            subject_kind: "process",
            capability_agent_id: None,
            process_id: Some(process),
            subject_version: Some(1),
            label: "process-proof",
            options: &json!({}),
            instance_ids: &instance_ids,
        },
    )
    .await
    .expect("run");
    let case_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM benchmark_case
          WHERE tenant_id = $1 AND benchmark_run_id = $2 AND instance_id = $3",
    )
    .bind(tenant_id)
    .bind(run.id)
    .bind("repo__i-0")
    .fetch_one(&mut *tx)
    .await
    .expect("case");
    tx.commit().await.expect("commit");

    ProcessFixture {
        tenant,
        run_id: run.id,
        case_id,
        instance_id: "repo__i-0".to_owned(),
        process_id: process,
        problem: problem.to_owned(),
    }
}

fn process_payload(fixture: &ProcessFixture) -> Value {
    json!({
        "run_id": fixture.run_id.to_string(),
        "instance_id": fixture.instance_id,
    })
}

/// `(produce_status, patch, patch_sha256, attempts)` of a process fixture's case.
async fn process_case_row(
    db: &common::TestDb,
    fixture: &ProcessFixture,
) -> (String, Option<String>, Option<String>, i32) {
    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    let row = sqlx::query_as(
        "SELECT produce_status, patch, patch_sha256, attempts
           FROM benchmark_case WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.case_id)
    .fetch_one(&mut *tx)
    .await
    .expect("case row");
    tx.commit().await.expect("commit");
    row
}

/// Drive the started process run terminal, with one terminal agent answer.
///
/// The start tick materialised the process's one step; this is the executor's terminal write
/// (`succeeded` + the action's output document), then the run's own terminal state.
async fn finish_process(
    db: &common::TestDb,
    fixture: &ProcessFixture,
    output: Value,
    status: &str,
) {
    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    let root_run_id: Uuid = sqlx::query_scalar(
        "SELECT r.id FROM run r
           JOIN card c ON c.tenant_id = r.tenant_id AND c.id = r.card_id
          WHERE r.tenant_id = $1 AND c.meta->>'instance_id' = $2
            AND r.parent_run_id IS NULL",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.instance_id.as_str())
    .fetch_one(&mut *tx)
    .await
    .expect("the started process run");
    sqlx::query(
        "UPDATE run_step
            SET status = 'succeeded', output = $3::jsonb, finished_at = now()
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(root_run_id)
    .bind(output.to_string())
    .execute(&mut *tx)
    .await
    .expect("the terminal step");
    sqlx::query("UPDATE run SET status = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(root_run_id)
        .bind(status)
        .execute(&mut *tx)
        .await
        .expect("the terminal run");
    tx.commit().await.expect("commit");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_process_arm_starts_the_pinned_process_on_the_case_card_and_waits() {
    let _serial = SERIAL.lock().await;
    let db = common::TestDb::fresh().await;
    let fixture = process_fixture(
        &db,
        "The ordering endpoint returns the wrong total.",
        "active",
    )
    .await;
    let input = process_payload(&fixture);

    produce(&db.runtime, fixture.tenant, "conveyor", &input)
        .await
        .expect("the start tick");

    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    // The host is the run's own project/board/list, keyed by the run id, marked as test
    // residue so the public programme never counts it (#1705).
    let (project, project_meta): (Uuid, Value) =
        sqlx::query_as("SELECT id, meta FROM project WHERE tenant_id = $1 AND key = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(format!("benchmark-{}", fixture.run_id))
            .fetch_one(&mut *tx)
            .await
            .expect("the host project");
    // @verify=benchmark-host-marked — the producer's host project is test residue (#1705).
    assert_eq!(
        project_meta["test_row"],
        json!(true),
        "the host project is test residue, not programme work"
    );
    let board: Uuid =
        sqlx::query_scalar("SELECT id FROM board WHERE tenant_id = $1 AND project_id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(project)
            .fetch_one(&mut *tx)
            .await
            .expect("the host board");
    let (card_id, code, name, description, meta): (Uuid, String, String, String, Value) =
        sqlx::query_as(
            "SELECT c.id, t.code, c.name, c.description, c.meta
               FROM card c
               JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
              WHERE c.tenant_id = $1 AND c.board_id = $2
              ORDER BY c.position, c.id",
        )
        .bind(fixture.tenant.as_uuid())
        .bind(board)
        .fetch_one(&mut *tx)
        .await
        .expect("the case card");
    assert_eq!(code, "benchmark", "the process arm's card type is P3a's");
    assert_eq!(name, fixture.instance_id);
    assert_eq!(
        description, fixture.problem,
        "the problem statement is the model's material"
    );
    assert_eq!(meta["instance_id"], json!(fixture.instance_id));
    assert_eq!(meta["base_commit"], json!("0".repeat(40)));
    assert!(
        !meta.to_string().contains("GOLD-ANSWER"),
        "the answer key must never reach the card: {meta}"
    );
    let (status, process_id, process_version, inputs): (String, Uuid, i64, Value) = sqlx::query_as(
        "SELECT status, process_id, process_version, inputs FROM run
              WHERE tenant_id = $1 AND card_id = $2 AND parent_run_id IS NULL",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(card_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the process run");
    assert_eq!(
        process_id, fixture.process_id,
        "the run pins the process the benchmark run measured"
    );
    assert_eq!(
        process_version, 1,
        "the pinned version is the published one"
    );
    // @verify=BP-P1.1 — the case's spend ceiling travels on the started run; the spend gate
    // refuses an unbudgeted model-calling run before its first call (measured 2026-12-06).
    assert_eq!(
        inputs["limits"]["cost_budget_usd"].as_f64(),
        Some(5.0),
        "the process run declares its spend budget; the spend gate refuses an unbudgeted \
         model-calling run before its first call"
    );
    assert_eq!(status, "running");
    tx.commit().await.expect("commit");

    let (produce_status, _, _, attempts) = process_case_row(&db, &fixture).await;
    assert_eq!(
        produce_status, "pending",
        "a live process is not collected yet; P3d reads the run's typed output on its terminal tick"
    );
    assert_eq!(attempts, 1, "the start tick is the one attempt");

    // A second tick is a WAIT: the live process starts nothing and spends nothing.
    produce(&db.runtime, fixture.tenant, "conveyor", &input)
        .await
        .expect("the wait tick");
    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    let cards: i64 =
        sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1 AND board_id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(board)
            .fetch_one(&mut *tx)
            .await
            .expect("cards");
    let runs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND card_id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(card_id)
            .fetch_one(&mut *tx)
            .await
            .expect("runs");
    tx.commit().await.expect("commit");
    assert_eq!(cards, 1, "one case is one card");
    assert_eq!(runs, 1, "one case is one process run");
    let (_, _, _, attempts) = process_case_row(&db, &fixture).await;
    assert_eq!(attempts, 1, "waiting spends no producer attempt");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_not_ready_process_is_no_attempt_not_a_retried_job() {
    let _serial = SERIAL.lock().await;
    let db = common::TestDb::fresh().await;
    let fixture = process_fixture(&db, "The process cannot start.", "retired").await;

    produce(
        &db.runtime,
        fixture.tenant,
        "conveyor",
        &process_payload(&fixture),
    )
    .await
    .expect("a typed refusal finishes the job");

    let (produce_status, _, _, attempts) = process_case_row(&db, &fixture).await;
    assert_eq!(
        produce_status, "no_attempt",
        "an unready binding is withheld, never graded"
    );
    assert_eq!(
        attempts, 1,
        "the start attempt was spent before the refusal"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_process_arm_collects_the_typed_patch_once() {
    let _serial = SERIAL.lock().await;
    let db = common::TestDb::fresh().await;
    let fixture =
        process_fixture(&db, "The terminal process's answer is the case.", "active").await;
    let input = process_payload(&fixture);

    produce(&db.runtime, fixture.tenant, "conveyor", &input)
        .await
        .expect("the start tick");
    // The process ran to a terminal success with one agent answer. P3b composes the declared
    // `patch` from that step's `output.output`; P3d must read exactly that.
    finish_process(&db, &fixture, json!({ "output": DIFF.trim() }), "succeeded").await;

    produce(&db.runtime, fixture.tenant, "conveyor", &input)
        .await
        .expect("the collect tick");

    let (status, patch, sha, attempts) = process_case_row(&db, &fixture).await;
    assert_eq!(status, "ok", "the typed output becomes the case's patch");
    assert_eq!(patch.as_deref(), Some(DIFF.trim()));
    let expected = sha256_hex(DIFF.trim());
    assert_eq!(sha.as_deref(), Some(expected.as_str()));
    assert_eq!(attempts, 1, "collecting the typed output spends no attempt");

    // A re-delivered collector writes nothing, spends nothing and starts no second process.
    produce(&db.runtime, fixture.tenant, "conveyor", &input)
        .await
        .expect("the re-delivered collect tick");
    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    let runs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run r
           JOIN card c ON c.tenant_id = r.tenant_id AND c.id = r.card_id
          WHERE r.tenant_id = $1 AND c.meta->>'instance_id' = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.instance_id.as_str())
    .fetch_one(&mut *tx)
    .await
    .expect("runs");
    tx.commit().await.expect("commit");
    assert_eq!(runs, 1, "one case is one process run, never a second");
    let (status, _, _, attempts) = process_case_row(&db, &fixture).await;
    assert_eq!(status, "ok");
    assert_eq!(attempts, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_terminal_process_without_a_patch_is_no_attempt_not_invented() {
    let _serial = SERIAL.lock().await;
    let db = common::TestDb::fresh().await;
    let fixture = process_fixture(&db, "The terminal process stores no answer.", "active").await;
    let input = process_payload(&fixture);

    produce(&db.runtime, fixture.tenant, "conveyor", &input)
        .await
        .expect("the start tick");
    // The process declares `patch`, but its terminal step stored no answer, so P3b composes
    // `{"patch": null}` — the no_attempt signal. Nothing here may become an invented patch.
    finish_process(&db, &fixture, json!({ "turns": 3 }), "succeeded").await;

    produce(&db.runtime, fixture.tenant, "conveyor", &input)
        .await
        .expect("the collect tick");

    let (status, patch, sha, attempts) = process_case_row(&db, &fixture).await;
    assert_eq!(status, "no_attempt", "a withheld case is never graded");
    assert!(patch.is_none(), "no patch is invented from a null output");
    assert!(sha.is_none());
    assert_eq!(attempts, 1, "the start tick is still the only attempt");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_baseline_arm_fetches_the_source_and_records_a_patch() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "The baseline sees the source.").await;

    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    sqlx::query(
        "UPDATE benchmark_run
            SET arm = 'baseline', subject_kind = 'suite', capability_agent_id = NULL,
                subject_version = NULL, options = $3::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .bind(json!({"model_ref": "test-model", "limits": {"cost_budget_usd": 5.0}}).to_string())
    .execute(&mut *tx)
    .await
    .expect("make the run a baseline");
    tx.commit().await.expect("commit");

    let before = stub.calls.lock().expect("calls").len();
    produce(&db.runtime, fixture.tenant, "conveyor", &payload(&fixture))
        .await
        .expect("produce");

    let calls = stub.calls.lock().expect("calls").clone();
    assert_eq!(calls.len(), before + 1, "one case is one model call");
    let text = calls[before].to_string();
    assert_eq!(calls[before]["model"], json!("test-model"));
    assert!(
        text.contains("SOURCE-MARKER"),
        "the source reached the model: {text}"
    );
    assert!(
        text.contains("## Source files at the base commit"),
        "the baseline's edit contract reached the model: {text}"
    );

    let (status, patch, _sha, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "ok");
    assert_eq!(patch.as_deref(), Some(DIFF.trim()));
    assert_eq!(attempts, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_baseline_with_failing_test_carries_the_first_fail_to_pass_id() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture(&db, "The baseline sees the failing test.").await;

    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    sqlx::query(
        "UPDATE benchmark_run
            SET arm = 'baseline', subject_kind = 'suite', capability_agent_id = NULL,
                subject_version = NULL, options = $3::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .bind(json!({"model_ref": "test-model", "with_failing_test": true, "limits": {"cost_budget_usd": 5.0}}).to_string())
    .execute(&mut *tx)
    .await
    .expect("make the run a labelled baseline");
    tx.commit().await.expect("commit");

    let before = stub.calls.lock().expect("calls").len();
    produce(&db.runtime, fixture.tenant, "conveyor", &payload(&fixture))
        .await
        .expect("produce");

    let calls = stub.calls.lock().expect("calls").clone();
    assert_eq!(calls.len(), before + 1, "the baseline is one model call");
    let text = calls[before].to_string();
    // @verify=EXECTOOLS-P4.1 — a baseline labelled with_failing_test carries real material.
    assert!(
        text.contains("tests/test_core.py::test_fix"),
        "the first FAIL_TO_PASS id reaches the labelled baseline: {text}"
    );
    assert!(
        !text.contains("tests/test_core.py::test_keep"),
        "PASS_TO_PASS never reaches any arm: {text}"
    );
    assert!(
        !text.contains("GOLD-ANSWER") && !text.contains("TEST-ANSWER"),
        "the gold and test patches never reach the baseline: {text}"
    );

    let (status, patch, _sha, attempts) = case_row(&db, &fixture).await;
    assert_eq!(status, "ok");
    assert_eq!(patch.as_deref(), Some(DIFF.trim()));
    assert_eq!(attempts, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_over_cap_source_is_carried_bounded() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture =
        fixture_with_files(&db, "An over-cap source.", vec!["django/big.py".to_owned()]).await;

    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    sqlx::query(
        "UPDATE benchmark_run
            SET arm = 'baseline', subject_kind = 'suite', capability_agent_id = NULL,
                subject_version = NULL, options = $3::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .bind(json!({"model_ref": "test-model", "limits": {"cost_budget_usd": 5.0}}).to_string())
    .execute(&mut *tx)
    .await
    .expect("make the run a baseline");
    tx.commit().await.expect("commit");

    let before = stub.calls.lock().expect("calls").len();
    produce(&db.runtime, fixture.tenant, "conveyor", &payload(&fixture))
        .await
        .expect("produce");

    // A source over the cap is an answer from an excerpt, never a refused case.
    let (status, _, _, _) = case_row(&db, &fixture).await;
    assert_eq!(status, "ok", "an over-cap source is not no_attempt");

    let calls = stub.calls.lock().expect("calls").clone();
    assert_eq!(calls.len(), before + 1, "one case is one model call");
    let text = calls[before].to_string();
    assert!(
        text.contains("HEAD-MARKER"),
        "the head reached the model: {text}"
    );
    assert!(
        text.contains("TAIL-MARKER"),
        "the tail reached the model: {text}"
    );
    assert!(
        text.contains("django/big.py: "),
        "the marker names the file: {text}"
    );
    assert!(
        text.contains("bytes are omitted"),
        "the marker is explicit: {text}"
    );
    assert!(
        !text.contains("MIDDLE-MARKER"),
        "the omitted middle never reaches the model: {text}"
    );
    assert!(
        text.contains("django/big.py: 80040 bytes"),
        "the marker names the total: {text}"
    );
    assert!(
        text.contains("the middle 14504 bytes are omitted"),
        "the marker names the omitted count: {text}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_over_cap_source_with_multibyte_characters_is_carried() {
    let _serial = SERIAL.lock().await;
    let stub = stub();
    let db = common::TestDb::fresh().await;
    let fixture = fixture_with_files(
        &db,
        "A multi-byte over-cap source.",
        vec!["django/utf8.py".to_owned()],
    )
    .await;

    // make the run a baseline exactly as the existing over-cap test does (the same UPDATE)
    let mut tx = store::begin_scoped(&db.runtime, fixture.tenant)
        .await
        .expect("scoped");
    sqlx::query(
        "UPDATE benchmark_run
            SET arm = 'baseline', subject_kind = 'suite', capability_agent_id = NULL,
                subject_version = NULL, options = $3::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .bind(json!({"model_ref": "test-model", "limits": {"cost_budget_usd": 5.0}}).to_string())
    .execute(&mut *tx)
    .await
    .expect("make the run a baseline");
    tx.commit().await.expect("commit");

    let before = stub.calls.lock().expect("calls").len();
    produce(&db.runtime, fixture.tenant, "conveyor", &payload(&fixture))
        .await
        .expect("produce");

    // The cut boundaries land inside a 2-byte character; a byte-slice panic would fail here.
    let (status, _, _, _) = case_row(&db, &fixture).await;
    assert_eq!(status, "ok");
    let calls = stub.calls.lock().expect("calls").clone();
    assert_eq!(calls.len(), before + 1, "one case is one model call");
    let text = calls[before].to_string();
    assert!(
        text.contains("HEAD-MARKER"),
        "the head reached the model: {text}"
    );
    assert!(
        text.contains("TAIL-MARKER"),
        "the tail reached the model: {text}"
    );
    assert!(
        text.contains("django/utf8.py: "),
        "the marker names the file: {text}"
    );
}
