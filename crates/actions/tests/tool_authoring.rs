//! T15 — tool authoring: spec → draft → published tool, the publication gate and the effect
//! ceiling (SPEC_V2 §11.4–§11.6, §11.8, D43, D50; issue #86).
//!
//! Every test runs against a fresh Postgres 18 and a real HTTP destination. The destination's
//! counter is the instrument: a publication that is refused must write no version AND make no
//! call, so the assertion is on the rows and on the wire.
//!
//! Scenario names are the issue's `Verify:` targets, one test each.

use crate::agent_autonomy::{
    CHANGES_TO_THE_SETTING, agent_account, auto_policy, change_the_setting, decide,
    restore_the_setting,
};
use crate::person_decides::{agent_operated_approver, given_through};
use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// A destination stub: counts every request and echoes the method and path.
struct Stub {
    base: String,
    hits: Arc<AtomicUsize>,
}

#[derive(Clone)]
struct StubState {
    hits: Arc<AtomicUsize>,
}

async fn answer(
    axum::extract::State(state): axum::extract::State<StubState>,
    method: axum::http::Method,
    uri: axum::http::Uri,
) -> axum::Json<Value> {
    state.hits.fetch_add(1, Ordering::SeqCst);
    axum::Json(json!({"stub": true, "method": method.as_str(), "path": uri.path()}))
}

impl Stub {
    async fn start() -> Stub {
        let hits = Arc::new(AtomicUsize::new(0));
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(StubState { hits: hits.clone() });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            hits,
        }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

/// One tenant, the shared server and a run that can be bound.
struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    running: support::Running,
    reviewer: String,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            tenant: seeded.tenant,
            tenant_id: seeded.tenant_id,
            running,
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

    /// One project and one running run — the binding's first-class target.
    async fn run(&self) -> (Uuid, Uuid) {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(format!("TA-{}", Uuid::now_v7().simple()))
        .bind("Tool authoring proof")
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
        tx.commit().await.expect("commit the fixture");
        (project_id, run_id)
    }

    /// A live authoring-job grant binding whose ceiling is `ceiling` — the binding every
    /// `tools.publish` call must name. It pins a synthetic published toolkit row, so a test can
    /// seed a grant without first publishing one through the gate.
    async fn grant(&self, ceiling: &str) -> Uuid {
        let (_project, run_id) = self.run().await;
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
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
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(run_id)
        .bind(toolkit_id)
        .bind(ceiling)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the grant binding");
        tx.commit().await.expect("commit the grant");
        binding_id
    }

    /// Record a passing `tool_authoring.test` replay for every operation of the draft (one
    /// recorded result per operation, bound to the draft's current content hash).
    async fn record_passing_replays(&self, draft_id: &str) {
        let (status, validated) = self
            .invoke(
                "tool_authoring.validate",
                "dev:alice",
                json!({"draft_id": draft_id}),
            )
            .await;
        assert_eq!(status, 200, "validate: {validated}");
        for operation in validated["operations"]
            .as_array()
            .expect("the validation reports the draft's operations")
        {
            let key = operation["key"].as_str().expect("operation key");
            let (status, tested) = self
                .invoke(
                    "tool_authoring.test",
                    "dev:alice",
                    json!({
                        "draft_id": draft_id,
                        "replay": {
                            "operation": key,
                            "response": {"status": 200}
                        }
                    }),
                )
                .await;
            assert_eq!(status, 200, "record the replay for {key}: {tested}");
            assert_eq!(
                tested["passed"], true,
                "the replay for {key} passes: {tested}"
            );
        }
    }

    /// The draft's stored `governed_asset.meta`.
    async fn draft_meta(&self, draft_id: &str) -> Value {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let meta: Value = sqlx::query_scalar(
            "SELECT meta FROM governed_asset
              WHERE tenant_id = $1 AND kind = 'tool_draft' AND id = $2",
        )
        .bind(self.tenant_id)
        .bind(Uuid::parse_str(draft_id).expect("draft id"))
        .fetch_one(&mut *tx)
        .await
        .expect("read the draft meta");
        tx.commit().await.expect("commit");
        meta
    }

    /// How many `tools.publish` approval rows this draft opened.
    async fn gate_count(&self, draft_id: &str) -> i64 {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM approval
              WHERE tenant_id = $1 AND gate = 'tools.publish' AND meta ->> 'draft_id' = $2",
        )
        .bind(self.tenant_id)
        .bind(draft_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count the publication gates");
        tx.commit().await.expect("commit");
        count
    }

