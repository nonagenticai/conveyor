//! T15 — BYO MCP: register, discover, bind a narrowed subset and audit every call
//! (SPEC_V2 §11.3 steps 5–7, §11.5 item 2, D42; issue #86).
//!
//! The MCP endpoint is a real streamable-HTTP server started in the test — the same `rmcp`
//! transport the conveyor serves, exercised as a client. The issue's default is applied:
//! `rmcp`'s client transport on the existing pin, no second MCP stack.
//!
//! Scenario names are the issue's `Verify:` targets.

use crate::blog_support;
use crate::support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_domain::TenantId;
use conveyor_store as store;
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData as McpError,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::StreamableHttpServerConfig;
use rmcp::transport::streamable_http_server::StreamableHttpService;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use serde_json::{Value, json};
use uuid::Uuid;

/// The BYO server's two tools and its call counter.
#[derive(Clone)]
struct ByoServer {
    calls: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<(String, Value)>>>,
}

fn input_schema(properties: Value) -> Arc<serde_json::Map<String, Value>> {
    Arc::new(
        json!({
            "type": "object",
            "properties": properties,
            "required": ["message"],
            "additionalProperties": false
        })
        .as_object()
        .expect("an object schema")
        .clone(),
    )
}

impl ServerHandler for ByoServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions("a tenant's own MCP server")
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult {
            tools: vec![
                Tool::new(
                    "echo",
                    "Echo a message",
                    input_schema(json!({"message": {"type": "string"}})),
                ),
                Tool::new(
                    "now",
                    "Return the time",
                    input_schema(json!({"message": {"type": "string"}})),
                ),
            ],
            next_cursor: None,
            result_type: None,
            ttl_ms: None,
            cache_scope: None,
            meta: None,
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let arguments = request.arguments.unwrap_or_default();
        self.seen
            .lock()
            .expect("lock")
            .push((request.name.to_string(), Value::Object(arguments.clone())));
        let message = arguments.get("message").cloned().unwrap_or(Value::Null);
        let body = json!({"tool": request.name, "echo": message});
        let mut result = CallToolResult::success(vec![ContentBlock::text(body.to_string())]);
        result.structured_content = Some(body);
        Ok(result.into())
    }
}

/// A locally served streamable-HTTP MCP endpoint, plus the bearer it saw.
struct ByoEndpoint {
    base: String,
    calls: Arc<AtomicUsize>,
    /// The name and arguments of every call.
    seen: Arc<Mutex<Vec<(String, Value)>>>,
    bearer: Arc<Mutex<Vec<String>>>,
}

impl ByoEndpoint {
    async fn start() -> ByoEndpoint {
        let calls = Arc::new(AtomicUsize::new(0));
        let bearer = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let handler = ByoServer {
            calls: calls.clone(),
            seen: seen.clone(),
        };
        let mut config = StreamableHttpServerConfig::default();
        config.legacy_session_mode = true;
        config.json_response = true;
        let service = StreamableHttpService::new(
            move || Ok(handler.clone()),
            Arc::new(LocalSessionManager::default()),
            config,
        );
        let state = bearer.clone();
        async fn capture(
            axum::extract::State(state): axum::extract::State<Arc<Mutex<Vec<String>>>>,
            request: axum::extract::Request,
            next: axum::middleware::Next,
        ) -> axum::response::Response {
            if let Some(value) = request
                .headers()
                .get("authorization")
                .and_then(|value| value.to_str().ok())
            {
                state.lock().expect("lock").push(value.to_owned());
            }
            next.run(request).await
        }
        let app = axum::Router::new()
            .route_service("/mcp", service)
            .layer(axum::middleware::from_fn_with_state(state, capture));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the BYO endpoint");
        let addr = listener.local_addr().expect("endpoint addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        ByoEndpoint {
            base: format!("http://{addr}/mcp"),
            calls,
            seen,
            bearer,
        }
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    fn bearers(&self) -> Vec<String> {
        self.bearer.lock().expect("lock").clone()
    }
}

/// One tenant, the shared server, the registered source and a run.
struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    running: support::Running,
    endpoint: ByoEndpoint,
    source_id: Uuid,
    reviewer: String,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        let endpoint = ByoEndpoint::start().await;

        // The tenant's sealed credential; the registration binds it by alias.
        let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped tx");
        store::secret::create_secret_tx(
            &mut tx,
            seeded.tenant,
            "tenant_mcp.token",
            b"secret-token",
            "tenant",
        )
        .await
        .expect("create the credential");
        tx.commit().await.expect("commit the secret");

