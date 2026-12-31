//! #2679 — the coding service's typed GitHub gateway (`POST /api/github`) exposed to role agents
//! as the `github` toolkit: 37 closed actions, the seed manifest, typed request schemas, and the
//! external dispatch/error mapping against a local stub.
//!
//! The operation list mirrors `coding/src/github_gateway.rs:ALL_OPS`. Every action sends the same
//! static `POST /api/github` body (the gateway's closed `GithubRequest`), with its own `op` pinned
//! by the schema; the gateway keeps the GitHub App credential and the repository allowlists.

use crate::support;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use conveyor_actions::registry::registry;
use conveyor_actions::spec::{ActionKind, Effect, HandlerRef, Scope, validate_input};
use conveyor_actions::toolkits::manifest;
use serde_json::{Value, json};

/// One test at a time: `CONVEYOR_EXTERNAL_CODING_URL` is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const CODING_URL: &str = "CONVEYOR_EXTERNAL_CODING_URL";

/// The gateway's closed operation set (`coding/src/github_gateway.rs`), in declaration order.
const OPS: [&str; 37] = [
    "issues_create",
    "issues_get",
    "issues_list",
    "issues_update",
    "issues_comment",
    "issues_close",
    "issues_labels_add",
    "issues_labels_remove",
    "issues_assignees_add",
    "issues_assignees_remove",
    "issues_milestones_list",
    "issues_milestones_create",
    "branches_list",
    "branches_get",
    "branches_create",
    "branches_delete",
    "commits_get",
    "commits_compare",
    "commits_create_file_changes",
    "pulls_create",
    "pulls_get",
    "pulls_list",
    "pulls_list_files",
    "pulls_update",
    "pulls_review",
    "pulls_comment",
    "pulls_checks",
    "pulls_merge",
    "actions_runs_list",
    "actions_runs_get",
    "actions_runs_logs",
    "actions_runs_rerun",
    "actions_runs_cancel",
    "workflows_list",
    "workflows_dispatch",
    "workflows_enable",
    "workflows_disable",
];

/// The gateway operations whose `GithubAccess` is `Read`.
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

/// Every member of the gateway's `GithubRequest` (and nothing else).
const REQUEST_FIELDS: [&str; 38] = [
    "op",
    "repo",
    "issue_number",
    "pull_number",
    "milestone_number",
    "run_id",
    "workflow_id",
    "title",
    "body",
    "description",
    "due_on",
    "message",
    "commit_title",
    "commit_message",
    "state",
    "labels",
    "assignees",
    "assignee",
    "clear_milestone",
    "branch",
    "base",
    "head",
    "sha",
    "ref",
    "head_sha",
    "page",
    "per_page",
    "status",
    "event",
    "draft",
    "review_event",
    "merge_method",
    "expected_checks",
    "required_checks",
    "changes",
    "inputs",
    "enable_debug_logging",
    "expected_head_sha",
];

fn required_fields(op: &str) -> &'static [&'static str] {
    match op {
        "issues_create" | "issues_milestones_create" => &["title"],
        "issues_get" | "issues_update" | "issues_close" => &["issue_number"],
        "issues_comment" => &["issue_number", "body"],
        "issues_labels_add" | "issues_labels_remove" => &["issue_number", "labels"],
        "issues_assignees_add" | "issues_assignees_remove" => &["issue_number", "assignees"],
        "issues_list"
        | "issues_milestones_list"
        | "branches_list"
        | "pulls_list"
        | "actions_runs_list"
        | "workflows_list" => &[],
        "branches_get" | "branches_create" | "branches_delete" => &["branch"],
        "commits_get" => &["sha"],
        "commits_compare" => &["base", "head"],
        "commits_create_file_changes" => &["branch", "message", "changes"],
        "pulls_create" => &["title", "head"],
        "pulls_get" | "pulls_list_files" | "pulls_update" | "pulls_checks" | "pulls_merge" => {
            &["pull_number"]
        }
        "pulls_review" => &["pull_number", "review_event"],
        "pulls_comment" => &["pull_number", "body"],
        "actions_runs_get" | "actions_runs_logs" | "actions_runs_rerun" | "actions_runs_cancel" => {
            &["run_id"]
        }
        "workflows_dispatch" => &["workflow_id", "ref"],
        "workflows_enable" | "workflows_disable" => &["workflow_id"],
        _ => &[],
    }
}

