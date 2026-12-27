//! The MCP tool-surface filter (`X-Conveyor-Mcp-Tools`): a per-request header that narrows
//! `tools/list` and `tools/call` on the conveyor `/mcp` server to named action families and/or
//! exact action ids, mirroring the coding service's `X-Coding-Mcp-Tools`.
//!
//! The client is local to this file: the shared `support::Mcp` is content-bound by the
//! T2/T4/T16 rework gate evidence, so this test must not edit `support/mod.rs`.

use conveyor_actions::mcp::filter::ToolFilter;
use conveyor_auth::Role;
use serde_json::{Value, json};

use crate::support;

const HEADER: &str = "x-conveyor-mcp-tools";
const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running) {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running)
}

/// A minimal `/mcp` JSON-RPC client that carries `X-Conveyor-Mcp-Tools` per request.
struct Client {
    client: reqwest::Client,
    base: String,
    token: String,
    session: String,
    next_id: u64,
    headers: Vec<(String, String)>,
}

impl Client {
    /// `initialize` (which mints the session) and `notifications/initialized`.
    async fn connect(running: &support::Running, token: &str) -> Client {
        let client = reqwest::Client::new();
        let base = running.base();
        let response = client
            .post(format!("{base}/mcp"))
            .header("authorization", format!("Bearer {token}"))
            .header("accept", "application/json, text/event-stream")
            .header("content-type", "application/json")
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-06-18",
                    "capabilities": {},
                    "clientInfo": {"name": "conveyor-mcp-tool-filter-test", "version": "1"}
                }
            }))
            .send()
            .await
            .expect("mcp initialize");
        assert!(
            response.status().is_success(),
            "initialize failed: {}",
            response.status()
        );
        let session = response
            .headers()
            .get("mcp-session-id")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
            .expect("the server mints a session id");
        let client_request = client
            .post(format!("{base}/mcp"))
            .header("authorization", format!("Bearer {token}"))
            .header("accept", "application/json, text/event-stream")
            .header("content-type", "application/json")
            .header("mcp-session-id", &session)
            .json(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .send()
            .await
            .expect("initialized notification");
        assert!(client_request.status().is_success());
        Client {
            client,
            base,
            token: token.to_owned(),
            session,
            next_id: 2,
            headers: Vec::new(),
        }
    }

    fn set_header(&mut self, name: &str, value: &str) {
        self.headers.retain(|(existing, _)| existing != name);
        self.headers.push((name.to_owned(), value.to_owned()));
    }

    /// One JSON-RPC request; the whole envelope (a protocol error has `error`, not `result`).
    async fn raw(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let mut request = self
            .client
            .post(format!("{}/mcp", self.base))
            .header("authorization", format!("Bearer {}", self.token))
            .header("accept", "application/json, text/event-stream")
            .header("content-type", "application/json")
            .header("mcp-session-id", &self.session);
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        let response = request
            .json(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .send()
            .await
            .unwrap_or_else(|error| panic!("mcp {method}: {error}"));
        let status = response.status();
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let bytes = response.bytes().await.unwrap_or_default();
        assert!(
            status.is_success(),
            "mcp {method} HTTP {status}: {}",
            String::from_utf8_lossy(&bytes)
        );
        if content_type.starts_with("text/event-stream") {
            let text = String::from_utf8_lossy(&bytes);
            for line in text.lines() {
                if let Some(data) = line.strip_prefix("data:")
                    && let Ok(value) = serde_json::from_str::<Value>(data.trim())
                    && value.get("id").is_some()
                {
                    return value;
                }
            }
            panic!("no JSON-RPC response in the SSE stream: {text}");
        }
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|error| panic!("mcp {method} body is not JSON: {error}"))
    }

    async fn list_tools(&mut self) -> Value {
        let response = self.raw("tools/list", json!({})).await;
        response
            .get("result")
            .cloned()
            .unwrap_or_else(|| panic!("tools/list failed: {response}"))
    }

    async fn call(&mut self, tool: &str, arguments: Value) -> Value {
        let response = self
            .raw("tools/call", json!({"name": tool, "arguments": arguments}))
            .await;
        response
            .get("result")
            .cloned()
            .unwrap_or_else(|| panic!("tools/call {tool} failed: {response}"))
    }
}