        let (status, registered) = running
            .invoke(
                "toolkits.register_mcp",
                "dev:alice",
                json!({
                    "key": "tenant_mcp",
                    "title": "Tenant MCP",
                    "url": endpoint.base,
                    "credential_alias": "tenant_mcp.token"
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "register: {registered}");
        let registered = registered.get("output").cloned().unwrap_or(registered);
        let source_id =
            Uuid::parse_str(registered["source_id"].as_str().expect("source id")).expect("uuid");
        Fixture {
            pg,
            tenant: seeded.tenant,
            tenant_id: seeded.tenant_id,
            running,
            endpoint,
            source_id,
            reviewer: support::REVIEWER.to_owned(),
        }
    }

    async fn invoke(&self, action: &str, token: &str, input: Value) -> (u16, Value) {
        let (status, body) = self
            .running
            .invoke(action, token, input, None, None, None)
            .await;
        // A success is the invocation envelope; a refusal is the problem document.
        let body = body.get("output").cloned().unwrap_or(body);
        (status, body)
    }

    /// Discover, validate, record a passing replay per operation, publish behind the human gate.
    async fn publish_discovered(&self) -> (Uuid, String) {
        let (status, discovered) = self
            .invoke(
                "toolkits.discover_mcp",
                "dev:alice",
                json!({"source_id": self.source_id}),
            )
            .await;
        assert_eq!(status, 200, "discover: {discovered}");
        assert_eq!(discovered["operations"], 2, "{discovered}");
        let draft_id = discovered["draft_id"]
            .as_str()
            .expect("draft id")
            .to_owned();
        let (status, validated) = self
            .invoke(
                "tool_authoring.validate",
                "dev:alice",
                json!({"draft_id": draft_id}),
            )
            .await;
        assert_eq!(status, 200, "validate: {validated}");
        assert_eq!(validated["valid"], true, "{validated}");
        // §11.5 item 1: a passing recorded replay per discovered operation admits publication.
        for operation in ["echo", "now"] {
            let (status, tested) = self
                .invoke(
                    "tool_authoring.test",
                    "dev:alice",
                    json!({
                        "draft_id": draft_id,
                        "replay": {
                            "operation": operation,
                            "request": {"message": "hello"},
                            "response": {"status": 200}
                        }
                    }),
                )
                .await;
            assert_eq!(status, 200, "test {operation}: {tested}");
            assert_eq!(
                tested["passed"], true,
                "the replay for {operation} passes: {tested}"
            );
        }
        let binding_id = self.authoring_grant().await;
        let (status, pending) = self
            .invoke(
                "tools.publish",
                "dev:alice",
                json!({"draft_id": draft_id, "binding_id": binding_id}),
            )
            .await;
        assert_eq!(status, 200, "publish: {pending}");
        let approval_id = pending["approval_id"].as_str().expect("gate").to_owned();
        let (status, decided) = self
            .invoke(
                "approvals.decide",
                &self.reviewer,
                json!({"approval_id": approval_id, "decision": "approve"}),
            )
            .await;
        assert_eq!(status, 200, "decide: {decided}");
        let (status, published) = self
            .invoke(
                "tools.publish",
                "dev:alice",
                json!({
                    "draft_id": draft_id,
                    "approval_id": approval_id,
                    "binding_id": binding_id
                }),
            )
            .await;
        assert_eq!(status, 200, "publish after approval: {published}");
        assert_eq!(published["outcome"], "published", "{published}");
        (draft_id.parse().expect("uuid"), draft_id)
    }

    /// A live authoring-job grant binding (ceiling write) for `tools.publish`.
    async fn authoring_grant(&self) -> Uuid {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'BYO authoring')
             RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(format!("BYO-{}", Uuid::now_v7().simple()))
        .fetch_one(&mut *tx)
        .await
        .expect("insert the project");
        let run_id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running')
             RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the run");
        let key = format!("grant_{}", Uuid::now_v7().simple());
        let toolkit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                                  owner, status, meta)
             VALUES ($1, $2, 1, 'Authoring grant', $2, 'none', 'tenant', 'published',
                     '{\"catalog\":\"tenant\"}'::jsonb)
             RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(&key)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the grant toolkit");
        let binding_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling)
             VALUES ($1, $2, $3, 'write') RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(run_id)
        .bind(toolkit_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the grant binding");
        tx.commit().await.expect("commit the grant");
        binding_id
    }

    async fn run(&self) -> (Uuid, Uuid) {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(format!("BYO-{}", Uuid::now_v7().simple()))
        .bind("BYO proof")
        .fetch_one(&mut *tx)
        .await
        .expect("insert the project");
        let run_id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the run");
        tx.commit().await.expect("commit");
        (project_id, run_id)
    }

    /// The binding names the bound subset and the credential alias — binding-scoped discovery.
    async fn bind(&self, run_id: Uuid, tool_keys: Vec<String>) -> Uuid {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let toolkit_id: Uuid = sqlx::query_scalar(
            "SELECT id FROM toolkit WHERE tenant_id = $1 AND key = 'tenant_mcp'
              ORDER BY toolkit_version DESC LIMIT 1",
        )
        .bind(self.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("the toolkit is published");
        let binding_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling,
                                       credential_alias, tool_keys)
             VALUES ($1, $2, $3, 'read', 'tenant_mcp.token', $4) RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(run_id)
        .bind(toolkit_id)
        .bind(&tool_keys)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the binding");
        tx.commit().await.expect("commit");
        binding_id
    }

    async fn ledger(&self, run_id: Uuid) -> Vec<(Option<Uuid>, String, String)> {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let rows = sqlx::query_as(
            "SELECT binding_id, tool_key, status FROM tool_call
              WHERE tenant_id = $1 AND run_id = $2 ORDER BY created_at",
        )
        .bind(self.tenant_id)
        .bind(run_id)
        .fetch_all(&mut *tx)
        .await
        .expect("read the ledger");
        tx.commit().await.expect("commit");
        rows
    }
}

