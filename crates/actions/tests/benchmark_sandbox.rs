//! @verify=EXECTOOLS-P3.2 — the case binding and the path jail cannot be forged.
//!
//! A fake [`SessionExec`] records every exec and answers from a queue, so the handler logic runs
//! without a cluster. The store is real: a seeded suite, run, case (with its P2 `session_ref`),
//! instance and test patch. The assertions cover the trusted case id (a model-supplied case field
//! is refused by the closed schema; a foreign case is refused), the `/testbed` jail (lexical
//! traversal, symlink escape, `/bench`), the test-patch write refusal, the output caps and the
//! fixed test command `run_tests` uses.

#[path = "support/mod.rs"]
mod support;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use conveyor_actions::benchmark_sandbox::{
    EDIT_PAYLOAD_CAP_BYTES, READ_CAP_BYTES, RUN_TESTS_TAIL_BYTES, SandboxFuture, SessionExec,
    set_test_session,
};
use conveyor_actions::invoke::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, UsageContext,
};
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_runner::session::ExecOut;
use serde_json::{Value, json};
use uuid::Uuid;

const TEST_PATCH: &str = "diff --git a/tests/test_x.py b/tests/test_x.py\n\
                          --- a/tests/test_x.py\n\
                          +++ b/tests/test_x.py\n\
                          @@ -1 +1 @@\n\
                          -def test_failing(): assert False\n\
                          +def test_failing(): assert True\n";

const EVAL_SCRIPT: &str = "#!/bin/bash\nset -uxo pipefail\ncd /testbed\n\
                           : '>>>>> Start Test Output'\n\
                           pytest -rA tests/test_x.py\n\
                           SWEBENCH_TEST_EXIT_CODE=$?\n\
                           : '>>>>> End Test Output'\n\
                           echo \">>>>> Test Exit Code: $SWEBENCH_TEST_EXIT_CODE\"\n";

const INSTANCE: &str = "django__django-16493";
/// The command P1's `session_instance_tx` extracts from [`EVAL_SCRIPT`].
const STORED_COMMAND: &str = "pytest -rA tests/test_x.py";

// ── the fake session ──────────────────────────────────────────────────────────────────────

/// The fake session is installed process-globally, so two tests in this binary must not race on
/// it; each takes this lock for its whole body. It is an async mutex so the guard may span the
/// test's awaits — clippy denies a std guard held across an await.
static SESSION_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn session_guard() -> tokio::sync::MutexGuard<'static, ()> {
    SESSION_LOCK.lock().await
}

#[derive(Clone, Debug)]
struct FakeCall {
    pod: String,
    container: String,
    argv: Vec<String>,
    stdin: Option<Vec<u8>>,
}

#[derive(Default)]
struct FakeSession {
    replies: Mutex<VecDeque<ExecOut>>,
    calls: Mutex<Vec<FakeCall>>,
}

impl FakeSession {
    fn reply(&self, out: ExecOut) {
        self.replies
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .push_back(out);
    }

    fn calls(&self) -> usize {
        self.calls
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .len()
    }

    fn last_call(&self) -> FakeCall {
        self.calls
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .last()
            .cloned()
            .expect("at least one recorded call")
    }
}

impl SessionExec for FakeSession {
    fn pod_name(&self, job: &str) -> SandboxFuture<'_, String> {
        let job = job.to_owned();
        Box::pin(async move { Ok(format!("pod-{job}")) })
    }

    fn exec(
        &self,
        pod: &str,
        container: &str,
        argv: &[String],
        stdin: Option<&[u8]>,
        _timeout: Duration,
        _output_cap: usize,
    ) -> SandboxFuture<'_, ExecOut> {
        self.calls
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .push(FakeCall {
                pod: pod.to_owned(),
                container: container.to_owned(),
                argv: argv.to_vec(),
                stdin: stdin.map(<[u8]>::to_vec),
            });
        let reply = self
            .replies
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .pop_front()
            .expect("the test queued a fake reply for this exec");
        Box::pin(async move { Ok(reply) })
    }
}

fn out(stdout: impl Into<String>) -> ExecOut {
    ExecOut {
        stdout: stdout.into(),
        stderr: String::new(),
        exit_code: 0,
        timed_out: false,
    }
}