    /// Bind one published toolkit version to a run, optionally narrowed to a tool subset.
    async fn bind(
        &self,
        run_id: Uuid,
        toolkit_key: &str,
        tool_keys: Vec<String>,
        ceiling: &str,
    ) -> Uuid {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let toolkit_id: Uuid = sqlx::query_scalar(
            "SELECT id FROM toolkit WHERE tenant_id = $1 AND key = $2
              ORDER BY toolkit_version DESC LIMIT 1",
        )
        .bind(self.tenant_id)
        .bind(toolkit_key)
        .fetch_one(&mut *tx)
        .await
        .expect("the toolkit is published");
        let binding_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, tool_keys)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(run_id)
        .bind(toolkit_id)
        .bind(ceiling)
        .bind(&tool_keys)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the binding");
        tx.commit().await.expect("commit the binding");
        binding_id
    }

    async fn toolkit_rows(&self, key: &str) -> i64 {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let count =
            sqlx::query_scalar("SELECT count(*) FROM toolkit WHERE tenant_id = $1 AND key = $2")
                .bind(self.tenant_id)
                .bind(key)
                .fetch_one(&mut *tx)
                .await
                .expect("count the toolkit versions");
        tx.commit().await.expect("commit");
        count
    }

    async fn tool_effects(&self, key: &str) -> Vec<String> {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let effects = sqlx::query_scalar(
            "SELECT t.effect FROM tool t JOIN toolkit k ON k.id = t.toolkit_id
              WHERE t.tenant_id = $1 AND k.key = $2 ORDER BY t.key",
        )
        .bind(self.tenant_id)
        .bind(key)
        .fetch_all(&mut *tx)
        .await
        .expect("read the tool rows");
        tx.commit().await.expect("commit");
        effects
    }

    async fn approval_row(
        &self,
        approval_id: Uuid,
    ) -> (String, i32, Option<chrono::DateTime<chrono::Utc>>, Value) {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let row = sqlx::query_as(
            "SELECT status, required_decisions, expires_at, meta FROM approval
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant_id)
        .bind(approval_id)
        .fetch_one(&mut *tx)
        .await
        .expect("read the approval");
        tx.commit().await.expect("commit");
        row
    }

    async fn decision_kinds(&self, approval_id: Uuid) -> Vec<String> {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let kinds = sqlx::query_scalar(
            "SELECT decided_by_kind FROM approval_decision
              WHERE tenant_id = $1 AND approval_id = $2 ORDER BY created_at",
        )
        .bind(self.tenant_id)
        .bind(approval_id)
        .fetch_all(&mut *tx)
        .await
        .expect("read the decisions");
        tx.commit().await.expect("commit");
        kinds
    }

    /// A validated draft of one operation with a passing replay and a binding, and its pending
    /// publication gate. A destructive draft carries the review that names its approver.
    async fn draft_at_its_gate(&self, key: &str, destructive: bool, base: &str) -> Value {
        let mut document = widgets_document(&format!("{key}Op"));
        if destructive {
            document["paths"]["/widgets"]["post"]["x-effect"] = json!("destructive");
            document["paths"]["/widgets"]["post"]["x-idempotency"] = json!("required");
        }
        let (status, imported) = self
            .invoke(
                "toolkits.import_openapi",
                "dev:alice",
                json!({"key": key, "title": key, "document": document, "base_url": base}),
            )
            .await;
        assert_eq!(status, 201, "{imported}");
        let draft_id = imported["draft_id"].as_str().expect("draft id");
        if destructive {
            let (status, reviewed) = self
                .invoke(
                    "tool_authoring.review",
                    "dev:alice",
                    json!({"draft_id": draft_id, "decision": "approve",
                           "named_approver": "Reviewer"}),
                )
                .await;
            assert_eq!(status, 200, "{reviewed}");
        }
        self.record_passing_replays(draft_id).await;
        let binding_id = self.grant("destructive").await;
        let mut call = json!({"draft_id": draft_id, "binding_id": binding_id});
        let (status, pending) = self
            .invoke("tools.publish", "dev:alice", call.clone())
            .await;
        assert_eq!(status, 200, "{pending}");
        assert_eq!(pending["outcome"], "pending_approval", "{pending}");
        call["approval_id"] = pending["approval_id"].clone();
        call
    }

    /// Let the gate carry exactly these approving decisions, and be approved.
    async fn approved_by(&self, gate: Uuid, required: i32, decisions: &[(Uuid, &str)]) {
        sqlx::query("DELETE FROM approval_decision WHERE approval_id = $1")
            .bind(gate)
            .execute(&self.pg.super_pool)
            .await
            .expect("clear the decisions");
        for (approver, kind) in decisions {
            sqlx::query(
                "INSERT INTO approval_decision
                     (tenant_id, approval_id, approver_id, decision, decided_by_kind)
                 VALUES ($1, $2, $3, 'approve', $4)",
            )
            .bind(self.tenant_id)
            .bind(gate)
            .bind(approver)
            .bind(kind)
            .execute(&self.pg.super_pool)
            .await
            .expect("store the decision");
        }
        sqlx::query(
            "UPDATE approval SET status = 'approved', required_decisions = $2 WHERE id = $1",
        )
        .bind(gate)
        .bind(required)
        .execute(&self.pg.super_pool)
        .await
        .expect("approve the gate");
    }

    async fn set_policy(&self, policy: store::approval_policy::ApprovalPolicy) {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        store::approval_policy::set(&mut tx, self.tenant, &policy, None)
            .await
            .expect("set the publication policy");
        tx.commit().await.expect("commit the policy");
    }

    /// Import, validate, request publication, decide it as the reviewer, publish.
    async fn publish_approved(&self, key: &str, document: Value, base_url: &str) -> Value {
        let (status, imported) = self
            .invoke(
                "toolkits.import_openapi",
                "dev:alice",
                json!({
                    "key": key,
                    "title": format!("{key} toolkit"),
                    "document": document,
                    "base_url": base_url,
                    // The stub destination declares no auth: under §11.3 a bearer toolkit
                    // needs a binding credential, and this fixture has nothing to seal.
                    "auth_adapter": "none",
                }),
            )
            .await;
        assert_eq!(status, 201, "import: {imported}");
        let draft_id = imported["draft_id"].as_str().expect("draft id");
        let (status, validated) = self
            .invoke(
                "tool_authoring.validate",
                "dev:alice",
                json!({"draft_id": draft_id}),
            )
            .await;
        assert_eq!(status, 200, "validate: {validated}");
        assert_eq!(
            validated["valid"], true,
            "the draft must validate: {validated}"
        );
        self.record_passing_replays(draft_id).await;
        let binding_id = self.grant("destructive").await;
        let (status, pending) = self
            .invoke(
                "tools.publish",
                "dev:alice",
                json!({"draft_id": draft_id, "binding_id": binding_id}),
            )
            .await;
        assert_eq!(status, 200, "publish: {pending}");
        let approval_id = pending["approval_id"].as_str().expect("the gate");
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
        published
    }
}

