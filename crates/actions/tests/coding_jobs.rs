//! The two `coding_jobs.*` externals: the caller's tenant on the wire, and the caller's body
//! passed through verbatim (S09 §5.1/§5.3, build-order item 11).
//!
//! This lives in its own test binary because it sets `CONVEYOR_EXTERNAL_CODING_URL`: `set_var` is
//! process-wide and unsafe in edition 2024, and a second env-setting test in the same binary would
//! race `external_actions.rs`'s fixtures URL. One binary, one env key, one runtime.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use conveyor_actions::spec::{ActionKind, Effect, HandlerRef, Scope, validate_input};
use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// The coding URL is process-global, so every test in this binary that sets it takes turns.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

type SeenCall = (
    axum::http::Method,
    axum::http::Uri,
    axum::http::HeaderMap,
    Value,
);
type Seen = Arc<tokio::sync::Mutex<Vec<SeenCall>>>;

/// A stand-in for the coding service's `POST /api/jobs`: records every call, answers the
/// configured success document, and can be flipped to a failing destination mid-test.
struct CodingStub {
    base: String,
    seen: Seen,
    fail: Arc<AtomicBool>,
    task: tokio::task::JoinHandle<()>,
}

impl CodingStub {
    async fn start(reply: Value) -> CodingStub {
        let seen: Seen = Arc::new(tokio::sync::Mutex::new(Vec::new()));
        let fail = Arc::new(AtomicBool::new(false));
        let handler = {
            let seen = Arc::clone(&seen);
            let fail = Arc::clone(&fail);
            let reply = reply.clone();
            move |method: axum::http::Method,
                  uri: axum::http::Uri,
                  headers: axum::http::HeaderMap,
                  axum::Json(body): axum::Json<Value>| {
                let seen = Arc::clone(&seen);
                let fail = Arc::clone(&fail);
                let reply = reply.clone();
                async move {
                    seen.lock().await.push((method, uri, headers, body));
                    if fail.load(Ordering::SeqCst) {
                        (
                            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                            axum::Json(json!({"error": "coding stub failed"})),
                        )
                    } else {
                        (axum::http::StatusCode::OK, axum::Json(reply))
                    }
                }
            }
        };
        let app = axum::Router::new()
            .route("/api/jobs", axum::routing::post(handler.clone()))
            .route("/api/jobs/artifacts", axum::routing::post(handler))
            .fallback(|| async {
                (
                    axum::http::StatusCode::NOT_FOUND,
                    axum::Json(json!({"error": "undeclared coding stub path"})),
                )
            });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind stub");
        let addr = listener.local_addr().expect("stub addr");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        CodingStub {
            base: format!("http://{addr}"),
            seen,
            fail,
            task,
        }
    }

    async fn calls(&self) -> Vec<SeenCall> {
        self.seen.lock().await.clone()
    }

    fn fail(&self) {
        self.fail.store(true, Ordering::SeqCst);
    }

    fn stop(&self) {
        self.task.abort();
    }
}

fn coding_job_body() -> Value {
    json!({
        "kind": "test",
        "input": {"source": {"kind": "inline", "files": [{"path": "src/lib.rs", "text": ""}]}},
        "timeout_seconds": 120,
    })
}

fn usage_for(run_id: Uuid) -> UsageContext {
    UsageContext {
        caller_kind: CallerKind::ProcessStep,
        run_id: Some(run_id),
        run_step_id: None,
        conversation_turn_id: None,
        eval_run_id: None,
        prompt_ref: None,
        prompt_version: None,
        prompt_sha256: None,
        correlation_id: Some("corr-coding-jobs".to_owned()),
        benchmark_case_id: None,
        call_role: Some("attempt".to_owned()),
    }
}

fn coding_request(input: Value, user_id: Uuid, usage: Option<UsageContext>) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: "coding_jobs.create".to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-coding-jobs".to_owned()),
        trace_id: Some("trace-coding-jobs".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage,
    }
}

/// One active capability and one active process agent carrying `tools.call`.
async fn seed_coding_agent(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the agent fixture");
    let capability_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.coding', 'Coding agent', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    let allowed = vec!["tools.call".to_owned()];
    let agent_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'coding_process_agent', 'tool_agent', 'active', 'local-llm', $3, 12, 300)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(&allowed)
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability agent");
    tx.commit().await.expect("commit the agent fixture");
    agent_id
}