fn path_reply(resolved: &str) -> ExecOut {
    out(json!({"resolved": resolved}).to_string())
}

fn read_reply(content: &[u8]) -> ExecOut {
    out(json!({
        "resolved": "/testbed/big.txt",
        "content_b64": BASE64_STANDARD.encode(content),
        "truncated": false,
        "bytes": content.len(),
        "total": content.len(),
    })
    .to_string())
}

// ── the real store fixture ───────────────────────────────────────────────────────────────

struct Fixture {
    tenant: TenantId,
    user_id: Uuid,
    run_a: Uuid,
    case_a: Uuid,
    case_b: Uuid,
}

async fn seed_benchmark(pg: &support::Pg, seeded: &support::Seeded) -> Fixture {
    let suite: Uuid = sqlx::query_scalar(
        "INSERT INTO benchmark_suite
             (tenant_id, slug, dataset, dataset_revision, seed_sha256, image_lock_sha256,
              swebench_version, parser_version)
         VALUES ($1, 'sandbox-test', 'SWE-bench/SWE-bench_Verified', 'pinned', 'seed', 'lock',
                 '5.0.2', '1')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the suite");

    sqlx::query(
        "INSERT INTO benchmark_instance
             (tenant_id, suite_id, instance_id, repo, base_commit, image, problem_statement,
              oracle_files, gold_patch, test_patch, fail_to_pass, pass_to_pass, eval_script,
              parser)
         VALUES ($1, $2, $3, 'django/django', 'deadbeef', 'image@sha256:deadbeef',
                 'task text', $4, $5, $6, $7, $8, $9, 'django')",
    )
    .bind(seeded.tenant_id)
    .bind(suite)
    .bind(INSTANCE)
    .bind(Vec::<String>::new())
    .bind("GOLD-PATCH-NOT-ADMITTED")
    .bind(TEST_PATCH)
    .bind(vec!["tests/test_x.py::test_failing".to_owned()])
    .bind(Vec::<String>::new())
    .bind(EVAL_SCRIPT)
    .execute(&pg.super_pool)
    .await
    .expect("seed the instance");

    let run_a = seed_run(pg, seeded.tenant_id, suite, "run-a").await;
    let run_b = seed_run(pg, seeded.tenant_id, suite, "run-b").await;
    let case_a = seed_case(pg, seeded.tenant_id, run_a, Some("swbs-run-a-case")).await;
    let case_b = seed_case(pg, seeded.tenant_id, run_b, None).await;
    Fixture {
        tenant: seeded.tenant,
        user_id: seeded.user_id,
        run_a,
        case_a,
        case_b,
    }
}

async fn seed_run(pg: &support::Pg, tenant: Uuid, suite: Uuid, label: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO benchmark_run (tenant_id, suite_id, arm, subject_kind, label)
         VALUES ($1, $2, 'baseline', 'suite', $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(suite)
    .bind(label)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the run")
}

async fn seed_case(pg: &support::Pg, tenant: Uuid, run: Uuid, session_ref: Option<&str>) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO benchmark_case (tenant_id, benchmark_run_id, instance_id, session_ref)
         VALUES ($1, $2, $3, $4)
         RETURNING id",
    )
    .bind(tenant)
    .bind(run)
    .bind(INSTANCE)
    .bind(session_ref)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the case")
}

// ── the invocation helper ────────────────────────────────────────────────────────────────

