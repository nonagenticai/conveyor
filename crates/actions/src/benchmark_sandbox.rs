#![forbid(unsafe_code)]
//! The benchmark sandbox tools (#1735 P3, S18 §5 · CONTRACT §19).
//!
//! Three actions let the measured agent work inside its per-case session: read a repo file, edit
//! one, and run the case's own test command. They are `kind: Internal`, dispatched through
//! [`crate::spec::HandlerRef::Detached`], and reachable **only** with
//! [`crate::invoke::Authority::Internal`]: the agent loop is the only caller, and a direct HTTP or
//! MCP caller is refused before any handler runs.
//!
//! Three rules are enforced here, never by the model:
//!
//! - **The case is trusted.** The case id rides the invocation's
//!   [`crate::invoke::UsageContext`], set by the executor from the producer's request field. The
//!   tool inputs have `deny_unknown_fields` and no case member, so a model cannot name another
//!   case; a case whose run differs from `usage.run_id` is refused.
//! - **Paths are jailed to `/testbed`.** A lexical check refuses absolute paths, `.`/`..`, NUL and
//!   empty paths; a fixed server-side Python helper then resolves the path with
//!   `os.path.realpath` and refuses anything that leaves `/testbed/`. Writes additionally refuse
//!   the paths named by the case's own `test_patch` and never follow a symlink.
//! - **The test command is the suite's.** `run_tests` takes no model input at all: the command is
//!   the one extracted from the instance's eval script (P1's `session_instance_tx`), run in the
//!   instance's conda environment, with the full output kept in the pod's `/tmp` and only its
//!   last 16 KiB returned.
//!
//! The session transport is the P2 client ([`conveyor_runner::session::Session`]), behind
//! [`SessionExec`] so the tests drive a fake without a cluster.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use conveyor_domain::TenantId;
use conveyor_runner::session::{ExecOut, SESSION_CONTAINER, Session, SessionError};
use conveyor_store as store;
use conveyor_store::benchmark::{SessionCase, SessionInstance};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, Confirm, DetachedFuture, Effect, HandlerOutput, HandlerRef,
    SchemaRef, Scope, Tenancy,
};

/// The workspace root every path is relative to.
pub const TESTBED: &str = "/testbed";
/// A read returns at most this many bytes of file content.
pub const READ_CAP_BYTES: usize = 64 * 1024;
/// `run_tests` returns the last this many bytes of the command's output.
pub const RUN_TESTS_TAIL_BYTES: usize = 16 * 1024;
/// `edit_file`'s serialised request travels as one argv element, so it is capped here: 64 KiB
/// leaves headroom under Linux `MAX_ARG_STRLEN` (128 KiB), which the helper script also spends.
pub const EDIT_PAYLOAD_CAP_BYTES: usize = 64 * 1024;
/// The read/edit deadline (the action's declared budget is the same number).
pub const FILE_TIMEOUT_MS: u32 = 30_000;
/// The test deadline; the session's own lifetime is 2400 s, so a run cannot outlive its sandbox.
pub const RUN_TESTS_TIMEOUT_MS: u32 = 600_000;
/// The marker the run script prints after the tail, carrying the fixed command's exit status.
const EXIT_MARKER: &str = "\nCONVEYOR_EXIT:";
/// The prelude every helper runs in: the instance's own conda environment, the same one the
/// stored test command needs.
const CONDA_PRELUDE: &str =
    "source /opt/miniconda3/bin/activate; conda activate testbed; cd /testbed; ";

// ── the transport seam ──────────────────────────────────────────────────────────────────────

/// A boxed future over borrowed transport state.
pub type SandboxFuture<'a, T> =
    Pin<Box<dyn std::future::Future<Output = Result<T, ActionError>> + Send + 'a>>;

/// The two session operations the tools need. [`Session`] implements it for production; the tests
/// implement it with a fake, so the handler logic runs without a cluster.
pub trait SessionExec: Send + Sync {
    /// The running pod of a session Job.
    fn pod_name(&self, job: &str) -> SandboxFuture<'_, String>;
    /// Exec `argv` in `container` and return the bounded output and exit status.
    fn exec(
        &self,
        pod: &str,
        container: &str,
        argv: &[String],
        stdin: Option<&[u8]>,
        timeout: Duration,
        output_cap: usize,
    ) -> SandboxFuture<'_, ExecOut>;
}