/// A closed read operation over `POST /widgets`.
fn widgets_document(operation_id: &str) -> Value {
    json!({
        "openapi": "3.1.0",
        "info": {"title": "widgets", "version": "1.0.0"},
        "paths": {
            "/widgets": {
                "post": {
                    "operationId": operation_id,
                    "summary": "Create a widget",
                    "requestBody": {
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "properties": {"name": {"type": "string"}},
                                    "required": ["name"],
                                    "additionalProperties": false
                                }
                            }
                        }
                    },
                    "responses": {
                        "201": {
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {"id": {"type": "string"}},
                                        "required": ["id"]
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    })
}

#[tokio::test]
async fn a_tool_generated_from_a_spec_is_published_and_called() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    let published = fixture
        .publish_approved("weather", widgets_document("createWidget"), &stub.base)
        .await;
    assert_eq!(published["toolkit_version"], 1, "{published}");
    assert_eq!(
        published["max_effect"], "read",
        "a missing effect class defaults to read: {published}"
    );

    // One immutable version: an unchanged draft publishes nothing, and a second published
    // version cannot appear under the same draft.
    let draft_id = published["draft_id"].as_str().expect("draft id");
    let unchanged_binding = fixture.grant("read").await;
    let (status, again) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": unchanged_binding}),
        )
        .await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(again["outcome"], "unchanged", "{again}");
    assert_eq!(fixture.toolkit_rows("weather").await, 1);
    assert_eq!(
        fixture.tool_effects("weather").await,
        vec!["read".to_owned()]
    );

    // The published toolkit names the registered destination alias, not a URL.
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let service: String =
        sqlx::query_scalar("SELECT service FROM toolkit WHERE tenant_id = $1 AND key = 'weather'")
            .bind(fixture.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the toolkit service");
    assert_eq!(service, "weather");
    tx.commit().await.expect("commit");

    // A bound job calls it by that pin.
    let (_project, run_id) = fixture.run().await;
    let binding_id = fixture.bind(run_id, "weather", Vec::new(), "read").await;
    let (status, called) = fixture
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "weather.createwidget",
                "input": {"name": "a widget"}
            }),
        )
        .await;
    assert_eq!(status, 200, "the bound call: {called}");
    assert_eq!(
        called["path"], "/widgets",
        "the destination's own path: {called}"
    );
    assert_eq!(called["method"], "POST");
    assert_eq!(stub.hits(), 1, "exactly one destination call");

    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let calls: Vec<(Option<Uuid>, i64, String)> = sqlx::query_as(
        "SELECT binding_id, toolkit_version, status FROM tool_call
          WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(fixture.tenant_id)
    .bind(run_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the ledger");
    tx.commit().await.expect("commit");
    assert_eq!(calls.len(), 1, "one tool_call row per call");
    assert_eq!(calls[0].0, Some(binding_id), "the ledger names the binding");
    assert_eq!(calls[0].1, 1, "the call pinned the published version");
    assert_eq!(calls[0].2, "ok");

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
}

#[tokio::test]
async fn a_scaffolded_service_registers_its_own_openapi() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    // The scaffolded service's own document: one operation, its own path. There is no wrapper
    // operation between the toolkit and the service.
    let document = json!({
        "openapi": "3.1.0",
        "info": {"title": "widgets service", "version": "1.0.0"},
        "paths": {
            "/widgets": {
                "get": {
                    "operationId": "listWidgets",
                    "responses": {
                        "200": {
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {"widgets": {"type": "array"}},
                                        "required": ["widgets"]
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    let published = fixture
        .publish_approved("widgets", document, &stub.base)
        .await;

    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let toolkits: i64 =
        sqlx::query_scalar("SELECT count(*) FROM toolkit WHERE tenant_id = $1 AND key = 'widgets'")
            .bind(fixture.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .expect("count the toolkits");
    let tools: Vec<(String, String, Value)> = sqlx::query_as(
        "SELECT t.key, k.service, t.destination FROM tool t
           JOIN toolkit k ON k.id = t.toolkit_id
          WHERE t.tenant_id = $1 AND k.key = 'widgets'",
    )
    .bind(fixture.tenant_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the tool");
    tx.commit().await.expect("commit");
    assert_eq!(toolkits, 1, "one toolkit, no wrapper around the service");
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].0, "listwidgets");
    assert_eq!(
        tools[0].1, "widgets",
        "the toolkit is the service's own alias"
    );
    assert_eq!(
        tools[0].2["path"], "/widgets",
        "the operation is the service's own path"
    );

    let (_project, run_id) = fixture.run().await;
    fixture.bind(run_id, "widgets", Vec::new(), "read").await;
    let (status, called) = fixture
        .invoke(
            "tools.call",
            "dev:alice",
            json!({"run_id": run_id, "tool": "widgets.listwidgets", "input": {}}),
        )
        .await;
    assert_eq!(status, 200, "{called}");
    assert_eq!(called["method"], "GET");
    assert_eq!(called["path"], "/widgets", "no wrapper path: {called}");
    assert_eq!(stub.hits(), 1);
    assert_eq!(published["toolkit_version"], 1);
}

#[tokio::test]
async fn publication_refuses_an_unbounded_draft_and_defaults_the_class_to_read() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;
    let base = stub.base.clone();

    let mut wildcard = widgets_document("wildcardOp");
    wildcard["paths"]["/widgets"]["post"]["x-egress"] = json!(["*"]);
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({"key": "wild", "title": "Wild", "document": wildcard, "base_url": base}),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let (status, refused) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": imported["draft_id"]}),
        )
        .await;
    assert_eq!(status, 422, "wildcard egress: {refused}");
    assert!(
        refused["errors"]
            .as_array()
            .expect("errors")
            .iter()
            .any(|error| error["code"] == "egress_wildcard"),
        "{refused}"
    );
    assert_eq!(fixture.toolkit_rows("wild").await, 0, "no version written");

    let mut open = widgets_document("openOp");
    open["paths"]["/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"] =
        json!({"type": "object"});
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({"key": "open", "title": "Open", "document": open, "base_url": &stub.base}),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let (status, refused) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": imported["draft_id"]}),
        )
        .await;
    assert_eq!(status, 422, "free-form schema: {refused}");
    assert!(
        refused["errors"]
            .as_array()
            .expect("errors")
            .iter()
            .any(|error| error["code"] == "input_schema_open"),
        "{refused}"
    );
    assert_eq!(fixture.toolkit_rows("open").await, 0);

    let mut write = widgets_document("writeOp");
    write["paths"]["/widgets"]["post"]["x-effect"] = json!("write");
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({"key": "writ", "title": "Write", "document": write, "base_url": &stub.base}),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let (status, refused) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": imported["draft_id"]}),
        )
        .await;
    assert_eq!(status, 422, "write without idempotency: {refused}");
    assert!(
        refused["errors"]
            .as_array()
            .expect("errors")
            .iter()
            .any(|error| error["code"] == "idempotency_missing"),
        "{refused}"
    );
    assert_eq!(fixture.toolkit_rows("writ").await, 0);

    // No declared effect class: the publication defaults it to `read`.
    let published = fixture
        .publish_approved("defaulted", widgets_document("defaultedOp"), &stub.base)
        .await;
    assert_eq!(published["max_effect"], "read", "{published}");
    assert_eq!(
        fixture.tool_effects("defaulted").await,
        vec!["read".to_owned()]
    );
    assert_eq!(
        stub.hits(),
        0,
        "no refused publication made a destination call"
    );
}

#[tokio::test]
async fn publication_waits_for_a_human_by_default() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "human",
                "title": "Human gate",
                "document": widgets_document("humanOp"),
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let draft_id = imported["draft_id"].as_str().expect("draft id");
    fixture.record_passing_replays(draft_id).await;
    let binding_id = fixture.grant("write").await;

    let (status, pending) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(status, 200, "{pending}");
    assert_eq!(pending["outcome"], "pending_approval", "{pending}");
    assert_eq!(
        pending["approver_kind"], "human",
        "the default approver is a person"
    );
    assert_eq!(pending["required_decisions"], 1);
    let approval_id =
        Uuid::parse_str(pending["approval_id"].as_str().expect("gate")).expect("uuid");
    let (approval_status, required, _expires, _meta) = fixture.approval_row(approval_id).await;
    assert_eq!(approval_status, "pending");
    assert_eq!(required, 1);
    assert_eq!(
        fixture.toolkit_rows("human").await,
        0,
        "no version before the decision"
    );

    let (status, decided) = fixture
        .invoke(
            "approvals.decide",
            &fixture.reviewer,
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    assert_eq!(
        fixture.decision_kinds(approval_id).await,
        vec!["human".to_owned()],
        "the approval records a human decided_by_kind"
    );

    let (status, published) = fixture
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
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");
    let (_, _, _, meta) = fixture.approval_row(approval_id).await;
    assert_eq!(
        meta["published"]["toolkit_version"], 1,
        "the published version is recorded on the approval: {meta}"
    );
}

#[tokio::test]
async fn a_tenant_policy_changes_the_publication_gate_without_a_code_change() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    // (a) A different approver kind: an earned auto policy with a `max_effect` term and an
    // expiry. The row — not the code — decides.
    let expires = chrono::Utc::now() + chrono::Duration::hours(1);
    fixture
        .set_policy(store::approval_policy::ApprovalPolicy {
            action: "tools.publish".to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Required,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"max_effect": "read"}),
            expires_at: Some(expires),
            required_decisions: 1,
        })
        .await;

    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "auto",
                "title": "Auto gate",
                "document": widgets_document("autoOp"),
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let auto_draft = imported["draft_id"].as_str().expect("draft id");
    fixture.record_passing_replays(auto_draft).await;
    let auto_binding = fixture.grant("write").await;
    let (status, published) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": auto_draft, "binding_id": auto_binding}),
        )
        .await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(
        published["outcome"], "published",
        "the auto policy publishes a read tool with no human decision: {published}"
    );
    assert_eq!(published["approver_kind"], "auto");
    let approval_id =
        Uuid::parse_str(published["approval_id"].as_str().expect("gate")).expect("uuid");
    let (approval_status, _, recorded_expiry, meta) = fixture.approval_row(approval_id).await;
    assert_eq!(approval_status, "approved");
    assert_eq!(
        recorded_expiry.map(|value| value.timestamp()),
        Some(expires.timestamp()),
        "the policy's expiry is the gate's expiry"
    );
    assert_eq!(meta["published"]["toolkit_version"], 1);
    assert_eq!(
        fixture.decision_kinds(approval_id).await,
        vec!["rule".to_owned()],
        "an auto decision is a rule, distinguishable after the fact"
    );

    // (b) A different quorum: two human decisions, the requester included.
    fixture
        .set_policy(store::approval_policy::ApprovalPolicy {
            action: "tools.publish".to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Required,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Human,
            conditions: json!({}),
            expires_at: None,
            required_decisions: 2,
        })
        .await;
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "quorum",
                "title": "Two decisions",
                "document": widgets_document("quorumOp"),
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let draft_id = imported["draft_id"].as_str().expect("draft id");
    fixture.record_passing_replays(draft_id).await;
    let binding_id = fixture.grant("write").await;
    let (status, pending) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(status, 200, "{pending}");
    assert_eq!(pending["required_decisions"], 2, "{pending}");
    let approval_id =
        Uuid::parse_str(pending["approval_id"].as_str().expect("gate")).expect("uuid");
    // §5.4 makes the requester's exclusion an invariant: a quorum of two is two OTHER
    // principals, never the requester plus one.
    support::seed(&fixture.pg, "dev-a", "carol", "Carol").await;
    for token in [fixture.reviewer.clone(), "dev:carol".to_owned()] {
        let (status, decided) = fixture
            .invoke(
                "approvals.decide",
                &token,
                json!({"approval_id": approval_id, "decision": "approve"}),
            )
            .await;
        assert_eq!(status, 200, "{decided}");
    }
    let (status, published) = fixture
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
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");
    let (_, required, _, _) = fixture.approval_row(approval_id).await;
    assert_eq!(required, 2, "the tenant's quorum is on the gate");
}

