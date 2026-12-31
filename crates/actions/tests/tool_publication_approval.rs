//! A tool publication approval is bound to the content it was requested for (SPEC_V2 §11.5,
//! §11.6, D43, D77; conveyor#4624).
//!
//! The rule under test: the gate records and shows the content it asks about, and
//! `tools.publish` publishes only what an approver was shown. Every test calls the real actions
//! against a fresh Postgres and asserts on the rows, because a refusal that still wrote a
//! version would be no refusal.
//!
//! Scenario names are the issue's `Verify:` targets.

use crate::meetings;
use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::development::ApproverKind;
use conveyor_store as store;
use conveyor_store::approval_policy::{ApprovalPolicy, ApprovalRequirement, SelfApproval};
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    ErrorData as McpError, ListToolsResult, PaginatedRequestParams, ServerCapabilities,
    ServerConfig, Tool,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::StreamableHttpServerConfig;
use rmcp::transport::streamable_http_server::StreamableHttpService;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use serde_json::{Value, json};
use uuid::Uuid;

/// The destination every draft names. No test calls it: publication reads rows, not the wire.
const BASE_URL: &str = "https://widgets.example.test";

/// One tenant, its server and an authoring grant that admits every effect.
struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    author_id: Uuid,
    running: support::Running,
    binding_id: Uuid,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        Self::over(pg, seeded, running).await
    }

    /// The fixture over a tenant another helper prepared.
    async fn over(pg: support::Pg, seeded: support::Seeded, running: support::Running) -> Fixture {
        let mut fixture = Fixture {
            pg,
            tenant: seeded.tenant,
            tenant_id: seeded.tenant_id,
            author_id: seeded.user_id,
            running,
            binding_id: Uuid::nil(),
        };
        fixture.binding_id = fixture.grant().await;
        fixture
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

    /// The authoring job's live grant: every `tools.publish` call names one.
    async fn grant(&self) -> Uuid {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        let suffix = Uuid::now_v7().simple().to_string();
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Publication approval')
             RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(format!("PA-{suffix}"))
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
        let toolkit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                                  owner, status, meta)
             VALUES ($1, $2, 1, 'Authoring grant', $2, 'none', 'tenant', 'published',
                     '{\"catalog\":\"tenant\"}'::jsonb)
             RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(format!("grant_{suffix}"))
        .fetch_one(&mut *tx)
        .await
        .expect("insert the grant toolkit");
        let binding_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling)
             VALUES ($1, $2, $3, 'destructive') RETURNING id",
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

    /// Import a draft and return its id.
    async fn import(&self, input: &Value) -> String {
        let (status, imported) = self
            .invoke("toolkits.import_openapi", "dev:alice", input.clone())
            .await;
        assert_eq!(status, 201, "import: {imported}");
        imported["draft_id"].as_str().expect("draft id").to_owned()
    }

    /// Record a passing replay for every operation at the draft's current content.
    async fn replay(&self, draft_id: &str) {
        let (status, validated) = self
            .invoke(
                "tool_authoring.validate",
                "dev:alice",
                json!({"draft_id": draft_id}),
            )
            .await;
        assert_eq!(status, 200, "validate: {validated}");
        assert_eq!(validated["valid"], true, "{validated}");
        for operation in validated["operations"].as_array().expect("operations") {
            let (status, tested) = self
                .invoke(
                    "tool_authoring.test",
                    "dev:alice",
                    json!({
                        "draft_id": draft_id,
                        "replay": {"operation": operation["key"], "response": {"status": 200}}
                    }),
                )
                .await;
            assert_eq!(status, 200, "{tested}");
            assert_eq!(tested["passed"], true, "{tested}");
        }
    }

    /// Import a draft and make it ready to publish.
    async fn ready(&self, input: &Value) -> String {
        let draft_id = self.import(input).await;
        self.replay(&draft_id).await;
        draft_id
    }

    async fn review(&self, draft_id: &str, named_approver: &str) {
        let (status, reviewed) = self
            .invoke(
                "tool_authoring.review",
                "dev:alice",
                json!({
                    "draft_id": draft_id,
                    "decision": "approve",
                    "named_approver": named_approver
                }),
            )
            .await;
        assert_eq!(status, 200, "{reviewed}");
    }

    async fn publish(&self, draft_id: &str, approval_id: Option<Uuid>) -> (u16, Value) {
        let mut input = json!({"draft_id": draft_id, "binding_id": self.binding_id});
        if let Some(approval_id) = approval_id {
            input["approval_id"] = json!(approval_id);
        }
        self.invoke("tools.publish", "dev:alice", input).await
    }

    /// Request publication and return the pending gate.
    async fn request(&self, draft_id: &str) -> Uuid {
        let (status, pending) = self.publish(draft_id, None).await;
        assert_eq!(status, 200, "{pending}");
        assert_eq!(pending["outcome"], "pending_approval", "{pending}");
        uuid_of(&pending["approval_id"])
    }

    async fn approve(&self, approval_id: Uuid) {
        let (status, decided) = self
            .invoke(
                "approvals.decide",
                support::REVIEWER,
                json!({"approval_id": approval_id, "decision": "approve"}),
            )
            .await;
        assert_eq!(status, 200, "{decided}");
    }

    /// A machine account decides the gate through the same action a person uses.
    async fn service_approves(&self, approval_id: Uuid) {
        let service_id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, display_name, kind)
             VALUES ('service:publisher', 'Publisher', 'service')
             ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
             DO UPDATE SET display_name = excluded.display_name
             RETURNING id",
        )
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("the service account");
        let request = InvokeRequest {
            action: "approvals.decide".to_owned(),
            input: json!({"approval_id": approval_id, "decision": "approve"}),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: service_id,
            actor_kind: "service".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Internal,
            request_id: None,
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
            credential_alias: None,
        };
        invoke(&self.pg.runtime, registry(), self.tenant, request)
            .await
            .unwrap_or_else(|error| panic!("the service decides: {}", error.detail));
    }

    async fn approved(&self, draft_id: &str) -> Uuid {
        let approval_id = self.request(draft_id).await;
        self.approve(approval_id).await;
        approval_id
    }

    /// Publishing `draft_id` with `approval_id` is refused with `code` and writes no version.
    async fn assert_refused(
        &self,
        draft_id: &str,
        approval_id: Uuid,
        key: &str,
        (status, code): (u16, &str),
    ) -> Value {
        let (answered, refused) = self.publish(draft_id, Some(approval_id)).await;
        assert_eq!(answered, status, "{refused}");
        assert_eq!(refused["type"], code, "{refused}");
        assert_eq!(self.versions(key).await, 0, "a refusal writes no version");
        refused
    }

    /// Request a gate for the current content, approve it and publish.
    async fn publish_with_a_new_gate(&self, draft_id: &str) -> Uuid {
        let approval_id = self.approved(draft_id).await;
        let (status, published) = self.publish(draft_id, Some(approval_id)).await;
        assert_eq!(status, 200, "{published}");
        assert_eq!(published["outcome"], "published", "{published}");
        approval_id
    }

    async fn versions(&self, key: &str) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM toolkit WHERE tenant_id = $1 AND key = $2")
            .bind(self.tenant_id)
            .bind(key)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("count the versions")
    }

    /// `(status, meta)` of one gate.
    async fn gate(&self, approval_id: Uuid) -> (String, Value) {
        sqlx::query_as("SELECT status, meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(self.tenant_id)
            .bind(approval_id)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("read the gate")
    }

    /// Every publication gate of the draft, oldest first, as `(id, status)`.
    async fn gates(&self, draft_id: &str) -> Vec<(Uuid, String)> {
        sqlx::query_as(
            "SELECT id, status FROM approval
              WHERE tenant_id = $1 AND gate = 'tools.publish' AND meta ->> 'draft_id' = $2
              ORDER BY created_at, id",
        )
        .bind(self.tenant_id)
        .bind(draft_id)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("read the gates")
    }

    /// Remove the content record from a gate, as a gate opened before the record existed.
    async fn forget_content(&self, approval_id: Uuid) {
        sqlx::query("UPDATE approval SET meta = meta - 'content_hash' WHERE id = $1")
            .bind(approval_id)
            .execute(&self.pg.super_pool)
            .await
            .expect("remove the content record");
    }

    /// Ask, as the author, for a gate that covers one change of who approves a publication.
    async fn ask_change(&self, change: &Value) -> (u16, Value) {
        self.invoke(
            "approvals.request",
            "dev:alice",
            json!({
                "gate": "approval_policies.set",
                "kind": "gate",
                "description": "as agreed",
                "action": "approval_policies.set",
                "input": change
            }),
        )
        .await
    }

    async fn change_gate(&self, change: &Value) -> Uuid {
        let (status, gate) = self.ask_change(change).await;
        assert!(matches!(status, 200 | 201), "{change}: {status} {gate}");
        uuid_of(&gate["id"])
    }

    async fn set_approver(&self, input: &Value, approval_id: Option<Uuid>) -> (u16, Value) {
        let action = "approval_policies.set";
        match approval_id {
            Some(approval_id) => {
                self.running
                    .invoke_approved(action, "dev:alice", input.clone(), None, approval_id)
                    .await
            }
            None => self.invoke(action, "dev:alice", input.clone()).await,
        }
    }

    /// Who approves a publication now; `None` while the default (a person) holds.
    async fn stored_approver(&self) -> Option<String> {
        sqlx::query_scalar(
            "SELECT approver_kind FROM approval_policy
              WHERE tenant_id = $1 AND action = 'tools.publish'",
        )
        .bind(self.tenant_id)
        .fetch_optional(&self.pg.super_pool)
        .await
        .expect("read the stored approver")
    }

    async fn policy(&self, approver_kind: ApproverKind, required_decisions: u16) {
        let auto = approver_kind == ApproverKind::Auto;
        let policy = ApprovalPolicy {
            action: "tools.publish".to_owned(),
            approval: ApprovalRequirement::Required,
            self_approval: SelfApproval::Forbidden,
            approver_kind,
            conditions: if auto {
                json!({"max_effect": "read"})
            } else {
                json!({})
            },
            expires_at: auto.then(|| chrono::Utc::now() + chrono::Duration::hours(1)),
            required_decisions,
        };
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scoped tx");
        store::approval_policy::set(&mut tx, self.tenant, &policy, None)
            .await
            .expect("set the publication policy");
        tx.commit().await.expect("commit the policy");
    }
}

