//! conveyor#3178 (T14/T13) — publish the GitHub gateway toolkit and bind the conveyor tenant's
//! `github` and `coding` toolkits under sealed credential aliases.
//!
//! Construction proof on ephemeral Postgres 19 and a local HTTP stub for the `coding`
//! destination (`CONVEYOR_EXTERNAL_CODING_URL`). Every call goes through the real broker:
//! `toolkits.publish` copies the effect class from the live `ActionSpec`, `tool_bindings.create`
//! pins the version and names the sealed credential alias, `tools.probe` probes the destination
//! health path, and `tools.call` resolves, dispatches and ledgers one `tool_call` row. The live
//! probe and one live read are filed under `docs/evidence/t14/live/2026-12-21/`.

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use conveyor_domain::TenantId;
use conveyor_store::{begin_scoped, tool};
use serde_json::{Value, json};
use uuid::Uuid;

/// `CONVEYOR_EXTERNAL_CODING_URL` is process-global: one test at a time.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const CODING_URL: &str = "CONVEYOR_EXTERNAL_CODING_URL";
const GITHUB_TOKEN_VALUE: &str = "fixture-github-3178";
const LICENCE_TOKEN_VALUE: &str = "fixture-licence-3178";
const TENANT_BINDINGS: &str = include_str!("../../../seed/tenant-tool-bindings.json");

#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    authorization: Option<String>,
    tenant: Option<String>,
    body: Option<Value>,
}

#[derive(Clone)]
struct StubState {
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<Seen>>>,
    github_reply: Arc<Mutex<Value>>,
    coding_reply: Arc<Mutex<Value>>,
}

async fn answer(
    State(state): State<StubState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Option<axum::Json<Value>>,
) -> Response {
    state.hits.fetch_add(1, Ordering::SeqCst);
    let authorization = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let tenant = headers
        .get("x-tenant-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    state.seen.lock().expect("stub seen").push(Seen {
        method: method.as_str().to_owned(),
        path: uri.path().to_owned(),
        authorization,
        tenant,
        body: body.map(|axum::Json(value)| value),
    });
    match uri.path() {
        "/health" => (StatusCode::OK, axum::Json(json!({"health": true}))).into_response(),
        "/api/github" => {
            let reply = state.github_reply.lock().expect("github reply").clone();
            (StatusCode::OK, axum::Json(reply)).into_response()
        }
        "/api/jobs/status" => {
            let reply = state.coding_reply.lock().expect("coding reply").clone();
            (StatusCode::OK, axum::Json(reply)).into_response()
        }
        _ => (StatusCode::OK, axum::Json(json!({"stub": true}))).into_response(),
    }
}

struct Stub {
    base: String,
    state: StubState,
}

impl Stub {
    async fn start() -> Stub {
        let state = StubState {
            hits: Arc::new(AtomicUsize::new(0)),
            seen: Arc::new(Mutex::new(Vec::new())),
            github_reply: Arc::new(Mutex::new(json!({
                "number": 3178,
                "title": "T14/T13: publish and bind the GitHub gateway and coding toolkits for the conveyor tenant",
                "state": "open"
            }))),
            coding_reply: Arc::new(Mutex::new(json!({
                "id": "job-1",
                "status": "succeeded"
            }))),
        };
        let app = axum::Router::new()
            .fallback(answer)
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the coding stub");
        let address = listener.local_addr().expect("stub address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{address}"),
            state,
        }
    }

    fn hits(&self) -> usize {
        self.state.hits.load(Ordering::SeqCst)
    }

    fn seen(&self) -> Vec<Seen> {
        self.state.seen.lock().expect("stub seen").clone()
    }

    fn calls_to(&self, path: &str) -> Vec<Seen> {
        self.seen()
            .into_iter()
            .filter(|call| call.path == path)
            .collect()
    }
}

struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(CODING_URL, &stub.base);
        let run_id = seed_run(&pg, seeded.tenant).await;
        seal(&pg, seeded.tenant, "github.token", GITHUB_TOKEN_VALUE).await;
        seal(&pg, seeded.tenant, "licence.token", LICENCE_TOKEN_VALUE).await;
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            tenant: seeded.tenant,
            run_id,
            stub,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, "dev:alice", input, None, None, None)
            .await
    }

    async fn publish(&self) {
        let (status, body) = self.invoke("toolkits.publish", json!({})).await;
        assert_eq!(status, 200, "publish the embedded toolkits: {body}");
    }

    async fn bind(&self, toolkit_key: &str, ceiling: &str, alias: &str) -> Value {
        let (status, body) = self
            .invoke(
                "tool_bindings.create",
                json!({
                    "run_id": self.run_id,
                    "toolkit_key": toolkit_key,
                    "effect_ceiling": ceiling,
                    "credential_alias": alias,
                }),
            )
            .await;
        assert_eq!(status, 200, "bind {toolkit_key}: {body}");
        body["output"].clone()
    }

    async fn disable(&self, binding: &Value) {
        let id = binding["id"].as_str().expect("binding id");
        let version = binding["version"]
            .as_i64()
            .expect("binding version")
            .to_string();
        let (status, body) = self
            .running
            .invoke(
                "tool_bindings.update",
                "dev:alice",
                json!({"id": id, "enabled": false}),
                Some(&version),
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "disable binding: {body}");
        assert_eq!(body["output"]["enabled"], false, "{body}");
    }

    async fn call(&self, name: &str, input: Value) -> (u16, Value) {
        self.invoke(
            "tools.call",
            json!({"run_id": self.run_id, "tool": name, "input": input}),
        )
        .await
    }

    async fn ledger(&self) -> Vec<tool::ToolCallRow> {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("a scoped read");
        let rows = tool::calls_for_run(&mut tx, self.tenant, self.run_id)
            .await
            .expect("read the ledger");
        tx.commit().await.expect("commit the read");
        rows
    }

    async fn toolkit_status(&self, key: &str) -> (String, i64) {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("a scoped read");
        let row = tool::latest_toolkit(&mut tx, self.tenant, key)
            .await
            .expect("read the toolkit")
            .expect("the toolkit exists");
        tx.commit().await.expect("commit the read");
        (row.status, row.toolkit_version)
    }

    async fn tool_rows(&self, key: &str) -> Vec<tool::ToolRow> {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("a scoped read");
        let toolkit = tool::latest_toolkit(&mut tx, self.tenant, key)
            .await
            .expect("read the toolkit")
            .expect("the toolkit exists");
        let rows = tool::tools_of(&mut tx, self.tenant, toolkit.id)
            .await
            .expect("read the toolkit's tools");
        tx.commit().await.expect("commit the read");
        rows
    }
}

async fn seal(pg: &support::Pg, tenant: TenantId, name: &str, value: &str) {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the secret write");
    conveyor_store::secret::create_secret_tx(&mut tx, tenant, name, value.as_bytes(), "tenant")
        .await
        .expect("seal the credential");
    tx.commit().await.expect("commit the secret write");
}

async fn seed_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("TBIND-{}", Uuid::now_v7().simple()))
    .bind("Toolkit bindings proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the fixture");
    run_id
}

const READ_OPS: [&str; 15] = [
    "issues_get",
    "issues_list",
    "issues_milestones_list",
    "branches_list",
    "branches_get",
    "commits_get",
    "commits_compare",
    "pulls_get",
    "pulls_list",
    "pulls_list_files",
    "pulls_checks",
    "actions_runs_list",
    "actions_runs_get",
    "actions_runs_logs",
    "workflows_list",
];