impl SessionExec for Session {
    fn pod_name(&self, job: &str) -> SandboxFuture<'_, String> {
        let job = job.to_owned();
        Box::pin(async move { Session::pod_name(self, &job).await.map_err(session_error) })
    }

    #[allow(clippy::too_many_arguments)]
    fn exec(
        &self,
        pod: &str,
        container: &str,
        argv: &[String],
        stdin: Option<&[u8]>,
        timeout: Duration,
        output_cap: usize,
    ) -> SandboxFuture<'_, ExecOut> {
        // The future borrows only the session: the exec arguments are owned locally, so its
        // lifetime is the session's, never a caller buffer's.
        let pod = pod.to_owned();
        let container = container.to_owned();
        let argv = argv.to_vec();
        let stdin = stdin.map(<[u8]>::to_vec);
        Box::pin(async move {
            Session::exec(
                self,
                &pod,
                &container,
                &argv,
                stdin.as_deref(),
                timeout,
                output_cap,
            )
            .await
            .map_err(session_error)
        })
    }
}

/// A session failure as a typed action error — never a panic.
fn session_error(error: SessionError) -> ActionError {
    match &error {
        SessionError::NotConfigured => ActionError::new(
            503,
            "benchmark_session_unavailable",
            "the benchmark session runner is not configured",
        ),
        SessionError::NotFound { .. } => ActionError::new(
            409,
            "benchmark_session_not_ready",
            format!("the case session is not ready: {error}"),
        ),
        SessionError::Timeout(_) => ActionError::new(
            504,
            "benchmark_session_timeout",
            format!("the case session did not answer in time: {error}"),
        ),
        _ => ActionError::new(
            502,
            "benchmark_session_failed",
            format!("the case session failed: {error}"),
        ),
    }
}

/// The test-only transport override. Each integration-test binary is its own process, and
/// production never calls [`set_test_session`], so the process-global is a test seam, not runtime
/// state.
static TEST_SESSION: Mutex<Option<Arc<dyn SessionExec>>> = Mutex::new(None);

/// Install (or clear) the in-process session transport. Test-only; `#[doc(hidden)]` because no
/// production caller has a reason to name it.
#[doc(hidden)]
pub fn set_test_session(session: Option<Arc<dyn SessionExec>>) {
    *TEST_SESSION
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = session;
}

fn session() -> Result<Arc<dyn SessionExec>, ActionError> {
    if let Some(session) = TEST_SESSION
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone()
    {
        return Ok(session);
    }
    Session::from_env()
        .map(|session| Arc::new(session) as Arc<dyn SessionExec>)
        .map_err(session_error)
}

// ── the closed inputs and outputs ───────────────────────────────────────────────────────────

/// `benchmark_sandbox.read_file` input.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadFileIn {
    /// Repo-relative path under `/testbed`.
    pub path: String,
    /// Byte offset to start at; default 0.
    #[serde(default)]
    pub offset: Option<u64>,
    /// Bytes to return; capped at [`READ_CAP_BYTES`].
    #[serde(default)]
    pub limit: Option<u64>,
}

/// `benchmark_sandbox.read_file` output.
#[derive(Debug, serde::Serialize, JsonSchema)]
pub struct ReadFileOut {
    /// The resolved absolute path (always under `/testbed/`).
    pub path: String,
    /// The byte offset the content starts at.
    pub offset: u64,
    /// The number of content bytes returned.
    pub bytes: u64,
    /// The file's size.
    pub total_bytes: u64,
    /// Whether content was withheld by the cap or the requested limit.
    pub truncated: bool,
    /// The UTF-8 (lossy) content.
    pub content: String,
}