fn uuid_of(value: &Value) -> Uuid {
    Uuid::parse_str(value.as_str().expect("an id")).expect("a uuid")
}

/// A one-operation import of toolkit `key` whose operation declares `effect`.
fn widgets(key: &str, effect: &str) -> Value {
    json!({
        "key": key,
        "title": "Widgets",
        "base_url": BASE_URL,
        "auth_adapter": "none",
        "document": {
            "openapi": "3.1.0",
            "info": {"title": "widgets", "version": "1.0.0"},
            "paths": {"/widgets": {"post": {
                "operationId": "createWidget",
                "summary": "Create a widget",
                "x-effect": effect,
                "x-idempotency": "required",
                "requestBody": {"content": {"application/json": {"schema": {
                    "type": "object",
                    "properties": {"name": {"type": "string"}},
                    "required": ["name"],
                    "additionalProperties": false
                }}}},
                "responses": {"201": {"description": "created"}}
            }}}
        }
    })
}

/// `input` with one member replaced.
fn with(input: &Value, member: &str, value: Value) -> Value {
    let mut changed = input.clone();
    changed[member] = value;
    changed
}

/// `input` with one member of its operation set; `pointer` names the member.
fn with_operation(input: &Value, pointer: &str, value: Value) -> Value {
    let mut changed = input.clone();
    let (parent, member) = pointer.rsplit_once('/').expect("a pointer");
    changed["document"]["paths"]["/widgets"]["post"]
        .pointer_mut(parent)
        .expect("the member's parent")[member] = value;
    changed
}

/// `input` with its operation served by another method or path.
fn moved(input: &Value, path: &str, method: &str) -> Value {
    let mut changed = input.clone();
    let operation = changed["document"]["paths"]["/widgets"]["post"].take();
    changed["document"]["paths"] = json!({ path: { method: operation } });
    changed
}

// @verify=PUBAP.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_gate_shows_its_content_and_an_approved_draft_publishes_once() {
    let fixture = Fixture::new().await;
    let mut input = widgets("shown", "write");
    input["credential_alias"] = json!("widgets.token");
    input["auth_adapter"] = json!("bearer");
    let draft_id = fixture.ready(&input).await;
    let approval_id = fixture.request(&draft_id).await;

    let (_, meta) = fixture.gate(approval_id).await;
    let hash = meta["content_hash"].as_str().expect("the content hash");
    assert_eq!(hash.len(), 64, "{meta}");
    assert_eq!(meta["max_effect"], "write", "{meta}");

    let (status, listed) = fixture
        .invoke(
            "approvals.list",
            support::REVIEWER,
            json!({"status": "pending"}),
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    let shown = listed["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["id"] == json!(approval_id))
        .unwrap_or_else(|| panic!("the approver sees the gate: {listed}"));
    let description = shown["description"].as_str().expect("a description");
    for term in [
        hash,
        "highest effect: write",
        BASE_URL,
        "widgets.example.test",
        "widgets.token",
        "bearer",
        "createwidget",
    ] {
        assert!(
            description.contains(term),
            "{term:?} is shown: {description}"
        );
    }

    fixture.approve(approval_id).await;
    let (status, published) = fixture.publish(&draft_id, Some(approval_id)).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");

    for named in [None, Some(approval_id)] {
        let (status, repeated) = fixture.publish(&draft_id, named).await;
        assert_eq!(status, 200, "{repeated}");
        assert_eq!(repeated["outcome"], "unchanged", "{repeated}");
    }
    assert_eq!(fixture.versions("shown").await, 1);
    assert_eq!(
        fixture.gates(&draft_id).await,
        vec![(approval_id, "approved".to_owned())],
        "a repeated publish opens no gate"
    );
}

// @verify=PUBAP.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pending_gate_follows_the_draft() {
    let fixture = Fixture::new().await;
    let input = widgets("follows", "read");
    let draft_id = fixture.ready(&input).await;
    let first = fixture.request(&draft_id).await;

    // The same content again: the gate still asks the right question.
    assert_eq!(fixture.ready(&input).await, draft_id);
    assert_eq!(fixture.gate(first).await.0, "pending");
    assert_eq!(fixture.request(&draft_id).await, first);

    // Other content: the open question is withdrawn with an event, and nobody can answer it.
    fixture.ready(&widgets("follows", "write")).await;
    assert_eq!(fixture.gate(first).await.0, "voided");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND topic = $2 AND type = 'approval.voided'",
    )
    .bind(fixture.tenant_id)
    .bind(format!("approval:{first}"))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("count the events");
    assert_eq!(events, 1, "the withdrawal is announced once");
    let (status, refused) = fixture
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": first, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    let refused = fixture
        .assert_refused(&draft_id, first, "follows", (403, "approval_not_approved"))
        .await;
    assert!(
        refused.to_string().contains("without approval_id"),
        "the refusal names the way forward: {refused}"
    );

    let second = fixture.request(&draft_id).await;
    assert_eq!(
        fixture.gates(&draft_id).await,
        vec![(first, "voided".to_owned()), (second, "pending".to_owned())]
    );
    assert_ne!(
        fixture.gate(first).await.1["content_hash"],
        fixture.gate(second).await.1["content_hash"]
    );
}