/// @verify=github-toolkit-seed — the seed binds all 37 gateway ops to closed actions, writes
/// declare their idempotency and read-back sibling, and every action points at the coding
/// gateway's one route with no credential of its own.
#[test]
// @verify=WPGH.1
fn the_github_toolkit_seed_binds_all_37_gateway_ops() {
    let manifests = manifest::manifests().expect("the embedded manifests validate");
    let github = manifests
        .iter()
        .find(|toolkit| toolkit.key == "github")
        .expect("the github toolkit is embedded");
    assert_eq!(
        github.service, "coding",
        "the coding gateway's service alias"
    );
    assert_eq!(github.health_path, "/health");
    assert_eq!(github.auth_adapter, "none");
    assert!(github.destination.is_none());
    assert_eq!(
        github.status, "published",
        "published after the 2026-12-21 dated live probe and one live read receipt (conveyor#3178)"
    );
    let keys: Vec<&str> = github.tools.iter().map(|tool| tool.key.as_str()).collect();
    assert_eq!(keys, OPS, "one tool per gateway op, in declaration order");

    for tool in &github.tools {
        assert_eq!(tool.action, format!("github.{}", tool.key));
        let spec = registry()
            .get(tool.action.as_str())
            .unwrap_or_else(|| panic!("{} is not registered", tool.action));
        assert_eq!(spec.kind, ActionKind::External, "{}", tool.key);
        match &spec.handler {
            HandlerRef::External {
                service,
                method,
                path,
                auth,
                auth_optional,
                upload,
            } => {
                assert_eq!(service.as_ref(), "coding", "{}", tool.key);
                assert_eq!(method.as_ref(), "POST", "{}", tool.key);
                assert_eq!(path.as_ref(), "/api/github", "{}", tool.key);
                assert!(auth.is_none(), "{} sends no conveyor credential", tool.key);
                assert!(!auth_optional, "{}", tool.key);
                assert!(upload.is_none(), "{}", tool.key);
            }
            other => panic!("{} is not an external action: {other:?}", tool.key),
        }

        if READ_OPS.contains(&tool.key.as_str()) {
            assert_eq!(spec.effect, Effect::Read, "{}", tool.key);
            assert_eq!(
                spec.scopes.as_ref(),
                [Scope::IntegrationsRead],
                "{}",
                tool.key
            );
            assert!(spec.idempotent, "{}", tool.key);
            assert!(tool.idempotency.is_none(), "{}", tool.key);
            assert!(tool.verification.is_none(), "{}", tool.key);
            assert!(tool.verify.is_none(), "{}", tool.key);
        } else {
            assert_eq!(spec.effect, Effect::Write, "{}", tool.key);
            assert_eq!(
                spec.scopes.as_ref(),
                [Scope::IntegrationsWrite],
                "{}",
                tool.key
            );
            assert!(!spec.idempotent, "{}", tool.key);
            assert_eq!(
                tool.idempotency.as_deref(),
                Some("required"),
                "{}",
                tool.key
            );
            let read_back = tool
                .verification
                .as_deref()
                .unwrap_or_else(|| panic!("{} names no verification", tool.key));
            assert_eq!(
                tool.verify
                    .as_ref()
                    .and_then(|verify| verify.read_back.as_deref()),
                Some(read_back),
                "{}",
                tool.key
            );
            let sibling = github
                .tools
                .iter()
                .find(|candidate| candidate.key.as_str() == read_back)
                .unwrap_or_else(|| panic!("{} names unknown read-back {read_back}", tool.key));
            assert!(
                READ_OPS.contains(&sibling.key.as_str()),
                "{} reads back through a read tool ({read_back})",
                tool.key
            );
            let sibling_spec = registry()
                .get(sibling.action.as_str())
                .expect("the read-back action is registered");
            assert_eq!(sibling_spec.effect, Effect::Read, "{}", tool.key);
        }
    }
}