/// `benchmark_sandbox.edit_file` input.
///
/// The serialised request is one argv element capped at 64 KiB (`EDIT_PAYLOAD_CAP_BYTES`); an
/// edit over the cap is refused with `benchmark_edit_too_large`, so split it into smaller writes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditFileIn {
    /// Repo-relative path under `/testbed`.
    pub path: String,
    /// The exact text to replace. Empty creates or overwrites the file.
    pub old: String,
    /// The replacement text.
    pub new: String,
}

/// `benchmark_sandbox.edit_file` output.
#[derive(Debug, serde::Serialize, JsonSchema)]
pub struct EditFileOut {
    /// The resolved absolute path.
    pub path: String,
    /// True when the file did not exist and was created.
    pub created: bool,
    /// The file's new size.
    pub bytes: u64,
}

/// `benchmark_sandbox.run_tests` input: deliberately empty and closed. The command is the
/// suite's, never the model's.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunTestsIn {}

/// `benchmark_sandbox.run_tests` output.
#[derive(Debug, serde::Serialize, JsonSchema)]
pub struct RunTestsOut {
    /// The test command's exit status.
    pub exit_code: i32,
    /// True when the command did not finish inside the deadline.
    pub timed_out: bool,
    /// Wall-clock milliseconds spent in the session.
    pub duration_ms: u64,
    /// The last [`RUN_TESTS_TAIL_BYTES`] of the command's combined output.
    pub output: String,
    /// Whether the returned tail itself was capped.
    pub output_truncated: bool,
}

fn read_file_input() -> schemars::Schema {
    schemars::schema_for!(ReadFileIn)
}
fn read_file_output() -> schemars::Schema {
    schemars::schema_for!(ReadFileOut)
}
fn edit_file_input() -> schemars::Schema {
    schemars::schema_for!(EditFileIn)
}
fn edit_file_output() -> schemars::Schema {
    schemars::schema_for!(EditFileOut)
}
fn run_tests_input() -> schemars::Schema {
    schemars::schema_for!(RunTestsIn)
}
fn run_tests_output() -> schemars::Schema {
    schemars::schema_for!(RunTestsOut)
}

// ── the registration ────────────────────────────────────────────────────────────────────────

fn read_file_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("benchmark_sandbox.read_file"),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(read_file_input),
        output: SchemaRef::Compiled(read_file_output),
        scopes: Cow::Borrowed(&[Scope::BenchmarksRead]),
        idempotent: true,
        timeout_ms: FILE_TIMEOUT_MS,
        effect: Effect::Read,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::Detached(read_file_handler),
    }
}
inventory::submit! { ActionRegistration::new(read_file_spec) }

fn edit_file_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("benchmark_sandbox.edit_file"),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(edit_file_input),
        output: SchemaRef::Compiled(edit_file_output),
        scopes: Cow::Borrowed(&[Scope::BenchmarksWrite]),
        idempotent: false,
        timeout_ms: FILE_TIMEOUT_MS,
        effect: Effect::Write,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::Detached(edit_file_handler),
    }
}
inventory::submit! { ActionRegistration::new(edit_file_spec) }

fn run_tests_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("benchmark_sandbox.run_tests"),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(run_tests_input),
        output: SchemaRef::Compiled(run_tests_output),
        scopes: Cow::Borrowed(&[Scope::BenchmarksWrite]),
        idempotent: false,
        timeout_ms: RUN_TESTS_TIMEOUT_MS,
        effect: Effect::Write,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::Detached(run_tests_handler),
    }
}
inventory::submit! { ActionRegistration::new(run_tests_spec) }

// ── the detached handlers ──────────────────────────────────────────────────────────────────

fn read_file_handler(pool: &PgPool, ctx: HandlerCtx, input: Value) -> DetachedFuture<'_> {
    Box::pin(async move {
        let session = session()?;
        sandbox_read_file(session.as_ref(), pool, &ctx, input).await
    })
}

fn edit_file_handler(pool: &PgPool, ctx: HandlerCtx, input: Value) -> DetachedFuture<'_> {
    Box::pin(async move {
        let session = session()?;
        sandbox_edit_file(session.as_ref(), pool, &ctx, input).await
    })
}