// @verify=PUBAP.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_covers_only_the_content_it_was_requested_for() {
    type Change = fn(&Value) -> Value;
    let fixture = Fixture::new().await;
    // One changed term each: everything else in the import stays equal.
    let changes: [(&str, Change); 13] = [
        ("method", |input| moved(input, "/widgets", "put")),
        ("path", |input| moved(input, "/gadgets", "post")),
        ("parameters", |input| {
            let limit = json!([{"name": "limit", "in": "query", "schema": {"type": "integer"}}]);
            with_operation(input, "/parameters", limit)
        }),
        ("body", |input| {
            with_operation(
                input,
                "/requestBody/content/application~1json/schema/properties/size",
                json!({"type": "integer"}),
            )
        }),
        ("redact", |input| {
            with_operation(input, "/x-redact", json!(["name"]))
        }),
        ("timeout", |input| {
            with_operation(input, "/x-timeout-seconds", json!(60))
        }),
        ("idempotency", |input| {
            with_operation(input, "/x-idempotency", json!("optional"))
        }),
        ("effect", |input| {
            with(
                input,
                "document",
                widgets("any", "write")["document"].clone(),
            )
        }),
        ("service", |input| {
            with(input, "service", json!("elsewhere"))
        }),
        ("base_url", |input| {
            with(input, "base_url", json!("https://widgets.example.test/v2"))
        }),
        ("egress", |input| {
            with(
                input,
                "egress",
                json!(["widgets.example.test", "files.example.test"]),
            )
        }),
        ("alias", |input| {
            with(input, "credential_alias", json!("other.token"))
        }),
        ("auth", |input| with(input, "auth_adapter", json!("bearer"))),
    ];
    for (term, change) in changes {
        let key = format!("covers_{term}");
        let input = widgets(&key, "read");
        let draft_id = fixture.ready(&input).await;
        let approval_id = fixture.approved(&draft_id).await;

        assert_eq!(fixture.ready(&change(&input)).await, draft_id);
        assert_eq!(
            fixture.gate(approval_id).await.0,
            "approved",
            "{term}: a decision that was taken is history, not withdrawn"
        );
        let refused = fixture
            .assert_refused(
                &draft_id,
                approval_id,
                &key,
                (409, "approval_content_changed"),
            )
            .await;
        assert!(
            refused.to_string().contains("without approval_id"),
            "{term}: the refusal names the way forward: {refused}"
        );

        let renewed = fixture.publish_with_a_new_gate(&draft_id).await;
        assert_ne!(renewed, approval_id, "{term}");
        assert_eq!(fixture.versions(&key).await, 1, "{term}");
    }
}

// @verify=PUBAP.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_registered_destination_is_part_of_the_approved_content() {
    let fixture = Fixture::new().await;
    let shared = with(&widgets("second", "read"), "service", json!("shared"));
    let draft_id = fixture.ready(&shared).await;
    let approval_id = fixture.approved(&draft_id).await;

    // Another toolkit registers the same destination with its own credential first. A
    // registered destination is immutable, so this is the one the draft would publish with.
    let mut first = with(&widgets("first", "read"), "service", json!("shared"));
    first["credential_alias"] = json!("shared.token");
    first["auth_adapter"] = json!("bearer");
    let first_draft = fixture.ready(&first).await;
    fixture.publish_with_a_new_gate(&first_draft).await;

    fixture
        .assert_refused(
            &draft_id,
            approval_id,
            "second",
            (409, "approval_content_changed"),
        )
        .await;
    let renewed = fixture.request(&draft_id).await;
    let description = fixture.gate(renewed).await.1["description"].to_string();
    assert!(
        description.contains("shared.token"),
        "the new gate shows the registered terms: {description}"
    );
    fixture.approve(renewed).await;
    let (status, published) = fixture.publish(&draft_id, Some(renewed)).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");
}

// @verify=PUBAP.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_without_recorded_content_is_not_sufficient() {
    let fixture = Fixture::new().await;
    let draft_id = fixture.ready(&widgets("unrecorded", "read")).await;
    let approved = fixture.approved(&draft_id).await;
    fixture.forget_content(approved).await;
    let refused = fixture
        .assert_refused(
            &draft_id,
            approved,
            "unrecorded",
            (409, "approval_content_unproven"),
        )
        .await;
    assert!(
        refused.to_string().contains("without approval_id"),
        "the refusal names the way forward: {refused}"
    );

    // A pending one is replaced by a gate that records its content.
    let pending = fixture.request(&draft_id).await;
    fixture.forget_content(pending).await;
    let renewed = fixture.request(&draft_id).await;
    assert_ne!(renewed, pending);
    assert_eq!(fixture.gate(pending).await.0, "voided");
    assert!(fixture.gate(renewed).await.1["content_hash"].is_string());
    fixture.approve(renewed).await;
    let (status, published) = fixture.publish(&draft_id, Some(renewed)).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");
}

// @verify=PUBAP.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_automatic_path_approves_only_the_current_content() {
    let fixture = Fixture::new().await;
    let draft_id = fixture.ready(&widgets("automatic", "read")).await;
    let earlier = fixture.request(&draft_id).await;
    fixture.policy(ApproverKind::Auto, 1).await;

    // A gate that records no content, and one that records other content, is never approved by
    // the rule, whether or not the caller names it.
    fixture.forget_content(earlier).await;
    fixture
        .assert_refused(
            &draft_id,
            earlier,
            "automatic",
            (409, "approval_content_unproven"),
        )
        .await;
    sqlx::query("UPDATE approval SET meta = meta || '{\"content_hash\":\"other\"}' WHERE id = $1")
        .bind(earlier)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("record other content");
    fixture
        .assert_refused(
            &draft_id,
            earlier,
            "automatic",
            (409, "approval_content_changed"),
        )
        .await;
    assert_eq!(fixture.gate(earlier).await.0, "pending");

    let (status, published) = fixture.publish(&draft_id, None).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");
    let current = uuid_of(&published["approval_id"]);
    assert_ne!(current, earlier);
    assert_eq!(
        fixture.gates(&draft_id).await,
        vec![
            (earlier, "voided".to_owned()),
            (current, "approved".to_owned())
        ]
    );
    let kinds: Vec<String> = sqlx::query_scalar(
        "SELECT decided_by_kind FROM approval_decision WHERE approval_id = ANY($1)",
    )
    .bind(vec![earlier, current])
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("read the decisions");
    assert_eq!(kinds, vec!["rule".to_owned()]);
}