/// PUB.1's fixture: the gate reads the documented `tools.publish` policy row — an absent row
/// keeps the human default, and a waived row publishes a read tool without a decision.
// @verify=PUB.1
#[tokio::test]
async fn the_tools_publish_policy_row_is_the_gate_the_action_reads() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    // (a) No policy row: the missing row is the safe default, one human decision.
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "default_gate",
                "title": "Default gate",
                "document": widgets_document("defaultGateOp"),
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let default_draft = imported["draft_id"].as_str().expect("draft id");
    fixture.record_passing_replays(default_draft).await;
    let default_binding = fixture.grant("write").await;
    let (status, pending) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": default_draft, "binding_id": default_binding}),
        )
        .await;
    assert_eq!(status, 200, "{pending}");
    assert!(
        pending["approval_id"].is_string(),
        "no policy row asks a human: {pending}"
    );
    assert_ne!(pending["outcome"], "published", "{pending}");

    // (b) A waived `tools.publish` row: the documented key is the one the gate reads.
    fixture
        .set_policy(store::approval_policy::ApprovalPolicy {
            action: "tools.publish".to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Waived,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"max_effect": "read"}),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::hours(1)),
            required_decisions: 1,
        })
        .await;
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "waived_gate",
                "title": "Waived gate",
                "document": widgets_document("waivedGateOp"),
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let waived_draft = imported["draft_id"].as_str().expect("draft id");
    fixture.record_passing_replays(waived_draft).await;
    let waived_binding = fixture.grant("write").await;
    let (status, published) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": waived_draft, "binding_id": waived_binding}),
        )
        .await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(
        published["outcome"], "published",
        "the tools.publish row publishes a read tool with no decision: {published}"
    );
}