/// The `_meta.operation` of every listed tool, sorted.
fn operations(listed: &Value) -> Vec<String> {
    let mut names: Vec<String> = listed["tools"]
        .as_array()
        .expect("tools is an array")
        .iter()
        .map(|tool| {
            tool["_meta"]["operation"]
                .as_str()
                .unwrap_or_else(|| panic!("a tool without _meta.operation: {tool}"))
                .to_owned()
        })
        .collect();
    names.sort();
    names
}

/// The admin role's granted registry surface, sorted — what an absent header must list.
fn granted_surface() -> Vec<String> {
    let mut names: Vec<String> = conveyor_actions::registry::registry()
        .tools(Role::Admin)
        .into_iter()
        .filter_map(|tool| tool["_meta"]["operation"].as_str().map(str::to_owned))
        .collect();
    names.sort();
    names
}

fn error_code(response: &Value) -> i64 {
    response["error"]["code"]
        .as_i64()
        .unwrap_or_else(|| panic!("no JSON-RPC error in {response}"))
}

/// @verify=MCPFILTER.1 — absent, empty and all are the full surface; a family or exact id
/// narrows it.
#[test]
fn absent_and_all_are_the_full_surface_and_tokens_narrow_it() {
    for raw in [None, Some(""), Some("  "), Some("all"), Some("ALL")] {
        let filter = ToolFilter::parse(raw).unwrap_or_else(|error| panic!("{raw:?}: {error}"));
        assert_eq!(filter, ToolFilter::all(), "{raw:?}");
        assert!(filter.allows_action("projects.get"));
        assert!(filter.allows_action("cards.get"));
        // Unknown names fall through to the dispatcher's own error on the full surface.
        assert!(filter.allows_action("no_such_action"));
    }

    let family = ToolFilter::parse(Some("projects")).unwrap();
    assert!(family.allows_action("projects.get"));
    assert!(family.allows_action("projects.create"));
    assert!(!family.allows_action("cards.get"));

    let exact = ToolFilter::parse(Some("projects.get")).unwrap();
    assert!(exact.allows_action("projects.get"));
    assert!(!exact.allows_action("projects.create"));
    assert!(!exact.allows_action("cards.get"));

    let mixed = ToolFilter::parse(Some("projects, cards.create")).unwrap();
    assert!(mixed.allows_action("projects.get"));
    assert!(mixed.allows_action("cards.create"));
    assert!(!mixed.allows_action("cards.get"));

    let ids = ToolFilter::parse(Some("projects.get,projects.create")).unwrap();
    assert!(ids.allows_action("projects.get"));
    assert!(ids.allows_action("projects.create"));
    assert!(!ids.allows_action("projects.list"));
}

/// @verify=MCPFILTER.2 — an unknown token or an empty selection is an error, never a silent
/// empty list.
#[test]
fn unknown_tokens_and_empty_selections_are_errors() {
    let error = ToolFilter::parse(Some("bogus")).unwrap_err();
    assert!(error.contains("unknown token \"bogus\""), "{error}");
    assert!(ToolFilter::parse(Some("all,projects")).is_err());
    assert!(ToolFilter::parse(Some(",")).is_err());
    assert!(ToolFilter::parse(Some("projects.")).is_err());
    assert!(ToolFilter::parse(Some("projects.get.x")).is_err());
}