#[allow(clippy::too_many_arguments)]
async fn sandbox(
    pg: &support::Pg,
    fixture: &Fixture,
    action: &str,
    input: Value,
    case: Uuid,
    run: Uuid,
) -> Result<InvokeOutcome, ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        fixture.tenant,
        InvokeRequest {
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: fixture.user_id,
            actor_kind: "service".to_owned(),
            role: conveyor_auth::Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some("sandbox-test".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor".to_owned(),
            usage: Some(UsageContext {
                caller_kind: CallerKind::AgentRun,
                run_id: Some(run),
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                correlation_id: None,
                benchmark_case_id: Some(case),
                call_role: None,
            }),
            credential_alias: None,
        },
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_case_binding_and_the_path_jail_cannot_be_forged() {
    let _session = session_guard().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let fixture = seed_benchmark(&pg, &seeded).await;
    let fake = Arc::new(FakeSession::default());
    set_test_session(Some(fake.clone()));

    // (a) The model cannot name a case: the input is closed, so a case field is a schema refusal
    // before any handler and any exec.
    let error = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.read_file",
        json!({"path": "src/core.py", "benchmark_case_id": fixture.case_b}),
        fixture.case_a,
        fixture.run_a,
    )
    .await
    .expect_err("a model-supplied case is refused");
    assert_eq!(error.status, 422, "{error}");
    assert_eq!(fake.calls(), 0, "a schema refusal reaches no handler");

    // (b) The trusted case must belong to the invoking run.
    let error = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.read_file",
        json!({"path": "src/core.py"}),
        fixture.case_b,
        fixture.run_a,
    )
    .await
    .expect_err("a foreign case is refused");
    assert_eq!(error.status, 403, "{error}");
    assert_eq!(error.code, "benchmark_case_forbidden");
    assert_eq!(fake.calls(), 0);

    // (c) Traversal, absolute paths and /bench are refused lexically, before any exec.
    for path in ["../etc/passwd", "/etc/passwd", "/bench/test.patch"] {
        let error = sandbox(
            &pg,
            &fixture,
            "benchmark_sandbox.read_file",
            json!({"path": path}),
            fixture.case_a,
            fixture.run_a,
        )
        .await
        .expect_err("a path outside /testbed is refused");
        assert_eq!(error.status, 422, "{path}: {error}");
        assert_eq!(error.code, "benchmark_path_forbidden", "{path}");
    }
    assert_eq!(fake.calls(), 0);

    // (d) A symlink that resolves outside /testbed is refused by the server-side helper.
    fake.reply(out(
        json!({"error": "escape", "resolved": "/etc/passwd"}).to_string()
    ));
    let error = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.read_file",
        json!({"path": "link"}),
        fixture.case_a,
        fixture.run_a,
    )
    .await
    .expect_err("a symlink escape is refused");
    assert_eq!(error.status, 422, "{error}");
    assert_eq!(error.code, "benchmark_path_forbidden");
    assert_eq!(fake.calls(), 1);

    // (e) A write to a test-patch path is refused after the path check and before any write.
    fake.reply(path_reply("/testbed/tests/test_x.py"));
    let before = fake.calls();
    let error = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.edit_file",
        json!({"path": "tests/test_x.py", "old": "a", "new": "b"}),
        fixture.case_a,
        fixture.run_a,
    )
    .await
    .expect_err("the test patch is not editable");
    assert_eq!(error.status, 403, "{error}");
    assert_eq!(error.code, "benchmark_test_path_forbidden");
    assert_eq!(
        fake.calls(),
        before + 1,
        "the path check ran, the write did not"
    );

    // (f) A write through a symlink escape is refused the same way.
    fake.reply(out(
        json!({"error": "escape", "resolved": "/etc/passwd"}).to_string()
    ));
    let error = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.edit_file",
        json!({"path": "link", "old": "a", "new": "b"}),
        fixture.case_a,
        fixture.run_a,
    )
    .await
    .expect_err("a symlink escape is refused");
    assert_eq!(error.status, 422, "{error}");
    assert_eq!(error.code, "benchmark_path_forbidden");

    // (g) The read cap holds even when the helper returns more than the cap.
    let big = vec![b'a'; READ_CAP_BYTES + 4096];
    fake.reply(read_reply(&big));
    let outcome = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.read_file",
        json!({"path": "big.txt"}),
        fixture.case_a,
        fixture.run_a,
    )
    .await
    .expect("the capped read succeeds");
    let content = outcome.body["output"]["content"].as_str().expect("content");
    assert_eq!(content.len(), READ_CAP_BYTES, "content is capped at 64 KiB");
    assert_eq!(outcome.body["output"]["truncated"], json!(true));

    // (h) run_tests executes exactly the stored command, in the instance's environment.
    fake.reply(out("the tail\nCONVEYOR_EXIT:3\n"));
    let outcome = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.run_tests",
        json!({}),
        fixture.case_a,
        fixture.run_a,
    )
    .await
    .expect("run_tests succeeds");
    assert_eq!(outcome.body["output"]["exit_code"], json!(3));
    assert_eq!(outcome.body["output"]["timed_out"], json!(false));
    assert_eq!(outcome.body["output"]["output"], json!("the tail"));
    let call = fake.last_call();
    assert_eq!(call.pod, "pod-swbs-run-a-case");
    assert_eq!(call.container, "session");
    assert_eq!(call.argv[0], "bash");
    assert_eq!(call.argv[1], "-lc");
    let script = &call.argv[2];
    assert_eq!(
        script.matches(STORED_COMMAND).count(),
        1,
        "the stored command runs exactly once: {script}"
    );
    assert!(script.contains("conda activate testbed"), "{script}");
    assert!(
        script.contains(&format!("tail -c {RUN_TESTS_TAIL_BYTES}")),
        "{script}"
    );
    assert!(call.stdin.is_none(), "run_tests supplies no stdin");

    // (i) The model cannot supply a command: the input is empty and closed.
    let calls_before = fake.calls();
    let error = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.run_tests",
        json!({"command": "rm -rf /"}),
        fixture.case_a,
        fixture.run_a,
    )
    .await
    .expect_err("a model-supplied command is refused");
    assert_eq!(error.status, 422, "{error}");
    assert_eq!(fake.calls(), calls_before);

    // (j) The ordinary edit lane: path check, then one write with the old/new document.
    fake.reply(path_reply("/testbed/src/core.py"));
    fake.reply(out(
        json!({"ok": true, "created": false, "bytes": 10}).to_string()
    ));
    let outcome = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.edit_file",
        json!({"path": "src/core.py", "old": "value = 1", "new": "value = 2"}),
        fixture.case_a,
        fixture.run_a,
    )
    .await
    .expect("the edit succeeds");
    assert_eq!(
        outcome.body["output"]["path"],
        json!("/testbed/src/core.py")
    );
    let write = fake.last_call();
    assert!(write.stdin.is_none(), "edit_file supplies no stdin (#1803)");
    // python_argv: ["bash", "-c", <preamble>, "conveyor-sandbox", <script>, <request>, ...]
    let request: Value =
        serde_json::from_str(&write.argv[5]).expect("the write document is JSON in the argv");
    assert_eq!(request["mode"], json!("replace"));
    assert_eq!(request["old"], json!("value = 1"));
    assert_eq!(request["new"], json!("value = 2"));

    set_test_session(None);
}