#[tokio::test]
async fn a_destructive_tool_needs_a_named_approver() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    let mut document = widgets_document("purgeOp");
    document["paths"]["/widgets"]["post"]["x-effect"] = json!("destructive");
    document["paths"]["/widgets"]["post"]["x-idempotency"] = json!("required");
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "purge",
                "title": "Purge",
                "document": document,
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let draft_id = imported["draft_id"].as_str().expect("draft id");

    // The security review names the approver — the review half is satisfied.
    let (status, reviewed) = fixture
        .invoke(
            "tool_authoring.review",
            "dev:alice",
            json!({
                "draft_id": draft_id,
                "decision": "approve",
                "named_approver": "Alice"
            }),
        )
        .await;
    assert_eq!(status, 200, "{reviewed}");

    // The policy names no approver: a waiver is not a named approver for a destructive tool.
    fixture
        .set_policy(store::approval_policy::ApprovalPolicy {
            action: "tools.publish".to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Waived,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Human,
            conditions: json!({}),
            expires_at: None,
            required_decisions: 1,
        })
        .await;

    fixture.record_passing_replays(draft_id).await;
    let binding_id = fixture.grant("destructive").await;
    let (status, refused) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "approver_required", "{refused}");
    assert_eq!(fixture.toolkit_rows("purge").await, 0, "no version written");
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'tools.publish'",
    )
    .bind(fixture.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("count the gates");
    tx.commit().await.expect("commit");
    assert_eq!(gates, 0, "the refusal opens no gate either");
}

/// v1-u5a-tool-idempotency-publish-1 / v1-p118-2: the published tool version carries the
/// manifest's declared idempotency policy and its output schema, not just the draft.
#[tokio::test]
async fn a_published_tool_carries_its_idempotency_and_output_schema() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    let mut document = widgets_document("purgeOp");
    document["paths"]["/widgets"]["post"]["x-effect"] = json!("destructive");
    document["paths"]["/widgets"]["post"]["x-idempotency"] = json!("required");
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "purge",
                "title": "Purge",
                "document": document,
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let draft_id = imported["draft_id"].as_str().expect("draft id");

    let (status, reviewed) = fixture
        .invoke(
            "tool_authoring.review",
            "dev:alice",
            json!({"draft_id": draft_id, "decision": "approve", "named_approver": "Alice"}),
        )
        .await;
    assert_eq!(status, 200, "{reviewed}");
    fixture.record_passing_replays(draft_id).await;
    let binding_id = fixture.grant("destructive").await;

    let (status, pending) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(status, 200, "{pending}");
    let approval_id = pending["approval_id"].as_str().expect("the gate");
    let (status, decided) = fixture
        .invoke(
            "approvals.decide",
            &fixture.reviewer,
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    let (status, published) = fixture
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
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");

    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let (output_schema, idempotency): (Option<Value>, String) = sqlx::query_as(
        "SELECT t.output_schema, t.idempotency
           FROM tool t JOIN toolkit k ON k.id = t.toolkit_id
          WHERE t.tenant_id = $1 AND k.key = 'purge'",
    )
    .bind(fixture.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the published tool row");
    tx.commit().await.expect("commit");
    assert!(
        output_schema.is_some(),
        "the response schema is stored on the tool version"
    );
    assert_eq!(
        idempotency, "required",
        "the declared idempotency policy is stored"
    );
}

/// PUBP2.2 — the authoring job cannot widen its own effect ceiling, and omitting `binding_id`
/// cannot skip the check (§11.6 final sentence).
// @verify=PUBP2.2
#[tokio::test]
async fn the_publishing_job_cannot_widen_its_own_effect_ceiling() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    let mut document = widgets_document("purgeOp");
    document["paths"]["/widgets"]["post"]["x-effect"] = json!("destructive");
    document["paths"]["/widgets"]["post"]["x-idempotency"] = json!("required");
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "widen",
                "title": "Widen",
                "document": document,
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let draft_id = imported["draft_id"].as_str().expect("draft id");
    let (status, _reviewed) = fixture
        .invoke(
            "tool_authoring.review",
            "dev:alice",
            json!({"draft_id": draft_id, "decision": "approve", "named_approver": "Alice"}),
        )
        .await;
    assert_eq!(status, 200);
    fixture.record_passing_replays(draft_id).await;

    // The authoring job's grant carries ceiling write; publishing a destructive tool exceeds it.
    let binding_id = fixture.grant("write").await;
    let (status, refused) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(
        status, 403,
        "a write binding cannot publish destructive: {refused}"
    );
    assert_eq!(refused["type"], "effect_ceiling", "{refused}");
    assert_eq!(fixture.toolkit_rows("widen").await, 0, "no version written");

    // Omitting binding_id cannot skip the ceiling check: the call is refused before any gate.
    let (status, refused) = fixture
        .invoke("tools.publish", "dev:alice", json!({"draft_id": draft_id}))
        .await;
    assert_eq!(
        status, 422,
        "omitting binding_id is refused, not skipped: {refused}"
    );
    assert_eq!(refused["type"], "binding_required", "{refused}");
    assert_eq!(fixture.toolkit_rows("widen").await, 0, "no version written");
    assert_eq!(
        fixture.gate_count(draft_id).await,
        0,
        "no approval gate opened"
    );

    // The same draft publishes once the job's grant is not the narrower one: the ceiling, not
    // the draft, was the refusal.
    let wide_binding = fixture.grant("destructive").await;
    let (status, pending) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": wide_binding}),
        )
        .await;
    assert_eq!(status, 200, "{pending}");
    assert_eq!(pending["outcome"], "pending_approval", "{pending}");
}

/// PUBP1.1 — publication refuses a draft with no passing recorded replay (§11.5 item 1).
#[tokio::test]
async fn publication_refuses_a_draft_with_no_passing_recorded_replay() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "untested",
                "title": "Untested",
                "document": widgets_document("untestedOp"),
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let draft_id = imported["draft_id"].as_str().expect("draft id");
    let binding_id = fixture.grant("write").await;

    let (status, refused) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(status, 422, "an untested draft cannot publish: {refused}");
    assert_eq!(refused["type"], "contract_test_required", "{refused}");
    assert_eq!(
        fixture.toolkit_rows("untested").await,
        0,
        "no version written"
    );
    assert_eq!(
        fixture.gate_count(draft_id).await,
        0,
        "no approval gate opened"
    );
    assert_eq!(stub.hits(), 0, "no destination call");
}