/// One running run in the tenant, optionally carrying the capability agent whose binding grants
/// its tools.
async fn seed_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    capability_agent_id: Option<Uuid>,
) -> Uuid {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the run fixture");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(format!("CODING-{}", Uuid::now_v7().simple()))
    .bind("Coding jobs proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status, capability_agent_id)
         VALUES ($1, $2, 'running', $3) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(project_id)
    .bind(capability_agent_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert run");
    tx.commit().await.expect("commit the run fixture");
    run_id
}

/// Publish the seeded toolkits and grant the run a write binding for the coding toolkit. T13
/// P2: the coding_* destinations are reachable only through `tools.call` under such a binding.
async fn bind_coding(running: &support::Running, run_id: Uuid) {
    let (status, published) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the toolkits: {published}");
    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            "dev:alice",
            json!({
                "run_id": run_id,
                "toolkit_key": "coding",
                "effect_ceiling": "write",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bind the coding toolkit to the run: {binding}");
}

/// @verify=T13P2.1 — every coding_jobs.*, coding_workspaces.* and coding_github.call action
/// stays a declared External destination but refuses a direct HTTP or MCP invocation with
/// `403 internal_action` before any backend request or ledger row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_coding_external_action_refuses_a_direct_call() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = CodingStub::start(json!({"ok": true})).await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let actions: Vec<(String, String)> = conveyor_actions::registry::registry()
        .iter()
        .filter(|spec| {
            conveyor_actions::integrations::external::is_coding_destination(spec.name.as_ref())
        })
        .map(|spec| (spec.name.to_string(), spec.mcp_name()))
        .collect();
    assert_eq!(
        actions.len(),
        28,
        "the 28 coding External actions are the broker-only set: {actions:?}"
    );

    let running = support::Running::start(&pg).await;
    let mut mcp = support::Mcp::connect(&running, "dev:alice").await;
    for (name, mcp_name) in &actions {
        let (status, response) = running
            .invoke(name, "dev:alice", json!({}), None, None, None)
            .await;
        assert_eq!(status, 403, "{name} over HTTP: {response}");
        assert_eq!(response["type"], "internal_action", "{name}: {response}");

        let result = mcp.call(mcp_name, json!({}), None).await;
        assert_eq!(
            result["isError"],
            json!(true),
            "{name} over MCP is refused: {result}"
        );
        assert!(
            result.to_string().contains("internal_action"),
            "{name} names internal_action over MCP: {result}"
        );
    }
    assert_eq!(
        stub.calls().await.len(),
        0,
        "no direct refusal reached the coding backend"
    );
    let ledger_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tool_call WHERE tenant_id = $1")
            .bind(seeded.tenant.as_uuid())
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the tool_call rows");
    assert_eq!(ledger_rows, 0, "no direct refusal wrote a tool_call row");
    let invocations: i64 =
        sqlx::query_scalar("SELECT count(*) FROM action_invocation WHERE tenant_id = $1")
            .bind(seeded.tenant.as_uuid())
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the action_invocation rows");
    assert_eq!(invocations, 0, "no direct refusal wrote an invocation row");
    running.shutdown().await;
    stub.stop();
}

// @verify=EXT.PATH.3 — the coding-jobs stub routes its declared /api/jobs path explicitly
// (an undeclared path is 404) and the test asserts the path reached on the wire.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coding_job_carries_the_callers_tenant_and_verbatim_body() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let stub = CodingStub::start(json!({"id": "job-1", "status": "queued"})).await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let running = support::Running::start(&pg).await;
    let run_id = seed_run(&pg, &seeded, None).await;
    bind_coding(&running, run_id).await;
    let body = coding_job_body();
    // The broker tool `coding.jobs_create` dispatches the declared `coding_jobs.create` External.
    assert!(
        conveyor_actions::integrations::external::is_coding_destination("coding_jobs.create"),
        "coding.jobs_create routes to the coding_jobs.create External destination"
    );
    let (status, response) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "coding.jobs_create",
                "input": body.clone(),
            }),
            None,
            Some("coding-job-carries-1"),
            None,
        )
        .await;
    assert_eq!(status, 200, "{response}");
    assert_eq!(
        response["output"],
        json!({"id": "job-1", "status": "queued"})
    );

    let calls = stub.calls().await;
    assert_eq!(calls.len(), 1, "the stub was called once: {calls:?}");
    let (method, uri, headers, sent) = &calls[0];
    assert_eq!(*method, axum::http::Method::POST);
    let expected = seeded.tenant.to_string();
    assert_eq!(
        uri.path(),
        "/api/jobs",
        "coding_jobs.create reaches its declared /api/jobs path"
    );
    assert_eq!(
        headers
            .get(conveyor_actions::invoke::TENANT_HEADER)
            .and_then(|value| value.to_str().ok()),
        Some(expected.as_str()),
        "the coding service sees the caller's tenant"
    );
    assert!(
        headers.get("x-actor-id").is_none(),
        "only model calls carry the billing actor: a coding job is not billed to a principal"
    );
    assert!(
        headers.get("x-project-id").is_none(),
        "only model calls carry the billing project"
    );
    assert_eq!(sent, &body, "an external input is passed through verbatim");

    running.shutdown().await;
    stub.stop();
}

