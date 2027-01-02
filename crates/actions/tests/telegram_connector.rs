//! Telegram connector transport tests: reply chunking and retry (TGCH.7, TGCH.8).

use conveyor_actions::control::channels::{TELEGRAM_MESSAGE_LIMIT, send_telegram_message};
use serde_json::{Value, json};

/// A Bot API stub answering a scripted list of `(status, body)`, then 200 `{"ok": true}`.
async fn send_stub(
    script: Vec<(u16, Value)>,
) -> (String, std::sync::Arc<std::sync::Mutex<Vec<Value>>>) {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    use axum::response::IntoResponse;

    let seen = Arc::new(Mutex::new(Vec::new()));
    let script = Arc::new(Mutex::new(VecDeque::from(script)));
    let app = axum::Router::new().fallback(axum::routing::any({
        let seen = seen.clone();
        move |axum::Json(body): axum::Json<Value>| {
            let seen = seen.clone();
            let script = script.clone();
            async move {
                seen.lock().expect("bodies").push(body);
                let next = script.lock().expect("script").pop_front();
                match next {
                    Some((status, body)) => (
                        axum::http::StatusCode::from_u16(status).expect("status"),
                        axum::Json(body),
                    )
                        .into_response(),
                    None => axum::Json(json!({"ok": true})).into_response(),
                }
            }
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let addr = listener.local_addr().expect("local addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{addr}"), seen)
}

/// @verify=TGCH.7
#[tokio::test]
async fn a_reply_is_chunked_at_the_telegram_limit() {
    let (base, seen) = send_stub(Vec::new()).await;
    let text = format!("{}{}", "a".repeat(4090), "😀".repeat(20));
    let outcome = send_telegram_message(&base, "123:token", "42", None, &text).await;
    assert!(outcome.ok, "{:?}", outcome.error);
    let texts: Vec<String> = seen
        .lock()
        .expect("bodies")
        .iter()
        .filter_map(|body| body["text"].as_str().map(str::to_owned))
        .collect();
    assert!(
        texts.len() >= 2,
        "the long reply was split: {:?}",
        texts.len()
    );
    for chunk in &texts {
        let units: usize = chunk.chars().map(char::len_utf16).sum();
        assert!(
            units <= TELEGRAM_MESSAGE_LIMIT,
            "a chunk exceeded the limit: {units}"
        );
    }
    assert_eq!(texts.concat(), text, "the chunks preserve every character");
}

/// @verify=TGCH.8
#[tokio::test]
async fn a_rate_limited_or_failed_send_is_retried_honouring_retry_after() {
    let (base, seen) = send_stub(vec![
        (
            429,
            json!({
                "ok": false,
                "description": "Too Many Requests: retry after 1",
                "parameters": {"retry_after": 1}
            }),
        ),
        (200, json!({"ok": true})),
    ])
    .await;
    let started = std::time::Instant::now();
    let outcome = send_telegram_message(&base, "123:token", "42", None, "hello").await;
    assert!(outcome.ok, "{:?}", outcome.error);
    assert!(
        started.elapsed() >= std::time::Duration::from_millis(800),
        "retry_after was honoured: {:?}",
        started.elapsed()
    );
    assert_eq!(seen.lock().expect("bodies").len(), 2);

    let (base, seen) = send_stub(vec![
        (500, json!({"ok": false, "description": "boom"})),
        (502, json!({"ok": false, "description": "boom"})),
        (200, json!({"ok": true})),
    ])
    .await;
    let outcome = send_telegram_message(&base, "123:token", "42", None, "hello").await;
    assert!(outcome.ok, "{:?}", outcome.error);
    assert_eq!(seen.lock().expect("bodies").len(), 3, "5xx retried");

    let (base, seen) = send_stub(vec![(
        400,
        json!({"ok": false, "description": "Bad Request: chat not found"}),
    )])
    .await;
    let outcome = send_telegram_message(&base, "123:token", "42", None, "hello").await;
    assert!(!outcome.ok);
    assert_eq!(
        seen.lock().expect("bodies").len(),
        1,
        "a business refusal is not retried"
    );

    // A retry_after above the 30 s cap is returned as a retryable failure without sleeping.
    let (base, seen) = send_stub(vec![
        (
            429,
            json!({
                "ok": false,
                "description": "Too Many Requests: retry after 31",
                "parameters": {"retry_after": 31}
            }),
        ),
        (200, json!({"ok": true})),
    ])
    .await;
    let started = std::time::Instant::now();
    let outcome = send_telegram_message(&base, "123:token", "42", None, "hello").await;
    assert!(
        !outcome.ok,
        "an oversized retry_after is not retried inline"
    );
    assert_eq!(outcome.status_code, Some(429));
    assert!(
        started.elapsed() < std::time::Duration::from_secs(2),
        "the send did not sleep for the oversized retry_after: {:?}",
        started.elapsed()
    );
    assert_eq!(
        seen.lock().expect("bodies").len(),
        1,
        "no immediate retry for an oversized retry_after"
    );
}