// The name is part of the content an approver is shown. Who decides is the policy's question.
// @verify=PUBAP.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_destructive_approval_covers_the_approver_name_it_shows() {
    let fixture = Fixture::new().await;
    let draft_id = fixture.ready(&widgets("purge", "destructive")).await;
    fixture.review(&draft_id, "Alice").await;
    let approval_id = fixture.approved(&draft_id).await;
    let description = fixture.gate(approval_id).await.1["description"].to_string();
    assert!(description.contains("Alice"), "{description}");
    assert!(
        description.contains("highest effect: destructive"),
        "{description}"
    );

    fixture.review(&draft_id, "Bob").await;
    fixture
        .assert_refused(
            &draft_id,
            approval_id,
            "purge",
            (409, "approval_content_changed"),
        )
        .await;

    // The same review again is the same content: the approval counts once more.
    fixture.review(&draft_id, "Alice").await;
    let (status, published) = fixture.publish(&draft_id, Some(approval_id)).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");

    let other = fixture.ready(&widgets("purge_other", "destructive")).await;
    fixture.review(&other, "Alice").await;
    fixture.approved(&other).await;
    fixture.review(&other, "Bob").await;
    let renewed = fixture.publish_with_a_new_gate(&other).await;
    let description = fixture.gate(renewed).await.1["description"].to_string();
    assert!(description.contains("Bob"), "{description}");
}

// @verify=PUBAP.8
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn publication_and_draft_changes_take_turns() {
    let fixture = Fixture::new().await;
    let draft_id = fixture.ready(&widgets("turns", "destructive")).await;
    fixture.review(&draft_id, "Alice").await;
    let approval_id = fixture.approved(&draft_id).await;

    // A draft change that is not committed yet holds the draft; publication waits for it and
    // compares what it finds then. The replays still hold, so only the approval can refuse.
    let mut change = fixture.pg.super_pool.begin().await.expect("begin");
    sqlx::query(
        "UPDATE governed_asset
            SET meta = jsonb_set(meta, '{review,named_approver}', '\"Bob\"'),
                version = version + 1
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant_id)
    .bind(Uuid::parse_str(&draft_id).expect("uuid"))
    .execute(&mut *change)
    .await
    .expect("change the draft");
    {
        let publication = fixture.publish(&draft_id, Some(approval_id));
        tokio::pin!(publication);
        assert!(
            tokio::time::timeout(Duration::from_secs(2), &mut publication)
                .await
                .is_err(),
            "publication waits for the change in progress"
        );
        change.commit().await.expect("commit the change");
        let (status, refused) = publication.await;
        assert_eq!(status, 409, "{refused}");
        assert_eq!(refused["type"], "approval_content_changed", "{refused}");
    }
    assert_eq!(fixture.versions("turns").await, 0);

    // Two publications at once: one version, and the other call reports it.
    let renewed = fixture.approved(&draft_id).await;
    let (one, two) = tokio::join!(
        fixture.publish(&draft_id, Some(renewed)),
        fixture.publish(&draft_id, Some(renewed))
    );
    let mut outcomes = [&one, &two].map(|(status, body)| {
        assert_eq!(*status, 200, "{body}");
        body["outcome"].as_str().expect("an outcome").to_owned()
    });
    outcomes.sort();
    assert_eq!(outcomes, ["published", "unchanged"]);
    assert_eq!(fixture.versions("turns").await, 1);
}

// @verify=PUBAP.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_quorum_is_reached_by_others_than_the_requester() {
    let fixture = Fixture::new().await;
    let draft_id = fixture.ready(&widgets("quorum", "read")).await;
    let approval_id = fixture.request(&draft_id).await;

    // The store refuses a requester's own decision; publication does not rely on that alone.
    let record = |via: Value| {
        sqlx::query(
            "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, note,
                                            decided_by_kind, via)
             VALUES ($1, $2, $3, 'approve', '', 'human', $4)",
        )
        .bind(fixture.tenant_id)
        .bind(approval_id)
        .bind(fixture.author_id)
        .bind(via)
    };
    record(json!({"channel": "web"}))
        .execute(&fixture.pg.super_pool)
        .await
        .expect("record the requester's decision");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval_id)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("resolve the gate");
    fixture
        .assert_refused(
            &draft_id,
            approval_id,
            "quorum",
            (403, "approval_quorum_missing"),
        )
        .await;

    // D77: a tenant with one active person may record that its requester decided.
    let alone = fixture.ready(&widgets("quorum_alone", "read")).await;
    sqlx::query("DELETE FROM membership WHERE tenant_id = $1 AND user_id <> $2")
        .bind(fixture.tenant_id)
        .bind(fixture.author_id)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("leave one member");
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let mut policy = ApprovalPolicy::default_for("tools.publish");
    policy.self_approval = SelfApproval::Allowed;
    store::approval_policy::set(&mut tx, fixture.tenant, &policy, None)
        .await
        .expect("record the one-person rule");
    tx.commit().await.expect("commit the policy");
    let own = fixture.request(&alone).await;
    let (status, decided) = fixture
        .invoke(
            "approvals.decide",
            "dev:alice",
            json!({"approval_id": own, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    let (status, published) = fixture.publish(&alone, Some(own)).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");
}

// @verify=PUBAP.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delegated_decision_needs_a_document_that_covers_the_gate() {
    let fixture = Fixture::new().await;
    let document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, category, published_at)
         VALUES ($1, 'Delegation', 'decision', now()) RETURNING id",
    )
    .bind(fixture.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("publish the delegation document");
    let delegate = |approval_id: Uuid| {
        fixture.invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({
                "approval_id": approval_id,
                "decision": "approve",
                "delegation_ref": document
            }),
        )
    };

    let alone = fixture.ready(&widgets("delegated", "read")).await;
    let alone_gate = fixture.request(&alone).await;
    let (status, decided) = delegate(alone_gate).await;
    assert_eq!(status, 200, "{decided}");

    // One delegated decision and one by a person do not make two.
    fixture.policy(ApproverKind::Human, 2).await;
    let shared = fixture.ready(&widgets("delegated_half", "read")).await;
    let shared_gate = fixture.request(&shared).await;
    let (status, decided) = delegate(shared_gate).await;
    assert_eq!(status, 200, "{decided}");
    let (status, decided) = fixture
        .invoke(
            "approvals.decide",
            support::REVIEWER_TWO,
            json!({"approval_id": shared_gate, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "{decided}");

    fixture.policy(ApproverKind::Human, 1).await;
    for (draft_id, gate, key) in [
        (&alone, alone_gate, "delegated"),
        (&shared, shared_gate, "delegated_half"),
    ] {
        assert_eq!(fixture.gate(gate).await.0, "approved", "{key}");
        let refused = fixture
            .assert_refused(draft_id, gate, key, (403, "delegation_not_covering"))
            .await;
        assert!(
            refused.to_string().contains("without approval_id"),
            "the refusal names the way forward: {refused}"
        );
        fixture.publish_with_a_new_gate(draft_id).await;
    }
}

// @verify=PUBAP.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_decision_recorded_by_a_meeting_does_not_publish() {
    let meetings::Fixture {
        pg,
        running,
        seeded,
        list_id,
        ..
    } = meetings::fixture().await;
    let fixture = Fixture::over(pg, seeded, running).await;
    let reviewer = support::reviewer_id(&fixture.pg).await;
    let done = |action: &'static str, token: &'static str, input: Value| {
        let fixture = &fixture;
        async move {
            let (status, output) = fixture.invoke(action, token, input).await;
            assert!(matches!(status, 200 | 201), "{action}: {status} {output}");
            output
        }
    };
    let meeting = done(
        "meetings.schedule",
        "dev:alice",
        json!({
            "title": "Publication board",
            "list_id": list_id,
            "meeting_type_key": "board",
            "policy": meetings::policy(),
            "convener_kind": "app_user",
            "convener_id": fixture.author_id
        }),
    )
    .await["id"]
        .clone();
    done("meetings.open", "dev:alice", json!({"meeting_id": meeting})).await;
    let seat = done(
        "meetings.invite",
        "dev:alice",
        json!({
            "meeting_id": meeting,
            "participant_kind": "app_user",
            "participant_id": reviewer,
            "seat": "member"
        }),
    )
    .await["id"]
        .clone();
    done(
        "meetings.invite",
        "dev:alice",
        json!({
            "meeting_id": meeting,
            "participant_kind": "app_user",
            "participant_id": fixture.author_id,
            "seat": "delegate",
            "delegated_from": seat
        }),
    )
    .await;

    // The reviewer's seat approves: once answered by its delegate, once by the reviewer.
    for (key, answered_by) in [
        ("met_delegate", "dev:alice"),
        ("met_reviewer", support::REVIEWER),
    ] {
        let draft_id = fixture.ready(&widgets(key, "write")).await;
        let approval_id = fixture.request(&draft_id).await;
        let item = done(
            "meetings.agenda_add",
            "dev:alice",
            json!({
                "meeting_id": meeting,
                "resolved_kind": "approval",
                "resolved_id": approval_id,
                "evidence_refs": []
            }),
        )
        .await["id"]
            .clone();
        done(
            "meetings.respond",
            answered_by,
            json!({
                "meeting_id": meeting,
                "participant_kind": "app_user",
                "participant_id": reviewer,
                "response": "accepted"
            }),
        )
        .await;
        done(
            "meetings.position",
            answered_by,
            json!({
                "meeting_id": meeting,
                "agenda_item_id": item,
                "participant_kind": "app_user",
                "participant_id": reviewer,
                "stance": "approve",
                "surface": "web"
            }),
        )
        .await;
        let closed = done(
            "meetings.close_item",
            "dev:alice",
            json!({"meeting_id": meeting, "agenda_item_id": item}),
        )
        .await;
        assert_eq!(closed["approval_status"], "approved", "{key}: {closed}");

        let refused = fixture
            .assert_refused(
                &draft_id,
                approval_id,
                key,
                (403, "meeting_decision_not_counted"),
            )
            .await;
        for term in ["approvals.decide", "without approval_id"] {
            assert!(
                refused.to_string().contains(term),
                "{key}: the refusal names the way forward: {refused}"
            );
        }
        fixture.publish_with_a_new_gate(&draft_id).await;
        assert_eq!(fixture.versions(key).await, 1, "{key}");
    }
}