/// @verify=CG-1.2 — a run whose capability agent holds the coding grant calls a coding tool
/// through the broker: the stub receives `POST /api/jobs` with the caller's tenant and body,
/// and the `tool_call` ledger records `coding.jobs_create` on the run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_agent_reaches_coding_through_the_broker() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = CodingStub::start(json!({"id": "job-1", "status": "queued"})).await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let running = support::Running::start(&pg).await;
    let (status, published) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the toolkits: {published}");

    let agent_id = seed_coding_agent(&pg, &seeded).await;
    let run_id = seed_run(&pg, &seeded, Some(agent_id)).await;

    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            "dev:alice",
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
    assert_eq!(
        status, 200,
        "bind the coding toolkit to the agent: {binding}"
    );

    let body = coding_job_body();
    let (status, response) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "coding.jobs_create",
                "input": body.clone(),
            }),
            None,
            Some("coding-job-call-1"),
            None,
        )
        .await;
    assert_eq!(status, 200, "the bound coding call: {response}");
    assert_eq!(response["output"]["id"], json!("job-1"), "{response}");

    let calls = stub.calls().await;
    assert_eq!(
        calls.len(),
        1,
        "exactly one coding destination call: {calls:?}"
    );
    let (method, uri, headers, sent) = &calls[0];
    assert_eq!(*method, axum::http::Method::POST);
    assert_eq!(uri.path(), "/api/jobs");
    let expected = seeded.tenant.to_string();
    assert_eq!(
        headers
            .get(conveyor_actions::invoke::TENANT_HEADER)
            .and_then(|value| value.to_str().ok()),
        Some(expected.as_str()),
        "the coding service sees the caller's tenant"
    );
    assert_eq!(
        sent, &body,
        "the coding service receives the caller's body verbatim"
    );

    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT tool_key, toolkit_key, status FROM tool_call
          WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the tool_call ledger");
    assert_eq!(
        rows,
        vec![(
            "coding.jobs_create".to_owned(),
            "coding".to_owned(),
            "ok".to_owned()
        )],
        "one call is one ledger row on the run"
    );

    let external_ref: Option<String> =
        sqlx::query_scalar("SELECT external_ref FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant.as_uuid())
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the run's external_ref");
    assert_eq!(
        external_ref.as_deref(),
        Some("job-1"),
        "the broker-dispatched coding job is recorded on the run"
    );

    running.shutdown().await;
    stub.stop();
}