fn run_tests_handler(pool: &PgPool, ctx: HandlerCtx, input: Value) -> DetachedFuture<'_> {
    Box::pin(async move {
        let session = session()?;
        sandbox_run_tests(session.as_ref(), pool, &ctx, input).await
    })
}

/// The four facts every tool needs, all resolved from the trusted case id.
struct CaseFacts {
    pod: String,
    instance: SessionInstance,
    test_paths: BTreeSet<String>,
}

/// Resolve the trusted case: `usage.benchmark_case_id` must be set, the case must belong to
/// `usage.run_id`, its session must exist and have a running pod, and its test material is P1's
/// projection.
async fn case_facts<S: SessionExec + ?Sized>(
    session: &S,
    pool: &PgPool,
    ctx: &HandlerCtx,
) -> Result<CaseFacts, ActionError> {
    let usage = ctx.usage.as_ref().ok_or_else(|| {
        ActionError::new(
            403,
            "benchmark_case_required",
            "the sandbox tools run only inside the benchmark pipeline's agent loop",
        )
    })?;
    let case_id = usage.benchmark_case_id.ok_or_else(|| {
        ActionError::new(
            403,
            "benchmark_case_required",
            "this invocation names no trusted benchmark case",
        )
    })?;
    let run_id = usage.run_id.ok_or_else(|| {
        ActionError::new(
            403,
            "benchmark_case_required",
            "this invocation names no benchmark run",
        )
    })?;
    let (case, instance) = load_case_material(pool, ctx.tenant, case_id).await?;
    if case.benchmark_run_id != run_id {
        return Err(ActionError::new(
            403,
            "benchmark_case_forbidden",
            format!(
                "case {case_id} belongs to run {}, not the invoking run {run_id}",
                case.benchmark_run_id
            ),
        ));
    }
    let session_ref = case.session_ref.ok_or_else(|| {
        ActionError::new(
            409,
            "benchmark_session_not_ready",
            format!("case {case_id} has no session; the producer has not started it"),
        )
    })?;
    let pod = session.pod_name(&session_ref).await?;
    let test_paths = test_patch_paths(&instance.test_patch);
    Ok(CaseFacts {
        pod,
        instance,
        test_paths,
    })
}

async fn load_case_material(
    pool: &PgPool,
    tenant: TenantId,
    case_id: Uuid,
) -> Result<(SessionCase, SessionInstance), ActionError> {
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, %case_id, "sandbox: begin the case read");
            ActionError::internal()
        })?;
    let case = store::benchmark::session_case_tx(&mut tx, tenant, case_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %case_id, "sandbox: read the case");
            match error {
                store::benchmark::BenchmarkStoreError::NotFound { .. } => {
                    ActionError::resource_not_found("benchmark case")
                }
                _ => ActionError::internal(),
            }
        })?;
    let instance =
        store::benchmark::session_instance_tx(&mut tx, tenant, case.suite_id, &case.instance_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, instance = %case.instance_id, "sandbox: read the instance");
                ActionError::internal()
            })?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, %case_id, "sandbox: commit the case read");
        ActionError::internal()
    })?;
    Ok((case, instance))
}

// ── read_file ──────────────────────────────────────────────────────────────────────────────