/// @verify=github-toolkit-schema — each action's schema is the closed gateway request with its
/// own `op` pinned as a `const`, its operation-specific required fields declared, and no token,
/// URL, host, shell or argv field.
#[test]
fn the_github_action_schemas_are_typed_and_pin_their_op() {
    let expected_fields: BTreeSet<&str> = REQUEST_FIELDS.into_iter().collect();
    let banned = [
        "token",
        "secret",
        "password",
        "authorization",
        "url",
        "host",
        "command",
        "argv",
        "shell",
        "bash",
    ];

    for op in OPS {
        let spec = registry()
            .get(&format!("github.{op}"))
            .unwrap_or_else(|| panic!("github.{op} is registered"));
        let schema = spec.input_schema();
        assert_eq!(schema["additionalProperties"], json!(false), "{op}");
        let properties = schema["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("{op}: no properties in {schema}"));
        let names: BTreeSet<&str> = properties.keys().map(String::as_str).collect();
        assert_eq!(names, expected_fields, "{op}: the closed gateway request");
        assert_eq!(properties["op"]["type"], json!("string"), "{op}");
        assert_eq!(properties["op"]["const"], json!(op), "{op}: op is pinned");
        for field in banned {
            assert!(!properties.contains_key(field), "{op}: exposes {field}");
        }
        let required: BTreeSet<&str> = schema["required"]
            .as_array()
            .unwrap_or_else(|| panic!("{op}: no required list"))
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(required.contains("op"), "{op}");
        assert!(required.contains("repo"), "{op}");
        for field in required_fields(op) {
            assert!(required.contains(field), "{op} must require {field}");
        }
    }

    // A read action refuses a write operation smuggled into its body, before any backend call.
    let issues_get = registry().get("github.issues_get").expect("registered");
    let schema = issues_get.input_schema();
    let mismatched = json!({"op": "pulls_merge", "repo": "owner/repo", "issue_number": 1});
    let errors = validate_input(&schema, &mismatched);
    assert!(
        errors
            .iter()
            .any(|error| error.field == "op" && error.code == "invalid_value"),
        "a read action must refuse another op: {errors:?}"
    );
    let unknown = json!({
        "op": "issues_get",
        "repo": "owner/repo",
        "issue_number": 1,
        "token": "ghp_not_a_real_token"
    });
    let errors = validate_input(&schema, &unknown);
    assert!(
        errors
            .iter()
            .any(|error| error.field == "token" && error.code == "unknown_field"),
        "a credential field is refused before dispatch: {errors:?}"
    );
    let wrong_type = json!({"op": "issues_get", "repo": "owner/repo", "issue_number": "1"});
    assert!(
        validate_input(&schema, &wrong_type)
            .iter()
            .any(|error| error.field == "issue_number"),
        "issue_number is an integer"
    );
    let valid = json!({"op": "issues_get", "repo": "owner/repo", "issue_number": 1});
    assert!(
        validate_input(&schema, &valid).is_empty(),
        "the valid gateway request passes"
    );

    let issues_create = registry().get("github.issues_create").expect("registered");
    let missing_title = json!({"op": "issues_create", "repo": "owner/repo"});
    assert!(
        validate_input(&issues_create.input_schema(), &missing_title)
            .iter()
            .any(|error| error.field == "title" && error.code == "required"),
        "issues_create requires title"
    );

    let review = registry().get("github.pulls_review").expect("registered");
    let missing_event = json!({"op": "pulls_review", "repo": "owner/repo", "pull_number": 2});
    assert!(
        validate_input(&review.input_schema(), &missing_event)
            .iter()
            .any(|error| error.field == "review_event" && error.code == "required"),
        "pulls_review requires review_event"
    );

    let changes = registry()
        .get("github.commits_create_file_changes")
        .expect("registered");
    let changes_schema = changes.input_schema();
    let valid_changes = json!({
        "op": "commits_create_file_changes",
        "repo": "owner/repo",
        "branch": "feature/x",
        "message": "one file",
        "changes": [{"path": "a.txt", "content": "hi"}]
    });
    assert!(
        validate_input(&changes_schema, &valid_changes).is_empty(),
        "a file-change batch is typed"
    );
    let hostile_change = json!({
        "op": "commits_create_file_changes",
        "repo": "owner/repo",
        "branch": "feature/x",
        "message": "one file",
        "changes": [{"path": "a.txt", "content": "hi", "exec": "rm -rf /"}]
    });
    assert!(
        validate_input(&changes_schema, &hostile_change)
            .iter()
            .any(|error| error.field.contains("changes")),
        "a file change refuses undeclared members"
    );
}

/// @verify=github-toolkit-no-bash-token — no GitHub tool spawns a command, speaks HTTP itself,
/// or accepts a token/URL/host/argv field; the credential stays inside the coding gateway.
#[test]
fn no_github_tool_exposes_a_shell_or_a_credential() {
    let source = include_str!("../src/integrations/github_gateway.rs");
    for forbidden in [
        "std::process::Command",
        "Command::new",
        "reqwest::",
        "GITHUB_TOKEN",
        "gh api",
        "bash -c",
        "sh -c",
    ] {
        assert!(
            !source.contains(forbidden),
            "the GitHub gateway module must not contain {forbidden:?}"
        );
    }
    let registry = registry();
    for op in OPS {
        let action = format!("github.{op}");
        let spec = registry.get(&action).expect("registered");
        assert_eq!(spec.kind, ActionKind::External);
        assert!(matches!(spec.handler, HandlerRef::External { .. }));
        let schema = spec.input_schema();
        let properties = schema["properties"].as_object().expect("properties");
        for banned in [
            "token",
            "secret",
            "password",
            "authorization",
            "url",
            "host",
            "command",
            "argv",
            "shell",
            "bash",
        ] {
            assert!(
                !properties.contains_key(banned),
                "{action} must not accept {banned}"
            );
        }
    }
    assert!(
        registry
            .names()
            .into_iter()
            .all(|name| !name.starts_with("bash.") && !name.starts_with("shell.")),
        "no shell action is registered by this toolkit"
    );
}

#[derive(Clone)]
struct Seen {
    path: String,
    method: String,
    authorization: Option<String>,
    tenant: Option<String>,
    body: Value,
}

#[derive(Clone)]
struct StubState {
    seen: Arc<Mutex<Vec<Seen>>>,
    reply: Arc<Mutex<(StatusCode, Value)>>,
}

async fn answer(
    State(state): State<StubState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> Response {
    let authorization = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let tenant = headers
        .get("x-tenant-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    state.seen.lock().expect("stub seen").push(Seen {
        path: uri.path().to_owned(),
        method: method.as_str().to_owned(),
        authorization,
        tenant,
        body,
    });
    let (status, body) = state.reply.lock().expect("stub reply").clone();
    (status, axum::Json(body)).into_response()
}

struct Stub {
    base: String,
    state: StubState,
}

impl Stub {
    async fn start() -> Stub {
        let state = StubState {
            seen: Arc::new(Mutex::new(Vec::new())),
            reply: Arc::new(Mutex::new((StatusCode::OK, json!({"ok": true})))),
        };
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the coding gateway stub");
        let address = listener.local_addr().expect("stub address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{address}"),
            state,
        }
    }

    fn reply(&self, status: StatusCode, body: Value) {
        *self.state.reply.lock().expect("stub reply") = (status, body);
    }

    fn seen(&self) -> Vec<Seen> {
        self.state.seen.lock().expect("stub seen").clone()
    }
}