/// @verify=CG-2.1 — a coding job created from a run's usage context through the broker is
/// recorded on the run's `external_ref`, without bumping the run's version.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coding_job_created_from_a_run_is_recorded_on_the_run() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = CodingStub::start(json!({"id": "job-42"})).await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let run_id = seed_run(&pg, &seeded, None).await;
    let running = support::Running::start(&pg).await;
    bind_coding(&running, run_id).await;
    let (status, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "coding.jobs_create",
                "input": coding_job_body(),
            }),
            None,
            Some("coding-job-run-ref-1"),
            None,
        )
        .await;
    assert_eq!(status, 200, "the bound coding job call: {body}");
    assert_eq!(body["output"], json!({"id": "job-42"}), "{body}");
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT tool_key, toolkit_key, status FROM tool_call
          WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(run_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the tool_call ledger");
    assert_eq!(
        rows,
        vec![(
            "coding.jobs_create".to_owned(),
            "coding".to_owned(),
            "ok".to_owned()
        )],
        "one call is one ledger row on the run"
    );

    let (external_ref, version): (Option<String>, i64) =
        sqlx::query_as("SELECT external_ref, version FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant.as_uuid())
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run row");
    assert_eq!(external_ref.as_deref(), Some("job-42"));
    assert_eq!(
        version, 1,
        "recording the ref does not bump the run's version"
    );
    running.shutdown().await;
    stub.stop();
}

/// @verify=CG-2.2 — a direct call outside `tools.call` (including one carrying a run usage
/// context) is refused `403 internal_action`, and a failed broker call from a run leaves every
/// run's `external_ref` untouched.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn external_ref_is_untouched_without_a_run_or_on_failure() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = CodingStub::start(json!({"id": "job-unattributed"})).await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let run_id = seed_run(&pg, &seeded, None).await;

    // A call outside `tools.call` with a run usage context: refused before any destination or
    // ledger row, so no job id can be written.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        coding_request(coding_job_body(), seeded.user_id, Some(usage_for(run_id))),
    )
    .await
    .expect_err("a direct run-context coding call is refused");
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "internal_action");
    assert_eq!(stub.calls().await.len(), 0, "the refusal made zero calls");

    // A broker call from the run whose destination fails.
    let running = support::Running::start(&pg).await;
    bind_coding(&running, run_id).await;
    stub.fail();
    let (status, failed) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "coding.jobs_create",
                "input": coding_job_body(),
            }),
            None,
            Some("coding-job-failing-1"),
            None,
        )
        .await;
    assert!(
        status >= 400,
        "the failing destination fails the call: {failed}"
    );

    let refs: Vec<Option<String>> =
        sqlx::query_scalar("SELECT external_ref FROM run WHERE tenant_id = $1")
            .bind(seeded.tenant.as_uuid())
            .fetch_all(&pg.super_pool)
            .await
            .expect("the run rows");
    assert_eq!(refs, vec![None], "no run was written by either call");
    running.shutdown().await;
    stub.stop();
}