/// @verify=TOOLBINDP1.1 — the published GitHub toolkit reports its pinned version, passes its
/// probe, and carries an explicit effect class for every tool (write tools declare idempotency
/// and verification; read tools do not).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn toolbindp1_1_published_github_toolkit_probes_and_declares_effects() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;

    let (status, version) = fixture.toolkit_status("github").await;
    assert_eq!(
        (status.as_str(), version),
        ("published", 1),
        "the github toolkit is published as an immutable version"
    );

    let rows = fixture.tool_rows("github").await;
    assert_eq!(rows.len(), 37, "all 37 gateway operations published");
    let mut reads = 0;
    let mut writes = 0;
    for row in &rows {
        match row.effect.as_str() {
            "read" => {
                reads += 1;
                assert_eq!(row.idempotency, "optional", "{}", row.key);
                assert!(
                    READ_OPS.contains(&row.key.as_str()),
                    "{} is a declared read operation",
                    row.key
                );
            }
            "write" => {
                writes += 1;
                assert!(
                    !READ_OPS.contains(&row.key.as_str()),
                    "{} is not a read operation",
                    row.key
                );
                assert_eq!(
                    row.idempotency, "required",
                    "write tool {} declares its idempotency contract",
                    row.key
                );
                assert!(
                    row.meta
                        .get("verification")
                        .and_then(Value::as_str)
                        .is_some(),
                    "write tool {} declares its read-back verification: {}",
                    row.key,
                    row.meta
                );
            }
            other => panic!("{} carries an undeclared effect class {other:?}", row.key),
        }
    }
    assert_eq!(reads, READ_OPS.len(), "15 read tools");
    assert_eq!(writes, 22, "22 write tools");
    assert!(
        !rows.iter().any(|row| row.effect.is_empty()),
        "no tool is exposed without an effect class"
    );

    let (code, probe) = fixture
        .invoke("tools.probe", json!({"toolkit": "github"}))
        .await;
    assert_eq!(code, 200, "probe github: {probe}");
    let row = &probe["output"]["toolkits"][0];
    assert_eq!(row["key"], "github", "{probe}");
    assert_eq!(row["toolkit_version"], 1, "{probe}");
    assert_eq!(row["probe"], "live", "{probe}");
    assert_eq!(row["http_status"], 200, "{probe}");
    assert!(row["latency_ms"].is_number(), "{probe}");
    assert_eq!(
        fixture.stub.calls_to("/health").len(),
        1,
        "the probe performed one read-only health call"
    );
    assert!(
        fixture.ledger().await.is_empty(),
        "a probe is not a tool call ledger row"
    );
}

/// @verify=TOOLBINDP1.2 — a bound run calls github.issues_get through the broker with the sealed
/// `github.token` alias; one tool_call row records version, latency and status, and the token is
/// never returned in the result.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn toolbindp1_2_bound_job_reads_github_with_sealed_alias() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;
    let binding = fixture.bind("github", "read", "github.token").await;
    assert_eq!(binding["enabled"], true, "{binding}");
    assert_eq!(binding["credential_alias"], "github.token", "{binding}");
    assert_eq!(binding["toolkit_version"], 1, "{binding}");

    let input = json!({
        "op": "issues_get",
        "repo": "nonagenticai/conveyor",
        "issue_number": 3178
    });
    let (code, body) = fixture.call("github.issues_get", input.clone()).await;
    assert_eq!(code, 200, "the bound github read succeeds: {body}");
    assert_eq!(body["output"]["number"], 3178, "{body}");
    assert_eq!(body["output"]["state"], "open", "{body}");

    let calls = fixture.stub.calls_to("/api/github");
    assert_eq!(
        calls.len(),
        1,
        "one call reached the coding gateway: {calls:?}"
    );
    assert_eq!(calls[0].method, "POST");
    let expected_auth = format!("Bearer {GITHUB_TOKEN_VALUE}");
    assert_eq!(
        calls[0].authorization.as_deref(),
        Some(expected_auth.as_str()),
        "the sealed github.token alias resolved as the bearer"
    );
    let tenant_text = fixture.tenant.to_string();
    assert_eq!(
        calls[0].tenant.as_deref(),
        Some(tenant_text.as_str()),
        "the engine's tenant header names the calling tenant"
    );
    assert_eq!(
        calls[0].body.as_ref(),
        Some(&input),
        "the gateway request is passed through verbatim"
    );
    assert!(
        !body.to_string().contains(GITHUB_TOKEN_VALUE),
        "the sealed token is not returned in the result: {body}"
    );

    let ledger = fixture.ledger().await;
    assert_eq!(
        ledger.len(),
        1,
        "one tool_call row for the call: {ledger:?}"
    );
    let row = &ledger[0];
    assert_eq!(row.tool_key, "github.issues_get");
    assert_eq!(row.toolkit_key, "github");
    assert_eq!(row.toolkit_version, 1, "the pinned version is recorded");
    assert_eq!(row.status, "ok");
    assert_eq!(row.http_status, Some(200));
    assert!(
        row.latency_ms >= 0,
        "latency is recorded: {}",
        row.latency_ms
    );
    assert_eq!(row.credential_alias.as_deref(), Some("github.token"));
    assert!(
        !format!("{row:?}").contains(GITHUB_TOKEN_VALUE),
        "the ledger carries the alias name, never the sealed plaintext"
    );
}