async fn sandbox_read_file<S: SessionExec + ?Sized>(
    session: &S,
    pool: &PgPool,
    ctx: &HandlerCtx,
    input: Value,
) -> Result<HandlerOutput, ActionError> {
    let request: ReadFileIn = serde_json::from_value(input)
        .map_err(|error| invalid_input("the read_file input", error))?;
    lexical_repo_path(&request.path)?;
    let facts = case_facts(session, pool, ctx).await?;
    let offset = request.offset.unwrap_or(0);
    let limit = request
        .limit
        .unwrap_or(READ_CAP_BYTES as u64)
        .min(READ_CAP_BYTES as u64);
    let argv = python_argv(
        READ_SCRIPT,
        &[request.path.clone(), offset.to_string(), limit.to_string()],
    );
    let out = session
        .exec(
            &facts.pod,
            SESSION_CONTAINER,
            &argv,
            None,
            Duration::from_millis(u64::from(FILE_TIMEOUT_MS)),
            READ_CAP_BYTES * 2 + 4096,
        )
        .await?;
    let reply: ReadReply = parse_helper(&out, "read_file")?;
    if let Some(error) = &reply.error {
        return Err(helper_error(error, "read_file"));
    }
    let resolved = reply.resolved.unwrap_or_default();
    repo_relative(&resolved)
        .ok_or_else(|| path_forbidden(format!("{resolved:?} is not inside {TESTBED}/")))?;
    let decoded = BASE64_STANDARD
        .decode(reply.content_b64.as_deref().unwrap_or_default())
        .map_err(|error| {
            ActionError::new(
                502,
                "benchmark_sandbox_protocol",
                format!("read_file: the helper returned invalid base64: {error}"),
            )
        })?;
    let text = String::from_utf8_lossy(&decoded).into_owned();
    let (content, capped) = truncate_bytes(&text, READ_CAP_BYTES);
    Ok(HandlerOutput::ok(json!(ReadFileOut {
        path: resolved,
        offset,
        bytes: decoded.len() as u64,
        total_bytes: reply.total.unwrap_or(decoded.len() as u64),
        truncated: reply.truncated.unwrap_or(false) || capped,
        content,
    })))
}

// ── edit_file ──────────────────────────────────────────────────────────────────────────────

async fn sandbox_edit_file<S: SessionExec + ?Sized>(
    session: &S,
    pool: &PgPool,
    ctx: &HandlerCtx,
    input: Value,
) -> Result<HandlerOutput, ActionError> {
    let request: EditFileIn = serde_json::from_value(input)
        .map_err(|error| invalid_input("the edit_file input", error))?;
    lexical_repo_path(&request.path)?;
    let facts = case_facts(session, pool, ctx).await?;

    // Resolve BEFORE writing: the realpath check is what refuses a symlink escape, and the
    // test-patch refusal must happen before any byte is written.
    let argv = python_argv(PATH_SCRIPT, std::slice::from_ref(&request.path));
    let out = session
        .exec(
            &facts.pod,
            SESSION_CONTAINER,
            &argv,
            None,
            Duration::from_millis(u64::from(FILE_TIMEOUT_MS)),
            4096,
        )
        .await?;
    let reply: PathReply = parse_helper(&out, "edit_file")?;
    if let Some(error) = &reply.error {
        return Err(helper_error(error, "edit_file"));
    }
    let resolved = reply.resolved.ok_or_else(|| {
        ActionError::new(
            502,
            "benchmark_sandbox_protocol",
            "edit_file: the path helper returned no resolved path",
        )
    })?;
    let relative = repo_relative(&resolved)
        .ok_or_else(|| path_forbidden(format!("{resolved:?} is not inside {TESTBED}/")))?;
    if facts.test_paths.contains(relative) {
        return Err(ActionError::new(
            403,
            "benchmark_test_path_forbidden",
            format!(
                "{relative} is named by the case test patch; the measured agent may not edit it"
            ),
        ));
    }

    let mode = if request.old.is_empty() {
        "create"
    } else {
        "replace"
    };
    let body = json!({
        "resolved": resolved.clone(),
        "mode": mode,
        "old": request.old,
        "new": request.new,
    });
    // The request travels as an argv, never stdin: the exec stream has no safe end-of-stdin
    // marker on the v5 WebSocket protocol (#1803), and a helper must not wait for EOF.
    let request = serde_json::to_string(&body).map_err(ActionError::serialize)?;
    // The request is one argv element, and the runtime refuses an argument over ~128 KiB
    // opaquely (a 502). Refuse it here — after the path check, before the write exec — with an
    // error that names the actual size and the cap.
    if request.len() > EDIT_PAYLOAD_CAP_BYTES {
        return Err(ActionError::new(
            422,
            "benchmark_edit_too_large",
            format!(
                "edit_file: the serialised edit request is {} bytes, over the {} byte cap; \
                 split the edit into smaller writes",
                request.len(),
                EDIT_PAYLOAD_CAP_BYTES
            ),
        ));
    }
    let argv = python_argv(WRITE_SCRIPT, &[request]);
    let out = session
        .exec(
            &facts.pod,
            SESSION_CONTAINER,
            &argv,
            None,
            Duration::from_millis(u64::from(FILE_TIMEOUT_MS)),
            4096,
        )
        .await?;
    let reply: WriteReply = parse_helper(&out, "edit_file")?;
    if let Some(error) = &reply.error {
        return Err(write_error(error, reply.count, "edit_file"));
    }
    if reply.ok != Some(true) {
        return Err(ActionError::new(
            502,
            "benchmark_sandbox_protocol",
            "edit_file: the write helper did not confirm the write",
        ));
    }
    Ok(HandlerOutput::ok(json!(EditFileOut {
        path: resolved,
        created: reply.created.unwrap_or(false),
        bytes: reply.bytes.unwrap_or(0),
    })))
}