struct Fixture {
    _pg: support::Pg,
    seeded: support::Seeded,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(CODING_URL, &stub.base);
        let running = support::Running::start(&pg).await;
        Fixture {
            _pg: pg,
            seeded,
            stub,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, "dev:alice", input, None, None, None)
            .await
    }
}

/// @verify=github-toolkit-dispatch — the declared action forwards its body verbatim to
/// `POST /api/github` with no credential header, the local schema refuses a mismatched op before
/// the backend, and the gateway's 403/404/5xx refusals map to the engine's typed errors.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=WPGH.2
async fn the_gateway_passes_through_and_maps_refusals_without_a_credential() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let tenant = fixture.seeded.tenant.to_string();

    let input = json!({"op": "issues_get", "repo": "owner/repo", "issue_number": 7});
    let answer = json!({"number": 7, "title": "hello", "state": "open"});
    fixture.stub.reply(StatusCode::OK, answer.clone());
    let (status, body) = fixture.invoke("github.issues_get", input.clone()).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"], answer, "{body}");

    let seen = fixture.stub.seen();
    assert_eq!(seen.len(), 1, "one call reached the coding gateway");
    assert_eq!(seen[0].path, "/api/github");
    assert_eq!(seen[0].method, "POST");
    assert_eq!(
        seen[0].body, input,
        "the gateway body is passed through verbatim"
    );
    assert!(
        seen[0].authorization.is_none(),
        "no bearer or GitHub credential leaves the conveyor"
    );
    assert_eq!(
        seen[0].tenant.as_deref(),
        Some(tenant.as_str()),
        "the engine's tenant header identifies the caller to the coding gateway"
    );

    // A mismatched op is refused by the action's own schema before any HTTP call.
    let (status, body) = fixture
        .invoke(
            "github.issues_get",
            json!({"op": "pulls_merge", "repo": "owner/repo", "issue_number": 7}),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        fixture.stub.seen().len(),
        1,
        "a schema refusal never reaches the coding gateway"
    );

    // The gateway's allowlist refusal (403 github_permission_denied) is a typed entitlement
    // refusal at the engine, never a 500 and never an echo of the upstream body.
    fixture.stub.reply(
        StatusCode::FORBIDDEN,
        json!({
            "code": "github_permission_denied",
            "detail": "owner/repo is not on CODING_OUTPUT_REPOS"
        }),
    );
    let (status, body) = fixture.invoke("github.issues_get", input.clone()).await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "action-upstream-unauthenticated", "{body}");
    assert!(
        !body.to_string().contains("CODING_OUTPUT_REPOS"),
        "the upstream refusal body is not echoed to the caller: {body}"
    );

    // A gateway 404 (github_not_found) is a caller-visible external refusal.
    fixture
        .stub
        .reply(StatusCode::NOT_FOUND, json!({"code": "github_not_found"}));
    let (status, body) = fixture
        .invoke(
            "github.pulls_get",
            json!({"op": "pulls_get", "repo": "owner/repo", "pull_number": 3}),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-external-refused", "{body}");

    // A gateway 5xx is a retryable upstream failure.
    fixture.stub.reply(
        StatusCode::INTERNAL_SERVER_ERROR,
        json!({"code": "github_api_error"}),
    );
    let (status, body) = fixture
        .invoke(
            "github.workflows_list",
            json!({"op": "workflows_list", "repo": "owner/repo"}),
        )
        .await;
    assert_eq!(status, 502, "{body}");
    assert_eq!(body["type"], "action-upstream-failed", "{body}");

    for call in fixture.stub.seen() {
        assert!(
            call.authorization.is_none(),
            "no call to the coding gateway carries a bearer credential"
        );
        let object = call.body.as_object().expect("a JSON request body");
        for forbidden in [
            "token",
            "secret",
            "authorization",
            "url",
            "host",
            "command",
            "argv",
            "shell",
        ] {
            assert!(
                !object.contains_key(forbidden),
                "the gateway request must not carry {forbidden}"
            );
        }
    }
}