/// PUBP1.2 — a failing replay is recorded and refuses publication; a passing replay is persisted
/// at the draft's content hash and admits publication, and a content change invalidates it.
#[tokio::test]
async fn a_failing_replay_is_recorded_and_a_passing_replay_admits_publication() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "replayed",
                "title": "Replayed",
                "document": widgets_document("createWidget"),
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let draft_id = imported["draft_id"].as_str().expect("draft id");
    let binding_id = fixture.grant("write").await;

    // A failing recorded replay is persisted on the draft and publication is still refused.
    let (status, tested) = fixture
        .invoke(
            "tool_authoring.test",
            "dev:alice",
            json!({
                "draft_id": draft_id,
                "replay": {
                    "operation": "createwidget",
                    "request": {"name": "a widget"},
                    "response": {"status": 500, "body": {"id": "w1"}}
                }
            }),
        )
        .await;
    assert_eq!(status, 200, "{tested}");
    assert_eq!(tested["passed"], false, "a 500 replay fails: {tested}");
    let meta = fixture.draft_meta(draft_id).await;
    let content_hash = meta["contract_tests"]["content_hash"]
        .as_str()
        .expect("the recorded content hash")
        .to_owned();
    assert_eq!(
        meta["contract_tests"]["operations"]["createwidget"]["passed"], false,
        "the failing result is recorded: {meta}"
    );
    assert_eq!(
        meta["contract_tests"]["operations"]["createwidget"]["content_hash"].as_str(),
        Some(content_hash.as_str()),
        "the result is bound to the draft's content hash: {meta}"
    );
    let (status, refused) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(
        status, 422,
        "a failing recorded replay cannot publish: {refused}"
    );
    assert_eq!(refused["type"], "contract_test_failed", "{refused}");
    assert_eq!(
        fixture.toolkit_rows("replayed").await,
        0,
        "no version written"
    );
    assert_eq!(
        fixture.gate_count(draft_id).await,
        0,
        "no approval gate opened"
    );

    // A passing replay for the operation is persisted at the same content hash and admits the
    // publication gate.
    let (status, tested) = fixture
        .invoke(
            "tool_authoring.test",
            "dev:alice",
            json!({
                "draft_id": draft_id,
                "replay": {
                    "operation": "createwidget",
                    "request": {"name": "a widget"},
                    "response": {"status": 201, "body": {"id": "widget-1"}}
                }
            }),
        )
        .await;
    assert_eq!(status, 200, "{tested}");
    assert_eq!(tested["passed"], true, "{tested}");
    let meta = fixture.draft_meta(draft_id).await;
    assert_eq!(
        meta["contract_tests"]["content_hash"].as_str(),
        Some(content_hash.as_str()),
        "the passing result carries the same content hash: {meta}"
    );
    assert_eq!(
        meta["contract_tests"]["operations"]["createwidget"]["passed"], true,
        "the passing result is recorded: {meta}"
    );
    let (status, pending) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(
        status, 200,
        "a passing recorded replay admits publication: {pending}"
    );
    assert_eq!(pending["outcome"], "pending_approval", "{pending}");
    assert_eq!(
        fixture.gate_count(draft_id).await,
        1,
        "the publication gate is opened"
    );

    // A content change invalidates prior results: the changed draft must be re-tested.
    let mut changed = widgets_document("createWidget");
    changed["paths"]["/widgets"]["post"]["x-effect"] = json!("write");
    changed["paths"]["/widgets"]["post"]["x-idempotency"] = json!("required");
    let (status, reimported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "replayed",
                "title": "Replayed",
                "document": changed,
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{reimported}");
    let (status, refused) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(
        status, 422,
        "changed draft content invalidates the recorded replay: {refused}"
    );
    assert_eq!(refused["type"], "contract_test_required", "{refused}");
    assert_eq!(
        fixture.toolkit_rows("replayed").await,
        0,
        "no version written"
    );
}

/// The recorded replay must cover every operation of the draft, not only one of them.
#[tokio::test]
async fn publication_requires_a_passing_replay_for_every_operation() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    let document = json!({
        "openapi": "3.1.0",
        "info": {"title": "two operations", "version": "1.0.0"},
        "paths": {
            "/widgets": {
                "get": {
                    "operationId": "listWidgets",
                    "responses": {"200": {"description": "the widgets"}}
                }
            },
            "/widgets/{id}": {
                "get": {
                    "operationId": "getWidget",
                    "responses": {"200": {"description": "one widget"}}
                }
            }
        }
    });
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "two_ops",
                "title": "Two operations",
                "document": document,
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let draft_id = imported["draft_id"].as_str().expect("draft id");
    let binding_id = fixture.grant("write").await;

    // Only one operation has a passing replay: publication is refused and names the other.
    let (status, tested) = fixture
        .invoke(
            "tool_authoring.test",
            "dev:alice",
            json!({
                "draft_id": draft_id,
                "replay": {
                    "operation": "listwidgets",
                    "request": {},
                    "response": {"status": 200}
                }
            }),
        )
        .await;
    assert_eq!(status, 200, "{tested}");
    assert_eq!(tested["passed"], true, "{tested}");
    let (status, refused) = fixture
        .invoke(
            "tools.publish",
            "dev:alice",
            json!({"draft_id": draft_id, "binding_id": binding_id}),
        )
        .await;
    assert_eq!(
        status, 422,
        "every operation needs a passing replay: {refused}"
    );
    assert_eq!(refused["type"], "contract_test_required", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("getwidget"),
        "the refusal names the untested operation: {refused}"
    );
    assert_eq!(
        fixture.toolkit_rows("two_ops").await,
        0,
        "no version written"
    );
}