/// @verify=CW-1.2 — the create schema mirrors the coding job contract: the kinds the service
/// accepts (including parity_schema and parity_behaviour; parity_perf remains refused), the
/// workspace source, the evaluate/repo_create/options/upgrade fields, the delivery options, and
/// neither the dropped top-level workspace fields.
#[test]
fn the_create_schema_mirrors_the_coding_contract() {
    let registry = conveyor_actions::registry::registry();
    let schema = registry
        .get("coding_jobs.create")
        .expect("declared")
        .input_schema();
    let properties = schema["properties"].as_object().expect("properties");
    assert!(!properties.contains_key("workspace_id"), "{schema}");
    assert!(!properties.contains_key("workspace"), "{schema}");

    let kind = deref(&schema, &schema["properties"]["kind"]);
    let kinds: Vec<String> = if let Some(values) = kind["enum"].as_array() {
        values
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(str::to_owned)
            .collect()
    } else {
        kind["oneOf"]
            .as_array()
            .map(|variants| {
                variants
                    .iter()
                    .filter_map(|variant| variant["const"].as_str())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    for expected in [
        "evaluate",
        "format",
        "lock",
        "repo_create",
        "sbom",
        "image_scan",
        "parity_schema",
        "parity_behaviour",
    ] {
        assert!(
            kinds.iter().any(|value| value == expected),
            "kind {expected} missing: {kinds:?}"
        );
    }
    assert!(
        !kinds.iter().any(|value| value == "parity_perf"),
        "rejected kind parity_perf must not be offered: {kinds:?}"
    );

    let input = deref(&schema, &schema["properties"]["input"]);
    let input_props = input["properties"].as_object().expect("input properties");
    for field in [
        "options",
        "evaluate",
        "repo_create",
        "upgrade",
        "read",
        "source",
    ] {
        assert!(
            input_props.contains_key(field),
            "input.{field} missing from {input}"
        );
    }

    // The source discriminator names the workspace kind and the output spec carries the
    // iterative-delivery options.
    let source = deref(&schema, non_null(&schema, &input_props["source"]));
    let source_text = serde_json::to_string(source).expect("serialise");
    assert!(
        source_text.contains("\"workspace\""),
        "source names the workspace kind: {source_text}"
    );
    let output = deref(&schema, non_null(&schema, &input_props["output"]));
    let output_text = serde_json::to_string(output).expect("serialise");
    for field in ["branch", "commit_message", "draft"] {
        assert!(
            output_text.contains(field),
            "output.{field} missing: {output_text}"
        );
    }

    // A workspace-source evaluate body validates at the broker.
    let body = json!({
        "kind": "evaluate",
        "input": {
            "source": {"kind": "workspace", "id": "ws-1"},
            "evaluate": {
                "changes": [{"op": "write", "path": "a.txt", "text": "x\n"}],
                "expected_revision": 2
            },
            "options": {"test_filter": "test(needle)"}
        }
    });
    let errors = conveyor_actions::spec::validate_input(&schema, &body);
    assert!(errors.is_empty(), "the evaluate body validates: {errors:?}");
}

/// @verify=COD-DUP4-SCHEMA — the create schema mirrors the coding analyze duplication
/// contract: the `duplication` family, `analyze.scope`, and the closed `analyze.duplication`
/// options including `granularity` symbol|block|both and the bounded block thresholds, plus the
/// additive `coding.duplication/6` fields `mode`, `budget.max_pairs_verified` and `cursor`. The
/// broker validates valid bodies and refuses unknown fields and out-of-range values before any
/// backend call.
#[test]
fn the_create_schema_mirrors_the_analyze_duplication_contract() {
    let registry = conveyor_actions::registry::registry();
    let schema = registry
        .get("coding_jobs.create")
        .expect("declared")
        .input_schema();
    let input = deref(&schema, &schema["properties"]["input"]);
    let input_props = input["properties"].as_object().expect("input properties");
    let analyze = deref(&schema, non_null(&schema, &input_props["analyze"]));
    let analyze_props = analyze["properties"]
        .as_object()
        .expect("analyze properties");
    for field in ["families", "scope", "duplication"] {
        assert!(
            analyze_props.contains_key(field),
            "input.analyze.{field} missing from {analyze}"
        );
    }

    let family = deref(&schema, &analyze_props["families"]["items"]);
    let families: Vec<&str> = family["enum"]
        .as_array()
        .expect("family enum")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for expected in [
        "structure",
        "complexity",
        "duplication",
        "dependency",
        "quality",
        "hunts",
    ] {
        assert!(
            families.contains(&expected),
            "analyze family {expected} missing: {families:?}"
        );
    }

    let scope = deref(&schema, non_null(&schema, &analyze_props["scope"]));
    let scope_props = scope["properties"].as_object().expect("scope properties");
    for field in ["path_prefix", "include", "exclude", "languages"] {
        assert!(
            scope_props.contains_key(field),
            "input.analyze.scope.{field} missing from {scope}"
        );
    }

    let duplication = deref(&schema, non_null(&schema, &analyze_props["duplication"]));
    let dup_props = duplication["properties"]
        .as_object()
        .expect("duplication properties");
    for field in [
        "config",
        "mode",
        "budget",
        "cursor",
        "min_tokens",
        "min_lines",
        "min_similarity_bp",
        "kinds",
        "threshold_bp",
        "report",
        "granularity",
        "block_min_tokens",
        "block_min_lines",
        "use_default_excludes",
    ] {
        assert!(
            dup_props.contains_key(field),
            "input.analyze.duplication.{field} missing from {duplication}"
        );
    }
    let granularity = deref(&schema, &dup_props["granularity"]);
    let granularities: Vec<&str> = granularity["enum"]
        .as_array()
        .expect("granularity enum")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        granularities,
        vec!["symbol", "block", "both"],
        "granularity enum: {granularity}"
    );
    let mode = deref(&schema, &dup_props["mode"]);
    let modes: Vec<&str> = mode["enum"]
        .as_array()
        .expect("mode enum")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(modes, vec!["bounded", "exhaustive"], "mode enum: {mode}");
    let budget = deref(&schema, non_null(&schema, &dup_props["budget"]));
    let budget_props = budget["properties"].as_object().expect("budget properties");
    assert!(
        budget_props.contains_key("max_pairs_verified"),
        "budget.max_pairs_verified missing from {budget}"
    );
    assert_eq!(
        budget_props["max_pairs_verified"]["minimum"].as_u64(),
        Some(1),
        "max_pairs_verified minimum: {budget}"
    );
    assert_eq!(
        budget["additionalProperties"],
        json!(false),
        "budget is a closed schema: {budget}"
    );
    assert!(
        dup_props.contains_key("cursor"),
        "input.analyze.duplication.cursor missing from {duplication}"
    );
    for (field, minimum, maximum) in [
        ("block_min_tokens", 1, 10_000),
        ("block_min_lines", 1, 1_000),
        ("min_tokens", 1, 100_000),
        ("min_lines", 1, 10_000),
        ("min_similarity_bp", 0, 10_000),
        ("threshold_bp", 0, 10_000),
    ] {
        let bound = &dup_props[field];
        assert_eq!(
            bound["minimum"].as_u64(),
            Some(minimum),
            "{field} minimum: {bound}"
        );
        assert_eq!(
            bound["maximum"].as_u64(),
            Some(maximum),
            "{field} maximum: {bound}"
        );
    }

    let valid = json!({
        "kind": "analyze",
        "input": {
            "source": {"kind": "inline", "files": [{"path": "src/lib.rs", "text": "fn a() {}\n"}]},
            "analyze": {
                "families": ["duplication"],
                "scope": {
                    "path_prefix": "src",
                    "include": ["**/*.rs"],
                    "exclude": ["target/**"],
                    "languages": ["rust"]
                },
                "duplication": {
                    "config": "repo",
                    "mode": "exhaustive",
                    "budget": {"max_pairs_verified": 1000},
                    "cursor": "pairs:0",
                    "min_tokens": 10,
                    "min_lines": 1,
                    "min_similarity_bp": 6500,
                    "kinds": ["exact", "normalized", "near"],
                    "threshold_bp": 1000,
                    "report": "artifact",
                    "granularity": "both",
                    "block_min_tokens": 40,
                    "block_min_lines": 4,
                    "use_default_excludes": true
                }
            }
        }
    });
    let errors = conveyor_actions::spec::validate_input(&schema, &valid);
    assert!(
        errors.is_empty(),
        "the analyze duplication body validates: {errors:?}"
    );

    for (field, bad) in [
        ("input.analyze.duplication.granularity", json!("token")),
        ("input.analyze.duplication.block_min_tokens", json!(0)),
        ("input.analyze.duplication.block_min_tokens", json!(10_001)),
        ("input.analyze.duplication.block_min_lines", json!(0)),
        ("input.analyze.duplication.block_min_lines", json!(1_001)),
        ("input.analyze.duplication.mode", json!("full")),
        (
            "input.analyze.duplication.budget.max_pairs_verified",
            json!(0),
        ),
        (
            "input.analyze.duplication.budget.unknown_option",
            json!(true),
        ),
        ("input.analyze.duplication.cursor", json!(7)),
        ("input.analyze.duplication.unknown_option", json!(true)),
        ("input.analyze.unknown_option", json!(true)),
    ] {
        let mut body = valid.clone();
        let parts: Vec<&str> = field.split('.').collect();
        let mut cursor = &mut body;
        for part in &parts[..parts.len() - 1] {
            cursor = cursor
                .get_mut(*part)
                .unwrap_or_else(|| panic!("path {field} missing at {part}"));
        }
        cursor[parts[parts.len() - 1]] = bad.clone();
        let errors = conveyor_actions::spec::validate_input(&schema, &body);
        assert!(
            !errors.is_empty(),
            "{field}={bad} must be refused by the closed schema"
        );
    }
}

/// @verify=COD-DUP4-SUBMIT — an analyze duplication request with block granularity and block
/// thresholds is submitted verbatim to the coding service's POST /api/jobs with the caller's
/// tenant; the worker's capability gate (sandbox_not_configured) stays the coding service's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_analyze_duplication_job_is_submitted_verbatim() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = CodingStub::start(json!({"id": "job-dup-4", "status": "queued"})).await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let running = support::Running::start(&pg).await;
    let run_id = seed_run(&pg, &seeded, None).await;
    bind_coding(&running, run_id).await;
    let body = json!({
        "kind": "analyze",
        "input": {
            "source": {"kind": "inline", "files": [{"path": "src/lib.rs", "text": "fn a() {}\n"}]},
            "analyze": {
                "families": ["duplication"],
                "scope": {"path_prefix": "src", "languages": ["rust"]},
                "duplication": {
                    "granularity": "both",
                    "block_min_tokens": 30,
                    "block_min_lines": 3,
                    "report": "artifact"
                }
            }
        },
        "idempotency_key": "analyze-dup-4"
    });
    let (status, response) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "coding.jobs_create",
                "input": body.clone(),
            }),
            None,
            Some("analyze-dup-4"),
            None,
        )
        .await;
    assert_eq!(status, 200, "{response}");
    assert_eq!(
        response["output"],
        json!({"id": "job-dup-4", "status": "queued"})
    );

    let calls = stub.calls().await;
    assert_eq!(calls.len(), 1, "the stub was called once: {calls:?}");
    let (method, uri, headers, sent) = &calls[0];
    assert_eq!(*method, axum::http::Method::POST);
    assert_eq!(uri.path(), "/api/jobs");
    assert_eq!(
        headers
            .get(conveyor_actions::invoke::TENANT_HEADER)
            .and_then(|value| value.to_str().ok()),
        Some(seeded.tenant.to_string().as_str()),
        "the coding service sees the caller's tenant"
    );
    assert_eq!(
        sent, &body,
        "the analyze duplication body is passed through verbatim"
    );

    running.shutdown().await;
    stub.stop();
}