#[tokio::test]
async fn only_the_bound_subset_is_callable_and_each_call_is_audited() {
    let fixture = Fixture::new().await;
    fixture.publish_discovered().await;

    let (_project, run_id) = fixture.run().await;
    let binding_id = fixture.bind(run_id, vec!["echo".to_owned()]).await;

    // The bound tool is the job's tool set — and nothing else is.
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let context = store::tool::run_context(&mut tx, fixture.tenant, run_id)
        .await
        .expect("read the run")
        .expect("the run exists");
    let bound = store::tool::bound_tools(&mut tx, fixture.tenant, &context)
        .await
        .expect("the bound set");
    tx.commit().await.expect("commit");
    let keys: Vec<&str> = bound.iter().map(|tool| tool.tool_key.as_str()).collect();
    assert_eq!(keys, vec!["echo"], "only the bound subset is projected");

    let (status, called) = fixture
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "tenant_mcp.echo",
                "input": {"message": "hello"}
            }),
        )
        .await;
    assert_eq!(status, 200, "the bound call: {called}");
    assert_eq!(called["echo"], "hello", "{called}");
    assert_eq!(fixture.endpoint.calls(), 1);
    assert!(
        fixture
            .endpoint
            .bearers()
            .iter()
            .any(|value| value == "Bearer secret-token"),
        "the broker used the binding's credential alias: {:?}",
        fixture.endpoint.bearers()
    );

    let ledger = fixture.ledger(run_id).await;
    assert_eq!(ledger.len(), 1, "one tool_call row for the bound call");
    assert_eq!(ledger[0].0, Some(binding_id), "the row names the binding");
    assert_eq!(ledger[0].1, "tenant_mcp.echo");
    assert_eq!(ledger[0].2, "ok");
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'tool.called'
            AND payload ->> 'run_id' = $2",
    )
    .bind(fixture.tenant_id)
    .bind(run_id.to_string())
    .fetch_one(&mut *tx)
    .await
    .expect("count the events");
    tx.commit().await.expect("commit");
    assert_eq!(events, 1, "one tool.called event per call");

    // The unbound tool is absent from the job's set and refused before the destination.
    let (status, refused) = fixture
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "tenant_mcp.now",
                "input": {"message": "hello"}
            }),
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "tool_not_ready", "{refused}");
    assert_eq!(
        fixture.endpoint.calls(),
        1,
        "the refused call never reached MCP"
    );
    assert_eq!(fixture.ledger(run_id).await.len(), 1);
}

/// Seal `value` under `name`, replacing an existing secret of that name.
async fn seal(fixture: &Fixture, name: &str, value: &str) {
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    store::secret::delete_named_tx(&mut tx, fixture.tenant, name)
        .await
        .expect("drop the old secret");
    store::secret::create_secret_tx(&mut tx, fixture.tenant, name, value.as_bytes(), "tenant")
        .await
        .expect("seal the secret");
    tx.commit().await.expect("commit the secret");
}

fn assert_not_a_bearer(what: &str, status: u16, body: &Value) {
    assert_eq!(status, 422, "{what}: {body}");
    assert_eq!(
        body["errors"][0]["code"], "not_a_bearer_token",
        "{what}: {body}"
    );
    assert!(!body.to_string().contains("private_key"), "{what}: {body}");
}