/// PUBP2.1 — omitting `binding_id` cannot skip the effect-ceiling check (§11.6).
#[tokio::test]
async fn publishing_without_a_binding_is_refused_without_a_version_or_gate() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;

    let mut document = widgets_document("writeOp");
    document["paths"]["/widgets"]["post"]["x-effect"] = json!("write");
    document["paths"]["/widgets"]["post"]["x-idempotency"] = json!("required");
    let (status, imported) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "unbound",
                "title": "Unbound",
                "document": document,
                "base_url": &stub.base,
            }),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    let draft_id = imported["draft_id"].as_str().expect("draft id");
    let (status, validated) = fixture
        .invoke(
            "tool_authoring.validate",
            "dev:alice",
            json!({"draft_id": draft_id}),
        )
        .await;
    assert_eq!(status, 200, "{validated}");
    assert_eq!(validated["valid"], true, "{validated}");
    assert_eq!(validated["max_effect"], "write", "{validated}");

    let (status, refused) = fixture
        .invoke("tools.publish", "dev:alice", json!({"draft_id": draft_id}))
        .await;
    assert_eq!(
        status, 422,
        "publishing without a binding is refused: {refused}"
    );
    assert_eq!(refused["type"], "binding_required", "{refused}");
    assert_eq!(
        fixture.toolkit_rows("unbound").await,
        0,
        "no version written"
    );
    assert_eq!(
        fixture.gate_count(draft_id).await,
        0,
        "no approval gate opened"
    );
}

#[tokio::test]
async fn promotion_is_not_an_admin_toggle() {
    let fixture = Fixture::new().await;
    let seeded = support::seed(&fixture.pg, "dev-a", "alice", "Alice").await;
    let stub = Stub::start().await;
    let published = fixture
        .publish_approved("tenant_tool", widgets_document("tenantOp"), &stub.base)
        .await;
    let toolkit_id =
        Uuid::parse_str(published["toolkit_id"].as_str().expect("toolkit id")).expect("uuid");

    // The tenant admin alone is refused.
    let (status, refused) = fixture
        .invoke(
            "tool_authoring.promote",
            "dev:alice",
            json!({"toolkit_id": toolkit_id}),
        )
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "platform_review_required", "{refused}");

    // A development project with no approved review is still refused.
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(fixture.tenant_id)
    .bind(format!("DEV-{}", Uuid::now_v7().simple()))
    .bind("Promotion review")
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let implementer = support::reviewer_id(&fixture.pg).await;
    let development_project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO development_project (tenant_id, project_id, repo, lane, implementer_id,
                                          acceptance_command)
         VALUES ($1, $2, 'nonagenticai/conveyor', 'issue/promotion', $3, 'cargo test')
         RETURNING id",
    )
    .bind(fixture.tenant_id)
    .bind(project_id)
    .bind(implementer)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the development project");
    tx.commit().await.expect("commit");

    let (status, refused) = fixture
        .invoke(
            "tool_authoring.promote",
            "dev:alice",
            json!({"toolkit_id": toolkit_id, "development_project_id": development_project_id}),
        )
        .await;
    assert_eq!(status, 403, "no approved review: {refused}");
    assert_eq!(refused["type"], "platform_review_required");

    // The sanctioned path: an approved platform review on the development project.
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let review_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, $2, 'development_projects.review', 'development', 'approved', 1, $3)
         RETURNING id",
    )
    .bind(fixture.tenant_id)
    .bind(project_id)
    .bind(json!({"development_project_id": development_project_id.to_string()}))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the review gate");
    // An approval under a delegation alone is not the platform's review.
    let approver = support::reviewer_two_id(&fixture.pg).await;
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, note, decided_by_kind, via)
         VALUES ($1, $2, $3, 'approve', 'reviewed', 'rule', $4)",
    )
    .bind(fixture.tenant_id)
    .bind(review_id)
    .bind(approver)
    .bind(json!({"channel": "web", "delegation_ref": Uuid::now_v7()}))
    .execute(&mut *tx)
    .await
    .expect("insert the delegated decision");
    tx.commit().await.expect("commit");
    let (status, refused) = fixture
        .invoke(
            "tool_authoring.promote",
            "dev:alice",
            json!({"toolkit_id": toolkit_id, "development_project_id": development_project_id}),
        )
        .await;
    assert_eq!(status, 403, "a delegation alone: {refused}");
    assert_eq!(refused["type"], "platform_review_required");

    // A person's approval is.
    sqlx::query(
        "UPDATE approval_decision SET decided_by_kind = 'human', via = $2 WHERE approval_id = $1",
    )
    .bind(review_id)
    .bind(json!({"channel": "web"}))
    .execute(&fixture.pg.super_pool)
    .await
    .expect("a person approved the review");

    // Given through an agent-operated account it is not, also when it is stored as a person's.
    let (operated, _) = agent_operated_approver(&fixture.pg, &seeded).await;
    given_through(&fixture.pg, review_id, approver, operated).await;
    let (status, refused) = fixture
        .invoke(
            "tool_authoring.promote",
            "dev:alice",
            json!({"toolkit_id": toolkit_id, "development_project_id": development_project_id}),
        )
        .await;
    assert_eq!(status, 403, "an agent-operated account: {refused}");
    assert_eq!(refused["type"], "platform_review_required", "{refused}");
    given_through(&fixture.pg, review_id, operated, approver).await;

    let (status, promoted) = fixture
        .invoke(
            "tool_authoring.promote",
            "dev:alice",
            json!({"toolkit_id": toolkit_id, "development_project_id": development_project_id}),
        )
        .await;
    assert_eq!(status, 200, "{promoted}");
    assert_eq!(promoted["status"], "requested", "{promoted}");
    assert_eq!(promoted["review_approval_id"], review_id.to_string());
}