/// @verify=TOOLBINDP2.1 — the seeded conveyor-tenant declaration names enabled github and
/// coding bindings with their sealed aliases; a run bound to each calls its read tool, both
/// probes pass, and both calls are recorded in tool_call with the pinned toolkit version.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn toolbindp2_1_seeded_tenant_bindings_call_both_read_tools() {
    let _serial = SERIAL.lock().await;
    let declaration: Value =
        serde_json::from_str(TENANT_BINDINGS).expect("seed/tenant-tool-bindings.json parses");
    assert_eq!(declaration["tenant"], "nonagentic", "{declaration}");
    let bindings = declaration["bindings"].as_array().expect("bindings array");
    let alias_for = |toolkit: &str| -> String {
        bindings
            .iter()
            .find(|entry| entry["toolkit_key"] == toolkit)
            .and_then(|entry| entry["credential_alias"].as_str())
            .unwrap_or_else(|| panic!("declaration names no {toolkit} binding"))
            .to_owned()
    };
    assert_eq!(alias_for("github"), "github.token");
    assert_eq!(alias_for("coding"), "licence.token");
    for toolkit in ["github", "coding"] {
        let agents: Vec<&str> = bindings
            .iter()
            .filter(|entry| entry["toolkit_key"] == toolkit)
            .flat_map(|entry| {
                entry["agent_keys"]
                    .as_array()
                    .expect("agent_keys array")
                    .iter()
                    .filter_map(Value::as_str)
            })
            .collect();
        for required in ["backend_engineer", "qa_engineer", "reviewer"] {
            assert!(
                agents.contains(&required),
                "the {toolkit} declaration binds {required}: {agents:?}"
            );
        }
    }

    let fixture = Fixture::new().await;
    fixture.publish().await;
    let github_binding = fixture.bind("github", "read", "github.token").await;
    let coding_binding = fixture.bind("coding", "read", "licence.token").await;
    assert_eq!(github_binding["enabled"], true, "{github_binding}");
    assert_eq!(coding_binding["enabled"], true, "{coding_binding}");

    for toolkit in ["github", "coding"] {
        let (code, probe) = fixture
            .invoke("tools.probe", json!({"toolkit": toolkit}))
            .await;
        assert_eq!(code, 200, "probe {toolkit}: {probe}");
        let row = &probe["output"]["toolkits"][0];
        assert_eq!(row["key"], toolkit, "{probe}");
        assert_eq!(row["probe"], "live", "{probe}");
        assert_eq!(row["http_status"], 200, "{probe}");
    }

    let (code, github_body) = fixture
        .call(
            "github.issues_get",
            json!({"op": "issues_get", "repo": "nonagenticai/conveyor", "issue_number": 3178}),
        )
        .await;
    assert_eq!(code, 200, "github read: {github_body}");
    let (code, coding_body) = fixture
        .call("coding.jobs_get", json!({"id": "job-1"}))
        .await;
    assert_eq!(code, 200, "coding read: {coding_body}");
    assert_eq!(coding_body["output"]["id"], "job-1", "{coding_body}");

    let ledger = fixture.ledger().await;
    assert_eq!(ledger.len(), 2, "one ledger row per call: {ledger:?}");
    let github_row = ledger
        .iter()
        .find(|row| row.tool_key == "github.issues_get")
        .expect("the github call is ledgered");
    let coding_row = ledger
        .iter()
        .find(|row| row.tool_key == "coding.jobs_get")
        .expect("the coding call is ledgered");
    for row in [github_row, coding_row] {
        assert_eq!(row.toolkit_version, 1, "the pinned version is recorded");
        assert_eq!(row.status, "ok");
        assert_eq!(row.http_status, Some(200));
        assert!(row.latency_ms >= 0);
    }
    assert_eq!(github_row.credential_alias.as_deref(), Some("github.token"));
    assert_eq!(
        coding_row.credential_alias.as_deref(),
        Some("licence.token")
    );
    let github_auth = format!("Bearer {GITHUB_TOKEN_VALUE}");
    let coding_auth = format!("Bearer {LICENCE_TOKEN_VALUE}");
    assert_eq!(
        fixture.stub.calls_to("/api/github")[0]
            .authorization
            .as_deref(),
        Some(github_auth.as_str())
    );
    assert_eq!(
        fixture.stub.calls_to("/api/jobs/status")[0]
            .authorization
            .as_deref(),
        Some(coding_auth.as_str())
    );
    assert!(!github_body.to_string().contains(GITHUB_TOKEN_VALUE));
    assert!(!coding_body.to_string().contains(LICENCE_TOKEN_VALUE));
}

