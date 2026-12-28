// @verify=ASYNC-DRAIN.1
//! S10 §5.4 — the `copilot.turn.drain` job arm runs an accepted turn to its terminal state through
//! the real worker child.
//!
//! This is the integration the async path depends on: the API test proves `drain` is idempotent,
//! but only the worker's dispatch table decides whether an accepted turn is ever drained. A
//! missing or misspelled arm leaves every async turn `streaming` forever.

use crate::common;

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::time::Duration;

use serde_json::json;
use uuid::Uuid;

/// Read one HTTP request completely: headers to the blank line, then the `content-length`
/// body, bounded so a malformed request cannot hang the stub.
///
/// The stub answers one request and closes. Reading only the first chunk leaves the rest of a
/// larger body — the copilot sends the caller's whole action surface as `tools` — unread in the
/// socket, and closing a socket that still holds unread bytes sends RST, which can reach the
/// worker before it has read the reply and fail the turn. Measured 2026-12-27 on the gate host:
/// the drain test failed intermittently with the turn `failed` for that race.
fn read_request(stream: &mut TcpStream) -> Vec<u8> {
    const MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;
    let mut request: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 16 * 1024];
    let mut header_end: Option<usize> = None;
    let mut content_length: usize = 0;
    loop {
        if let Some(end) = header_end
            && request.len() >= end + content_length
        {
            break;
        }
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                request.extend_from_slice(&chunk[..read]);
                if header_end.is_none()
                    && let Some(position) = request.windows(4).position(|w| w == b"\r\n\r\n")
                {
                    let end = position + 4;
                    header_end = Some(end);
                    let head = String::from_utf8_lossy(&request[..end]).to_ascii_lowercase();
                    for line in head.lines() {
                        if let Some(value) = line.strip_prefix("content-length:") {
                            content_length = value.trim().parse().unwrap_or(0);
                        }
                    }
                }
                if request.len() > MAX_REQUEST_BYTES {
                    break;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    request
}

/// A one-shot `completions.create` stub: accept one request, answer one completion document.
///
/// The accept is bounded: a turn that fails before its model call must not leave this thread —
/// and therefore `join` — waiting for a connection that never comes. The bound exceeds the
/// test's own 30 s wait so the stub is still listening when a slowly started worker calls it.
fn completion_stub() -> (String, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind the completion stub");
    listener
        .set_nonblocking(true)
        .expect("the stub's listener is non-blocking");
    let port = listener.local_addr().expect("stub address").port();
    let handle = std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        loop {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    // The listener is non-blocking, and an accepted stream inherits that mode.
                    // Go blocking with a bound so the read waits for the request bytes instead of
                    // returning WouldBlock and answering/closing before the client has sent.
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
                    let _request = read_request(&mut stream);
                    // #3767 refuses an empty reply as `assistant_empty`; the stub answers a
                    // visible reply so the drained turn completes.
                    let body = json!({
                        "model": "stub-model",
                        "choices": [{"message": {"role": "assistant", "content": "stub answer"}}],
                    })
                    .to_string();
                    let response = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(response.as_bytes());
                    let _ = stream.flush();
                    // Half-close the write side and drain to EOF so the close is a FIN, never an
                    // RST from unread request bytes.
                    let _ = stream.shutdown(Shutdown::Write);
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
                    let mut drain = [0u8; 4096];
                    while let Ok(read) = stream.read(&mut drain) {
                        if read == 0 {
                            break;
                        }
                    }
                    return;
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    if std::time::Instant::now() > deadline {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(_) => return,
            }
        }
    });
    (format!("http://127.0.0.1:{port}"), handle)
}

async fn turn_status(db: &common::TestDb, turn: Uuid) -> String {
    sqlx::query_scalar("SELECT meta->>'status' FROM conversation_turn WHERE id = $1")
        .bind(turn)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the turn status")
}

/// @verify=WREADY.6 — the stub reads the whole request and closes cleanly, and the test waits
/// for the worker's heartbeat before its functional wait.
#[tokio::test(flavor = "multi_thread")]
async fn the_worker_drains_an_accepted_turn_to_terminal() {
    let db = common::TestDb::fresh().await;
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('drain', 'Drain') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant");
    // SPEC D27: the copilot compiles its system message from the tenant's prompt catalogue, so a
    // tenant without it fails the turn before any model call.
    conveyor_store::seed::prompts_for_tenant(&db.super_pool, tenant_id)
        .await
        .expect("seed the prompt catalogue");
    let user: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name, kind)
         VALUES ('dev:alice', 'Alice', 'human') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed user");
    let conversation: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, title)
         VALUES ($1, $2, 'drain') RETURNING id",
    )
    .bind(tenant_id)
    .bind(user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed conversation");

    // The row the async handler leaves behind: a streaming assistant turn with its queue
    // descriptor, and the drain job.
    let meta = json!({
        "status": "streaming",
        "queue": {"actor_id": user, "actor_kind": "human", "role": "admin", "redriven": false},
    });
    let turn: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation_turn (tenant_id, conversation_id, seq, role, body, meta)
         VALUES ($1, $2, 2, 'assistant', '', $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(conversation)
    .bind(&meta)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed turn");
    let payload = json!({
        "conversation_id": conversation,
        "turn_id": turn,
        "project_id": null,
    });
    sqlx::query(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload, max_attempts)
         VALUES ($1, 'copilot.turn.drain', $2, $3, 3)",
    )
    .bind(tenant_id)
    .bind(format!("copilot.turn:{turn}"))
    .bind(&payload)
    .execute(&db.super_pool)
    .await
    .expect("enqueue the drain job");

    let (base, stub) = completion_stub();
    common::register_service_endpoint(&db, tenant_id, "llm_medium", &base).await;
    let _worker = common::WorkerChild::spawn_with_env(
        env!("CARGO_BIN_EXE_conveyor"),
        &db,
        &[("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1")],
    )
    .await;

    common::wait_for(
        "the worker to drain the accepted turn",
        Duration::from_secs(30),
        || async { turn_status(&db, turn).await != "streaming" },
    )
    .await;
    let _ = stub.join();

    let status = turn_status(&db, turn).await;
    let meta: serde_json::Value =
        sqlx::query_scalar("SELECT meta FROM conversation_turn WHERE id = $1")
            .bind(turn)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the turn meta");
    assert_eq!(
        status, "completed",
        "the worker ran the copilot.turn.drain arm; turn meta: {meta}"
    );
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'conversation_turn.created' AND aggregate_id = $2",
    )
    .bind(tenant_id)
    .bind(turn)
    .fetch_one(&db.super_pool)
    .await
    .expect("count events");
    assert_eq!(events, 1, "one terminal event");
}
