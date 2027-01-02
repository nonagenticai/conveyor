//! The invocation body is JSON whatever its `Content-Type`, and every envelope failure is the
//! same RFC 9457 problem the route has always returned.
//!
//! The body now reaches axum's `Json` through the framework rather than `serde_json` in this
//! crate; these tests pin the three failures that change must not alter.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::support;

use serde_json::Value;

struct Fixture {
    /// Held so the harness's pools outlive the assertions; the served app has its own.
    #[allow(dead_code)]
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    Fixture {
        pg,
        running,
        seeded,
    }
}

/// POST a raw body with no `Content-Type`: the protocol's body is JSON and callers have always
/// sent it without the header, so the extractor must normalise it before axum parses.
async fn post_raw(fixture: &Fixture, body: &str) -> (u16, Value) {
    let response = reqwest::Client::new()
        .post(format!(
            "{}/api/actions/departments.create/invocations",
            fixture.running.base()
        ))
        .header("authorization", "Bearer dev:alice")
        .header("x-active-tenant", fixture.seeded.tenant_id.to_string())
        .body(body.to_owned())
        .send()
        .await
        .expect("the route answers");
    let status = response.status().as_u16();
    let value = response.json::<Value>().await.unwrap_or(Value::Null);
    (status, value)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_malformed_body_is_the_same_invalid_json_problem() {
    let fixture = fixture().await;
    let (status, body) = post_raw(&fixture, "{not json").await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "body", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_json", "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_body_without_input_names_the_missing_field() {
    let fixture = fixture().await;
    let (status, body) = post_raw(&fixture, r#"{"approval_id": null}"#).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "input", "{body}");
    assert_eq!(body["errors"][0]["code"], "required", "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_id_that_is_not_a_uuid_is_refused() {
    let fixture = fixture().await;
    let (status, body) = post_raw(
        &fixture,
        r#"{"input": {"name": "Operations"}, "approval_id": 7}"#,
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "approval_id", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_type", "{body}");
}

/// A list of small objects: a few bytes each on the wire, and far more once parsed.
fn many_small_objects() -> String {
    format!(
        r#"{{"input": {{"name": [{}]}}}}"#,
        vec![r#"{"":0}"#; 400_000].join(",")
    )
}

/// @verify=REQMEM.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_body_of_too_many_values_is_refused_as_invalid_input() {
    let fixture = fixture().await;
    let (status, body) = post_raw(&fixture, &many_small_objects()).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "body", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");
    assert_eq!(
        body["errors"][0]["detail"], "the body holds too many values",
        "{body}"
    );
}

/// @verify=REQMEM.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_body_nested_too_deeply_is_refused_as_invalid_input() {
    let fixture = fixture().await;
    let nested = format!(
        r#"{{"input": {{"name": {}{}}}}}"#,
        "[".repeat(80),
        "]".repeat(80)
    );
    let (status, body) = post_raw(&fixture, &nested).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(
        body["errors"][0]["detail"], "the body is nested too deeply",
        "{body}"
    );
}

/// The caller is identified before the body is looked at, on both surfaces. A regression guard:
/// this held before bodies were measured as well.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_caller_without_a_credential_is_refused_before_the_body() {
    let fixture = fixture().await;
    let base = fixture.running.base();
    let address = base.strip_prefix("http://").expect("a plain address");
    for path in ["/api/actions/departments.create/invocations", "/mcp"] {
        // Only the head is sent, with the length of a body that never follows: a route that waited
        // for the body would give no answer. Sending the body as well lets the client lose the
        // answer, because the server may close the connection while the client still writes.
        let mut connection = TcpStream::connect(address).expect("reach the server");
        connection
            .set_read_timeout(Some(Duration::from_secs(30)))
            .expect("bound the read");
        write!(
            connection,
            "POST {path} HTTP/1.1\r\nhost: {address}\r\n\
             accept: application/json, text/event-stream\r\n\
             content-type: application/json\r\ncontent-length: {}\r\n\r\n",
            many_small_objects().len()
        )
        .expect("send the head");
        let mut status = String::new();
        BufReader::new(connection)
            .read_line(&mut status)
            .expect("the route answers before the body");
        assert!(status.starts_with("HTTP/1.1 401 "), "{path}: {status}");
    }
}

/// @verify=REQMEM.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_mcp_message_of_too_many_values_is_an_invalid_request() {
    let fixture = fixture().await;
    let message = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"arguments":{}}}}}"#,
        many_small_objects()
    );
    let response = reqwest::Client::new()
        .post(format!("{}/mcp", fixture.running.base()))
        .header("authorization", "Bearer dev:alice")
        .header("x-active-tenant", fixture.seeded.tenant_id.to_string())
        .header("accept", "application/json, text/event-stream")
        .header("content-type", "application/json")
        .body(message)
        .send()
        .await
        .expect("the route answers");
    assert_eq!(response.status().as_u16(), 400);
    let body = response.json::<Value>().await.expect("a JSON-RPC error");
    assert_eq!(body["error"]["code"], -32600, "{body}");
    assert_eq!(
        body["error"]["message"], "Invalid request: the body holds too many values",
        "{body}"
    );
}