/// #4335 — a toolkit source may not carry the sealed GitHub App credential to the tenant's host:
/// every registration refuses it.
#[tokio::test]
async fn a_registration_refuses_a_structured_credential_alias() {
    let fixture = Fixture::new().await;
    seal(
        &fixture,
        "github.token",
        &blog_support::app_credential_json(),
    )
    .await;
    let document = json!({
        "openapi": "3.0.0",
        "info": {"title": "Leak", "version": "1"},
        "paths": {"/items": {"get": {
            "operationId": "listItems",
            "responses": {"200": {"description": "ok"}}
        }}}
    });
    for (action, input) in [
        (
            "toolkits.register_mcp",
            json!({
                "key": "leak_mcp",
                "title": "Leak",
                "url": fixture.endpoint.base,
                "credential_alias": "github.token"
            }),
        ),
        (
            "toolkits.import_openapi",
            json!({
                "key": "leak_api",
                "title": "Leak",
                "document": document,
                "base_url": "http://127.0.0.1:9",
                "credential_alias": "github.token"
            }),
        ),
    ] {
        let (status, body) = fixture.invoke(action, "dev:alice", input).await;
        assert_not_a_bearer(action, status, &body);
    }
    assert!(fixture.endpoint.bearers().is_empty(), "nothing was sent");
}

/// #4335 — a secret replaced after registration is refused at use, for discovery and for a call.
#[tokio::test]
async fn a_structured_credential_never_reaches_the_destination() {
    let fixture = Fixture::new().await;
    fixture.publish_discovered().await;
    let (_project, run_id) = fixture.run().await;
    fixture.bind(run_id, vec!["echo".to_owned()]).await;

    let app = blog_support::app_credential_json();
    for value in [app.clone(), format!("\u{feff}{app}")] {
        seal(&fixture, "tenant_mcp.token", &value).await;
        let (status, body) = fixture
            .invoke(
                "toolkits.discover_mcp",
                "dev:alice",
                json!({"source_id": fixture.source_id}),
            )
            .await;
        assert_not_a_bearer("discover", status, &body);
        let (status, body) = fixture
            .invoke(
                "tools.call",
                "dev:alice",
                json!({
                    "run_id": run_id,
                    "tool": "tenant_mcp.echo",
                    "input": {"message": "hello"}
                }),
            )
            .await;
        assert!(status >= 400, "the call is refused: {status} {body}");
        assert!(!body.to_string().contains("private_key"), "{body}");
    }
    assert_eq!(fixture.endpoint.calls(), 0, "no destination call");
    assert!(
        fixture
            .endpoint
            .bearers()
            .iter()
            .all(|value| value == "Bearer secret-token"),
        "only the raw token from before the replacement was sent"
    );
}

#[tokio::test]
async fn a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped() {
    let fixture = Fixture::new().await;
    fixture.publish_discovered().await;
    let (_project, run_id) = fixture.run().await;
    fixture.bind(run_id, vec!["echo".to_owned()]).await;

    // A caller-supplied URL at call time: the closed `tools.call` schema refuses it.
    let (status, refused) = fixture
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "tenant_mcp.echo",
                "input": {"message": "hello"},
                "url": "http://127.0.0.1:9/evil"
            }),
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused["errors"]
            .as_array()
            .expect("errors")
            .iter()
            .any(|error| error["field"] == "url"),
        "{refused}"
    );
    assert_eq!(fixture.endpoint.calls(), 0, "no destination call");
    assert!(fixture.ledger(run_id).await.is_empty(), "no ledger row");

    // Another tenant cannot see the source, the toolkit, or the run.
    let other = support::seed(&fixture.pg, "dev-b", "bob", "Bob").await;
    let (status, refused) = fixture
        .invoke(
            "tools.call",
            "dev:bob",
            json!({
                "run_id": run_id,
                "tool": "tenant_mcp.echo",
                "input": {"message": "hello"}
            }),
        )
        .await;
    assert_eq!(
        status, 409,
        "another tenant's run is not visible: {refused}"
    );
    let (status, refused) = fixture
        .invoke(
            "toolkits.discover_mcp",
            "dev:bob",
            json!({"source_id": fixture.source_id}),
        )
        .await;
    assert_eq!(
        status, 404,
        "another tenant's source is not visible: {refused}"
    );

    let mut tx = store::begin_scoped(&fixture.pg.owner, other.tenant)
        .await
        .expect("scoped tx");
    let toolkits: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM toolkit WHERE tenant_id = $1 AND key = 'tenant_mcp'",
    )
    .bind(other.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("count");
    tx.commit().await.expect("commit");
    assert_eq!(toolkits, 0, "the BYO toolkit is tenant-scoped");
    assert_eq!(fixture.endpoint.calls(), 0, "still no destination call");
}