// @verify=PUBAP.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_publishes_one_version() {
    let fixture = Fixture::new().await;
    let draft_id = fixture.ready(&widgets("once", "write")).await;
    let approval_id = fixture.publish_with_a_new_gate(&draft_id).await;

    let decision: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, kind, title, status, category, body, publishable,
                               published_at)
         VALUES ($1, 'document', 'Retire the toolkit', 'active', 'decision', 'owner decision',
                 true, now())
         RETURNING id",
    )
    .bind(fixture.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("publish the retirement decision");
    let (status, retired) = fixture
        .invoke(
            "tools.retire",
            "dev:alice",
            json!({"toolkit_key": "once", "decision_ref": decision}),
        )
        .await;
    assert_eq!(status, 200, "{retired}");

    let (status, refused) = fixture.publish(&draft_id, Some(approval_id)).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "approval_already_used", "{refused}");
    assert!(
        refused.to_string().contains("without approval_id"),
        "the refusal names the way forward: {refused}"
    );
    assert_eq!(fixture.versions("once").await, 1);

    // A second version takes a second approval, and repeating that publication changes nothing.
    let renewed = fixture.publish_with_a_new_gate(&draft_id).await;
    assert_ne!(renewed, approval_id);
    let (status, repeated) = fixture.publish(&draft_id, Some(renewed)).await;
    assert_eq!(status, 200, "{repeated}");
    assert_eq!(repeated["outcome"], "unchanged", "{repeated}");
    assert_eq!(fixture.versions("once").await, 2);
}

// @verify=PUBAP.19
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejected_draft_does_not_publish() {
    let fixture = Fixture::new().await;
    let draft_id = fixture.ready(&widgets("rejected", "read")).await;
    let approval_id = fixture.approved(&draft_id).await;
    let (status, reviewed) = fixture
        .invoke(
            "tool_authoring.review",
            "dev:alice",
            json!({"draft_id": draft_id, "decision": "reject"}),
        )
        .await;
    assert_eq!(status, 200, "{reviewed}");

    let refused = fixture
        .assert_refused(&draft_id, approval_id, "rejected", (409, "draft_rejected"))
        .await;
    assert!(
        refused.to_string().contains("tool_authoring.review"),
        "the refusal names the way forward: {refused}"
    );
    let (status, refused) = fixture.publish(&draft_id, None).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "draft_rejected", "{refused}");
    assert_eq!(
        fixture.gates(&draft_id).await,
        vec![(approval_id, "approved".to_owned())],
        "a rejected draft requests no gate"
    );

    // The same content stays rejected when it is imported again.
    let again = fixture.ready(&widgets("rejected", "read")).await;
    assert_eq!(again, draft_id);
    fixture
        .assert_refused(&draft_id, approval_id, "rejected", (409, "draft_rejected"))
        .await;
    let review: Value =
        sqlx::query_scalar("SELECT meta -> 'review' FROM governed_asset WHERE id = $1")
            .bind(Uuid::parse_str(&draft_id).expect("uuid"))
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the review");
    assert_eq!(review["decision"], "reject", "{review}");

    fixture.review(&draft_id, "Alice").await;
    let (status, published) = fixture.publish(&draft_id, Some(approval_id)).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");

    // Other content is a new draft.
    let changed = fixture.ready(&widgets("changed", "read")).await;
    let (status, reviewed) = fixture
        .invoke(
            "tool_authoring.review",
            "dev:alice",
            json!({"draft_id": changed, "decision": "reject"}),
        )
        .await;
    assert_eq!(status, 200, "{reviewed}");
    assert_eq!(fixture.ready(&widgets("changed", "write")).await, changed);
    fixture.request(&changed).await;
}