/// @verify=TOOLBINDP2.2 — a job whose binding is absent or disabled is refused `409
/// tool_not_ready` by the broker and records no backend call and no tool_call row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn toolbindp2_2_absent_or_disabled_binding_is_409_without_backend_call() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;

    let calls = [
        (
            "github.issues_get",
            json!({"op": "issues_get", "repo": "nonagenticai/conveyor", "issue_number": 3178}),
        ),
        ("coding.jobs_get", json!({"id": "job-1"})),
    ];
    let hits = fixture.stub.hits();
    for (tool_name, input) in calls.clone() {
        let (code, body) = fixture.call(tool_name, input).await;
        assert_eq!(code, 409, "{tool_name} without a binding: {body}");
        assert_eq!(body["type"], "tool_not_ready", "{body}");
        assert_eq!(body["errors"][0]["field"], "tool", "{body}");
    }
    assert_eq!(
        fixture.stub.hits(),
        hits,
        "a missing binding is refused before any backend call"
    );
    assert!(
        fixture.ledger().await.is_empty(),
        "no tool_call row is recorded for an unbound refusal"
    );

    let github_binding = fixture.bind("github", "read", "github.token").await;
    let coding_binding = fixture.bind("coding", "read", "licence.token").await;
    fixture.disable(&github_binding).await;
    fixture.disable(&coding_binding).await;

    for (tool_name, input) in calls {
        let (code, body) = fixture.call(tool_name, input).await;
        assert_eq!(code, 409, "{tool_name} with a disabled binding: {body}");
        assert_eq!(body["type"], "tool_not_ready", "{body}");
    }
    assert_eq!(
        fixture.stub.hits(),
        hits,
        "a disabled binding is refused before any backend call"
    );
    assert!(
        fixture.ledger().await.is_empty(),
        "no tool_call row is recorded for a disabled binding"
    );
}