/// @verify=MCPFILTER.3 — an absent header keeps the granted tool surface unchanged.
#[tokio::test]
async fn absent_header_keeps_the_granted_surface() {
    let (_pg, running) = fixture().await;
    let mut mcp = Client::connect(&running, TOKEN).await;

    let absent = operations(&mcp.list_tools().await);
    let granted = granted_surface();
    assert_eq!(
        absent, granted,
        "an absent header lists the full granted surface"
    );
    assert!(absent.contains(&"projects.get".to_owned()));
    assert!(absent.contains(&"cards.get".to_owned()));

    // `all` is the same full surface.
    mcp.set_header(HEADER, "all");
    assert_eq!(
        operations(&mcp.list_tools().await),
        granted,
        "`all` is the full surface"
    );

    // An empty header is the full surface too, and a granted tool still invokes.
    mcp.set_header(HEADER, "");
    let me = mcp.call("me_get", json!({})).await;
    assert_eq!(
        me["isError"], false,
        "a granted tool invokes through tools/call: {me}"
    );
}

/// @verify=MCPFILTER.4 — a family token narrows tools/list to that family.
#[tokio::test]
async fn family_token_narrows_tools_list_to_the_family() {
    let (_pg, running) = fixture().await;
    let mut mcp = Client::connect(&running, TOKEN).await;
    mcp.set_header(HEADER, "projects");

    let names = operations(&mcp.list_tools().await);
    assert!(!names.is_empty(), "the projects family has tools");
    assert!(
        names
            .iter()
            .all(|operation| operation.starts_with("projects.")),
        "every listed tool is in the projects family: {names:?}"
    );
    assert!(names.contains(&"projects.get".to_owned()), "{names:?}");
    assert!(!names.contains(&"cards.get".to_owned()), "{names:?}");
}

/// @verify=MCPFILTER.5 — an exact action token narrows tools/list to that action only.
#[tokio::test]
async fn exact_action_token_narrows_tools_list_to_that_action() {
    let (_pg, running) = fixture().await;
    let mut mcp = Client::connect(&running, TOKEN).await;
    mcp.set_header(HEADER, "projects.get");

    let names = operations(&mcp.list_tools().await);
    assert_eq!(names, vec!["projects.get".to_owned()]);
}

/// @verify=MCPFILTER.6 — a bad token answers JSON-RPC -32602 on tools/list and tools/call.
#[tokio::test]
async fn bad_token_is_invalid_params_on_list_and_call() {
    let (_pg, running) = fixture().await;
    let mut mcp = Client::connect(&running, TOKEN).await;
    mcp.set_header(HEADER, "bogus");

    let listed = mcp.raw("tools/list", json!({})).await;
    assert_eq!(error_code(&listed), -32602, "{listed}");
    assert!(
        listed["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("bogus"),
        "the refusal names the unknown token: {listed}"
    );

    let called = mcp
        .raw(
            "tools/call",
            json!({"name": "projects_get", "arguments": {"id": "00000000-0000-0000-0000-000000000000"}}),
        )
        .await;
    assert_eq!(error_code(&called), -32602, "{called}");
}

/// @verify=MCPFILTER.7 — tools/call outside the filter is refused and inside it still invokes.
#[tokio::test]
async fn call_outside_the_filter_is_refused_and_inside_still_invokes() {
    let (_pg, running) = fixture().await;
    let mut mcp = Client::connect(&running, TOKEN).await;
    mcp.set_header(HEADER, "projects,me.get");

    let refused = mcp
        .raw(
            "tools/call",
            json!({"name": "cards_get", "arguments": {"id": "00000000-0000-0000-0000-000000000000"}}),
        )
        .await;
    assert_eq!(error_code(&refused), -32602, "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("tool \"cards_get\" is not exposed by this server (X-Conveyor-Mcp-Tools)"),
        "the refusal is the not-exposed message: {refused}"
    );

    let allowed = mcp.call("me_get", json!({})).await;
    assert_eq!(
        allowed["isError"], false,
        "a tool inside the filter is not refused and returns a result: {allowed}"
    );
}