// @verify=PUBAP.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_decision_counts_only_from_an_admitted_kind() {
    let fixture = Fixture::new().await;
    let reviewer = support::reviewer_id(&fixture.pg).await;

    // The tenant names a service as this gate's approver (D43, D50): its decision counts.
    fixture.policy(ApproverKind::Service, 1).await;
    let admitted = fixture.ready(&widgets("admitted", "read")).await;
    let gate = fixture.request(&admitted).await;
    fixture.service_approves(gate).await;
    let (status, published) = fixture.publish(&admitted, Some(gate)).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");

    // For a destructive tool only persons' decisions count.
    fixture.policy(ApproverKind::Human, 1).await;
    let destructive = fixture.ready(&widgets("removes", "destructive")).await;
    fixture.review(&destructive, "Alice").await;
    fixture.publish_with_a_new_gate(&destructive).await;
    assert_eq!(fixture.versions("removes").await, 1);

    fixture.policy(ApproverKind::Service, 1).await;
    // One decision by a service, and one gate decided by a service and a person together.
    let alone = fixture.ready(&widgets("service_alone", "read")).await;
    let alone_gate = fixture.request(&alone).await;
    fixture.service_approves(alone_gate).await;
    fixture.policy(ApproverKind::Service, 2).await;
    let mixed = fixture.ready(&widgets("mixed", "read")).await;
    let mixed_gate = fixture.request(&mixed).await;
    fixture.service_approves(mixed_gate).await;
    fixture.approve(mixed_gate).await;
    assert_eq!(fixture.gate(mixed_gate).await.0, "approved");
    // Two kinds together do not reach the quorum, also while the policy admits both.
    fixture
        .assert_refused(
            &mixed,
            mixed_gate,
            "mixed",
            (403, "approver_kind_not_admitted"),
        )
        .await;

    // Under the default only people decide, and every counted decision must be admitted.
    fixture.policy(ApproverKind::Human, 1).await;
    for (draft_id, gate, key) in [
        (&alone, alone_gate, "service_alone"),
        (&mixed, mixed_gate, "mixed"),
    ] {
        fixture
            .assert_refused(draft_id, gate, key, (403, "approver_kind_not_admitted"))
            .await;
        fixture.publish_with_a_new_gate(draft_id).await;
    }

    // Who counts as a person is read when the approval is used.
    let register = |kind: &'static str| {
        sqlx::query("UPDATE app_user SET kind = $2 WHERE id = $1")
            .bind(reviewer)
            .bind(kind)
            .execute(&fixture.pg.super_pool)
    };
    let person = fixture.ready(&widgets("person", "read")).await;
    let gate = fixture.approved(&person).await;
    register("agent").await.expect("register as an agent");
    fixture
        .assert_refused(&person, gate, "person", (403, "approver_kind_not_admitted"))
        .await;
    register("human").await.expect("register as a person");
    let (status, published) = fixture.publish(&person, Some(gate)).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(published["outcome"], "published", "{published}");
}

// @verify=PUBAP.18
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_test_and_a_review_keep_a_change_made_meanwhile() {
    let fixture = Fixture::new().await;
    let draft_id = fixture.ready(&widgets("kept", "read")).await;
    let id = Uuid::parse_str(&draft_id).expect("uuid");
    for (action, input) in [
        (
            "tool_authoring.test",
            json!({
                "draft_id": draft_id,
                "replay": {"operation": "createwidget", "response": {"status": 200}}
            }),
        ),
        (
            "tool_authoring.review",
            json!({"draft_id": draft_id, "decision": "approve"}),
        ),
    ] {
        let mut change = fixture.pg.super_pool.begin().await.expect("begin");
        sqlx::query(
            "UPDATE governed_asset SET meta = meta || jsonb_build_object('meanwhile', $2::text)
              WHERE id = $1",
        )
        .bind(id)
        .bind(action)
        .execute(&mut *change)
        .await
        .expect("change the draft");
        let call = fixture.invoke(action, "dev:alice", input);
        tokio::pin!(call);
        assert!(
            tokio::time::timeout(Duration::from_secs(2), &mut call)
                .await
                .is_err(),
            "{action} waits for the change in progress"
        );
        change.commit().await.expect("commit the change");
        let (status, body) = call.await;
        assert_eq!(status, 200, "{action}: {body}");
        let kept: Option<String> =
            sqlx::query_scalar("SELECT meta ->> 'meanwhile' FROM governed_asset WHERE id = $1")
                .bind(id)
                .fetch_one(&fixture.pg.super_pool)
                .await
                .expect("read the draft");
        assert_eq!(kept.as_deref(), Some(action), "{action} keeps the change");
    }
}