// ── run_tests ─────────────────────────────────────────────────────────────────────────────

async fn sandbox_run_tests<S: SessionExec + ?Sized>(
    session: &S,
    pool: &PgPool,
    ctx: &HandlerCtx,
    input: Value,
) -> Result<HandlerOutput, ActionError> {
    // The input is empty and closed: a model-supplied `command` (or anything else) is a schema
    // refusal, not a shell injection.
    let _: RunTestsIn = serde_json::from_value(input)
        .map_err(|error| invalid_input("the run_tests input", error))?;
    let facts = case_facts(session, pool, ctx).await?;
    let command = facts.instance.test_command.trim();
    if command.is_empty() {
        return Err(ActionError::new(
            409,
            "benchmark_session_not_ready",
            "the case has no stored test command",
        ));
    }
    let script = run_tests_script(command);
    let argv = vec!["bash".to_owned(), "-lc".to_owned(), script];
    let started = Instant::now();
    let out = session
        .exec(
            &facts.pod,
            SESSION_CONTAINER,
            &argv,
            None,
            Duration::from_millis(u64::from(RUN_TESTS_TIMEOUT_MS)),
            RUN_TESTS_TAIL_BYTES + 4096,
        )
        .await?;
    let duration_ms = started.elapsed().as_millis().min(u64::MAX as u128) as u64;
    if out.timed_out {
        let (output, capped) = truncate_bytes(&out.stdout, RUN_TESTS_TAIL_BYTES);
        return Ok(HandlerOutput::ok(json!(RunTestsOut {
            exit_code: out.exit_code,
            timed_out: true,
            duration_ms,
            output,
            output_truncated: capped,
        })));
    }
    let Some((body, status)) = out.stdout.rsplit_once(EXIT_MARKER) else {
        return Err(ActionError::new(
            502,
            "benchmark_sandbox_protocol",
            "run_tests: the session returned no exit marker",
        ));
    };
    let exit_code = status.trim().parse::<i32>().map_err(|error| {
        ActionError::new(
            502,
            "benchmark_sandbox_protocol",
            format!("run_tests: the exit marker {status:?} is not a status: {error}"),
        )
    })?;
    let (output, capped) = truncate_bytes(body, RUN_TESTS_TAIL_BYTES);
    Ok(HandlerOutput::ok(json!(RunTestsOut {
        exit_code,
        timed_out: false,
        duration_ms,
        output,
        output_truncated: capped,
    })))
}

/// The fixed run script. The command is the stored one, verbatim; the full output stays in the
/// pod's `/tmp` and only its tail crosses the exec transport.
fn run_tests_script(command: &str) -> String {
    format!(
        "source /opt/miniconda3/bin/activate\n\
         conda activate testbed\n\
         cd /testbed\n\
         {command} > /tmp/conveyor-run-tests.log 2>&1\n\
         status=$?\n\
         tail -c {tail} /tmp/conveyor-run-tests.log\n\
         printf '\\nCONVEYOR_EXIT:%d\\n' \"$status\"\n",
        tail = RUN_TESTS_TAIL_BYTES,
    )
}

// ── the server-side helpers ───────────────────────────────────────────────────────────────