/// A tool is published on an agent's decision only while the tenant gives the publication gate to
/// the role the agent judged as.
#[tokio::test]
async fn publishing_a_tool_relies_on_an_agents_decision_while_its_setting_stands() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;
    let seeded = support::seed(&fixture.pg, "dev-a", "alice", "Alice").await;
    let (_, agent) = agent_account(&fixture.pg, &seeded, "role-agent").await;
    restore_the_setting(&fixture.pg, &seeded, "tools.publish").await;
    let call = fixture.draft_at_its_gate("judged", false, &stub.base).await;
    let gate = Uuid::parse_str(call["approval_id"].as_str().expect("gate")).expect("uuid");
    let (status, decided) = decide(&fixture.running, &agent, gate, None).await;
    assert_eq!(status, 200, "{decided}");

    for change in CHANGES_TO_THE_SETTING {
        change_the_setting(&fixture.pg, &seeded, "tools.publish", change).await;
        let (status, refused) = fixture
            .invoke("tools.publish", "dev:alice", call.clone())
            .await;
        assert_eq!(status, 403, "{change}: {refused}");
        assert_eq!(
            refused["type"], "human_decision_required",
            "{change}: {refused}"
        );
        assert_eq!(fixture.toolkit_rows("judged").await, 0, "{change}");
    }

    restore_the_setting(&fixture.pg, &seeded, "tools.publish").await;
    let (status, published) = fixture.invoke("tools.publish", "dev:alice", call).await;
    assert_eq!(status, 200, "the setting stands: {published}");
    assert_eq!(published["outcome"], "published", "{published}");
}

/// A person's decision publishes a tool whatever becomes of a setting it did not rely on.
#[tokio::test]
async fn a_persons_decision_publishes_a_tool_after_every_change_of_the_setting() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;
    let seeded = support::seed(&fixture.pg, "dev-a", "alice", "Alice").await;
    for (number, change) in CHANGES_TO_THE_SETTING.into_iter().enumerate() {
        restore_the_setting(&fixture.pg, &seeded, "tools.publish").await;
        let call = fixture
            .draft_at_its_gate(&format!("person{number}"), false, &stub.base)
            .await;
        let gate = Uuid::parse_str(call["approval_id"].as_str().expect("gate")).expect("uuid");
        let (status, decided) = decide(&fixture.running, &fixture.reviewer, gate, None).await;
        assert_eq!(status, 200, "{change}: {decided}");
        change_the_setting(&fixture.pg, &seeded, "tools.publish", change).await;
        let (status, published) = fixture.invoke("tools.publish", "dev:alice", call).await;
        assert_eq!(status, 200, "{change}: {published}");
        assert_eq!(published["outcome"], "published", "{change}: {published}");
    }
}

/// While the publication of tools is given to an agent role, or waived, a destructive tool is not
/// published, on an agent's decision or on a person's. Once the gate is a person's again, it is
/// published on a person's decision and not on an agent's.
/// @verify=AUTONOMY.18
#[tokio::test]
async fn a_destructive_tool_is_not_published_while_its_gate_is_an_agent_roles_or_waived() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;
    let seeded = support::seed(&fixture.pg, "dev-a", "alice", "Alice").await;
    let (agent, _) = agent_account(&fixture.pg, &seeded, "role-agent").await;
    let person = support::reviewer_id(&fixture.pg).await;
    let call = fixture.draft_at_its_gate("purge", true, &stub.base).await;
    let gate = Uuid::parse_str(call["approval_id"].as_str().expect("gate")).expect("uuid");

    for waived in [false, true] {
        if waived {
            auto_policy(
                &fixture.pg,
                &seeded,
                "tools.publish",
                store::approval_policy::ApprovalRequirement::Waived,
                store::approval_policy::SelfApproval::Forbidden,
            )
            .await;
        } else {
            restore_the_setting(&fixture.pg, &seeded, "tools.publish").await;
        }
        for decision in [(agent, "agent"), (person, "human")] {
            let what = format!("waived: {waived}, {decision:?}");
            fixture.approved_by(gate, 1, &[decision]).await;
            let (status, refused) = fixture
                .invoke("tools.publish", "dev:alice", call.clone())
                .await;
            assert_eq!(status, 422, "{what}: {refused}");
            assert_eq!(refused["type"], "approver_required", "{what}: {refused}");
            assert_eq!(fixture.toolkit_rows("purge").await, 0, "{what}");
        }
    }

    change_the_setting(
        &fixture.pg,
        &seeded,
        "tools.publish",
        "the gate is a person's again",
    )
    .await;
    fixture.approved_by(gate, 1, &[(agent, "agent")]).await;
    let (status, refused) = fixture
        .invoke("tools.publish", "dev:alice", call.clone())
        .await;
    assert_eq!(status, 403, "an agent's decision: {refused}");
    assert_eq!(refused["type"], "human_decision_required", "{refused}");
    assert_eq!(fixture.toolkit_rows("purge").await, 0);

    fixture.approved_by(gate, 1, &[(person, "human")]).await;
    let (status, published) = fixture.invoke("tools.publish", "dev:alice", call).await;
    assert_eq!(status, 200, "a person's decision: {published}");
    assert_eq!(published["outcome"], "published", "{published}");
    assert_eq!(fixture.toolkit_rows("purge").await, 1);
}

/// A destructive tool is published on the decisions of as many persons as its approval needs.
/// @verify=AUTONOMY.18
#[tokio::test]
async fn a_destructive_tool_is_published_on_persons_decisions() {
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;
    let seeded = support::seed(&fixture.pg, "dev-a", "alice", "Alice").await;
    let (agent, _) = agent_account(&fixture.pg, &seeded, "role-agent").await;
    let person = support::reviewer_id(&fixture.pg).await;
    let another = support::reviewer_two_id(&fixture.pg).await;
    let call = fixture.draft_at_its_gate("purge", true, &stub.base).await;
    let gate = Uuid::parse_str(call["approval_id"].as_str().expect("gate")).expect("uuid");

    for (required, decisions) in [
        (1, vec![(agent, "agent")]),
        (1, vec![(agent, "rule")]),
        (1, vec![(person, "rule")]),
        (1, vec![(person, "service")]),
        // The label of a person, on an account that is registered as an agent.
        (1, vec![(agent, "human")]),
        (2, vec![(person, "human"), (agent, "agent")]),
    ] {
        fixture.approved_by(gate, required, &decisions).await;
        let (status, refused) = fixture
            .invoke("tools.publish", "dev:alice", call.clone())
            .await;
        assert_eq!(status, 403, "{decisions:?}: {refused}");
        assert_eq!(
            refused["type"], "human_decision_required",
            "{decisions:?}: {refused}"
        );
        assert_eq!(fixture.toolkit_rows("purge").await, 0, "{decisions:?}");
    }

    fixture
        .approved_by(gate, 2, &[(person, "human"), (another, "human")])
        .await;
    let (status, published) = fixture.invoke("tools.publish", "dev:alice", call).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");
    assert_eq!(fixture.toolkit_rows("purge").await, 1);
}