// @verify=PUBAP.17
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_gate_shows_what_each_operation_does() {
    let fixture = Fixture::new().await;
    let describe = |approval_id: Uuid| {
        let fixture = &fixture;
        async move {
            fixture.gate(approval_id).await.1["description"]
                .as_str()
                .expect("a description")
                .to_owned()
        }
    };

    let limit = json!([{"name": "limit", "in": "query", "schema": {"type": "integer"}}]);
    let input = with_operation(&widgets("detail", "write"), "/parameters", limit);
    let input = with_operation(&input, "/x-redact", json!(["name"]));
    let approval_id = fixture.request(&fixture.ready(&input).await).await;
    let description = describe(approval_id).await;
    assert!(
        description.contains(
            r#""createwidget" (write; "POST" "/widgets"; parameters: 1; body: yes; redacted fields: 1)"#
        ),
        "{description}"
    );
    for absent in ["Attention", "cut off"] {
        assert!(!description.contains(absent), "{description}");
    }

    // Each draft holds more operations than the list shows. What an approver must not miss is
    // counted before the lists and before the first name an author typed.
    let many = |key: &str, terms: fn(usize) -> (&'static str, &'static str)| {
        let mut input = widgets(key, "write");
        let operation = input["document"]["paths"]["/widgets"]["post"].take();
        let paths: serde_json::Map<String, Value> = (0..26)
            .map(|index| {
                let (method, effect) = terms(index);
                let mut operation = operation.clone();
                operation["operationId"] = json!(format!("item_{index}"));
                operation["x-effect"] = json!(effect);
                if method == "delete" {
                    operation
                        .as_object_mut()
                        .expect("an operation")
                        .remove("requestBody");
                }
                let mut item = serde_json::Map::new();
                item.insert(method.to_owned(), operation);
                (format!("/items/{index}"), Value::Object(item))
            })
            .collect();
        input["document"]["paths"] = Value::Object(paths);
        input
    };
    let before_the_name = |description: &str| {
        description
            .split_once(" Toolkit ")
            .unwrap_or_else(|| panic!("the toolkit is named: {description}"))
            .0
            .to_owned()
    };

    // One read calls POST and sorts last, so the list leaves it out.
    let input = many("many", |index| {
        ("post", if index == 7 { "read" } else { "write" })
    });
    let approval_id = fixture.request(&fixture.ready(&input).await).await;
    let description = describe(approval_id).await;
    let first = before_the_name(&description);
    for term in [
        "Publish 26 operation(s); highest effect: write; by effect: write 25, read 1;",
        "by method: POST 26;",
        r#"Attention: 1 operation(s) count as read but use a writing method: "item_7" ("POST")."#,
    ] {
        assert!(first.contains(term), "{term:?}: {description}");
    }
    assert!(
        description.contains("list cut off: 20 of 26 shown"),
        "{description}"
    );
    assert!(!description.contains(r#""item_7" (read"#), "{description}");

    // Every operation is a write; the one that deletes is counted and listed first.
    let input = many("writes", |index| {
        (if index == 25 { "delete" } else { "post" }, "write")
    });
    let approval_id = fixture.request(&fixture.ready(&input).await).await;
    let description = describe(approval_id).await;
    assert!(
        before_the_name(&description)
            .contains("by effect: write 26; by method: DELETE 1, POST 25;"),
        "{description}"
    );
    assert!(
        description.contains(r#" Operations: "item_25" (write; "DELETE" "/items/25";"#),
        "{description}"
    );

    // Every operation counts as a read; the notice is cut off too and starts with the deletion.
    let input = many("reads", |index| {
        (if index == 25 { "delete" } else { "post" }, "read")
    });
    let approval_id = fixture.request(&fixture.ready(&input).await).await;
    let description = describe(approval_id).await;
    let first = before_the_name(&description);
    for term in [
        "by effect: read 26; by method: DELETE 1, POST 25;",
        r#"Attention: 26 operation(s) count as read but use a writing method: "item_25" ("DELETE"), "#,
        "list cut off: 20 of 26 shown",
    ] {
        assert!(first.contains(term), "{term:?}: {description}");
    }
}

/// A policy write for `tools.publish` that names `approver_kind`.
fn approver(approver_kind: &str) -> Value {
    let mut input = json!({
        "action": "tools.publish",
        "approval": "required",
        "self_approval": "forbidden",
        "approver_kind": approver_kind
    });
    if approver_kind == "auto" {
        input["conditions"] = json!({"max_effect": "read"});
        input["expires_at"] = json!(chrono::Utc::now() + chrono::Duration::hours(1));
    }
    input
}

// @verify=PUBAP.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_kind_of_approver_is_admitted_with_a_persons_approval() {
    let fixture = Fixture::new().await;
    let mut waived = approver("auto");
    waived["approval"] = json!("waived");
    waived["conditions"] = json!({"consecutive_green_runs": 1});
    let mut changes: Vec<Value> = ["triage_agent", "rule", "agent", "service", "auto"]
        .into_iter()
        .map(approver)
        .collect();
    changes.push(waived);

    for change in &changes {
        let (status, refused) = fixture.set_approver(change, None).await;
        assert_eq!(status, 403, "{change}: {refused}");
        assert_eq!(refused["type"], "approval_required", "{change}: {refused}");
        assert_eq!(fixture.stored_approver().await, None, "{change}");
    }
    for change in &changes {
        let gate = fixture.change_gate(change).await;
        fixture.approve(gate).await;
        let (status, set) = fixture.set_approver(change, Some(gate)).await;
        assert_eq!(status, 200, "{change}: {set}");
        assert_eq!(
            fixture.stored_approver().await.as_deref(),
            change["approver_kind"].as_str()
        );
        // Back to a person needs no approval.
        let (status, set) = fixture.set_approver(&approver("human"), None).await;
        assert_eq!(status, 200, "{set}");
        assert_eq!(fixture.stored_approver().await.as_deref(), Some("human"));
    }

    // The rule names one action; another gate keeps its own.
    let mut other = approver("rule");
    other["action"] = json!("change");
    let (status, set) = fixture.set_approver(&other, None).await;
    assert_eq!(status, 200, "{set}");
}

// @verify=PUBAP.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_another_persons_decision_admits_another_kind_of_approver() {
    let fixture = Fixture::new().await;
    let refused_with = async |gate: Uuid, change: &Value| {
        assert_eq!(fixture.gate(gate).await.0, "approved");
        let (status, refused) = fixture.set_approver(change, Some(gate)).await;
        assert_eq!(status, 403, "{change}: {refused}");
        assert_eq!(refused["type"], "person_decision_required", "{refused}");
        assert_eq!(fixture.stored_approver().await, None);
    };
    let changes = [approver("service"), approver("auto")];

    // The gate for the change may itself admit a service; that decision is not enough here.
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scoped tx");
    let mut policy = ApprovalPolicy::default_for("approval_policies.set");
    policy.approver_kind = ApproverKind::Service;
    store::approval_policy::set(&mut tx, fixture.tenant, &policy, None)
        .await
        .expect("admit a service");
    tx.commit().await.expect("commit the policy");
    let by_service = fixture.change_gate(&changes[0]).await;
    fixture.service_approves(by_service).await;

    let document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, category, published_at)
         VALUES ($1, 'Delegation', 'decision', now()) RETURNING id",
    )
    .bind(fixture.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("publish the delegation document");
    let delegated = fixture.change_gate(&changes[0]).await;
    let (status, decided) = fixture
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({
                "approval_id": delegated,
                "decision": "approve",
                "delegation_ref": document
            }),
        )
        .await;
    assert_eq!(status, 200, "{decided}");

    let by_requester = async |via: Value| {
        let gate = fixture.change_gate(&changes[0]).await;
        sqlx::query(
            "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, note,
                                            decided_by_kind, via)
             VALUES ($1, $2, $3, 'approve', '', 'human', $4)",
        )
        .bind(fixture.tenant_id)
        .bind(gate)
        .bind(fixture.author_id)
        .bind(via)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("record the requester's decision");
        sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
            .bind(gate)
            .execute(&fixture.pg.super_pool)
            .await
            .expect("resolve the gate");
        gate
    };
    let own = by_requester(json!({"channel": "web"})).await;

    for change in &changes {
        for gate in [by_service, delegated, own] {
            refused_with(gate, change).await;
        }
    }

    // D77: the one-person rule, recorded on the decision, counts here too.
    let sole = by_requester(json!({"sole_holder_waiver": true})).await;
    let (status, set) = fixture.set_approver(&changes[0], Some(sole)).await;
    assert_eq!(status, 200, "{set}");
}

// @verify=PUBAP.20
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_admits_one_change_of_approver() {
    let fixture = Fixture::new().await;
    let service = approver("service");
    let refused_with = async |change: &Value, gate: Uuid, code: &str| {
        let before = fixture.stored_approver().await;
        let (status, refused) = fixture.set_approver(change, Some(gate)).await;
        assert_eq!(status, 409, "{change}: {refused}");
        assert_eq!(refused["type"], code, "{change}: {refused}");
        assert!(
            refused.to_string().contains("approvals.request"),
            "the refusal names the way forward: {refused}"
        );
        assert_eq!(fixture.stored_approver().await, before, "{change}");
    };

    // The approver reads the whole change; the requester's text only follows it.
    let gate = fixture.change_gate(&service).await;
    let meta = fixture.gate(gate).await.1;
    let description = meta["description"].as_str().expect("a description");
    let shown = [
        r#"Change who approves "tools.publish""#,
        "New policy: approver service; approval required; decisions 1;",
        "Policy it replaces: approver human; approval required; decisions 1;",
        r#"Note by the requester: "as agreed""#,
    ]
    .map(|term| {
        description
            .find(term)
            .unwrap_or_else(|| panic!("{term:?}: {description}"))
    });
    assert!(shown.is_sorted(), "{description}");
    assert_eq!(meta["proposed_input"], service, "{meta}");

    // Another kind, another quorum: not the change that was approved.
    fixture.approve(gate).await;
    let mut quorum = service.clone();
    quorum["required_decisions"] = json!(2);
    for other in [&approver("agent"), &quorum] {
        refused_with(other, gate, "approval_content_changed").await;
    }
    let (status, set) = fixture.set_approver(&service, Some(gate)).await;
    assert_eq!(status, 200, "{set}");

    // The change is made once.
    let (status, set) = fixture.set_approver(&approver("human"), None).await;
    assert_eq!(status, 200, "{set}");
    refused_with(&service, gate, "approval_already_used").await;

    // The policy it replaces is part of the change.
    let gate = fixture.change_gate(&service).await;
    fixture.approve(gate).await;
    let mut stricter = approver("human");
    stricter["required_decisions"] = json!(2);
    let (status, set) = fixture.set_approver(&stricter, None).await;
    assert_eq!(status, 200, "{set}");
    refused_with(&service, gate, "approval_content_changed").await;

    // A gate that names only the action records no change.
    let (status, bare) = fixture
        .invoke(
            "approvals.request",
            "dev:alice",
            json!({
                "gate": "approval_policies.set",
                "kind": "gate",
                "target": "tools.publish"
            }),
        )
        .await;
    assert!(matches!(status, 200 | 201), "{status} {bare}");
    let bare = uuid_of(&bare["id"]);
    fixture.approve(bare).await;
    refused_with(&service, bare, "approval_content_unproven").await;

    let (status, refused) = fixture.ask_change(&approver("human")).await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused.to_string().contains("needs no approval"),
        "{refused}"
    );
}