/// `argv` for a helper: bash activates the instance environment, then runs a fixed Python script
/// with the script and its arguments as positional parameters. The script is a constant and the
/// arguments are never shell-interpreted.
fn python_argv(script: &str, args: &[String]) -> Vec<String> {
    let mut argv = vec![
        "bash".to_owned(),
        "-c".to_owned(),
        format!("{CONDA_PRELUDE}exec python -I -c \"$1\" \"${{@:2}}\""),
        "conveyor-sandbox".to_owned(),
        script.to_owned(),
    ];
    argv.extend(args.iter().cloned());
    argv
}

const PATH_SCRIPT: &str = r#"import json, os, sys
root = "/testbed"
arg = sys.argv[1]
if not arg or "\x00" in arg or os.path.isabs(arg):
    print(json.dumps({"error": "path"}))
    sys.exit(0)
resolved = os.path.realpath(os.path.join(root, arg))
if resolved != root and not resolved.startswith(root + os.sep):
    print(json.dumps({"error": "escape", "resolved": resolved}))
    sys.exit(0)
print(json.dumps({"resolved": resolved}))
"#;

const READ_SCRIPT: &str = r#"import base64, json, os, sys
root = "/testbed"
arg = sys.argv[1]
offset = int(sys.argv[2])
limit = int(sys.argv[3])
if not arg or "\x00" in arg or os.path.isabs(arg):
    print(json.dumps({"error": "path"}))
    sys.exit(0)
resolved = os.path.realpath(os.path.join(root, arg))
if resolved != root and not resolved.startswith(root + os.sep):
    print(json.dumps({"error": "escape", "resolved": resolved}))
    sys.exit(0)
if not os.path.isfile(resolved):
    print(json.dumps({"error": "missing"}))
    sys.exit(0)
with open(resolved, "rb") as handle:
    handle.seek(offset)
    data = handle.read(limit + 1)
truncated = len(data) > limit
data = data[:limit]
print(json.dumps({
    "resolved": resolved,
    "content_b64": base64.b64encode(data).decode("ascii"),
    "truncated": truncated,
    "bytes": len(data),
    "total": os.path.getsize(resolved),
}))
"#;

const WRITE_SCRIPT: &str = r#"import json, os, sys
root = "/testbed"
request = json.loads(sys.argv[1])
resolved = request["resolved"]
if not resolved.startswith(root + os.sep):
    print(json.dumps({"error": "escape"}))
    sys.exit(0)
if os.path.islink(resolved):
    print(json.dumps({"error": "symlink"}))
    sys.exit(0)
created = not os.path.exists(resolved)
try:
    if request["mode"] == "replace":
        if not os.path.isfile(resolved):
            print(json.dumps({"error": "missing"}))
            sys.exit(0)
        with open(resolved, "r", encoding="utf-8", errors="surrogateescape") as handle:
            text = handle.read()
        old = request["old"]
        count = text.count(old)
        if count != 1:
            print(json.dumps({"error": "ambiguous" if count > 1 else "no_match", "count": count}))
            sys.exit(0)
        data = text.replace(old, request["new"], 1).encode("utf-8", "surrogateescape")
    else:
        data = request["new"].encode("utf-8")
    directory = os.path.dirname(resolved)
    temporary = os.path.join(directory, "." + os.path.basename(resolved) + ".conveyor-" + str(os.getpid()) + ".tmp")
    descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o644)
    with os.fdopen(descriptor, "wb") as handle:
        handle.write(data)
    os.replace(temporary, resolved)
except OSError as error:
    print(json.dumps({"error": "io", "detail": str(error)}))
    sys.exit(0)
print(json.dumps({"ok": True, "created": created, "bytes": len(data)}))
"#;