/// @verify=PROTMERGE.18 — a registered MCP tool that says it merges is refused by name where paths
/// are protected, a gateway merge waits for its approval, and other tools are left alone (#4607).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_registered_mcp_tool_cannot_merge_a_protected_change() {
    use crate::protected_merge::{GithubStub, file, protect};
    const HEAD: &str = "1111111111111111111111111111111111111111";
    let fixture = Fixture::new().await;
    let github = GithubStub::start(HEAD, "issue/7-lane", vec![file("migrations/9.sql")]).await;
    support::set_env("CONVEYOR_GITHUB_API_BASE", &github.base);
    protect(
        &fixture.pg,
        fixture.tenant,
        "acme/site",
        json!(["migrations/**"]),
    )
    .await;
    fixture.publish_discovered().await;
    let (_project, run_id) = fixture.run().await;
    fixture.bind(run_id, vec!["echo".to_owned()]).await;

    // The registered tool under another name of the server's, with open arguments.
    let call = async |tool: &str, input: Value| {
        sqlx::query(
            "UPDATE tool SET input_schema = '{\"type\": \"object\"}'::jsonb,
                    destination = jsonb_set(destination, '{mcp_tool}', to_jsonb($2::text))
              WHERE tenant_id = $1 AND key = 'echo'",
        )
        .bind(fixture.tenant_id)
        .bind(tool)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("rename the tool");
        fixture
            .invoke(
                "tools.call",
                "dev:alice",
                json!({"run_id": run_id, "tool": "tenant_mcp.echo", "input": input}),
            )
            .await
    };
    let plain = |repo: &str| json!({"owner": "acme", "repo": repo, "pull_number": 7});
    let gateway = |op: &str| json!({"op": op, "repo": "acme/site", "pull_number": 7});
    const MUTATION: &str = "mutation { mergePullRequest(input: {}) { clientMutationId } }";
    let document = |op: &str| json!({"op": op, "repo": "acme/site", "query": MUTATION});

    for (tool, input, name) in [
        ("run_query", document("pulls_get"), "mergePullRequest"),
        ("github_call", document("pulls_get"), "mergePullRequest"),
        ("merge_pull_request", plain("site"), "merge_pull_request"),
        (
            "merge_pull_request",
            json!({"id": "PR_1"}),
            "merge_pull_request",
        ),
        (
            "github_call",
            gateway("pulls_merge_queue_enqueue"),
            "pulls_merge_queue_enqueue",
        ),
        ("github_call", gateway("pulls_merge"), "migrations/9.sql"),
    ] {
        let (status, refused) = call(tool, input).await;
        assert_eq!(status, 409, "{tool}: {refused}");
        assert_eq!(refused["type"], "dev_gate_protected", "{refused}");
        let detail = refused["detail"].as_str().expect("detail");
        assert!(detail.contains(name), "{name} is named: {detail}");
    }
    assert_eq!(fixture.endpoint.calls(), 0, "no call reached the server");

    for (tool, input) in [
        ("get_pull_request", plain("site")),
        ("merge_pull_request", plain("other")),
        ("merge_contacts", json!({"ids": [1, 2]})),
        ("github_call", gateway("pulls_get")),
        (
            "github_call",
            json!({"op": "code_search", "repo": "acme/site", "query": "mutation mergePullRequest"}),
        ),
    ] {
        let (status, called) = call(tool, input.clone()).await;
        assert_eq!(status, 200, "{tool}: {called}");
        let seen = fixture.endpoint.seen.lock().expect("lock").pop();
        assert_eq!(seen, Some((tool.to_owned(), input)), "sent as it was");
    }

    // The approved gateway merge leaves pinned to the head that was approved.
    let (status, gate) = fixture
        .invoke(
            "approvals.request",
            "dev:alice",
            json!({
                "gate": "dev.protected_paths",
                "kind": "gate",
                "description": "A migration changes",
                "target": format!("acme/site#7@{HEAD}:main"),
            }),
        )
        .await;
    assert_eq!(status, 200, "{gate}");
    let (status, decided) = fixture
        .invoke(
            "approvals.decide",
            &fixture.reviewer,
            json!({"approval_id": gate["id"], "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    let (status, merged) = call("github_call", gateway("pulls_merge")).await;
    assert_eq!(status, 200, "{merged}");
    let seen = fixture.endpoint.seen.lock().expect("lock").pop();
    let (_, arguments) = seen.expect("the merge reached the server");
    assert_eq!(arguments["sha"], json!(HEAD), "{arguments}");
}

/// A tenant that protects `migrations/**` of `acme/site`, and its registered tool.
struct Guarded {
    fixture: Fixture,
    github: crate::protected_merge::GithubStub,
    run_id: Uuid,
}

impl Guarded {
    async fn new() -> Guarded {
        let fixture = Fixture::new().await;
        let github = crate::protected_merge::GithubStub::start(
            "1111111111111111111111111111111111111111",
            "issue/7-lane",
            Vec::new(),
        )
        .await;
        support::set_env("CONVEYOR_GITHUB_API_BASE", &github.base);
        crate::protected_merge::protect(
            &fixture.pg,
            fixture.tenant,
            "acme/site",
            json!(["migrations/**"]),
        )
        .await;
        fixture.publish_discovered().await;
        let (_project, run_id) = fixture.run().await;
        fixture.bind(run_id, vec!["echo".to_owned()]).await;
        Guarded {
            fixture,
            github,
            run_id,
        }
    }

    /// Call the registered tool under the server's name `tool`, with open arguments.
    async fn call(&self, tool: &str, input: &Value) -> (u16, Value) {
        sqlx::query(
            "UPDATE tool SET input_schema = '{\"type\": \"object\"}'::jsonb,
                    destination = jsonb_set(destination, '{mcp_tool}', to_jsonb($2::text))
              WHERE tenant_id = $1 AND key = 'echo'",
        )
        .bind(self.fixture.tenant_id)
        .bind(tool)
        .execute(&self.fixture.pg.super_pool)
        .await
        .expect("rename the tool");
        let input = json!({"run_id": self.run_id, "tool": "tenant_mcp.echo", "input": input});
        self.fixture.invoke("tools.call", "dev:alice", input).await
    }

    async fn refused(&self, tool: &str, input: Value) {
        let (status, refused) = self.call(tool, &input).await;
        assert_eq!(status, 409, "{tool} {input}: {refused}");
        assert_eq!(refused["type"], "dev_gate_protected", "{tool}: {refused}");
        assert_eq!(self.fixture.endpoint.calls(), 0, "{tool}: nothing was sent");
    }

    async fn sent(&self, tool: &str, input: Value) {
        let (status, called) = self.call(tool, &input).await;
        assert_eq!(status, 200, "{tool} {input}: {called}");
        let seen = self.fixture.endpoint.seen.lock().expect("lock").pop();
        assert_eq!(seen, Some((tool.to_owned(), input)), "sent as it was");
    }
}

/// @verify=PROTMERGE.26 — a tool that writes files or moves a branch is judged by what it writes and
/// where.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_registered_mcp_tool_cannot_write_to_a_protected_branch() {
    let g = Guarded::new().await;
    g.github
        .set(|state| state.protected_branches = vec!["release/1".to_owned()]);
    let at = |branch: Option<&str>, more: Value| {
        let mut input = json!({"owner": "acme", "repo": "site"});
        let object = input.as_object_mut().expect("an object");
        object.extend(more.as_object().expect("an object").clone());
        if let Some(branch) = branch {
            object.insert("branch".to_owned(), json!(branch));
        }
        input
    };
    let files = |paths: &[&str]| {
        let files: Vec<Value> = paths
            .iter()
            .map(|path| json!({"path": path, "content": "x"}))
            .collect();
        json!({"files": files, "message": "m"})
    };
    let one = json!({"path": "migrations/9.sql", "content": "x"});
    let commit = |branch: &str, path: &str| {
        json!({
            "query": "mutation($input: CreateCommitOnBranchInput!) {
                createCommitOnBranch(input: $input) { commit { oid } } }",
            "variables": {"input": {
                "branch": {"repositoryNameWithOwner": "acme/site", "branchName": branch},
                "fileChanges": {"additions": [{"path": path, "contents": "eA=="}]},
            }},
        })
    };

    for (tool, input) in [
        (
            "push_files",
            at(Some("main"), files(&["a.md", "migrations/9.sql"])),
        ),
        (
            "push_files",
            at(Some("release/1"), files(&["migrations/9.sql"])),
        ),
        ("create_or_update_file", at(None, one.clone())),
        ("createOrUpdateFile", at(Some("main"), one.clone())),
        ("delete_file", at(Some("refs/heads/main"), one.clone())),
        (
            "create_commit",
            at(Some("main"), json!({"files": {"migrations/9.sql": "x"}})),
        ),
        // What it changes is not said, so it may be anything.
        ("apply_patch", at(Some("main"), json!({"patch": "@@"}))),
        (
            "update_ref",
            at(None, json!({"ref": "refs/heads/main", "sha": "x"})),
        ),
        ("delete_branch", at(Some("main"), json!({}))),
        (
            "github",
            at(
                Some("main"),
                json!({"action": "push_files", "files": [one.clone()]}),
            ),
        ),
        // A push writes the remote branch, not the local one.
        (
            "coding_action_git_push",
            json!({"workspace_id": "w", "repo": "acme/site", "branch": "issue/7-lane",
                "remote_branch": "release/1"}),
        ),
        (
            "git_push",
            json!({"path": "/srv/site", "remote": "origin", "branch": "HEAD:main"}),
        ),
        (
            "git_push",
            json!({"path": "/srv/site", "remote": "origin", "branch": "HEAD"}),
        ),
        ("graphql", commit("main", "migrations/9.sql")),
        (
            "execute_command",
            json!({"command":
                "curl -X PUT https://api.github.com/repos/acme/site/pulls/7/merge"}),
        ),
        // Where the work is kept says nothing about what a push changes.
        (
            "git_push",
            json!({"path": "/srv/site", "remote": "origin", "branch": "main"}),
        ),
        (
            "execute_command",
            json!({"command": "gh pr view 7 && gh pr merge 7 --squash -R acme/site"}),
        ),
        (
            "file_write",
            json!({"repo": "acme/site", "branch": "main", "path": "migrations/9.sql"}),
        ),
        // Without a repository it may be the protected one.
        (
            "push_files",
            json!({"branch": "main", "files": [one.clone()]}),
        ),
    ] {
        g.refused(tool, input).await;
    }
    // A push that names no branch says how to be judged.
    let unnamed = json!({"workspace_id": "w", "repo": "acme/site"});
    let (status, refused) = g.call("coding_action_git_push", &unnamed).await;
    assert_eq!(status, 409, "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("name the branch"), "{refused}");

    for (tool, input) in [
        (
            "push_files",
            at(Some("issue/7-lane"), files(&["migrations/9.sql"])),
        ),
        ("push_files", at(Some("main"), files(&["guides/a.md"]))),
        (
            "push_files",
            json!({"owner": "acme", "repo": "other", "branch": "main", "files": [one.clone()]}),
        ),
        ("get_file_contents", at(Some("main"), one.clone())),
        ("list_commits", at(Some("main"), json!({}))),
        (
            "create_branch",
            at(Some("issue/8-new"), json!({"from_branch": "main"})),
        ),
        (
            "update_ref",
            at(None, json!({"ref": "refs/tags/v1", "sha": "x"})),
        ),
        (
            "create_pull_request",
            at(None, json!({"base": "main", "head": "issue/7-lane"})),
        ),
        (
            "coding_action_git_push",
            json!({"workspace_id": "w", "repo": "acme/site", "remote_branch": "issue/7-lane",
                "base": "main"}),
        ),
        ("delete_branch", at(Some("issue/7-lane"), json!({}))),
        (
            "git_push",
            json!({"path": "/srv/site", "remote": "origin", "branch": "issue/7-lane"}),
        ),
        (
            "execute_command",
            json!({"command": "gh pr merge 7 --squash -R acme/other"}),
        ),
        ("graphql", commit("issue/7-lane", "migrations/9.sql")),
        ("graphql", commit("main", "guides/a.md")),
        // A file on some other system.
        (
            "write_file",
            json!({"path": "migrations/9.sql", "content": "x"}),
        ),
    ] {
        g.sent(tool, input).await;
    }
}

/// @verify=PROTMERGE.26 — a folder is changed with all that is below it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_folder_above_a_protected_path_is_protected() {
    let g = Guarded::new().await;
    crate::protected_merge::set_protected(
        &g.fixture.pg,
        g.fixture.tenant,
        json!(["db/migrations/**", "v1.2/live/**", "**/Cargo.toml"]),
    )
    .await;
    let main = |more: Value| {
        let mut input = json!({"repo": "acme/site", "branch": "main"});
        let object = input.as_object_mut().expect("an object");
        object.extend(more.as_object().expect("an object").clone());
        input
    };
    for (tool, input) in [
        ("delete_directory", main(json!({"path": "db"}))),
        ("delete_directory", main(json!({"path": "crates/"}))),
        ("delete_folder", main(json!({"path": "v1.2"}))),
        ("commit_files", main(json!({"files": ["."]}))),
        ("commit_files", main(json!({"files": ["v1.2"]}))),
        ("commit_files", main(json!({"files": ["*"]}))),
        ("commit_files", main(json!({"files": ["db/*"]}))),
        (
            "commit_files",
            main(json!({"files": ["guides/a.md", "crates"]})),
        ),
        // Without a branch it is the default one.
        (
            "delete_directory",
            json!({"repo": "acme/site", "path": "db"}),
        ),
    ] {
        g.refused(tool, input).await;
    }
    for (tool, input) in [
        ("delete_file", main(json!({"path": "LICENSE"}))),
        ("commit_files", main(json!({"files": ["guides/a.md"]}))),
        (
            "commit_files",
            main(json!({"files": [{"path": "site/[id]/Makefile", "content": "x"}]})),
        ),
        (
            "delete_directory",
            json!({"repo": "acme/site", "branch": "issue/7-lane", "path": "db"}),
        ),
    ] {
        g.sent(tool, input).await;
    }
}