/// @verify=COD-DUP5-ARTIFACT-SCHEMA — `coding_jobs.artifacts` mirrors the coding service's
/// closed artifact fetch: an external POST `/api/jobs/artifacts` read accepting `{id, kind,
/// source?}` and refusing unknown fields and an empty id; the coding toolkit registers
/// `jobs_artifacts` as a read tool.
#[test]
fn the_artifacts_action_mirrors_the_coding_artifact_request() {
    let registry = conveyor_actions::registry::registry();
    let spec = registry
        .get("coding_jobs.artifacts")
        .expect("coding_jobs.artifacts registered");
    assert_eq!(spec.kind, ActionKind::External);
    assert_eq!(spec.effect, Effect::Read);
    assert!(
        spec.idempotent,
        "an artifact fetch is a read and idempotent"
    );
    assert_eq!(spec.timeout_ms, 30_000);
    assert_eq!(
        spec.scopes.as_ref(),
        [Scope::IntegrationsRead],
        "an artifact fetch is an integrations read"
    );
    match &spec.handler {
        HandlerRef::External {
            service,
            method,
            path,
            ..
        } => {
            assert_eq!(&**service, "coding");
            assert_eq!(&**method, "POST");
            assert_eq!(&**path, "/api/jobs/artifacts");
        }
        other => panic!("coding_jobs.artifacts is not an external handler: {other:?}"),
    }

    let schema = spec.input_schema();
    let properties = schema["properties"].as_object().expect("properties");
    for field in ["id", "kind", "source"] {
        assert!(
            properties.contains_key(field),
            "coding_jobs.artifacts lacks {field}: {schema}"
        );
    }
    let required: Vec<&str> = schema["required"]
        .as_array()
        .expect("required")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(required.contains(&"id"), "{schema}");
    assert!(required.contains(&"kind"), "{schema}");
    assert!(
        !required.contains(&"source"),
        "source is optional for a single-source job: {schema}"
    );
    let kind = deref(&schema, &properties["kind"]);
    let kinds: Vec<&str> = if let Some(values) = kind["enum"].as_array() {
        values.iter().filter_map(Value::as_str).collect()
    } else {
        kind["oneOf"]
            .as_array()
            .unwrap_or_else(|| panic!("kind enum: {kind}"))
            .iter()
            .filter_map(|variant| variant["const"].as_str())
            .collect()
    };
    assert_eq!(kinds, vec!["duplication_report"], "kind enum: {kind}");

    let valid = json!({"id": "job-dup-5", "kind": "duplication_report"});
    assert!(
        validate_input(&schema, &valid).is_empty(),
        "the artifact request validates: {:?}",
        validate_input(&schema, &valid)
    );
    let with_source = json!({
        "id": "job-dup-5",
        "kind": "duplication_report",
        "source": "target"
    });
    assert!(
        validate_input(&schema, &with_source).is_empty(),
        "the multi-source artifact request validates: {:?}",
        validate_input(&schema, &with_source)
    );
    for (name, bad) in [
        (
            "unknown field",
            json!({
                "id": "job-dup-5",
                "kind": "duplication_report",
                "format": "coding.duplication/5"
            }),
        ),
        ("empty id", json!({"id": "", "kind": "duplication_report"})),
        (
            "unknown kind",
            json!({"id": "job-dup-5", "kind": "sbom_report"}),
        ),
        ("missing id", json!({"kind": "duplication_report"})),
    ] {
        let errors = validate_input(&schema, &bad);
        assert!(!errors.is_empty(), "{name} must be refused: {bad}");
    }

    let manifests = conveyor_actions::toolkits::manifest::manifests().expect("manifests validate");
    let coding = manifests
        .iter()
        .find(|manifest| manifest.key == "coding")
        .expect("coding toolkit");
    let tool = coding
        .tools
        .iter()
        .find(|tool| tool.key == "jobs_artifacts")
        .expect("coding toolkit lacks jobs_artifacts");
    assert_eq!(tool.action, "coding_jobs.artifacts");
    assert!(
        tool.idempotency.is_none() && tool.verification.is_none() && tool.verify.is_none(),
        "a read tool carries no write verification: {tool:?}"
    );
}