/// @verify=EDITCAP.1 — an edit whose serialised payload exceeds the argv cap is refused with a
/// typed 422 naming the size and the cap; the path check still runs, the write exec does not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn edit_over_cap_is_typed() {
    let _session = session_guard().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let fixture = seed_benchmark(&pg, &seeded).await;
    let fake = Arc::new(FakeSession::default());
    set_test_session(Some(fake.clone()));

    // Only the path-resolution reply is queued: a write exec would panic on an empty queue, so
    // reaching `before + 1` proves the write was never attempted.
    fake.reply(path_reply("/testbed/src/core.py"));
    let before = fake.calls();
    let error = sandbox(
        &pg,
        &fixture,
        "benchmark_sandbox.edit_file",
        json!({
            "path": "src/core.py",
            "old": "",
            "new": "x".repeat(EDIT_PAYLOAD_CAP_BYTES + 1),
        }),
        fixture.case_a,
        fixture.run_a,
    )
    .await
    .expect_err("an edit over the payload cap is refused");
    assert_eq!(error.status, 422, "{error}");
    assert_eq!(error.code, "benchmark_edit_too_large");
    assert!(
        error.detail.contains(&EDIT_PAYLOAD_CAP_BYTES.to_string()),
        "the error names the cap: {error}"
    );
    assert!(
        error.detail.contains("split the edit into smaller writes"),
        "the error says how to recover: {error}"
    );
    assert_eq!(
        fake.calls(),
        before + 1,
        "the path check ran, the write did not"
    );

    set_test_session(None);
}