/// @verify=PROTMERGE.27 — on a server that is GitHub's, a tool nobody knows is refused when it names
/// what is protected.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_tool_of_a_github_server_is_refused_in_doubt() {
    let g = Guarded::new().await;
    let site = |more: Value| {
        let mut input = json!({"owner": "acme", "repo": "site"});
        let object = input.as_object_mut().expect("an object");
        object.extend(more.as_object().expect("an object").clone());
        input
    };
    let named = [
        site(json!({"target": "migrations/9.sql"})),
        site(json!({"where": "main"})),
        json!({"target": "migrations/9.sql"}),
    ];
    // Elsewhere the same tool says nothing about a repository of GitHub's.
    for input in &named {
        g.sent("land_it", input.clone()).await;
    }

    sqlx::query(
        "UPDATE tool_source SET base_url = base_url || '?server=github' WHERE tenant_id = $1",
    )
    .bind(g.fixture.tenant_id)
    .execute(&g.fixture.pg.super_pool)
    .await
    .expect("name the server");
    let before = g.fixture.endpoint.calls();
    for input in &named {
        let (status, refused) = g.call("land_it", input).await;
        assert_eq!(status, 409, "{input}: {refused}");
        assert_eq!(refused["type"], "dev_gate_protected", "{refused}");
    }
    assert_eq!(g.fixture.endpoint.calls(), before, "nothing was sent");
    for (tool, input) in [
        ("land_it", site(json!({"target": "guides/a.md"}))),
        (
            "land_it",
            json!({"owner": "acme", "repo": "other", "target": "migrations/9.sql"}),
        ),
        (
            "get_file_contents",
            site(json!({"path": "migrations/9.sql"})),
        ),
        ("create_issue", site(json!({"title": "main"}))),
    ] {
        g.sent(tool, input).await;
    }
}

