//! The shared HTTP helpers of these tests ([`support::Running`], [`support::Mcp`]) fail a test when
//! they cannot read an answer, so a broken or foreign answer never counts as an empty one.
//!
//! The answers come from a real TCP server on this machine; the helpers are the ones every test
//! uses, pointed at that server.

use std::future::Future;
use std::net::SocketAddr;

use reqwest::Method;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::support::{Mcp, Pg, Running};

const PATH: &str = "/api/projects/one";

/// Read one whole request, so that closing the connection afterwards loses no answer.
async fn read_request(socket: &mut TcpStream) {
    let mut request = Vec::new();
    let mut buffer = [0_u8; 4096];
    loop {
        let text = String::from_utf8_lossy(&request).to_ascii_lowercase();
        if let Some(head) = text.find("\r\n\r\n") {
            let length = text[..head]
                .lines()
                .find_map(|line| line.strip_prefix("content-length:"))
                .map_or(0, |value| {
                    value.trim().parse::<usize>().expect("a content length")
                });
            if request.len() >= head + 4 + length {
                break;
            }
        }
        let read = socket.read(&mut buffer).await.expect("read the request");
        assert!(read > 0, "the request broke off");
        request.extend_from_slice(&buffer[..read]);
    }
}

/// A server that gives every request `body` under a head that announces `length` bytes, and then
/// closes the connection.
async fn server(status: &str, content_type: &str, length: usize, body: &str) -> SocketAddr {
    let answer = format!(
        "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\nmcp-session-id: session\r\n\
         content-length: {length}\r\nconnection: close\r\n\r\n{body}"
    );
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the answering server");
    let addr = listener.local_addr().expect("its address");
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.expect("accept a connection");
            read_request(&mut socket).await;
            socket
                .write_all(answer.as_bytes())
                .await
                .expect("write the answer");
            socket.shutdown().await.expect("close the connection");
        }
    });
    addr
}

/// The shared app helper, pointed at `addr` instead of its own app.
async fn helper_at(pg: &Pg, addr: SocketAddr) -> Running {
    let mut running = Running::start(pg).await;
    running.addr = addr;
    running
}

/// What a test reads through [`Running::http`].
async fn read(running: Running) -> (u16, Value) {
    running
        .http(Method::GET, PATH, Some("dev:alice"), &[], None)
        .await
}

/// What a test reads through [`Mcp::connect`].
async fn read_mcp(running: Running) -> Value {
    Mcp::connect(&running, "dev:alice").await.initialize
}

/// The message with which `reading` fails its test.
async fn failure<T>(reading: impl Future<Output = T> + Send + 'static) -> String
where
    T: std::fmt::Debug + Send + 'static,
{
    match tokio::spawn(reading).await {
        Ok(value) => panic!("the helper returned {value:?} for an answer it cannot read"),
        Err(error) => error
            .into_panic()
            .downcast_ref::<String>()
            .cloned()
            .expect("the failure has a message"),
    }
}

/// An answer that stops in the middle fails the test that reads it; the same answer in full is
/// returned.
///
/// @verify=READFAIL.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answer_that_breaks_off_fails_the_test() {
    let pg = Pg::fresh().await;
    let whole = r#"{"output":{"name":"first project"}}"#;
    let half = &whole[..20];

    let broken = server("200 OK", "application/json", whole.len(), half).await;
    let message = failure(read(helper_at(&pg, broken).await)).await;
    assert!(message.contains("could not be read"), "{message}");
    assert!(message.contains("HTTP 200"), "{message}");
    assert!(message.contains(PATH), "{message}");

    let message = failure(read_mcp(helper_at(&pg, broken).await)).await;
    assert!(message.contains("could not be read"), "{message}");
    assert!(message.contains("/mcp"), "{message}");

    // An answer that stops before its first byte is broken too, not empty.
    let silent = server("200 OK", "application/json", whole.len(), "").await;
    let message = failure(read(helper_at(&pg, silent).await)).await;
    assert!(message.contains("could not be read"), "{message}");

    let complete = server("200 OK", "application/json", whole.len(), whole).await;
    let (status, body) = read(helper_at(&pg, complete).await).await;
    assert_eq!(status, 200);
    assert_eq!(body, json!({"output": {"name": "first project"}}));
}

/// An answer in plain text fails the test that reads it, and the message shows the status, the
/// path and how the text starts. Only an answer that may be empty is read without a body.
///
/// @verify=READFAIL.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answer_that_is_not_json_fails_the_test() {
    let pg = Pg::fresh().await;
    let text = format!("upstream is away{}the end", " ".repeat(400));

    let plain = server("502 Bad Gateway", "text/plain", text.len(), &text).await;
    let message = failure(read(helper_at(&pg, plain).await)).await;
    assert!(message.contains("not JSON"), "{message}");
    assert!(message.contains("502"), "{message}");
    assert!(message.contains(PATH), "{message}");
    assert!(message.contains("upstream is away"), "{message}");
    assert!(!message.contains("the end"), "only the start: {message}");

    let welcome = "welcome";
    let plain = server("200 OK", "text/plain", welcome.len(), welcome).await;
    let message = failure(read_mcp(helper_at(&pg, plain).await)).await;
    assert!(message.contains("200"), "{message}");
    assert!(message.contains("/mcp"), "{message}");
    assert!(message.contains(welcome), "{message}");

    let none = server("204 No Content", "text/plain", 0, "").await;
    assert_eq!(read(helper_at(&pg, none).await).await, (204, Value::Null));
    let empty = server("200 OK", "text/plain", 0, "").await;
    let message = failure(read(helper_at(&pg, empty).await)).await;
    assert!(message.contains("has no body"), "{message}");
}