/// A tenant's own MCP server; its tool set grows when `extended` is set.
#[derive(Clone)]
struct TenantMcp {
    extended: Arc<AtomicBool>,
}

impl ServerHandler for TenantMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let schema = Arc::new(
            json!({"type": "object", "properties": {}, "additionalProperties": false})
                .as_object()
                .expect("an object schema")
                .clone(),
        );
        let mut tools = vec![Tool::new("echo", "Echo a message", schema.clone())];
        if self.extended.load(Ordering::SeqCst) {
            tools.push(Tool::new("now", "Return the time", schema));
        }
        Ok(ListToolsResult {
            tools,
            next_cursor: None,
            result_type: None,
            ttl_ms: None,
            cache_scope: None,
            meta: None,
        })
    }
}

// @verify=PUBAP.21
#[tokio::test]
async fn an_openapi_operation_names_a_known_method() {
    let fixture = Fixture::new().await;
    let draft = |key: &'static str, method: &'static str| {
        fixture.invoke(
            "tool_authoring.draft",
            "dev:alice",
            json!({
                "key": key,
                "title": key,
                "source": {"kind": "openapi", "key": key, "base_url": BASE_URL},
                "operations": [{
                    "key": "call",
                    "method": method,
                    "path": "/widgets",
                    "input_schema": {
                        "type": "object", "properties": {}, "additionalProperties": false
                    }
                }]
            }),
        )
    };
    // The draft is stored and readable, its one finding names the method, and publishing it is
    // refused with that finding.
    let assert_method_refused = async |draft_id: &str| {
        let (status, report) = fixture
            .invoke(
                "tool_authoring.validate",
                "dev:alice",
                json!({"draft_id": draft_id}),
            )
            .await;
        assert_eq!(status, 200, "{report}");
        assert_eq!(report["valid"], false, "{report}");
        let findings = report["findings"].as_array().expect("the findings");
        assert_eq!(findings.len(), 1, "{report}");
        assert_eq!(findings[0]["operation"], "call", "{report}");
        assert_eq!(findings[0]["field"], "method", "{report}");
        assert_eq!(findings[0]["code"], "method_invalid", "{report}");

        let (status, refused) = fixture.publish(draft_id, None).await;
        assert_eq!(status, 422, "{refused}");
        assert_eq!(refused["type"], "draft_invalid", "{refused}");
        assert_eq!(
            refused["errors"][0]["field"], "operations.call.method",
            "{refused}"
        );
        assert_eq!(refused["errors"][0]["code"], "method_invalid", "{refused}");
        assert!(fixture.gates(draft_id).await.is_empty(), "no gate opens");
    };

    for (key, method) in [
        ("known_get", "GET"),
        ("known_post", "POST"),
        ("known_put", "PUT"),
        ("known_patch", "PATCH"),
        ("known_delete", "DELETE"),
    ] {
        let (status, drafted) = draft(key, method).await;
        assert_eq!(status, 201, "{drafted}");
        assert_eq!(drafted["valid"], true, "{method}: {drafted}");
    }
    for (key, method) in [
        ("lower_case", "get"),
        ("other_text", "POST 1; content none. \"GET\""),
        ("unknown", "HEAD"),
        ("empty", ""),
    ] {
        let (status, drafted) = draft(key, method).await;
        assert_eq!(status, 201, "{drafted}");
        assert_method_refused(drafted["draft_id"].as_str().expect("draft id")).await;
    }

    // A draft an earlier version stored.
    let (status, earlier) = draft("earlier", "GET").await;
    assert_eq!(status, 201, "{earlier}");
    let earlier = earlier["draft_id"].as_str().expect("draft id");
    let changed = sqlx::query(
        "UPDATE governed_asset SET meta = jsonb_set(meta, '{operations,0,method}', '\"delete\"')
          WHERE id = $1 AND kind = 'tool_draft'",
    )
    .bind(Uuid::parse_str(earlier).expect("uuid"))
    .execute(&fixture.pg.super_pool)
    .await
    .expect("store the method");
    assert_eq!(changed.rows_affected(), 1);
    assert_method_refused(earlier).await;
}

// @verify=PUBAP.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_discovered_mcp_toolkit_follows_the_same_rule() {
    let fixture = Fixture::new().await;
    let extended = Arc::new(AtomicBool::new(false));
    let handler = TenantMcp {
        extended: extended.clone(),
    };
    let mut config = StreamableHttpServerConfig::default();
    config.legacy_session_mode = true;
    config.json_response = true;
    let service = StreamableHttpService::new(
        move || Ok(handler.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the MCP endpoint");
    let address = listener.local_addr().expect("the endpoint address");
    tokio::spawn(async move {
        let app = axum::Router::new().route_service("/mcp", service);
        let _ = axum::serve(listener, app).await;
    });

    let (status, registered) = fixture
        .invoke(
            "toolkits.register_mcp",
            "dev:alice",
            json!({
                "key": "tenant_mcp",
                "title": "Tenant MCP",
                "url": format!("http://{address}/mcp"),
                "auth_adapter": "none"
            }),
        )
        .await;
    assert_eq!(status, 201, "{registered}");
    let discover = || async {
        let (status, discovered) = fixture
            .invoke(
                "toolkits.discover_mcp",
                "dev:alice",
                json!({"source_id": registered["source_id"]}),
            )
            .await;
        assert_eq!(status, 200, "{discovered}");
        let draft_id = discovered["draft_id"].as_str().expect("id").to_owned();
        fixture.replay(&draft_id).await;
        draft_id
    };

    let draft_id = discover().await;
    let approval_id = fixture.approved(&draft_id).await;
    extended.store(true, Ordering::SeqCst);
    assert_eq!(discover().await, draft_id);
    fixture
        .assert_refused(
            &draft_id,
            approval_id,
            "tenant_mcp",
            (409, "approval_content_changed"),
        )
        .await;
    fixture.publish_with_a_new_gate(&draft_id).await;
    assert_eq!(fixture.versions("tenant_mcp").await, 1);
}