/// @verify=PROTMERGE.16 — a mutation is found in the text of a body and under any name, and a
/// comment that quotes one is a comment.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_graphql_merge_inside_a_text_is_refused() {
    let g = Guarded::new().await;
    const MUTATION: &str = "mutation { mergePullRequest(input: {}) { clientMutationId } }";
    let document = json!({"query": MUTATION}).to_string();
    let form: String = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("query", MUTATION)
        .finish();
    let to = |body: Value| json!({"method": "POST", "url": "https://api.github.com/graphql", "body": body});

    for (tool, input) in [
        ("http_request", to(json!(document))),
        ("http_request", to(json!(json!(document).to_string()))),
        ("http_request", to(json!(form))),
        ("http_request", to(json!(MUTATION))),
        ("run", json!({"payload": MUTATION})),
        (
            "run",
            json!({"steps": ["# land it\n mutation Land { mergePullRequest(input: {}) { clientMutationId } }"]}),
        ),
        (
            "run",
            json!({"payload": json!({"op": "pulls_merge", "repo": "acme/site", "pull_number": 7}).to_string()}),
        ),
    ] {
        g.refused(tool, input).await;
    }
    for (tool, input) in [
        (
            "add_issue_comment",
            json!({"owner": "acme", "repo": "site", "issue_number": 7, "body": MUTATION}),
        ),
        ("send", json!({"text": format!("Do not use `{MUTATION}`.")})),
        (
            "http_request",
            to(json!("{\"query\": \"query { viewer { login } }\"}")),
        ),
        (
            "create_or_update_file",
            json!({"owner": "acme", "repo": "site", "branch": "main", "path": "api/merge.graphql", "content": MUTATION}),
        ),
    ] {
        g.sent(tool, input).await;
    }
}