#[derive(Debug, Deserialize)]
struct PathReply {
    #[serde(default)]
    resolved: Option<String>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReadReply {
    #[serde(default)]
    resolved: Option<String>,
    #[serde(default)]
    content_b64: Option<String>,
    #[serde(default)]
    truncated: Option<bool>,
    #[serde(default)]
    total: Option<u64>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WriteReply {
    #[serde(default)]
    ok: Option<bool>,
    #[serde(default)]
    created: Option<bool>,
    #[serde(default)]
    bytes: Option<u64>,
    #[serde(default)]
    count: Option<u64>,
    #[serde(default)]
    error: Option<String>,
}

fn parse_helper<T: serde::de::DeserializeOwned>(
    out: &ExecOut,
    tool: &str,
) -> Result<T, ActionError> {
    serde_json::from_str(&out.stdout).map_err(|error| {
        ActionError::new(
            502,
            "benchmark_sandbox_protocol",
            format!(
                "{tool}: the session helper returned no JSON (exit {}): {error}",
                out.exit_code
            ),
        )
    })
}

fn helper_error(error: &str, tool: &str) -> ActionError {
    match error {
        "path" => path_forbidden(format!("{tool}: the path is not a plain relative path")),
        "escape" => path_forbidden(format!("{tool}: the path resolves outside {TESTBED}/")),
        "symlink" => path_forbidden(format!("{tool}: the path is a symlink")),
        "missing" => ActionError::new(
            404,
            "benchmark_file_not_found",
            format!("{tool}: no such file"),
        ),
        other => ActionError::new(
            502,
            "benchmark_sandbox_failed",
            format!("{tool}: the session helper failed: {other}"),
        ),
    }
}

fn write_error(error: &str, count: Option<u64>, tool: &str) -> ActionError {
    match error {
        "ambiguous" => ActionError::new(
            422,
            "benchmark_edit_ambiguous",
            format!(
                "{tool}: `old` matches {} times; it must match exactly once",
                count.unwrap_or(0)
            ),
        ),
        "no_match" => ActionError::new(
            422,
            "benchmark_edit_no_match",
            format!("{tool}: `old` does not occur in the file"),
        ),
        "io" => ActionError::new(
            502,
            "benchmark_sandbox_failed",
            format!("{tool}: the session could not write the file"),
        ),
        other => helper_error(other, tool),
    }
}

fn invalid_input(what: &str, error: serde_json::Error) -> ActionError {
    ActionError::new(
        422,
        "benchmark_sandbox_invalid_input",
        format!("{what} is not a closed request document: {error}"),
    )
}

fn path_forbidden(detail: impl Into<String>) -> ActionError {
    ActionError::new(422, "benchmark_path_forbidden", detail)
}

/// The lexical half of the jail: empty, NUL, absolute, `.` or `..` are refused before any exec.
fn lexical_repo_path(raw: &str) -> Result<(), ActionError> {
    if raw.is_empty() {
        return Err(path_forbidden("the path is empty"));
    }
    if raw.contains('\0') {
        return Err(path_forbidden("the path contains a NUL byte"));
    }
    let path = std::path::Path::new(raw);
    if path.is_absolute() {
        return Err(path_forbidden(format!(
            "the path {raw:?} is absolute; it must be relative to {TESTBED}/"
        )));
    }
    let plain = path
        .components()
        .all(|component| matches!(component, std::path::Component::Normal(_)));
    if !plain {
        return Err(path_forbidden(format!(
            "the path {raw:?} contains a traversal or a non-plain component"
        )));
    }
    Ok(())
}

/// `resolved` relative to `/testbed/`, when it is inside; the root itself is not a file path.
fn repo_relative(resolved: &str) -> Option<&str> {
    let root = format!("{TESTBED}/");
    resolved
        .strip_prefix(&root)
        .filter(|relative| !relative.is_empty())
}

/// The paths the case's test patch names (`diff --git a/<path> b/<path>` headers). The measured
/// agent may receive the test patch (the owner's 2026-12-06 exception) but may never edit it.
fn test_patch_paths(patch: &str) -> BTreeSet<String> {
    patch
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("diff --git a/")?;
            let (path, _) = rest.split_once(" b/")?;
            Some(path.to_owned())
        })
        .collect()
}

/// Truncate to `cap` bytes at a char boundary; returns the text and whether it was cut.
fn truncate_bytes(text: &str, cap: usize) -> (String, bool) {
    if text.len() <= cap {
        return (text.to_owned(), false);
    }
    let mut end = cap;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    (text[..end].to_owned(), true)
}