/// @verify=COD-DUP5-ARTIFACT-CALL — an artifact read `{id, kind: "duplication_report"}`
/// reaches the coding service's POST `/api/jobs/artifacts` unchanged with the caller's tenant,
/// and the returned JSON report document passes through unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_artifact_read_is_submitted_verbatim() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let report = json!({
        "format": "coding.duplication/5",
        "engine": {
            "name": "coding-duplication",
            "version": "5.0.0",
            "contract": "coding.duplication/5"
        },
        "clusters": [{
            "cluster_id": "cluster-1",
            "same_file": false,
            "overlap_lines": 0,
            "actionable": true
        }],
        "units": {"per_file": []}
    });
    let stub = CodingStub::start(report.clone()).await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let running = support::Running::start(&pg).await;
    let run_id = seed_run(&pg, &seeded, None).await;
    bind_coding(&running, run_id).await;
    let body = json!({"id": "job-dup-5", "kind": "duplication_report"});
    let (status, response) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "coding.jobs_artifacts",
                "input": body.clone(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{response}");
    assert_eq!(
        response["output"], report,
        "the stored report document passes through unchanged"
    );

    let calls = stub.calls().await;
    assert_eq!(calls.len(), 1, "the stub was called once: {calls:?}");
    let (method, uri, headers, sent) = &calls[0];
    assert_eq!(*method, axum::http::Method::POST);
    assert_eq!(uri.path(), "/api/jobs/artifacts");
    assert_eq!(
        headers
            .get(conveyor_actions::invoke::TENANT_HEADER)
            .and_then(|value| value.to_str().ok()),
        Some(seeded.tenant.to_string().as_str()),
        "the coding service sees the caller's tenant"
    );
    assert_eq!(
        sent, &body,
        "the artifact request body is passed through verbatim"
    );

    running.shutdown().await;
    stub.stop();
}

/// Resolve a local `$ref` against the schema root (schemars emits definitions under `$defs`).
fn deref<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let Some(reference) = schema.get("$ref").and_then(Value::as_str) else {
        return schema;
    };
    let path = reference
        .strip_prefix("#/")
        .unwrap_or_else(|| panic!("not a local ref: {reference}"));
    let mut current = root;
    for segment in path.split('/') {
        let segment = segment.replace("~1", "/").replace("~0", "~");
        current = current
            .get(&segment)
            .unwrap_or_else(|| panic!("unresolved ref {reference}"));
    }
    current
}

/// Resolve an `Option<T>` schema's non-null branch (`anyOf: [T, null]`).
fn non_null<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let Some(branches) = schema.get("anyOf").and_then(Value::as_array) else {
        return schema;
    };
    let chosen = branches
        .iter()
        .find(|branch| branch.get("type").and_then(Value::as_str) != Some("null"))
        .unwrap_or_else(|| panic!("no non-null branch in {schema}"));
    deref(root, chosen)
}
